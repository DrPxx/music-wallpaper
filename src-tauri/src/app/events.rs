use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::domain::{ImportProgress, WallpaperStatus};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Envelope<T: Serialize> {
    pub version: u32,
    pub payload: T,
}

impl<T: Serialize> Envelope<T> {
    pub fn new(payload: T) -> Self {
        Self {
            version: 1,
            payload,
        }
    }
}

pub fn emit_import(app: &AppHandle, event: &str, progress: &ImportProgress) {
    let _ = app.emit(event, Envelope::new(progress.clone()));
}

pub fn emit_wallpaper(app: &AppHandle, status: &WallpaperStatus) {
    let _ = app.emit("wallpaper://status-changed", Envelope::new(status.clone()));
}

pub fn emit_session_expired(app: &AppHandle) {
    let _ = app.emit(
        "auth://session-expired",
        Envelope::new(serde_json::json!({
            "message": "登录已失效，请重新扫码。已缓存壁纸仍可使用。"
        })),
    );
}
