import { convertFileSrc } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import { LoginScreen } from "../features/auth/LoginScreen";
import { ImportPanel } from "../features/import-playlist/ImportProgress";
import { LibraryScreen } from "../features/playlist-library/LibraryScreen";
import { PreviewScreen } from "../features/preview/PreviewScreen";
import { api, AppError } from "../ipc/commands";
import { onImportProgress, onSessionExpired, onWallpaperStatus } from "../ipc/events";
import {
  defaultSettings,
  type AuthStatus,
  type CacheStats,
  type ImportProgress,
  type Playlist,
  type PlaylistSummary,
  type WallpaperSettings,
  type WallpaperStatus,
} from "../ipc/dto";
import type { CoverItem } from "../renderer/engine/types";

type Route = "login" | "library" | "preview";

export function ControlApp() {
  const [route, setRoute] = useState<Route>("login");
  const [auth, setAuth] = useState<AuthStatus | null>(null);
  const [playlists, setPlaylists] = useState<PlaylistSummary[]>([]);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [playlist, setPlaylist] = useState<Playlist | null>(null);
  const [items, setItems] = useState<CoverItem[]>([]);
  const [settings, setSettings] = useState<WallpaperSettings>(defaultSettings());
  const [progress, setProgress] = useState<ImportProgress | null>(null);
  const [status, setStatus] = useState<WallpaperStatus | null>(null);
  const [stats, setStats] = useState<CacheStats | null>(null);
  const [error, setError] = useState<AppError | null>(null);
  const importGeneration = useRef(0);
  const openedImportJob = useRef<string | null>(null);

  const boot = useCallback(async () => {
    try {
      const [authStatus, stored, wall] = await Promise.all([
        api.authStatus(),
        api.getSettings(),
        api.wallpaperStatus(),
      ]);
      setAuth(authStatus);
      setSettings(stored);
      setStatus(wall);
      if (authStatus.sessionValid || authStatus.state === "demo") {
        setRoute("library");
        const list = await api.listPlaylists().catch(async () => {
          const cached = await api.listCached();
          return cached.map((item) => ({
            id: item.id,
            provider: item.provider,
            name: item.name,
            coverUrl: null,
            trackCount: item.trackCount,
            ownerUserId: authStatus.user?.userId ?? "",
            ownership: "created" as const,
            privacy: "public" as const,
          }));
        });
        setPlaylists(list);
        if (stored.lastPlaylistId) {
          setSelectedId(stored.lastPlaylistId);
          await openCached(stored.lastPlaylistId);
        }
      } else if (stored.lastPlaylistId) {
        try {
          await openCached(stored.lastPlaylistId);
          setRoute("preview");
        } catch {
          setRoute("login");
        }
      }
    } catch (err) {
      setError(err as AppError);
      setRoute("login");
    }
  }, []);

  useEffect(() => {
    void boot();
  }, [boot]);

  useEffect(() => {
    let disposed = false;
    let unlisten: Array<() => void> = [];
    void (async () => {
      const listeners = await Promise.all([
        onImportProgress(setProgress),
        onSessionExpired(() => {
          setAuth((prev) =>
            prev
              ? { ...prev, state: "expired", sessionValid: false }
              : prev,
          );
        }),
        onWallpaperStatus(setStatus),
      ]);
      if (disposed) {
        listeners.forEach((fn) => fn());
      } else {
        unlisten = listeners;
      }
    })();
    return () => {
      disposed = true;
      importGeneration.current += 1;
      unlisten.forEach((fn) => fn());
    };
  }, []);

  async function openCached(id: string) {
    const cached = await api.cachedPlaylist(id);
    setPlaylist(cached);
    setItems(await toCoverItems(cached));
    setStats(await api.cacheStats());
    setRoute("preview");
  }

  async function loadLibrary() {
    const list = await api.listPlaylists();
    setPlaylists(list);
    setRoute("library");
  }

  async function importSelected() {
    if (!selectedId) {
      return;
    }
    setError(null);
    try {
      const generation = ++importGeneration.current;
      const jobId = await api.importPlaylist(selectedId);
      while (generation === importGeneration.current) {
        const next = await api.importStatus(jobId);
        setProgress(next);
        if (
          next.stage === "completed" ||
          next.stage === "failed" ||
          next.stage === "cancelled"
        ) {
          break;
        }
        await new Promise((resolve) => window.setTimeout(resolve, 500));
      }
    } catch (err) {
      setError(err as AppError);
    }
  }

  useEffect(() => {
    if (
      progress?.stage === "completed" &&
      progress.playlistId &&
      openedImportJob.current !== progress.jobId
    ) {
      openedImportJob.current = progress.jobId;
      void openCached(progress.playlistId);
    }
  }, [progress]);

  const demo = auth?.state === "demo";

  const errorBox = error ? (
    <div className="error-box" style={{ padding: "0 4vw 2rem" }}>
      <div>{error.dto.message}</div>
      <div>{error.dto.nextAction}</div>
      <div>{error.dto.dataKept}</div>
    </div>
  ) : null;

  if (!auth || route === "login") {
    return (
      <>
        <LoginScreen
          onAuthenticated={async (next) => {
            setAuth(next);
            try {
              await loadLibrary();
            } catch (err) {
              setError(err as AppError);
            }
          }}
        />
        {errorBox}
      </>
    );
  }

  if (route === "preview" && playlist) {
    return (
      <>
        <PreviewScreen
          playlist={playlist}
          items={items}
          settings={settings}
          status={status}
          stats={stats}
          onChange={async (next) => {
            setSettings(next);
            await api.saveSettings(next);
            if (next.paused) {
              await api.pauseWallpaper().catch(() => undefined);
            } else {
              await api.resumeWallpaper().catch(() => undefined);
            }
          }}
          onApply={async () => {
            try {
              setStatus(await api.startWallpaper(settings));
            } catch (err) {
              setError(err as AppError);
            }
          }}
          onStop={async () => setStatus(await api.stopWallpaper())}
          onRepair={async () => setStatus(await api.repairWallpaper())}
          onBack={() => setRoute("library")}
          onClearCache={async () => {
            await api.clearUnused();
            setStats(await api.cacheStats());
          }}
          onReimport={() => void importSelected()}
        />
        <div style={{ padding: "0 4vw 2rem" }}>
          <ImportPanel progress={progress} />
        </div>
        {errorBox}
      </>
    );
  }

  return (
    <>
      <LibraryScreen
        user={auth.user}
        playlists={playlists}
        selectedId={selectedId}
        demo={demo}
        onSelect={setSelectedId}
        onLogout={async () => {
          await api.logout();
          setAuth({ state: "anonymous", user: null, sessionValid: false });
          setRoute("login");
        }}
        onImport={() => void importSelected()}
      />
      <div style={{ padding: "0 4vw 3rem" }}>
        <ImportPanel progress={progress} />
      </div>
      {errorBox}
    </>
  );
}

async function toCoverItems(playlist: Playlist): Promise<CoverItem[]> {
  const out: CoverItem[] = [];
  for (const track of playlist.tracks) {
    let src: string | null = null;
    if (track.artworkKey) {
      try {
        const path = await api.artworkPath(track.artworkKey);
        src = convertFileSrc(path);
      } catch {
        src = null;
      }
    }
    out.push({
      id: track.id,
      key: track.artworkKey ?? track.id,
      title: track.title,
      src,
      placeholder: (track.albumName || track.title || "辑").slice(0, 1),
    });
  }
  return out;
}
