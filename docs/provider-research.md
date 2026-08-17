# 网易云 Provider 调研

## 采用的公开 Web 端点

实现位于 `src-tauri/src/providers/netease.rs`，请求经 weapi 加密后发往 `https://music.163.com`：

| 能力 | 路径 |
| --- | --- |
| 二维码 unikey | `POST /weapi/login/qrcode/unikey` |
| 扫码状态 | `POST /weapi/login/qrcode/client/login` |
| 账号资料 | `POST /weapi/w/nuser/account/get` |
| 用户歌单 | `POST /weapi/user/playlist` |
| 歌单详情 | `POST /weapi/v6/playlist/detail` |
| 歌曲详情 | `POST /weapi/v3/song/detail` |

二维码内容为 `https://music.163.com/login?codekey={unikey}`，由 Rust 生成 SVG 交给前端展示。Cookie 只写入 Rust Cookie 集合与系统凭据存储。

状态码映射：`800` 过期、`801` 等待扫码、`802` 等待确认、`803` 成功、`301/302` 会话失效、`401/403` 私密无权限、`429/460/503` 限流。

## 安全约束

- 认证材料不出现在 IPC DTO、日志、`settings.json`、LocalStorage。
- Windows 优先 Credential Manager（`keyring`）；不可用时把密文写入当前用户 DPAPI 保护的 `session.bin`。
- 退出登录删除凭据并清空内存 Cookie Jar；不删除封面缓存。

## 自动化覆盖

`src-tauri/tests/fixtures/` 存放脱敏 JSON。单元/集成测试覆盖：

- 等待扫码 / 等待确认 / 成功 / 过期
- 成功登录时 Cookie 留在 Rust，状态 DTO 不含 `MUSIC_U`
- 创建/收藏/私密歌单映射
- 无权访问与不存在歌单
- 会话失效与接口结构变化（`ProviderChanged`）
- 限流归一化

这些测试使用 `httpmock` 本地服务器，**不访问真实网易云**。

## 真实线上验证限制

以下内容**不能**由本仓库的自动化证明，必须人工实机完成：

1. 手机网易云 App 扫码、确认、过期刷新。
2. 重启后从 Credential Manager / DPAPI 恢复真实会话。
3. 真实账号的创建/收藏/私密歌单、无权访问歌单。
4. 风控、验证码、接口字段变更。
5. 封面 CDN 防盗链与实际分辨率分布。

若线上扫码或歌单接口持续失败，应停止扩展产品功能，保留演示模式与本地 JSON 缓存作为降级，并考虑官方授权或用户导入本地图片目录。

## 演示模式

`start_demo_session` 使用本地 Mock Provider 与色块占位封面，供 UI 与自动测试使用。它明确标记 `provider: demo`，不得被描述成网易云线上验证通过。
