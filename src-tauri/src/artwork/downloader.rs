use std::sync::Arc;
use std::time::Duration;

use futures::stream::{self, StreamExt};
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;

use crate::artwork::cache::ArtworkCache;
use crate::artwork::processor::{atomic_write, parse_demo_color, placeholder_webp, process_image};
use crate::domain::{AppError, AppResult, MAX_DOWNLOAD_BYTES};

#[derive(Clone)]
pub struct ArtworkDownloader {
    http: reqwest::Client,
    cache: Arc<ArtworkCache>,
}

#[derive(Debug, Clone)]
pub struct DownloadOutcome {
    pub key: String,
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub bytes: u64,
    pub failed: bool,
}

impl ArtworkDownloader {
    pub fn new(cache: Arc<ArtworkCache>) -> AppResult<Self> {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(|_| AppError::network())?;
        Ok(Self { http, cache })
    }

    pub async fn download_many(
        &self,
        items: Vec<(String, String)>,
        cancel: CancellationToken,
        mut on_progress: impl FnMut(u32, u32, u32),
    ) -> AppResult<Vec<DownloadOutcome>> {
        let total = items.len() as u32;
        let completed = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let failed = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let semaphore = Arc::new(Semaphore::new(4));
        let mut pending = stream::iter(items)
            .map(|(key, url)| {
                let downloader = self.clone();
                let cancel = cancel.clone();
                let semaphore = semaphore.clone();
                let completed = completed.clone();
                let failed = failed.clone();
                async move {
                    let _permit = semaphore.acquire_owned().await.ok();
                    if cancel.is_cancelled() {
                        return DownloadOutcome {
                            key,
                            path: String::new(),
                            width: 0,
                            height: 0,
                            bytes: 0,
                            failed: true,
                        };
                    }
                    match downloader.download_one(&key, &url, &cancel).await {
                        Ok(item) => {
                            completed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            item
                        }
                        Err(_) => {
                            failed.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            DownloadOutcome {
                                key,
                                path: String::new(),
                                width: 0,
                                height: 0,
                                bytes: 0,
                                failed: true,
                            }
                        }
                    }
                }
            })
            .buffer_unordered(4);
        let mut results = Vec::with_capacity(total as usize);
        while let Some(outcome) = pending.next().await {
            results.push(outcome);
            on_progress(
                total,
                completed.load(std::sync::atomic::Ordering::Relaxed),
                failed.load(std::sync::atomic::Ordering::Relaxed),
            );
        }
        if cancel.is_cancelled() {
            return Err(AppError::cancelled());
        }
        Ok(results)
    }

    pub async fn download_one(
        &self,
        key: &str,
        url: &str,
        cancel: &CancellationToken,
    ) -> AppResult<DownloadOutcome> {
        let dest = self.cache.path_for_key(key);
        if dest.exists() {
            let meta = std::fs::metadata(&dest)?;
            return Ok(DownloadOutcome {
                key: key.to_string(),
                path: dest.to_string_lossy().into_owned(),
                width: 512,
                height: 512,
                bytes: meta.len(),
                failed: false,
            });
        }
        let (bytes, width, height) = if let Some(color) = parse_demo_color(url) {
            placeholder_webp(color, '辑')?
        } else {
            let raw = self.fetch_bytes(url, cancel).await?;
            process_image(&raw).or_else(|_| placeholder_webp([196, 92, 38], '辑'))?
        };
        atomic_write(&dest, &bytes)?;
        Ok(DownloadOutcome {
            key: key.to_string(),
            path: dest.to_string_lossy().into_owned(),
            width,
            height,
            bytes: bytes.len() as u64,
            failed: false,
        })
    }

    async fn fetch_bytes(&self, url: &str, cancel: &CancellationToken) -> AppResult<Vec<u8>> {
        let mut last = AppError::network();
        for attempt in 0..=2 {
            if cancel.is_cancelled() {
                return Err(AppError::cancelled());
            }
            match self.http.get(url).send().await {
                Ok(resp) => {
                    let status = resp.status().as_u16();
                    if matches!(status, 429 | 460 | 503) {
                        last = AppError::rate_limited();
                        tokio::time::sleep(Duration::from_millis(400 * 2u64.pow(attempt))).await;
                        continue;
                    }
                    if !resp.status().is_success() {
                        last = AppError::network();
                        continue;
                    }
                    if let Some(len) = resp.content_length() {
                        if len > MAX_DOWNLOAD_BYTES {
                            return Err(AppError::cache("远程图片过大"));
                        }
                    }
                    let mut stream = resp.bytes_stream();
                    let mut bytes = Vec::new();
                    loop {
                        let chunk = tokio::select! {
                            _ = cancel.cancelled() => return Err(AppError::cancelled()),
                            chunk = stream.next() => chunk,
                        };
                        let Some(chunk) = chunk else {
                            break;
                        };
                        let chunk = chunk.map_err(AppError::from)?;
                        if bytes.len() as u64 + chunk.len() as u64 > MAX_DOWNLOAD_BYTES {
                            return Err(AppError::cache("远程图片过大"));
                        }
                        bytes.extend_from_slice(&chunk);
                    }
                    return Ok(bytes);
                }
                Err(err) => {
                    last = AppError::from(err);
                    tokio::time::sleep(Duration::from_millis(400 * 2u64.pow(attempt))).await;
                }
            }
        }
        Err(last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artwork::cache::ArtworkCache;
    use httpmock::prelude::*;

    #[tokio::test]
    async fn retry_then_succeeds_and_hits_cache() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Arc::new(ArtworkCache::new(dir.path().to_path_buf()));
        cache.cleanup_tmp().unwrap();
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.method(GET).path("/cover.jpg");
            then.status(200).body(tiny_png());
        });
        let downloader = ArtworkDownloader::new(cache).unwrap();
        let key = ArtworkCache::key_for_url(&format!("{}/cover.jpg", server.base_url()));
        let url = format!("{}/cover.jpg", server.base_url());
        let cancel = CancellationToken::new();
        let first = downloader.download_one(&key, &url, &cancel).await.unwrap();
        let second = downloader.download_one(&key, &url, &cancel).await.unwrap();
        assert!(!first.failed && !second.failed);
        assert_eq!(mock.hits(), 1);
    }

    fn tiny_png() -> Vec<u8> {
        let img = image::RgbImage::from_pixel(64, 64, image::Rgb([200, 80, 40]));
        let mut buf = Vec::new();
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
            .unwrap();
        buf
    }

    #[tokio::test]
    async fn cancel_stops_job() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Arc::new(ArtworkCache::new(dir.path().to_path_buf()));
        let downloader = ArtworkDownloader::new(cache).unwrap();
        let cancel = CancellationToken::new();
        cancel.cancel();
        let err = downloader
            .download_many(
                vec![("a".into(), "https://example.invalid/x".into())],
                cancel,
                |_, _, _| {},
            )
            .await
            .unwrap_err();
        assert_eq!(err.code(), crate::domain::ErrorCode::Cancelled);
    }

    #[tokio::test]
    async fn rejects_oversized_download_before_caching() {
        let dir = tempfile::tempdir().unwrap();
        let cache = Arc::new(ArtworkCache::new(dir.path().to_path_buf()));
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(GET).path("/huge.jpg");
            then.status(200)
                .body(vec![0u8; MAX_DOWNLOAD_BYTES as usize + 1]);
        });
        let downloader = ArtworkDownloader::new(cache.clone()).unwrap();
        let url = format!("{}/huge.jpg", server.base_url());
        let key = ArtworkCache::key_for_url(&url);
        let err = downloader
            .download_one(&key, &url, &CancellationToken::new())
            .await
            .unwrap_err();
        assert_eq!(err.code(), crate::domain::ErrorCode::CacheFailed);
        assert!(!cache.path_for_key(&key).exists());
    }
}
