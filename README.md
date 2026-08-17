# 辑墙 Music Wallpaper

Windows 本地动态壁纸：用网易云 App 扫码登录，选择当前账号的歌单，把专辑封面铺成一面持续横向滚动的桌面专辑墙。

凭据只保存在本机系统凭据存储（Windows Credential Manager，失败时回退到当前用户 DPAPI 保护文件）。封面缓存在本地。应用没有自己的服务器。

## 功能边界

- 仅 Windows 10/11，仅网易云，仅主显示器。
- 仅扫码登录，不收集账号密码，不允许粘贴 Cookie。
- 不播放音频、不做歌词、不做多显示器、不做 QQ 音乐。
- 网易云接口来自公开 Web 端点，可能随时变化。失败时可使用「演示歌单」预览渲染，但演示模式不等于线上验证通过。

## 开发前置

- Windows 10/11 x64
- [Rust MSVC 工具链](https://rustup.rs/)（`stable-x86_64-pc-windows-msvc`）
- [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
- WebView2 Runtime（Windows 11 通常已内置）
- Node.js 20+ 与 [pnpm](https://pnpm.io/)

## 命令

```bash
pnpm install
pnpm tauri dev
pnpm test
pnpm typecheck
pnpm lint
pnpm build
cd src-tauri && cargo fmt && cargo test && cargo check
pnpm tauri build
```

安装包为 NSIS，产物在 `src-tauri/target/release/bundle/nsis/`。

## 窗口与托盘

- `control`：登录、歌单、导入进度、预览与设置。关闭时隐藏到托盘。
- `wallpaper`：无边框渲染窗口，挂载到 WorkerW。
- 托盘：打开控制台、暂停/继续、修复壁纸、退出。退出才会结束进程并解除挂载。

## 数据位置

`%APPDATA%\com.musicwallpaper.app\`

- `settings.json`：显示参数与最后歌单，不含 Cookie
- `playlists/`：歌单索引
- `artwork/`：512px WebP 缓存（默认上限 1GB）
- `logs/app.log`：本机日志，已脱敏

## 卸载与凭据

退出登录会立即删除系统凭据中的会话。卸载程序不会自动询问是否删除凭据；请先在应用内退出登录。本地封面缓存可手动删除上述目录。卸载后不会修改系统静态壁纸文件。

## 已知限制

- 需要网易云扫码登录；接口可能被风控或变更。
- WorkerW 是未公开桌面机制，Windows 更新后可能需要「修复壁纸」。
- 首版只覆盖主显示器。
- 专辑封面版权归权利人所有，仅供本机显示。
