#[cfg(not(windows))]
use crate::domain::{AppError, AppResult, MonitorInfo};

#[cfg(windows)]
pub use sys::{attach, detach, is_parent_alive};

#[cfg(not(windows))]
pub fn attach(_hwnd: isize, _monitor: MonitorInfo) -> AppResult<isize> {
    Err(AppError::unsupported())
}

#[cfg(not(windows))]
pub fn detach(_hwnd: isize) -> AppResult<()> {
    Ok(())
}

#[cfg(not(windows))]
pub fn is_parent_alive(_parent: isize) -> bool {
    false
}

#[cfg(windows)]
mod sys {
    use windows::core::{w, BOOL};
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, FindWindowExW, FindWindowW, GetClassNameW, GetWindowLongPtrW, IsWindow,
        SendMessageTimeoutW, SetParent, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, GWL_STYLE,
        HWND_BOTTOM, SMTO_NORMAL, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_NOZORDER, SWP_SHOWWINDOW, WS_CHILD, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
    };

    use crate::domain::{AppError, AppResult, MonitorInfo};

    struct FindState {
        workerw: HWND,
        fallback: HWND,
    }

    fn hwnd_or_null(result: windows::core::Result<HWND>) -> HWND {
        result.unwrap_or_default()
    }

    fn is_null(hwnd: HWND) -> bool {
        hwnd.0.is_null()
    }

    pub fn workerw_hwnd() -> AppResult<isize> {
        unsafe {
            let progman = FindWindowW(w!("Progman"), None)
                .map_err(|_| AppError::wallpaper("找不到 Progman 窗口"))?;
            let mut result: usize = 0;
            let _ = SendMessageTimeoutW(
                progman,
                0x052C,
                WPARAM(0xD),
                LPARAM(0),
                SMTO_NORMAL,
                1000,
                Some(&mut result),
            );
            let _ = SendMessageTimeoutW(
                progman,
                0x052C,
                WPARAM(0xD),
                LPARAM(0x1),
                SMTO_NORMAL,
                1000,
                Some(&mut result),
            );
            let _ = SendMessageTimeoutW(
                progman,
                0x052C,
                WPARAM(0),
                LPARAM(0),
                SMTO_NORMAL,
                1000,
                Some(&mut result),
            );

            let mut state = FindState {
                workerw: HWND::default(),
                fallback: HWND::default(),
            };
            let _ = EnumWindows(
                Some(enum_workerw),
                LPARAM(&mut state as *mut FindState as isize),
            );

            if is_null(state.workerw) {
                if !is_null(state.fallback) {
                    state.workerw = state.fallback;
                }
            }
            if is_null(state.workerw) {
                state.workerw = progman;
            }
            if is_null(state.workerw) {
                return Err(AppError::wallpaper("找不到 WorkerW 层"));
            }
            Ok(state.workerw.0 as isize)
        }
    }

    unsafe extern "system" fn enum_workerw(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let state = &mut *(lparam.0 as *mut FindState);
        let defview = hwnd_or_null(FindWindowExW(
            Some(hwnd),
            None,
            w!("SHELLDLL_DefView"),
            None,
        ));
        if !is_null(defview) {
            let next = hwnd_or_null(FindWindowExW(None, Some(hwnd), w!("WorkerW"), None));
            if !is_null(next) {
                state.workerw = next;
                return false.into();
            }
        } else {
            let mut buf = [0u16; 64];
            let len = GetClassNameW(hwnd, &mut buf);
            let class = String::from_utf16_lossy(&buf[..len as usize]);
            if class == "WorkerW" && is_null(state.fallback) {
                state.fallback = hwnd;
            }
        }
        true.into()
    }

    pub fn attach(hwnd_raw: isize, monitor: MonitorInfo) -> AppResult<isize> {
        unsafe {
            let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
            if is_null(hwnd) {
                return Err(AppError::wallpaper("壁纸窗口句柄无效"));
            }
            let parent_raw = workerw_hwnd()?;
            let parent = HWND(parent_raw as *mut core::ffi::c_void);
            SetParent(hwnd, Some(parent)).map_err(|_| AppError::wallpaper("SetParent 失败"))?;
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let new_style = (style | WS_CHILD.0 as isize) & !(WS_POPUP.0 as isize);
            SetWindowLongPtrW(hwnd, GWL_STYLE, new_style);
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(
                hwnd,
                GWL_EXSTYLE,
                ex | WS_EX_TOOLWINDOW.0 as isize | WS_EX_NOACTIVATE.0 as isize,
            );
            SetWindowPos(
                hwnd,
                Some(HWND_BOTTOM),
                0,
                0,
                monitor.width,
                monitor.height,
                SWP_SHOWWINDOW | SWP_FRAMECHANGED | SWP_NOACTIVATE,
            )
            .map_err(|_| AppError::wallpaper("调整壁纸窗口尺寸失败"))?;
            Ok(parent_raw)
        }
    }

    pub fn detach(hwnd_raw: isize) -> AppResult<()> {
        unsafe {
            let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
            if is_null(hwnd) {
                return Ok(());
            }
            let _ = SetParent(hwnd, None);
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let restored_style = (style | WS_POPUP.0 as isize) & !(WS_CHILD.0 as isize);
            SetWindowLongPtrW(hwnd, GWL_STYLE, restored_style);
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let restored_ex = ex & !(WS_EX_TOOLWINDOW.0 as isize) & !(WS_EX_NOACTIVATE.0 as isize);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, restored_ex);
            SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
            )
            .map_err(|_| AppError::wallpaper("恢复壁纸窗口样式失败"))?;
            Ok(())
        }
    }

    pub fn is_parent_alive(parent: isize) -> bool {
        unsafe { IsWindow(Some(HWND(parent as *mut core::ffi::c_void))).as_bool() }
    }
}
