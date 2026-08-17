import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Envelope, ImportProgress, QrLoginStatus, WallpaperSettings, WallpaperStatus } from "./dto";

export async function onQrStatus(
  handler: (status: QrLoginStatus) => void,
): Promise<UnlistenFn> {
  return listen<Envelope<QrLoginStatus>>("auth://qr-status-changed", (event) => {
    handler(event.payload.payload);
  });
}

export async function onSessionExpired(handler: () => void): Promise<UnlistenFn> {
  return listen("auth://session-expired", () => handler());
}

export async function onImportProgress(
  handler: (progress: ImportProgress) => void,
): Promise<UnlistenFn> {
  const a = await listen<Envelope<ImportProgress>>("import://progress", (e) =>
    handler(e.payload.payload),
  );
  const b = await listen<Envelope<ImportProgress>>("import://completed", (e) =>
    handler(e.payload.payload),
  );
  const c = await listen<Envelope<ImportProgress>>("import://failed", (e) =>
    handler(e.payload.payload),
  );
  return () => {
    a();
    b();
    c();
  };
}

export async function onWallpaperStatus(
  handler: (status: WallpaperStatus) => void,
): Promise<UnlistenFn> {
  return listen<Envelope<WallpaperStatus>>("wallpaper://status-changed", (event) => {
    handler(event.payload.payload);
  });
}

export async function onWallpaperSettings(
  handler: (settings: WallpaperSettings) => void,
): Promise<UnlistenFn> {
  return listen<WallpaperSettings>("wallpaper://settings-changed", (event) => {
    handler(event.payload);
  });
}
