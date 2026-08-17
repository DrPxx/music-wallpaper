# Windows WorkerW 测试矩阵

WorkerW 属于未公开桌面机制。代码在 `src-tauri/src/wallpaper/windows_desktop.rs`：探测 `Progman` / `SHELLDLL_DefView` / `WorkerW`，必要时发送 `0x052C`，`SetParent` 挂载，退出时解除。非 Windows 编译为返回 `UnsupportedPlatform` 的 stub。

状态机：`Detached → Attaching → Attached → Lost → Reattaching → Attached | Failed`。连续失败 5 次停止重试，托盘提供「修复壁纸」。

## 必须人工实机的项目

| 场景 | Win10 22H2 | Win11 23H2/24H2 | 结果 |
| --- | --- | --- | --- |
| 首次挂载，桌面图标仍可点击 | 待测 | 待测 | 未自动验证 |
| 任务栏不出现壁纸窗口 | 待测 | 待测 | 未自动验证 |
| Win+D | 待测 | 待测 | 未自动验证 |
| Alt+Tab / 任务视图 | 待测 | 待测 | 未自动验证 |
| 锁屏 / 解锁 | 待测 | 待测 | 未自动验证 |
| 睡眠唤醒 | 待测 | 待测 | 未自动验证 |
| Explorer 重启后 10 秒内恢复 | 待测 | 待测 | 未自动验证 |
| 100% / 125% / 150% DPI | 待测 | 待测 | 未自动验证 |
| 1080p / 2K 主屏 | 待测 | 待测 | 未自动验证 |
| 修改系统静态壁纸后仍可恢复 | 待测 | 待测 | 未自动验证 |
| 正常退出后无残留窗口 | 待测 | 待测 | 未自动验证 |
| 连续失败进入 Failed 且可一键修复 | 待测 | 待测 | 状态机已单测，实机未测 |

自动化已覆盖：状态机转换、失败上限、退避、非 Windows stub、主屏尺寸在测试环境返回正数。

未挂载成功时保留控制窗口预览模式，不把失败伪装成已设为壁纸。
