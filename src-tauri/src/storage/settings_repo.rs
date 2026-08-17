use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::domain::{AppResult, UserProfile, WallpaperSettings};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PersistedSettings {
    pub wallpaper: WallpaperSettings,
    pub last_user: Option<UserProfile>,
    pub demo_mode: bool,
}

pub struct SettingsRepo {
    path: PathBuf,
}

impl SettingsRepo {
    pub fn new(root: &Path) -> Self {
        Self {
            path: root.join("settings.json"),
        }
    }

    pub fn load(&self) -> AppResult<PersistedSettings> {
        if !self.path.exists() {
            return Ok(PersistedSettings {
                wallpaper: WallpaperSettings::default(),
                last_user: None,
                demo_mode: false,
            });
        }
        let bytes = std::fs::read(&self.path)?;
        let parsed: PersistedSettings = serde_json::from_slice(&bytes).unwrap_or_default();
        Ok(PersistedSettings {
            wallpaper: parsed.wallpaper.clamp(),
            last_user: parsed.last_user,
            demo_mode: parsed.demo_mode,
        })
    }

    pub fn save(&self, settings: &PersistedSettings) -> AppResult<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(settings)?)?;
        std::fs::rename(tmp, &self.path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_without_secrets() {
        let dir = tempfile::tempdir().unwrap();
        let repo = SettingsRepo::new(dir.path());
        let mut data = PersistedSettings::default();
        data.wallpaper.speed_px_per_second = 33.0;
        repo.save(&data).unwrap();
        let json = std::fs::read_to_string(dir.path().join("settings.json")).unwrap();
        assert!(!json.to_ascii_lowercase().contains("cookie"));
        assert!(!json.contains("MUSIC_U"));
        let loaded = repo.load().unwrap();
        assert_eq!(loaded.wallpaper.speed_px_per_second, 33.0);
    }
}
