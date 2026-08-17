import { AlbumWallCanvas } from "../../renderer/AlbumWallCanvas";
import type { CoverItem } from "../../renderer/engine/types";
import type { CacheStats, Playlist, WallpaperSettings, WallpaperStatus } from "../../ipc/dto";

interface Props {
  playlist: Playlist;
  items: CoverItem[];
  settings: WallpaperSettings;
  status: WallpaperStatus | null;
  stats: CacheStats | null;
  onChange: (settings: WallpaperSettings) => void;
  onApply: () => void;
  onStop: () => void;
  onRepair: () => void;
  onBack: () => void;
  onClearCache: () => void;
  onReimport: () => void;
}

export function PreviewScreen({
  playlist,
  items,
  settings,
  status,
  stats,
  onChange,
  onApply,
  onStop,
  onRepair,
  onBack,
  onClearCache,
  onReimport,
}: Props) {
  const ready = items.filter((item) => item.src).length;
  return (
    <section className="preview-layout">
      <header className="topbar">
        <div>
          <div className="brand-mark" style={{ fontSize: "2.6rem" }}>
            {playlist.name}
          </div>
          <div>
            {playlist.trackCount} 首 · 有效封面 {ready}
            {stats
              ? ` · 缓存 ${(stats.byteSize / (1024 * 1024)).toFixed(1)} MB / 1024 MB`
              : ""}
          </div>
        </div>
        <button className="linkish" onClick={onBack}>
          返回歌单
        </button>
      </header>
      <AlbumWallCanvas
        className="wall"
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
      <div className="controls">
        <div className="sliders">
          <label>
            速度
            <input
              type="range"
              min={5}
              max={80}
              value={settings.speedPxPerSecond}
              onChange={(e) =>
                onChange({ ...settings, speedPxPerSecond: Number(e.target.value) })
              }
            />
            <span>{settings.speedPxPerSecond}</span>
          </label>
          <label>
            大小
            <input
              type="range"
              min={120}
              max={320}
              value={settings.coverSizePx}
              onChange={(e) =>
                onChange({ ...settings, coverSizePx: Number(e.target.value) })
              }
            />
            <span>{settings.coverSizePx}</span>
          </label>
          <label>
            间距
            <input
              type="range"
              min={8}
              max={64}
              value={settings.gapPx}
              onChange={(e) => onChange({ ...settings, gapPx: Number(e.target.value) })}
            />
            <span>{settings.gapPx}</span>
          </label>
          <label>
            帧率
            <input
              type="range"
              min={30}
              max={60}
              step={30}
              value={settings.targetFps}
              onChange={(e) =>
                onChange({
                  ...settings,
                  targetFps: Number(e.target.value) >= 45 ? 60 : 30,
                })
              }
            />
            <span>{settings.targetFps === 60 ? "60 更高功耗" : "30"}</span>
          </label>
        </div>
        <div className="actions" style={{ flexDirection: "column", alignItems: "stretch" }}>
          <button className="primary" onClick={onApply}>
            设置为壁纸
          </button>
          <button onClick={settings.paused ? () => onChange({ ...settings, paused: false }) : () => onChange({ ...settings, paused: true })}>
            {settings.paused ? "继续" : "暂停"}
          </button>
          <button onClick={onStop}>取消壁纸</button>
          {status?.canRepair ? <button onClick={onRepair}>修复壁纸</button> : null}
          <button onClick={onReimport}>重新导入</button>
          <button onClick={onClearCache}>清理未使用缓存</button>
          {status ? <div>{status.message}</div> : null}
        </div>
      </div>
    </section>
  );
}
