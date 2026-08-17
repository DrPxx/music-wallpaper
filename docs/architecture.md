# 架构说明

```text
React Control UI
  ├─ 扫码登录 / 演示模式
  ├─ 歌单库
  ├─ 导入进度
  └─ 预览（同源 Canvas Renderer）
        │ Tauri Commands / Events
        ▼
Rust Core
  ├─ AuthSession + CredentialStore（Keyring / DPAPI）
  ├─ Provider（Netease / Mock）
  ├─ Artwork pipeline（下载、裁切、WebP、SHA-256、1GB LRU）
  ├─ Settings / Playlist repositories
  └─ WallpaperSession + WindowsDesktopAdapter
        ▼
Wallpaper WebView
  └─ Canvas 2D 虚拟化专辑墙
```

依赖方向：UI 不直接请求网易云；Cookie 不进入 IPC / 日志 / LocalStorage；Renderer 只消费封面键与本地资源 URL；Windows Adapter 不包含业务状态。

事件均为 `{ version: 1, payload }`。长任务 `import_playlist` 立即返回 `job_id`。
