use crate::domain::{MonitorInfo, WallpaperPhase, WallpaperStatus};
use crate::wallpaper::monitor::primary_monitor;
use crate::wallpaper::recovery::{AttachPhase, AttachState};
use crate::wallpaper::windows_desktop;

pub struct WallpaperSession {
    pub attach: AttachState,
    pub parent: Option<isize>,
    pub hwnd: Option<isize>,
    pub enabled: bool,
}

impl Default for WallpaperSession {
    fn default() -> Self {
        Self {
            attach: AttachState::default(),
            parent: None,
            hwnd: None,
            enabled: false,
        }
    }
}

impl WallpaperSession {
    pub fn status(&self) -> WallpaperStatus {
        let monitor = primary_monitor();
        let phase = match self.attach.phase {
            AttachPhase::Detached => WallpaperPhase::Detached,
            AttachPhase::Attaching => WallpaperPhase::Attaching,
            AttachPhase::Attached => WallpaperPhase::Attached,
            AttachPhase::Lost => WallpaperPhase::Lost,
            AttachPhase::Reattaching => WallpaperPhase::Reattaching,
            AttachPhase::Failed => WallpaperPhase::Failed,
        };
        let message = match phase {
            WallpaperPhase::Detached => "尚未设置为壁纸".into(),
            WallpaperPhase::Attaching => "正在挂载到桌面层".into(),
            WallpaperPhase::Attached => "动态壁纸运行中".into(),
            WallpaperPhase::Lost => "桌面层丢失，准备恢复".into(),
            WallpaperPhase::Reattaching => "正在重新挂载壁纸".into(),
            WallpaperPhase::Failed => self
                .attach
                .last_error
                .clone()
                .unwrap_or_else(|| "壁纸挂载失败，已停止自动重试".into()),
            WallpaperPhase::PreviewOnly => "仅预览".into(),
        };
        WallpaperStatus {
            phase,
            message,
            can_repair: matches!(
                phase,
                WallpaperPhase::Failed | WallpaperPhase::Lost | WallpaperPhase::Detached
            ),
            primary_width: monitor.width,
            primary_height: monitor.height,
        }
    }

    pub fn attach_hwnd(&mut self, hwnd: isize) -> crate::domain::AppResult<MonitorInfo> {
        let monitor = primary_monitor();
        self.attach.begin_attach();
        match windows_desktop::attach(hwnd, monitor.clone()) {
            Ok(parent) => {
                self.hwnd = Some(hwnd);
                self.parent = Some(parent);
                self.enabled = true;
                self.attach.attached();
                Ok(monitor)
            }
            Err(err) => {
                self.attach.fail(err.to_string());
                Err(err)
            }
        }
    }

    pub fn detach_hwnd(&mut self) {
        if let Some(hwnd) = self.hwnd {
            let _ = windows_desktop::detach(hwnd);
        }
        self.hwnd = None;
        self.parent = None;
        self.enabled = false;
        self.attach.detach();
    }

    pub fn check_lost(&mut self) -> bool {
        if !self.enabled {
            return false;
        }
        if let Some(parent) = self.parent {
            if !windows_desktop::is_parent_alive(parent) {
                self.attach.mark_lost();
                return true;
            }
        }
        false
    }
}
