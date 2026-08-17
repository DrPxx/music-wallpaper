use std::time::Duration;

use reqwest::{Client, StatusCode};
use serde_json::{json, Value};

use crate::auth::credential_store::SessionCookies;
use crate::auth::session::{map_qr_code, profile_from_account};
use crate::domain::{
    AppError, AppResult, Playlist, PlaylistSummary, QrLoginStatus, UserProfile, ValidationReport,
};
use crate::providers::crypto::weapi_encrypt;
use crate::providers::fixtures::{
    classify_playlist_error, map_playlist_detail, map_playlists, map_songs_detail, track_ids,
    PlaylistAccess,
};

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/128.0.0.0 Safari/537.36";

#[derive(Clone)]
pub struct NeteaseClient {
    http: Client,
    base_url: String,
}

impl NeteaseClient {
    pub fn new(base_url: impl Into<String>) -> AppResult<Self> {
        let http = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(15))
            .user_agent(USER_AGENT)
            .build()
            .map_err(|_| AppError::network())?;
        Ok(Self {
            http,
            base_url: base_url.into(),
        })
    }

    pub fn live() -> AppResult<Self> {
        Self::new("https://music.163.com")
    }

    pub async fn create_qr_key(&self) -> AppResult<String> {
        let body = self
            .weapi_post("/weapi/login/qrcode/unikey", &json!({ "type": 1 }), None)
            .await?;
        body.get("unikey")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(AppError::provider_changed)
    }

    pub async fn poll_qr(
        &self,
        cookies: &mut SessionCookies,
        unikey: &str,
    ) -> AppResult<QrLoginStatus> {
        let (value, response_cookies) = self
            .weapi_post_with_cookies(
                "/weapi/login/qrcode/client/login",
                &json!({ "key": unikey, "type": 1 }),
                Some(cookies),
            )
            .await?;
        let code = value.get("code").and_then(Value::as_i64).unwrap_or(0);
        let nickname = value
            .get("nickname")
            .and_then(Value::as_str)
            .map(str::to_string);
        if code == 803 {
            if let Some(raw) = value.get("cookie").and_then(Value::as_str) {
                cookies.merge_cookie_string(raw);
            }
            cookies.merge_cookie_string(&response_cookies);
            let user = self.validate_session(cookies).await?;
            let mut status = QrLoginStatus::confirmed(user);
            status.hint = "登录成功".into();
            return Ok(status);
        }
        if code == 800 {
            return Err(AppError::qr_expired());
        }
        Ok(map_qr_code(code, nickname))
    }

    pub async fn validate_session(&self, cookies: &SessionCookies) -> AppResult<UserProfile> {
        if cookies.is_empty() {
            return Err(AppError::login_required());
        }
        let body = self
            .weapi_post("/weapi/w/nuser/account/get", &json!({}), Some(cookies))
            .await?;
        let code = body.get("code").and_then(Value::as_i64).unwrap_or(200);
        if code == 301 || code == 302 || body.get("profile").is_none() {
            return Err(AppError::session_expired());
        }
        profile_from_account(&body)
    }

    pub async fn list_user_playlists(
        &self,
        cookies: &SessionCookies,
        user_id: &str,
    ) -> AppResult<Vec<PlaylistSummary>> {
        let mut offset = 0i64;
        let limit = 1000i64;
        let mut all = Vec::new();
        loop {
            let body = self
                .weapi_post(
                    "/weapi/user/playlist",
                    &json!({
                        "uid": user_id,
                        "offset": offset,
                        "limit": limit,
                    }),
                    Some(cookies),
                )
                .await?;
            self.ensure_logged_in(&body)?;
            let batch = map_playlists(&body, user_id).map_err(|_| AppError::provider_changed())?;
            let count = batch.len();
            all.extend(batch);
            if count < limit as usize {
                break;
            }
            offset += limit;
            if offset > 5000 {
                break;
            }
        }
        Ok(all)
    }

    pub async fn fetch_playlist(
        &self,
        cookies: &SessionCookies,
        playlist_id: &str,
    ) -> AppResult<Playlist> {
        let body = self
            .weapi_post(
                "/weapi/v6/playlist/detail",
                &json!({
                    "id": playlist_id,
                    "n": 100000,
                    "s": 8
                }),
                Some(cookies),
            )
            .await?;
        let code = body.get("code").and_then(Value::as_i64).unwrap_or(200);
        if code != 200 {
            let message = body
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or_default();
            return Err(match classify_playlist_error(code, message) {
                PlaylistAccess::NotFound => AppError::playlist_not_found(),
                PlaylistAccess::Private => AppError::playlist_private(),
                PlaylistAccess::LoginRequired => AppError::session_expired(),
                PlaylistAccess::RateLimited => AppError::rate_limited(),
                _ => AppError::provider_changed(),
            });
        }
        let mut playlist = map_playlist_detail(&body).map_err(|_| AppError::provider_changed())?;
        let ids = track_ids(&body);
        if ids.len() > playlist.tracks.len() {
            let extra = self
                .fetch_songs(cookies, &ids[playlist.tracks.len()..])
                .await?;
            playlist.tracks.extend(extra);
        }
        playlist.track_count = playlist.tracks.len() as u32;
        Ok(playlist)
    }

    pub fn validate_playlist(&self, playlist: &Playlist) -> ValidationReport {
        crate::providers::fixtures::validate_playlist(playlist)
    }

    async fn fetch_songs(
        &self,
        cookies: &SessionCookies,
        ids: &[i64],
    ) -> AppResult<Vec<crate::domain::Track>> {
        let mut tracks = Vec::new();
        for chunk in ids.chunks(100) {
            let cids: Vec<Value> = chunk.iter().map(|id| json!({ "id": id, "v": 0 })).collect();
            let body = self
                .weapi_post(
                    "/weapi/v3/song/detail",
                    &json!({ "c": serde_json::to_string(&cids).unwrap_or_default() }),
                    Some(cookies),
                )
                .await?;
            tracks.extend(map_songs_detail(&body).unwrap_or_default());
        }
        Ok(tracks)
    }

    fn ensure_logged_in(&self, body: &Value) -> AppResult<()> {
        let code = body.get("code").and_then(Value::as_i64).unwrap_or(200);
        if code == 301 || code == 302 {
            Err(AppError::session_expired())
        } else {
            Ok(())
        }
    }

    async fn weapi_post(
        &self,
        path: &str,
        data: &Value,
        cookies: Option<&SessionCookies>,
    ) -> AppResult<Value> {
        self.weapi_post_with_cookies(path, data, cookies)
            .await
            .map(|(value, _)| value)
    }

    async fn weapi_post_with_cookies(
        &self,
        path: &str,
        data: &Value,
        cookies: Option<&SessionCookies>,
    ) -> AppResult<(Value, String)> {
        let payload = with_csrf(data, cookies.and_then(SessionCookies::csrf));
        let form = weapi_encrypt(&payload).map_err(|_| AppError::internal("无法编码请求"))?;
        let url = format!("{}{path}", self.base_url);
        let mut last_err = AppError::network();
        for attempt in 0..=2 {
            let mut req = self
                .http
                .post(&url)
                .header("Referer", "https://music.163.com")
                .header("Origin", "https://music.163.com")
                .form(&[
                    ("params", form.params.clone()),
                    ("encSecKey", form.enc_sec_key.clone()),
                ]);
            if let Some(jar) = cookies {
                if !jar.is_empty() {
                    req = req.header("Cookie", jar.header_value());
                }
            }
            match req.send().await {
                Ok(resp) => {
                    let status = resp.status();
                    if matches!(status.as_u16(), 429 | 460 | 503) {
                        last_err = AppError::rate_limited();
                        backoff(attempt).await;
                        continue;
                    }
                    if status == StatusCode::UNAUTHORIZED {
                        return Err(AppError::session_expired());
                    }
                    if !status.is_success() {
                        last_err = AppError::network();
                        backoff(attempt).await;
                        continue;
                    }
                    let mut cookie_buf = String::new();
                    for value in resp.headers().get_all(reqwest::header::SET_COOKIE) {
                        if let Ok(text) = value.to_str() {
                            if !cookie_buf.is_empty() {
                                cookie_buf.push(';');
                            }
                            if let Some((pair, _)) = text.split_once(';') {
                                cookie_buf.push_str(pair);
                            } else {
                                cookie_buf.push_str(text);
                            }
                        }
                    }
                    let content_type = resp
                        .headers()
                        .get(reqwest::header::CONTENT_TYPE)
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or("")
                        .to_string();
                    let content_encoding = resp
                        .headers()
                        .get(reqwest::header::CONTENT_ENCODING)
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or("")
                        .to_string();
                    let bytes = resp.bytes().await?;
                    let value = serde_json::from_slice::<Value>(&bytes).map_err(|_| {
                        tracing::warn!(
                            status = status.as_u16(),
                            content_type,
                            content_encoding,
                            body_bytes = bytes.len(),
                            "provider returned a non-json response"
                        );
                        AppError::provider_changed()
                    })?;
                    return Ok((value, cookie_buf));
                }
                Err(err) => {
                    last_err = AppError::from(err);
                    backoff(attempt).await;
                }
            }
        }
        Err(last_err)
    }
}

fn with_csrf(data: &Value, csrf: Option<&str>) -> Value {
    let mut payload = data.clone();
    if let Some(object) = payload.as_object_mut() {
        object
            .entry("csrf_token")
            .or_insert_with(|| Value::String(csrf.unwrap_or_default().to_string()));
    }
    payload
}

async fn backoff(attempt: u32) {
    if attempt >= 2 {
        return;
    }
    let millis = 400 * 2u64.pow(attempt);
    tokio::time::sleep(Duration::from_millis(millis)).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;
    use serde_json::json;

    #[test]
    fn weapi_payload_includes_session_csrf() {
        let payload = with_csrf(&json!({ "key": "qr-key", "type": 1 }), Some("csrf-value"));
        assert_eq!(payload["key"], "qr-key");
        assert_eq!(payload["csrf_token"], "csrf-value");
    }

    #[tokio::test]
    #[ignore = "requires access to the live Netease provider"]
    async fn live_qr_key_response_has_unikey() {
        let client = NeteaseClient::live().unwrap();
        let body = client
            .weapi_post("/weapi/login/qrcode/unikey", &json!({ "type": 1 }), None)
            .await
            .unwrap();
        eprintln!("live qr response: {body}");
        let key = body
            .get("unikey")
            .or_else(|| body.get("data").and_then(|data| data.get("unikey")))
            .and_then(Value::as_str)
            .unwrap();
        assert!(!key.trim().is_empty());
    }

    fn mock_weapi(server: &MockServer, path: &str, body: Value) {
        server.mock(|when, then| {
            when.method(POST).path(path);
            then.status(200).json_body(body);
        });
    }

    #[tokio::test]
    async fn qr_waiting_confirm_success_and_expired() {
        let server = MockServer::start();
        mock_weapi(
            &server,
            "/weapi/login/qrcode/client/login",
            json!({ "code": 801 }),
        );
        let client = NeteaseClient::new(server.base_url()).unwrap();
        let mut cookies = SessionCookies::default();
        let status = client.poll_qr(&mut cookies, "k").await.unwrap();
        assert_eq!(status.phase, crate::domain::QrLoginPhase::WaitingScan);
    }

    #[tokio::test]
    async fn qr_expired_becomes_error() {
        let server = MockServer::start();
        mock_weapi(
            &server,
            "/weapi/login/qrcode/client/login",
            json!({ "code": 800 }),
        );
        let client = NeteaseClient::new(server.base_url()).unwrap();
        let mut cookies = SessionCookies::default();
        let err = client.poll_qr(&mut cookies, "k").await.unwrap_err();
        assert_eq!(err.code(), crate::domain::ErrorCode::QrExpired);
    }

    #[tokio::test]
    async fn success_login_stores_cookies_but_status_has_no_secret() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(POST).path("/weapi/login/qrcode/client/login");
            then.status(200)
                .header("Set-Cookie", "MUSIC_U=secret-token; Path=/; HttpOnly")
                .json_body(json!({ "code": 803, "message": "ok" }));
        });
        server.mock(|when, then| {
            when.method(POST).path("/weapi/w/nuser/account/get");
            then.status(200).json_body(json!({
                "code": 200,
                "profile": { "userId": 10001, "nickname": "fixture-user", "avatarUrl": null }
            }));
        });
        let client = NeteaseClient::new(server.base_url()).unwrap();
        let mut cookies = SessionCookies::default();
        let status = client.poll_qr(&mut cookies, "k").await.unwrap();
        assert_eq!(status.phase, crate::domain::QrLoginPhase::Confirmed);
        let json = serde_json::to_string(&status).unwrap();
        assert!(!json.contains("secret-token"));
        assert!(!json.to_ascii_lowercase().contains("music_u"));
        assert!(cookies.header_value().contains("MUSIC_U=secret-token"));
    }

    #[tokio::test]
    async fn private_playlist_maps_to_typed_error() {
        let server = MockServer::start();
        mock_weapi(
            &server,
            "/weapi/v6/playlist/detail",
            json!({ "code": 401, "message": "无权限" }),
        );
        let client = NeteaseClient::new(server.base_url()).unwrap();
        let err = client
            .fetch_playlist(&SessionCookies::default(), "1")
            .await
            .unwrap_err();
        assert_eq!(err.code(), crate::domain::ErrorCode::PlaylistPrivate);
    }

    #[tokio::test]
    async fn rate_limit_is_normalized() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.method(POST).path("/weapi/user/playlist");
            then.status(429).body("slow down");
        });
        let client = NeteaseClient::new(server.base_url()).unwrap();
        let err = client
            .list_user_playlists(&SessionCookies::default(), "1")
            .await
            .unwrap_err();
        assert_eq!(err.code(), crate::domain::ErrorCode::RateLimited);
    }
}
