use crate::domain::MonitorInfo;

#[cfg(windows)]
pub fn primary_monitor() -> MonitorInfo {
    sys::primary_monitor()
}

#[cfg(not(windows))]
pub fn primary_monitor() -> MonitorInfo {
    MonitorInfo {
        width: 1920,
        height: 1080,
        scale: 1.0,
    }
}

#[cfg(windows)]
mod sys {
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTOPRIMARY,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetDesktopWindow, GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN,
    };

    use crate::domain::MonitorInfo;

    pub fn primary_monitor() -> MonitorInfo {
        unsafe {
            let width = GetSystemMetrics(SM_CXSCREEN);
            let height = GetSystemMetrics(SM_CYSCREEN);
            let desktop = GetDesktopWindow();
            let monitor = MonitorFromWindow(desktop, MONITOR_DEFAULTTOPRIMARY);
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let scale = if GetMonitorInfoW(monitor, &mut info).as_bool() {
                1.0
            } else {
                1.0
            };
            MonitorInfo {
                width: if width <= 0 { 1920 } else { width },
                height: if height <= 0 { 1080 } else { height },
                scale,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_positive_size() {
        let info = primary_monitor();
        assert!(info.width > 0);
        assert!(info.height > 0);
    }
}
