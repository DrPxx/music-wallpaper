use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WallpaperSettings {
    pub speed_px_per_second: f32,
    pub cover_size_px: u32,
    pub gap_px: u32,
    pub target_fps: u32,
    pub paused: bool,
    pub last_playlist_id: Option<String>,
}

impl Default for WallpaperSettings {
    fn default() -> Self {
        Self {
            speed_px_per_second: 20.0,
            cover_size_px: 220,
            gap_px: 24,
            target_fps: 30,
            paused: false,
            last_playlist_id: None,
        }
    }
}

impl WallpaperSettings {
    pub fn clamp(mut self) -> Self {
        self.speed_px_per_second = self.speed_px_per_second.clamp(5.0, 80.0);
        self.cover_size_px = self.cover_size_px.clamp(120, 320);
        self.gap_px = self.gap_px.clamp(8, 64);
        self.target_fps = if self.target_fps >= 45 { 60 } else { 30 };
        self
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum WallpaperPhase {
    Detached,
    Attaching,
    Attached,
    Lost,
    Reattaching,
    Failed,
    PreviewOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WallpaperStatus {
    pub phase: WallpaperPhase,
    pub message: String,
    pub can_repair: bool,
    pub primary_width: i32,
    pub primary_height: i32,
}

impl WallpaperStatus {
    pub fn detached() -> Self {
        Self {
            phase: WallpaperPhase::Detached,
            message: "尚未设置为壁纸".into(),
            can_repair: false,
            primary_width: 0,
            primary_height: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub width: i32,
    pub height: i32,
    pub scale: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_settings_to_mvp_ranges() {
        let s = WallpaperSettings {
            speed_px_per_second: 200.0,
            cover_size_px: 12,
            gap_px: 0,
            target_fps: 120,
            paused: false,
            last_playlist_id: None,
        }
        .clamp();
        assert_eq!(s.speed_px_per_second, 80.0);
        assert_eq!(s.cover_size_px, 120);
        assert_eq!(s.gap_px, 8);
        assert_eq!(s.target_fps, 60);
    }
}
