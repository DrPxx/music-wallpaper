use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::domain::{ArtworkAsset, ArtworkStatus, CacheStats, Playlist, Track, MAX_CACHE_BYTES};

pub struct ArtworkCache {
    root: PathBuf,
}

impl ArtworkCache {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn artwork_dir(&self) -> PathBuf {
        self.root.join("artwork")
    }

    pub fn tmp_dir(&self) -> PathBuf {
        self.artwork_dir().join("tmp")
    }

    pub fn key_for_url(url: &str) -> String {
        let normalized = url
            .split('?')
            .next()
            .unwrap_or(url)
            .trim()
            .to_ascii_lowercase();
        let mut hasher = Sha256::new();
        hasher.update(normalized.as_bytes());
        hex::encode(hasher.finalize())
    }

    pub fn path_for_key(&self, key: &str) -> PathBuf {
        let prefix = &key[..key.len().min(2)];
        self.artwork_dir().join(prefix).join(format!("{key}.webp"))
    }

    pub fn cleanup_tmp(&self) -> std::io::Result<()> {
        let tmp = self.tmp_dir();
        if tmp.exists() {
            std::fs::remove_dir_all(&tmp)?;
        }
        std::fs::create_dir_all(&tmp)?;
        Ok(())
    }

    pub fn stats(&self, playlist_count: u32) -> CacheStats {
        let mut byte_size = 0u64;
        let mut artwork_count = 0u32;
        if let Ok(entries) = walk(&self.artwork_dir()) {
            for (path, len) in entries {
                if path.extension().and_then(|e| e.to_str()) == Some("webp") {
                    artwork_count += 1;
                    byte_size += len;
                }
            }
        }
        CacheStats {
            artwork_count,
            byte_size,
            limit_bytes: MAX_CACHE_BYTES,
            playlist_count,
        }
    }

    pub fn evict_unreferenced(&self, referenced: &HashSet<String>) -> std::io::Result<u64> {
        let mut files = walk(&self.artwork_dir())?;
        files.sort_by_key(|(_, len)| *len);
        files.sort_by_key(|(path, _)| path.metadata().and_then(|m| m.accessed()).ok());
        let mut total: u64 = files.iter().map(|(_, len)| *len).sum();
        let mut removed = 0u64;
        for (path, len) in files {
            if total <= MAX_CACHE_BYTES {
                break;
            }
            let key = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string();
            if referenced.contains(&key) {
                continue;
            }
            if std::fs::remove_file(&path).is_ok() {
                total = total.saturating_sub(len);
                removed += len;
            }
        }
        Ok(removed)
    }

    pub fn referenced_keys(playlists: &[Playlist]) -> HashSet<String> {
        playlists
            .iter()
            .flat_map(|p| p.tracks.iter())
            .filter_map(|t| t.artwork_key.clone())
            .collect()
    }
}

pub fn assign_keys(tracks: &mut [Track]) {
    let mut seen: HashMap<String, String> = HashMap::new();
    for track in tracks {
        if let Some(url) = &track.artwork_url {
            let key = seen
                .entry(url.clone())
                .or_insert_with(|| ArtworkCache::key_for_url(url))
                .clone();
            track.artwork_key = Some(key);
        }
    }
}

pub fn unique_downloads(tracks: &[Track]) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for track in tracks {
        if let (Some(url), Some(key)) = (&track.artwork_url, &track.artwork_key) {
            if seen.insert(key.clone()) {
                out.push((key.clone(), url.clone()));
            }
        }
    }
    out
}

pub fn ready_asset(
    key: &str,
    url: &str,
    path: &Path,
    width: u32,
    height: u32,
    bytes: u64,
) -> ArtworkAsset {
    ArtworkAsset {
        key: key.to_string(),
        original_url: redact_url(url),
        local_path: path.to_string_lossy().into_owned(),
        width,
        height,
        byte_size: bytes,
        status: ArtworkStatus::Ready,
    }
}

fn redact_url(url: &str) -> String {
    if url.starts_with("demo://") {
        url.to_string()
    } else if let Some((base, _)) = url.split_once('?') {
        base.to_string()
    } else {
        url.to_string()
    }
}

fn walk(root: &Path) -> std::io::Result<Vec<(PathBuf, u64)>> {
    let mut out = Vec::new();
    if !root.exists() {
        return Ok(out);
    }
    fn rec(dir: &Path, out: &mut Vec<(PathBuf, u64)>) -> std::io::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                rec(&path, out)?;
            } else if let Ok(meta) = entry.metadata() {
                out.push((path, meta.len()));
            }
        }
        Ok(())
    }
    rec(root, &mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_url_shares_sha256_key() {
        let a = ArtworkCache::key_for_url("https://p1.music.126.net/abc.jpg?param=512y512");
        let b = ArtworkCache::key_for_url("https://p1.music.126.net/abc.jpg?param=300y300");
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
    }

    #[test]
    fn unique_downloads_dedupes_albums() {
        let mut tracks = vec![
            Track {
                id: "1".into(),
                title: "a".into(),
                album_id: "1".into(),
                album_name: "A".into(),
                artists: vec![],
                artwork_url: Some("https://x/a.jpg".into()),
                artwork_key: None,
            },
            Track {
                id: "2".into(),
                title: "b".into(),
                album_id: "1".into(),
                album_name: "A".into(),
                artists: vec![],
                artwork_url: Some("https://x/a.jpg".into()),
                artwork_key: None,
            },
        ];
        assign_keys(&mut tracks);
        assert_eq!(unique_downloads(&tracks).len(), 1);
    }
}
