use std::path::{Path, PathBuf};

use crate::domain::{AppError, AppResult, Playlist};

pub struct PlaylistRepo {
    root: PathBuf,
}

impl PlaylistRepo {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn dir(&self) -> PathBuf {
        self.root.join("playlists")
    }

    fn path(&self, playlist_id: &str) -> PathBuf {
        let safe = playlist_id.replace(['/', '\\', ':'], "_");
        self.dir().join(format!("{safe}.json"))
    }

    pub fn save(&self, playlist: &Playlist) -> AppResult<()> {
        std::fs::create_dir_all(self.dir())?;
        let path = self.path(&format!(
            "{}-{}",
            match playlist.provider {
                crate::domain::ProviderKind::Netease => "netease",
                crate::domain::ProviderKind::Demo => "demo",
            },
            playlist.id
        ));
        let tmp = path.with_extension("json.tmp");
        let json = serde_json::to_vec_pretty(playlist)?;
        std::fs::write(&tmp, json)?;
        std::fs::rename(tmp, path)?;
        Ok(())
    }

    pub fn load(&self, playlist_id: &str) -> AppResult<Playlist> {
        for prefix in ["netease", "demo"] {
            let path = self.path(&format!("{prefix}-{playlist_id}"));
            if path.exists() {
                let bytes = std::fs::read(path)?;
                return Ok(serde_json::from_slice(&bytes)?);
            }
        }
        let direct = self.path(playlist_id);
        if direct.exists() {
            let bytes = std::fs::read(direct)?;
            return Ok(serde_json::from_slice(&bytes)?);
        }
        Err(AppError::playlist_not_found())
    }

    pub fn list(&self) -> AppResult<Vec<Playlist>> {
        let dir = self.dir();
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(bytes) = std::fs::read(&path) {
                if let Ok(item) = serde_json::from_slice::<Playlist>(&bytes) {
                    out.push(item);
                }
            }
        }
        out.sort_by(|a, b| b.imported_at.cmp(&a.imported_at));
        Ok(out)
    }

    pub fn delete(&self, playlist_id: &str) -> AppResult<()> {
        for prefix in ["netease", "demo"] {
            let path = self.path(&format!("{prefix}-{playlist_id}"));
            if path.exists() {
                std::fs::remove_file(path)?;
                return Ok(());
            }
        }
        Err(AppError::playlist_not_found())
    }

    pub fn ensure(&self) -> AppResult<()> {
        std::fs::create_dir_all(self.dir())?;
        Ok(())
    }
}

pub fn data_root(path: &Path) -> PathBuf {
    path.to_path_buf()
}
