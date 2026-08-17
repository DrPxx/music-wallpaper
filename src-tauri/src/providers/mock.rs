use chrono::Utc;

use crate::auth::credential_store::SessionCookies;
use crate::domain::{
    AppError, AppResult, Ownership, Playlist, PlaylistSummary, Privacy, ProviderKind,
    QrLoginStatus, Track, UserProfile, ValidationReport,
};
use crate::providers::fixtures::{load_json, map_playlist_detail, map_playlists};

#[derive(Clone, Default)]
pub struct MockProvider {
    pub poll_code: i64,
}

impl MockProvider {
    pub fn demo() -> Self {
        Self { poll_code: 803 }
    }

    pub async fn create_qr_key(&self) -> AppResult<String> {
        Ok("demo-unikey".into())
    }

    pub async fn poll_qr(
        &self,
        cookies: &mut SessionCookies,
        _unikey: &str,
    ) -> AppResult<QrLoginStatus> {
        match self.poll_code {
            800 => Err(AppError::qr_expired()),
            801 => Ok(QrLoginStatus::waiting_scan()),
            802 => Ok(QrLoginStatus::waiting_confirm()),
            803 => {
                cookies.insert("DEMO_SESSION".into(), "local-only".into());
                Ok(QrLoginStatus::confirmed(demo_user()))
            }
            _ => Err(AppError::authentication_failed("演示登录失败")),
        }
    }

    pub async fn validate_session(&self, _cookies: &SessionCookies) -> AppResult<UserProfile> {
        Ok(demo_user())
    }

    pub async fn list_user_playlists(
        &self,
        _cookies: &SessionCookies,
        user_id: &str,
    ) -> AppResult<Vec<PlaylistSummary>> {
        let mut list =
            map_playlists(&load_json("playlists"), user_id).unwrap_or_else(|_| demo_playlists());
        for item in &mut list {
            item.provider = ProviderKind::Demo;
        }
        Ok(list)
    }

    pub async fn fetch_playlist(
        &self,
        _cookies: &SessionCookies,
        playlist_id: &str,
    ) -> AppResult<Playlist> {
        if playlist_id == "missing" {
            return Err(AppError::playlist_not_found());
        }
        if playlist_id == "forbidden" {
            return Err(AppError::playlist_private());
        }
        let mut playlist = map_playlist_detail(&load_json("playlist_detail"))
            .unwrap_or_else(|_| demo_playlist(playlist_id));
        playlist.id = playlist_id.to_string();
        playlist.provider = ProviderKind::Demo;
        playlist.imported_at = Utc::now().to_rfc3339();
        if playlist.tracks.is_empty() {
            playlist = demo_playlist(playlist_id);
        }
        Ok(playlist)
    }

    pub fn validate_playlist(&self, playlist: &Playlist) -> ValidationReport {
        crate::providers::fixtures::validate_playlist(playlist)
    }
}

pub fn demo_user() -> UserProfile {
    UserProfile {
        provider: ProviderKind::Demo,
        user_id: "10001".into(),
        nickname: "演示听众".into(),
        avatar_url: None,
    }
}

pub fn demo_playlists() -> Vec<PlaylistSummary> {
    vec![PlaylistSummary {
        id: "demo-night".into(),
        provider: ProviderKind::Demo,
        name: "夜间驾驶（演示）".into(),
        cover_url: None,
        track_count: 24,
        owner_user_id: "10001".into(),
        ownership: Ownership::Created,
        privacy: Privacy::Public,
    }]
}

pub fn demo_playlist(id: &str) -> Playlist {
    let colors = [
        ("#c45c26", "赤陶"),
        ("#6b7f5a", "苔绿"),
        ("#c4a35a", "麦金"),
        ("#8c4a32", "赭石"),
        ("#3f5d4c", "松影"),
        ("#d27a54", "柿色"),
    ];
    let tracks = (0..24)
        .map(|i| {
            let (color, name) = colors[i % colors.len()];
            Track {
                id: format!("demo-{i}"),
                title: format!("{name} {i}"),
                album_id: format!("album-{i}"),
                album_name: format!("{name}集"),
                artists: vec!["辑墙演示".into()],
                artwork_url: Some(format!("demo://color/{color}")),
                artwork_key: None,
            }
        })
        .collect();
    Playlist {
        id: id.to_string(),
        provider: ProviderKind::Demo,
        name: "夜间驾驶（演示）".into(),
        track_count: 24,
        tracks,
        imported_at: Utc::now().to_rfc3339(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::QrLoginPhase;

    #[tokio::test]
    async fn mock_poll_phases() {
        let mut cookies = SessionCookies::default();
        let waiting = MockProvider { poll_code: 801 };
        assert_eq!(
            waiting.poll_qr(&mut cookies, "k").await.unwrap().phase,
            QrLoginPhase::WaitingScan
        );
        let confirm = MockProvider { poll_code: 802 };
        assert_eq!(
            confirm.poll_qr(&mut cookies, "k").await.unwrap().phase,
            QrLoginPhase::WaitingConfirm
        );
    }
}
