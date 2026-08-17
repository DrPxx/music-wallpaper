use std::sync::Arc;

use tauri::{AppHandle, Emitter, Manager, State};
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::app::events::{emit_import, emit_session_expired, emit_wallpaper, Envelope};
use crate::app::state::{job_progress, AppState, ImportJob};
use crate::artwork::cache::{assign_keys, unique_downloads, ArtworkCache};
use crate::domain::{
    AppError, AppResult, AuthStatus, CacheStats, ImportProgress, ImportStage, MonitorInfo,
    Playlist, PlaylistSummary, QrLoginChallenge, QrLoginStatus, UserProfile, WallpaperSettings,
    WallpaperStatus,
};
use crate::providers::mock::{demo_user, MockProvider};
use crate::providers::netease::NeteaseClient;
use crate::providers::Provider;
use crate::wallpaper::monitor::primary_monitor;

#[tauri::command]
pub async fn begin_netease_qr_login(state: State<'_, AppState>) -> AppResult<QrLoginChallenge> {
    let provider = state.provider.read().clone();
    let unikey = provider.create_qr_key().await?;
    state.auth.write().begin_qr(unikey)
}

#[tauri::command]
pub async fn poll_netease_qr_login(
    app: AppHandle,
    state: State<'_, AppState>,
    challenge_id: String,
) -> AppResult<QrLoginStatus> {
    let challenge = state.auth.read().take_challenge(&challenge_id)?;
    let mut cookies = state.auth.read().cookies.clone();
    let status = {
        let provider = state.provider.read().clone();
        provider.poll_qr(&mut cookies, &challenge.unikey).await?
    };
    if let Some(user) = status.user.clone() {
        state.auth.write().apply_login(cookies, user.clone())?;
        persist_user(&state, Some(user), false)?;
    }
    let _ = app.emit("auth://qr-status-changed", Envelope::new(status.clone()));
    Ok(status)
}

#[tauri::command]
pub async fn cancel_netease_qr_login(
    state: State<'_, AppState>,
    challenge_id: String,
) -> AppResult<()> {
    state.auth.write().cancel(&challenge_id)
}

#[tauri::command]
pub async fn get_auth_status(app: AppHandle, state: State<'_, AppState>) -> AppResult<AuthStatus> {
    if state.auth.read().demo {
        return Ok(state.auth.read().status());
    }
    if state.auth.read().cookies.is_empty() {
        return Ok(AuthStatus::anonymous());
    }
    let provider = state.provider.read().clone();
    let cookies = state.auth.read().cookies.clone();
    match provider.validate_session(&cookies).await {
        Ok(user) => {
            state.auth.write().user = Some(user.clone());
            Ok(AuthStatus::authenticated(user))
        }
        Err(err)
            if matches!(
                err.code(),
                crate::domain::ErrorCode::SessionExpired
                    | crate::domain::ErrorCode::AuthenticationFailed
                    | crate::domain::ErrorCode::LoginRequired
            ) =>
        {
            let _ = state.auth.write().logout();
            emit_session_expired(&app);
            Ok(AuthStatus::expired(None))
        }
        Err(_) => Ok(AuthStatus::expired(state.auth.read().user.clone())),
    }
}

#[tauri::command]
pub async fn get_current_user(state: State<'_, AppState>) -> AppResult<Option<UserProfile>> {
    Ok(state.auth.read().user.clone())
}

#[tauri::command]
pub async fn logout_netease(state: State<'_, AppState>) -> AppResult<()> {
    state.auth.write().logout()?;
    persist_user(&state, None, false)?;
    *state.provider.write() = match NeteaseClient::live() {
        Ok(client) => Provider::Netease(client),
        Err(_) => Provider::Mock(MockProvider::demo()),
    };
    Ok(())
}

#[tauri::command]
pub async fn start_demo_session(state: State<'_, AppState>) -> AppResult<AuthStatus> {
    let user = demo_user();
    state.auth.write().enter_demo(user.clone());
    *state.provider.write() = Provider::Mock(MockProvider::demo());
    persist_user(&state, Some(user.clone()), true)?;
    Ok(AuthStatus::demo(user))
}

#[tauri::command]
pub async fn list_my_playlists(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<Vec<PlaylistSummary>> {
    ensure_session(&app, &state).await?;
    let (cookies, user_id, demo) = {
        let auth = state.auth.read();
        (
            auth.cookies.clone(),
            auth.user
                .as_ref()
                .map(|u| u.user_id.clone())
                .unwrap_or_default(),
            auth.demo,
        )
    };
    if user_id.is_empty() && !demo {
        return Err(AppError::login_required());
    }
    let provider = state.provider.read().clone();
    match provider.list_user_playlists(&cookies, &user_id).await {
        Ok(list) => Ok(list),
        Err(err) if matches!(err.code(), crate::domain::ErrorCode::SessionExpired) => {
            emit_session_expired(&app);
            Err(err)
        }
        Err(err) => Err(err),
    }
}

#[tauri::command]
pub async fn import_playlist(
    app: AppHandle,
    state: State<'_, AppState>,
    playlist_id: String,
) -> AppResult<String> {
    ensure_session(&app, &state).await?;
    state.jobs.retain(|_, job| {
        !matches!(
            job.progress.read().stage,
            ImportStage::Completed | ImportStage::Failed | ImportStage::Cancelled
        )
    });
    let job_id = Uuid::new_v4().to_string();
    let cancel = CancellationToken::new();
    let progress = job_progress(&job_id, &playlist_id, ImportStage::Fetching);
    let job = Arc::new(ImportJob {
        cancel: cancel.clone(),
        progress: parking_lot::RwLock::new(progress.clone()),
    });
    state.jobs.insert(job_id.clone(), job.clone());
    let app2 = app.clone();
    let playlist_id2 = playlist_id.clone();
    let job_id2 = job_id.clone();
    tauri::async_runtime::spawn(async move {
        let state = app2.state::<AppState>();
        let result = run_import(&app2, &state, &job_id2, &playlist_id2, cancel).await;
        if let Err(err) = result {
            let mut progress = job.progress.write();
            progress.stage = if err.code() == crate::domain::ErrorCode::Cancelled {
                ImportStage::Cancelled
            } else {
                ImportStage::Failed
            };
            progress.message = err.to_string();
            let event = if progress.stage == ImportStage::Cancelled {
                "import://progress"
            } else {
                "import://failed"
            };
            emit_import(&app2, event, &progress);
        }
    });
    Ok(job_id)
}

#[tauri::command]
pub async fn get_import_status(
    state: State<'_, AppState>,
    job_id: String,
) -> AppResult<ImportProgress> {
    state
        .jobs
        .get(&job_id)
        .map(|job| job.progress.read().clone())
        .ok_or_else(|| AppError::internal("找不到导入任务"))
}

#[tauri::command]
pub async fn cancel_import(state: State<'_, AppState>, job_id: String) -> AppResult<()> {
    if let Some(job) = state.jobs.get(&job_id) {
        job.cancel.cancel();
        job.progress.write().stage = ImportStage::Cancelled;
    }
    Ok(())
}

#[tauri::command]
pub async fn get_cached_playlist(
    state: State<'_, AppState>,
    playlist_id: String,
) -> AppResult<Playlist> {
    state.playlists.load(&playlist_id)
}

#[tauri::command]
pub async fn list_cached_playlists(state: State<'_, AppState>) -> AppResult<Vec<Playlist>> {
    state.playlists.list()
}

#[tauri::command]
pub async fn delete_cached_playlist(
    state: State<'_, AppState>,
    playlist_id: String,
) -> AppResult<()> {
    state.playlists.delete(&playlist_id)
}

#[tauri::command]
pub async fn get_cache_stats(state: State<'_, AppState>) -> AppResult<CacheStats> {
    let count = state.playlists.list()?.len() as u32;
    Ok(state.cache.stats(count))
}

#[tauri::command]
pub async fn clear_unused_cache(state: State<'_, AppState>) -> AppResult<u64> {
    let playlists = state.playlists.list()?;
    let referenced = ArtworkCache::referenced_keys(&playlists);
    Ok(state.cache.evict_unreferenced(&referenced)?)
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> AppResult<WallpaperSettings> {
    Ok(state.persisted.read().wallpaper.clone())
}

#[tauri::command]
pub async fn save_settings(
    state: State<'_, AppState>,
    settings: WallpaperSettings,
) -> AppResult<WallpaperSettings> {
    let clamped = settings.clamp();
    {
        let mut persisted = state.persisted.write();
        persisted.wallpaper = clamped.clone();
        state.settings_repo.save(&persisted)?;
    }
    Ok(clamped)
}

#[tauri::command]
pub async fn start_wallpaper(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: WallpaperSettings,
) -> AppResult<WallpaperStatus> {
    {
        let mut persisted = state.persisted.write();
        persisted.wallpaper = settings.clamp();
        state.settings_repo.save(&persisted)?;
    }
    prepare_wallpaper_window(&app)?;
    let hwnd = wallpaper_hwnd(&app)?;
    let mut session = state.wallpaper.write();
    session.attach_hwnd(hwnd)?;
    let status = session.status();
    emit_wallpaper(&app, &status);
    Ok(status)
}

#[tauri::command]
pub async fn stop_wallpaper(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<WallpaperStatus> {
    if let Some(window) = app.get_webview_window("wallpaper") {
        let _ = window.hide();
        let _ = window.set_ignore_cursor_events(false);
    }
    state.wallpaper.write().detach_hwnd();
    let status = state.wallpaper.read().status();
    emit_wallpaper(&app, &status);
    Ok(status)
}

#[tauri::command]
pub async fn pause_wallpaper(state: State<'_, AppState>) -> AppResult<WallpaperSettings> {
    let mut persisted = state.persisted.write();
    persisted.wallpaper.paused = true;
    state.settings_repo.save(&persisted)?;
    Ok(persisted.wallpaper.clone())
}

#[tauri::command]
pub async fn resume_wallpaper(state: State<'_, AppState>) -> AppResult<WallpaperSettings> {
    let mut persisted = state.persisted.write();
    persisted.wallpaper.paused = false;
    state.settings_repo.save(&persisted)?;
    Ok(persisted.wallpaper.clone())
}

#[tauri::command]
pub async fn get_wallpaper_status(state: State<'_, AppState>) -> AppResult<WallpaperStatus> {
    Ok(state.wallpaper.read().status())
}

#[tauri::command]
pub async fn repair_wallpaper(
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<WallpaperStatus> {
    {
        let mut session = state.wallpaper.write();
        session.attach.fail_count = 0;
        session.attach.phase = crate::wallpaper::recovery::AttachPhase::Detached;
    }
    let settings = state.persisted.read().wallpaper.clone();
    start_wallpaper(app, state, settings).await
}

#[tauri::command]
pub async fn get_monitor_info() -> AppResult<MonitorInfo> {
    Ok(primary_monitor())
}

#[tauri::command]
pub async fn get_artwork_path(state: State<'_, AppState>, key: String) -> AppResult<String> {
    Ok(state
        .cache
        .path_for_key(&key)
        .to_string_lossy()
        .into_owned())
}

#[tauri::command]
pub async fn get_app_paths(state: State<'_, AppState>) -> AppResult<serde_json::Value> {
    Ok(serde_json::json!({
        "dataDir": state.data_dir,
        "logDir": state.data_dir.join("logs"),
        "cacheDir": state.cache.artwork_dir(),
    }))
}

#[tauri::command]
pub async fn export_logs(state: State<'_, AppState>) -> AppResult<String> {
    let path = state.data_dir.join("logs").join("app.log");
    Ok(path.to_string_lossy().into_owned())
}

async fn ensure_session(app: &AppHandle, state: &AppState) -> AppResult<()> {
    if state.auth.read().demo {
        return Ok(());
    }
    state.auth.read().require_login()?;
    if !state.auth.read().cookies.is_empty() {
        let provider = state.provider.read().clone();
        let cookies = state.auth.read().cookies.clone();
        match provider.validate_session(&cookies).await {
            Ok(user) => {
                state.auth.write().user = Some(user);
            }
            Err(_) => {
                emit_session_expired(app);
                return Err(AppError::session_expired());
            }
        }
    }
    Ok(())
}

fn persist_user(state: &AppState, user: Option<UserProfile>, demo: bool) -> AppResult<()> {
    let mut persisted = state.persisted.write();
    persisted.last_user = user;
    persisted.demo_mode = demo;
    state.settings_repo.save(&persisted)
}

async fn run_import(
    app: &AppHandle,
    state: &AppState,
    job_id: &str,
    playlist_id: &str,
    cancel: CancellationToken,
) -> AppResult<()> {
    let job = state
        .jobs
        .get(job_id)
        .ok_or_else(|| AppError::internal("任务丢失"))?;
    {
        let mut progress = job.progress.write();
        progress.stage = ImportStage::Fetching;
        progress.message = "正在获取歌单".into();
        emit_import(app, "import://progress", &progress);
    }
    let cookies = state.auth.read().cookies.clone();
    let provider = state.provider.read().clone();
    let mut playlist = provider.fetch_playlist(&cookies, playlist_id).await?;
    assign_keys(&mut playlist.tracks);
    let downloads = unique_downloads(&playlist.tracks);
    {
        let mut progress = job.progress.write();
        progress.stage = ImportStage::Downloading;
        progress.total = downloads.len() as u32;
        progress.message = format!("开始下载 {} 张封面", downloads.len());
        emit_import(app, "import://progress", &progress);
    }
    let outcomes = state
        .downloader
        .download_many(downloads, cancel.clone(), |total, completed, failed| {
            if let Some(job) = state.jobs.get(job_id) {
                let mut progress = job.progress.write();
                progress.total = total;
                progress.completed = completed;
                progress.failed = failed;
                progress.stage = ImportStage::Processing;
                progress.message = format!("已处理 {completed}/{total}，失败 {failed}");
                emit_import(app, "import://progress", &progress);
            }
        })
        .await?;
    let failed = outcomes.iter().filter(|o| o.failed).count() as u32;
    let completed = outcomes.iter().filter(|o| !o.failed).count() as u32;
    playlist.track_count = playlist.tracks.len() as u32;
    {
        let mut progress = job.progress.write();
        progress.stage = ImportStage::Indexing;
        progress.completed = completed;
        progress.failed = failed;
        progress.message = "正在写入本地索引".into();
        emit_import(app, "import://progress", &progress);
    }
    state.playlists.save(&playlist)?;
    let wallpaper_settings = {
        let mut persisted = state.persisted.write();
        persisted.wallpaper.last_playlist_id = Some(playlist.id.clone());
        state.settings_repo.save(&persisted)?;
        persisted.wallpaper.clone()
    };
    let _ = app.emit("wallpaper://settings-changed", wallpaper_settings);
    let playlists = state.playlists.list()?;
    let referenced = ArtworkCache::referenced_keys(&playlists);
    let _ = state.cache.evict_unreferenced(&referenced);
    {
        let mut progress = job.progress.write();
        progress.stage = ImportStage::Completed;
        progress.completed = completed;
        progress.failed = failed;
        progress.message = if failed > 0 {
            format!(
                "歌单可以访问，但 {failed} 张封面失败。已保留其余 {completed} 张，可继续生成壁纸。"
            )
        } else {
            format!("已缓存 {completed} 张封面，可以预览或设为壁纸")
        };
        emit_import(app, "import://completed", &progress);
    }
    Ok(())
}

fn prepare_wallpaper_window(app: &AppHandle) -> AppResult<()> {
    let window = app
        .get_webview_window("wallpaper")
        .ok_or_else(|| AppError::wallpaper("找不到壁纸窗口"))?;
    let monitor = primary_monitor();
    let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize {
        width: monitor.width as f64,
        height: monitor.height as f64,
    }));
    let _ = window.set_position(tauri::Position::Logical(tauri::LogicalPosition {
        x: 0.0,
        y: 0.0,
    }));
    let _ = window.set_skip_taskbar(true);
    let _ = window.set_ignore_cursor_events(true);
    let _ = window.show();
    Ok(())
}

fn wallpaper_hwnd(app: &AppHandle) -> AppResult<isize> {
    let window = app
        .get_webview_window("wallpaper")
        .ok_or_else(|| AppError::wallpaper("找不到壁纸窗口"))?;
    #[cfg(windows)]
    {
        hwnd_from_window(&window)
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        Err(AppError::unsupported())
    }
}

#[cfg(windows)]
fn hwnd_from_window(window: &tauri::WebviewWindow) -> AppResult<isize> {
    match window.hwnd() {
        Ok(hwnd) => Ok(hwnd.0 as isize),
        Err(err) => Err(AppError::wallpaper(err.to_string())),
    }
}
