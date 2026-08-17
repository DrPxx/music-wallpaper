use std::sync::Arc;
use std::time::Duration;

use dashmap::DashMap;
use parking_lot::RwLock;
use tokio_util::sync::CancellationToken;

use crate::artwork::cache::ArtworkCache;
use crate::artwork::downloader::ArtworkDownloader;
use crate::auth::credential_store::CredentialStore;
use crate::auth::session::AuthSession;
use crate::domain::{ImportProgress, ImportStage};
use crate::providers::{mock::MockProvider, netease::NeteaseClient, Provider};
use crate::storage::playlist_repo::PlaylistRepo;
use crate::storage::settings_repo::{PersistedSettings, SettingsRepo};
use crate::wallpaper::session::WallpaperSession;

pub struct ImportJob {
    pub cancel: CancellationToken,
    pub progress: RwLock<ImportProgress>,
}

pub struct AppState {
    pub auth: RwLock<AuthSession>,
    pub provider: RwLock<Provider>,
    pub wallpaper: RwLock<WallpaperSession>,
    pub persisted: RwLock<PersistedSettings>,
    pub jobs: DashMap<String, Arc<ImportJob>>,
    pub cache: Arc<ArtworkCache>,
    pub downloader: ArtworkDownloader,
    pub playlists: PlaylistRepo,
    pub settings_repo: SettingsRepo,
    pub data_dir: std::path::PathBuf,
}

impl AppState {
    pub fn new(data_dir: std::path::PathBuf) -> crate::domain::AppResult<Self> {
        std::fs::create_dir_all(&data_dir)?;
        let store = CredentialStore::open(&data_dir);
        let mut auth = AuthSession::new(store);
        let _ = auth.restore();
        let settings_repo = SettingsRepo::new(&data_dir);
        let persisted = settings_repo.load().unwrap_or_default();
        if persisted.demo_mode {
            auth.enter_demo(
                persisted
                    .last_user
                    .clone()
                    .unwrap_or_else(crate::providers::mock::demo_user),
            );
        }
        let provider = if persisted.demo_mode {
            Provider::Mock(MockProvider::demo())
        } else {
            match NeteaseClient::live() {
                Ok(client) => Provider::Netease(client),
                Err(_) => Provider::Mock(MockProvider::demo()),
            }
        };
        let cache = Arc::new(ArtworkCache::new(data_dir.clone()));
        let _ = cache.cleanup_tmp();
        let downloader = ArtworkDownloader::new(cache.clone())?;
        let playlists = PlaylistRepo::new(data_dir.clone());
        playlists.ensure()?;
        Ok(Self {
            auth: RwLock::new(auth),
            provider: RwLock::new(provider),
            wallpaper: RwLock::new(WallpaperSession::default()),
            persisted: RwLock::new(persisted),
            jobs: DashMap::new(),
            cache,
            downloader,
            playlists,
            settings_repo,
            data_dir,
        })
    }
}

pub fn job_progress(job_id: &str, playlist_id: &str, stage: ImportStage) -> ImportProgress {
    ImportProgress {
        job_id: job_id.to_string(),
        playlist_id: playlist_id.to_string(),
        stage,
        total: 0,
        completed: 0,
        failed: 0,
        message: String::new(),
    }
}

pub const RECOVERY_INTERVAL: Duration = Duration::from_secs(3);
