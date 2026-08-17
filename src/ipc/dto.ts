export type ProviderKind = "netease" | "demo";

export type ErrorCode =
  | "qrExpired"
  | "loginCancelled"
  | "sessionExpired"
  | "authenticationFailed"
  | "playlistNotFound"
  | "playlistPrivate"
  | "loginRequired"
  | "rateLimited"
  | "providerChanged"
  | "networkUnavailable"
  | "partialData"
  | "cacheFailed"
  | "wallpaperFailed"
  | "unsupportedPlatform"
  | "cancelled"
  | "internal";

export interface AppErrorDto {
  code: ErrorCode;
  message: string;
  nextAction: string;
  dataKept: string;
}

export interface UserProfile {
  provider: ProviderKind;
  userId: string;
  nickname: string;
  avatarUrl: string | null;
}

export type AuthState = "anonymous" | "authenticated" | "expired" | "demo";

export interface AuthStatus {
  state: AuthState;
  user: UserProfile | null;
  sessionValid: boolean;
}

export interface QrLoginChallenge {
  challengeId: string;
  qrSvg: string;
  expiresAt: string;
}

export type QrLoginPhase =
  | "waitingScan"
  | "waitingConfirm"
  | "confirmed"
  | "expired"
  | "cancelled";

export interface QrLoginStatus {
  phase: QrLoginPhase;
  user: UserProfile | null;
  hint: string;
}

export type Ownership = "created" | "subscribed";
export type Privacy = "public" | "private";

export interface PlaylistSummary {
  id: string;
  provider: ProviderKind;
  name: string;
  coverUrl: string | null;
  trackCount: number;
  ownerUserId: string;
  ownership: Ownership;
  privacy: Privacy;
}

export interface Track {
  id: string;
  title: string;
  albumId: string;
  albumName: string;
  artists: string[];
  artworkUrl: string | null;
  artworkKey: string | null;
}

export interface Playlist {
  id: string;
  provider: ProviderKind;
  name: string;
  trackCount: number;
  tracks: Track[];
  importedAt: string;
}

export interface WallpaperSettings {
  speedPxPerSecond: number;
  coverSizePx: number;
  gapPx: number;
  targetFps: 30 | 60;
  paused: boolean;
  lastPlaylistId: string | null;
}

export interface WallpaperStatus {
  phase:
    | "detached"
    | "attaching"
    | "attached"
    | "lost"
    | "reattaching"
    | "failed"
    | "previewOnly";
  message: string;
  canRepair: boolean;
  primaryWidth: number;
  primaryHeight: number;
}

export interface ImportProgress {
  jobId: string;
  playlistId: string;
  stage:
    | "fetching"
    | "downloading"
    | "processing"
    | "indexing"
    | "completed"
    | "failed"
    | "cancelled";
  total: number;
  completed: number;
  failed: number;
  message: string;
}

export interface CacheStats {
  artworkCount: number;
  byteSize: number;
  limitBytes: number;
  playlistCount: number;
}

export interface Envelope<T> {
  version: number;
  payload: T;
}

export const defaultSettings = (): WallpaperSettings => ({
  speedPxPerSecond: 20,
  coverSizePx: 220,
  gapPx: 24,
  targetFps: 30,
  paused: false,
  lastPlaylistId: null,
});

export function clampSettings(settings: WallpaperSettings): WallpaperSettings {
  return {
    ...settings,
    speedPxPerSecond: Math.min(80, Math.max(5, settings.speedPxPerSecond)),
    coverSizePx: Math.min(320, Math.max(120, settings.coverSizePx)),
    gapPx: Math.min(64, Math.max(8, settings.gapPx)),
    targetFps: settings.targetFps >= 45 ? 60 : 30,
  };
}
