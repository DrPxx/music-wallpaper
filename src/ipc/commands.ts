import { invoke } from "@tauri-apps/api/core";
import type {
  AppErrorDto,
  AuthStatus,
  CacheStats,
  ImportProgress,
  Playlist,
  PlaylistSummary,
  QrLoginChallenge,
  QrLoginStatus,
  UserProfile,
  WallpaperSettings,
  WallpaperStatus,
} from "./dto";

export class AppError extends Error {
  readonly dto: AppErrorDto;

  constructor(dto: AppErrorDto) {
    super(dto.message);
    this.dto = dto;
  }
}

function asError(error: unknown): AppError {
  if (error instanceof AppError) {
    return error;
  }
  if (typeof error === "object" && error && "code" in error && "message" in error) {
    return new AppError(error as AppErrorDto);
  }
  return new AppError({
    code: "internal",
    message: error instanceof Error ? error.message : "未知错误",
    nextAction: "稍后重试，或查看日志",
    dataKept: "已缓存数据通常仍可用",
  });
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (error) {
    throw asError(error);
  }
}

export const api = {
  beginQr: () => call<QrLoginChallenge>("begin_netease_qr_login"),
  pollQr: (challengeId: string) =>
    call<QrLoginStatus>("poll_netease_qr_login", { challengeId }),
  cancelQr: (challengeId: string) =>
    call<void>("cancel_netease_qr_login", { challengeId }),
  authStatus: () => call<AuthStatus>("get_auth_status"),
  currentUser: () => call<UserProfile | null>("get_current_user"),
  logout: () => call<void>("logout_netease"),
  startDemo: () => call<AuthStatus>("start_demo_session"),
  listPlaylists: () => call<PlaylistSummary[]>("list_my_playlists"),
  importPlaylist: (playlistId: string) =>
    call<string>("import_playlist", { playlistId }),
  importStatus: (jobId: string) =>
    call<ImportProgress>("get_import_status", { jobId }),
  cancelImport: (jobId: string) => call<void>("cancel_import", { jobId }),
  cachedPlaylist: (playlistId: string) =>
    call<Playlist>("get_cached_playlist", { playlistId }),
  listCached: () => call<Playlist[]>("list_cached_playlists"),
  deleteCached: (playlistId: string) =>
    call<void>("delete_cached_playlist", { playlistId }),
  cacheStats: () => call<CacheStats>("get_cache_stats"),
  clearUnused: () => call<number>("clear_unused_cache"),
  getSettings: () => call<WallpaperSettings>("get_settings"),
  saveSettings: (settings: WallpaperSettings) =>
    call<WallpaperSettings>("save_settings", { settings }),
  startWallpaper: (settings: WallpaperSettings) =>
    call<WallpaperStatus>("start_wallpaper", { settings }),
  stopWallpaper: () => call<WallpaperStatus>("stop_wallpaper"),
  pauseWallpaper: () => call<WallpaperSettings>("pause_wallpaper"),
  resumeWallpaper: () => call<WallpaperSettings>("resume_wallpaper"),
  wallpaperStatus: () => call<WallpaperStatus>("get_wallpaper_status"),
  repairWallpaper: () => call<WallpaperStatus>("repair_wallpaper"),
  artworkPath: (key: string) => call<string>("get_artwork_path", { key }),
  appPaths: () => call<{ dataDir: string; logDir: string; cacheDir: string }>("get_app_paths"),
  exportLogs: () => call<string>("export_logs"),
};
