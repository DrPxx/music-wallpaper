import { convertFileSrc } from "@tauri-apps/api/core";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { api } from "../ipc/commands";
import { onWallpaperSettings } from "../ipc/events";
import { defaultSettings, type Playlist, type WallpaperSettings } from "../ipc/dto";
import { AlbumWallCanvas } from "../renderer/AlbumWallCanvas";
import type { CoverItem } from "../renderer/engine/types";

export function WallpaperApp() {
  const [items, setItems] = useState<CoverItem[]>([]);
  const [settings, setSettings] = useState<WallpaperSettings>(defaultSettings());
  const [playlistRevision, setPlaylistRevision] = useState(0);

  useEffect(() => {
    let disposed = false;
    void (async () => {
      const stored = await api.getSettings();
      if (!disposed) {
        setSettings(stored);
      }
    })();
    let unlisten: UnlistenFn = () => {};
    void onWallpaperSettings((next) => {
      setSettings(next);
      setPlaylistRevision((value) => value + 1);
    }).then((fn) => {
      if (disposed) {
        fn();
      } else {
        unlisten = fn;
      }
    });
    const timer = window.setInterval(async () => {
      const stored = await api.getSettings();
      if (!disposed) {
        setSettings(stored);
      }
    }, 1500);
    return () => {
      disposed = true;
      unlisten();
      window.clearInterval(timer);
    };
  }, []);

  useEffect(() => {
    if (!settings.lastPlaylistId) {
      setItems([]);
      return;
    }
    let cancelled = false;
    void (async () => {
      try {
        const playlist = await api.cachedPlaylist(settings.lastPlaylistId!);
        const nextItems = await toItems(playlist);
        if (!cancelled) {
          setItems(nextItems);
        }
      } catch {
        if (!cancelled) {
          setItems([]);
        }
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [settings.lastPlaylistId, playlistRevision]);

  return (
    <div className="wallpaper-root">
      <AlbumWallCanvas
        items={items}
        options={{
          speedPxPerSecond: settings.speedPxPerSecond,
          coverSizePx: settings.coverSizePx,
          gapPx: settings.gapPx,
          targetFps: settings.targetFps,
          paused: settings.paused,
          showMetrics: import.meta.env.DEV,
        }}
      />
    </div>
  );
}

async function toItems(playlist: Playlist): Promise<CoverItem[]> {
  const items: CoverItem[] = [];
  for (const track of playlist.tracks) {
    let src: string | null = null;
    if (track.artworkKey) {
      try {
        src = convertFileSrc(await api.artworkPath(track.artworkKey));
      } catch {
        src = null;
      }
    }
    items.push({
      id: track.id,
      key: track.artworkKey ?? track.id,
      title: track.title,
      src,
      placeholder: (track.albumName || "辑").slice(0, 1),
    });
  }
  return items;
}
