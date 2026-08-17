# 可行性报告（V0.1 自动化阶段）

日期：2026-08-17  
环境：Windows 10，仓库内 Tauri 2 + React + TypeScript。本报告只记录**实际执行过**的检查。

## 总评

工程已形成可编译的 MVP 骨架：双窗口、托盘、网易云 Provider（weapi + 脱敏夹具）、凭据 Rust-only 存储、WorkerW 适配器与状态机、封面缓存管线、中文控制 UI、Canvas 虚拟化专辑墙、NSIS 打包配置。

**是否值得继续 V0.1.1（多显示器）**：值得，但必须先完成两道人工闸门——真实扫码登录/个人歌单，以及 Win10/Win11 WorkerW 实机挂载。这两项未通过前，不应把多显示器当主线。

## 逐项结果

| 项 | 状态 | 说明 |
| --- | --- | --- |
| 前端 typecheck | 通过 | `pnpm typecheck` |
| 前端 lint | 通过 | `pnpm lint` |
| 前端单元测试 | 通过 | Vitest 8 项：布局、循环 offset、设置钳制、图片 LRU、登录文案 |
| 前端 production build | 通过 | `pnpm build` |
| Rust `cargo fmt` | 通过 | 已执行 |
| Rust `cargo check --tests` | 通过 | 有 dead_code 警告，不影响编译 |
| Rust `cargo test` | 通过 | 29 项：二维码状态映射、Cookie 不进 DTO、凭据内存存储、歌单映射、私密/缺失/限流、weapi 形态、下载取消与缓存命中、WorkerW 状态机、设置落盘无密钥 |
| 网易云真实扫码 | 未验证 | 自动化只用 httpmock 与演示模式 |
| 会话 Credential Manager 实机恢复 | 未验证 | 单元测试覆盖 Memory store；Keyring/DPAPI 需实机 |
| 个人歌单/私密歌单线上 | 未验证 | 夹具覆盖映射与错误码，未打真实账号 |
| WorkerW Win10/Win11 挂载 | 未验证 | 代码与状态机已实现；未做双机实机 |
| Win+D / 锁屏 / Explorer 重启 | 未验证 | 见 `docs/test-matrix.md` |
| 500 首歌内存与 2 小时压测 | 未验证 | 虚拟化测试证明不会为 500 首生成 500 个可见项；无 2 小时运行数据 |
| `pnpm tauri build` / NSIS | 受限 | Release 可执行文件已编译成功；NSIS 工具链需从 GitHub 下载 `nsis-3.11.zip`，当前环境连接 github.com:443 超时，安装包未生成 |

- Release 二进制：`cargo build --release` 已通过。本次环境 `CARGO_TARGET_DIR` 指向临时目录，生成约 16.6MB 的 `music-wallpaper.exe`；本机默认会输出到 `src-tauri/target/release/`。
- NSIS 安装包：`pnpm tauri build` 在编译 exe 后下载 `https://github.com/tauri-apps/binary-releases/releases/download/nsis-3.11/nsis-3.11.zip` 时因 github.com:443 连接超时失败。网络恢复后重新执行 `pnpm tauri build` 即可打安装包。

## 只能人工实机 / 扫码完成的事项

1. 手机网易云 App 扫码、确认、过期刷新、取消。
2. 重启后从 Windows Credential Manager 或 DPAPI 恢复真实会话。
3. 真实账号的创建/收藏/私密歌单、无权访问歌单、下架曲目封面。
4. Windows 10 与 Windows 11 各一台：WorkerW 挂载、图标可点、任务栏无壁纸窗口。
5. Win+D、锁屏解锁、睡眠唤醒、Explorer 重启、DPI 与分辨率。
6. 1080p / 30 FPS 连续 2 小时：崩溃、内存曲线、CPU、P95 帧耗时。
7. NSIS 安装、卸载、退出登录清凭据、卸载说明是否被用户看到。
8. 网易云风控、验证码、接口字段变更。

演示模式（`start_demo_session`）可用于 UI 与自动化，**不是**线上验证通过。

## 已知工程限制

- 网易云无官方稳定 API，weapi 可能随时失效；失败时返回归一化错误，并提供演示歌单。
- WorkerW 未公开，Windows 更新后可能找不到桌面层；失败进入 `Failed` 并提供「修复壁纸」。
- 首版仅主显示器。
- 封面版权仍归权利人；仅本机缓存显示。
