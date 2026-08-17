mod app;
mod artwork;
mod auth;
mod domain;
mod providers;
mod storage;
mod telemetry;
mod wallpaper;

use std::time::Duration;

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager,
};
use tracing_appender::non_blocking::WorkerGuard;

use crate::app::commands::*;
use crate::app::events::emit_wallpaper;
use crate::app::state::AppState;
use crate::domain::AppError;

#[allow(dead_code)]
struct LogGuard(WorkerGuard);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir().map_err(|err| err.to_string())?;
            let log_dir = data_dir.join("logs");
            let guard = telemetry::logging::init(&log_dir).map_err(|err| err.to_string())?;
            app.manage(LogGuard(guard));
            let state = AppState::new(data_dir).map_err(|err| err.to_string())?;
            app.manage(state);
            setup_tray(app.handle())?;
            setup_control_close(app.handle());
            spawn_recovery_loop(app.handle().clone());
            tracing::info!("music wallpaper started");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            begin_netease_qr_login,
            poll_netease_qr_login,
            cancel_netease_qr_login,
            get_auth_status,
            get_current_user,
            logout_netease,
            start_demo_session,
            list_my_playlists,
            import_playlist,
            get_import_status,
            cancel_import,
            get_cached_playlist,
            list_cached_playlists,
            delete_cached_playlist,
            get_cache_stats,
            clear_unused_cache,
            get_settings,
            save_settings,
            start_wallpaper,
            stop_wallpaper,
            pause_wallpaper,
            resume_wallpaper,
            get_wallpaper_status,
            repair_wallpaper,
            get_monitor_info,
            get_artwork_path,
            get_app_paths,
            export_logs
        ])
        .on_window_event(|window, event| {
            if window.label() == "control" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn setup_control_close(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("control") {
        let _ = window;
    }
}

fn setup_tray(app: &tauri::AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let open = MenuItem::with_id(app, "open", "打开控制台", true, None::<&str>)?;
    let pause = MenuItem::with_id(app, "pause", "暂停壁纸", true, None::<&str>)?;
    let resume = MenuItem::with_id(app, "resume", "继续壁纸", true, None::<&str>)?;
    let repair = MenuItem::with_id(app, "repair", "修复壁纸", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &pause, &resume, &repair, &quit])?;
    TrayIconBuilder::new()
        .icon(app.default_window_icon().cloned().ok_or("missing icon")?)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("辑墙")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_control(app),
            "pause" => {
                if let Some(state) = app.try_state::<AppState>() {
                    state.persisted.write().wallpaper.paused = true;
                    let _ = state.settings_repo.save(&state.persisted.read());
                    let _ = app.emit(
                        "wallpaper://settings-changed",
                        state.persisted.read().wallpaper.clone(),
                    );
                }
            }
            "resume" => {
                if let Some(state) = app.try_state::<AppState>() {
                    state.persisted.write().wallpaper.paused = false;
                    let _ = state.settings_repo.save(&state.persisted.read());
                    let _ = app.emit(
                        "wallpaper://settings-changed",
                        state.persisted.read().wallpaper.clone(),
                    );
                }
            }
            "repair" => {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    if let Some(state) = app.try_state::<AppState>() {
                        let _ = crate::app::commands::repair_wallpaper(app.clone(), state).await;
                    }
                });
            }
            "quit" => {
                if let Some(state) = app.try_state::<AppState>() {
                    state.wallpaper.write().detach_hwnd();
                }
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_control(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

fn show_control(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("control") {
        let _ = window.show();
        let _ = window.set_focus();
        let _ = window.unminimize();
    }
}

fn spawn_recovery_loop(app: tauri::AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(3)).await;
            let Some(state) = app.try_state::<AppState>() else {
                continue;
            };
            let lost = state.wallpaper.write().check_lost();
            if !lost {
                continue;
            }
            let can_retry = state.wallpaper.read().attach.can_retry();
            let backoff = state.wallpaper.read().attach.backoff_ms();
            emit_wallpaper(&app, &state.wallpaper.read().status());
            if !can_retry {
                continue;
            }
            tokio::time::sleep(Duration::from_millis(backoff)).await;
            if let Ok(hwnd) = wallpaper_hwnd_now(&app) {
                match state.wallpaper.write().attach_hwnd(hwnd) {
                    Ok(_) => emit_wallpaper(&app, &state.wallpaper.read().status()),
                    Err(err) => {
                        tracing::warn!(error = %err, "wallpaper reattach failed");
                        emit_wallpaper(&app, &state.wallpaper.read().status());
                    }
                }
            }
        }
    });
}

fn wallpaper_hwnd_now(app: &tauri::AppHandle) -> Result<isize, AppError> {
    let window = app
        .get_webview_window("wallpaper")
        .ok_or_else(|| AppError::wallpaper("找不到壁纸窗口"))?;
    #[cfg(windows)]
    {
        window
            .hwnd()
            .map(|hwnd| hwnd.0 as isize)
            .map_err(|err| AppError::wallpaper(err.to_string()))
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        Err(AppError::unsupported())
    }
}
