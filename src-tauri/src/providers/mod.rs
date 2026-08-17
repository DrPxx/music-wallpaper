pub mod crypto;
pub mod fixtures;
pub mod mock;
pub mod netease;

use crate::auth::credential_store::SessionCookies;
use crate::domain::{
    AppResult, Playlist, PlaylistSummary, QrLoginStatus, UserProfile, ValidationReport,
};

#[derive(Clone)]
pub enum Provider {
    Netease(netease::NeteaseClient),
    Mock(mock::MockProvider),
}

impl Provider {
    pub async fn create_qr_key(&self) -> AppResult<String> {
        match self {
            Self::Netease(c) => c.create_qr_key().await,
            Self::Mock(c) => c.create_qr_key().await,
        }
    }

    pub async fn poll_qr(
        &self,
        cookies: &mut SessionCookies,
        unikey: &str,
    ) -> AppResult<QrLoginStatus> {
        match self {
            Self::Netease(c) => c.poll_qr(cookies, unikey).await,
            Self::Mock(c) => c.poll_qr(cookies, unikey).await,
        }
    }

    pub async fn validate_session(&self, cookies: &SessionCookies) -> AppResult<UserProfile> {
        match self {
            Self::Netease(c) => c.validate_session(cookies).await,
            Self::Mock(c) => c.validate_session(cookies).await,
        }
    }

    pub async fn list_user_playlists(
        &self,
        cookies: &SessionCookies,
        user_id: &str,
    ) -> AppResult<Vec<PlaylistSummary>> {
        match self {
            Self::Netease(c) => c.list_user_playlists(cookies, user_id).await,
            Self::Mock(c) => c.list_user_playlists(cookies, user_id).await,
        }
    }

    pub async fn fetch_playlist(
        &self,
        cookies: &SessionCookies,
        playlist_id: &str,
    ) -> AppResult<Playlist> {
        match self {
            Self::Netease(c) => c.fetch_playlist(cookies, playlist_id).await,
            Self::Mock(c) => c.fetch_playlist(cookies, playlist_id).await,
        }
    }

    pub fn validate_playlist(&self, playlist: &Playlist) -> ValidationReport {
        match self {
            Self::Netease(c) => c.validate_playlist(playlist),
            Self::Mock(c) => c.validate_playlist(playlist),
        }
    }
}
