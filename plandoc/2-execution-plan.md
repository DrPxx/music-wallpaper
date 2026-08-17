# Music Wallpaper：可执行开发方案

> 文档状态：MVP 执行基线  
> 目标平台：Windows 10/11 x64  
> 产品目标：用户登录网易云音乐后，从自己的歌单中选择一个，在本机获取专辑封面并生成持续横向滚动的桌面壁纸。  
> 核心原则：Windows-only、网易云-only、本地优先、先验证高风险链路、先完成动态壁纸再考虑音乐可视化。

## 1. 结论与关键修正

项目可行，但不能直接按“完整产品”开工。必须先通过两个技术闸门：

1. **网易云登录与歌单数据闸门**：在不部署自有服务端的前提下，能否通过扫码安全登录、维持本地会话，并稳定取得当前用户的歌单、歌曲和封面信息。
2. **Windows 壁纸闸门**：Tauri WebView2 窗口注入 WorkerW 后，能否在 Windows 10/11 上持续渲染，并能从 Explorer 重启、Win+D、锁屏恢复。

对原始设想做以下落地调整：

- MVP 不接 QQ 音乐、不做 macOS、不播放音乐、不接当前播放状态。
- MVP 要求用户先登录网易云，首选手机网易云 App 扫码登录；不在本应用中收集账号密码。
- MVP 不生成 GIF 或 MP4，采用 WebView2 中的 Canvas 2D 实时渲染。
- MVP 首先支持主显示器；多显示器作为第二个可交付增量，不阻塞首个可用版本。
- 第一版只提供一套高质量“错位横向专辑墙”布局，不同时开发多主题。
- 默认 30 FPS；壁纸场景下稳定和低功耗优先于 60 FPS。
- 不把第三方网易云 API 项目作为不可替换的核心依赖。
- WorkerW 是未公开的 Windows 桌面机制，必须封装、探测、恢复，并保留“预览模式”降级路径。

## 2. MVP 边界

### 2.1 必须实现

- 使用网易云 App 扫码登录，并显示扫码、确认、成功、过期和失败状态。
- 登录成功后获取用户资料和该账号可访问的歌单列表。
- 支持选择“我创建的歌单”和“我收藏的歌单”，包括账号有权访问的私密歌单。
- 安全保存本地登录会话，支持会话校验、过期后重新登录和主动退出登录。
- 拉取歌单名称、歌曲列表、专辑 ID、专辑名、艺术家和封面 URL。
- 展示导入进度、成功数、失败数和可理解的错误原因。
- 将封面下载到本地，校验格式和尺寸，生成适合渲染的缓存。
- 提供动态专辑墙预览。
- 支持速度、封面尺寸、间距三个参数并实时预览。
- 一键设置/取消 Windows 动态壁纸。
- 支持暂停/继续。
- 系统托盘提供打开控制台、暂停/继续、退出。
- 保存最后一次歌单和显示参数，重启后恢复。
- Explorer 重启或壁纸层丢失后自动重新挂载。
- 应用退出时清理窗口挂载，不破坏系统桌面。

### 2.2 明确不做

- QQ 音乐、Spotify、Apple Music 等其他 Provider。
- 手机号、邮箱、账号密码登录，以及手动 Cookie 导入。
- 在应用内创建、编辑、收藏或删除网易云歌单。
- 音频播放、歌词、BPM、麦克风或系统音频响应。
- 当前播放歌曲识别与封面高亮。
- 云同步、用户系统、社区、壁纸分享。
- macOS/Linux。
- 视频/GIF 导出。
- 多套布局、粒子、3D、复杂着色器。
- 在线自动更新；可在 MVP 稳定后加入。

### 2.3 MVP 完成定义

以下条件全部满足才算完成：

- 新用户可以完成“扫码登录 → 查看自己的歌单 → 选择歌单 → 生成壁纸”的完整流程。
- 应用重启后可在会话有效时恢复登录；会话过期时不会卡死或无限重试。
- 10 个当前账号有权访问的歌单样本中至少 9 个可以成功导入；失败时能说明原因。
- 500 首歌歌单不会一次性将全部原图常驻内存。
- 1080p、30 FPS 连续运行 2 小时，无崩溃、明显内存持续增长或画面断裂。
- 参考电脑上稳定运行时，应用总内存目标不超过 300 MB，平均 CPU 目标不超过 8%。
- Win+D、锁屏/解锁、Explorer 重启后可自动恢复，或给出明确的一键恢复入口。
- 无网络时可使用已经缓存成功的歌单启动壁纸。
- 卸载或正常退出后不残留失效窗口、不修改用户静态壁纸文件。

性能指标必须记录测试机器 CPU、GPU、内存、分辨率；指标不是所有硬件上的绝对承诺。

## 3. 技术选型

### 3.1 固定技术栈

- 桌面框架：Tauri 2
- 前端：React + TypeScript + Vite
- 状态管理：React Context + reducer；MVP 不引入大型状态库
- 样式：CSS Modules 或普通 CSS；不为 MVP 引入 UI 框架
- 渲染：Canvas 2D + `requestAnimationFrame`
- 原生核心：Rust
- HTTP：Rust `reqwest`
- 序列化：`serde` / `serde_json`
- 图片处理：Rust `image` crate
- Windows API：Rust `windows` crate
- 日志：`tracing` + 本地滚动日志
- 测试：Vitest、React Testing Library、Rust 单元/集成测试
- 包管理：pnpm
- 安装包：Tauri NSIS

依赖版本在初始化项目时通过包管理器选取当时最新稳定版并锁定，不在规划文档中硬编码猜测版本。

### 3.2 为什么先用 Canvas 2D

专辑墙只需要图片平移、裁剪、圆角和少量透明度，Canvas 2D 足以完成 MVP，并比提前引入 WebGL 更容易调试。渲染层必须通过接口隔离；只有在性能压测无法达标时才切换 WebGL，而不是一开始承担纹理管理复杂度。

### 3.3 窗口模型

应用使用两个独立窗口：

- `control`：普通控制窗口，负责导入、预览、设置和错误反馈。
- `wallpaper`：无边框、不可聚焦、跳过任务栏的渲染窗口，挂载到 WorkerW。

控制窗口关闭时默认隐藏到托盘，壁纸窗口继续运行；用户从托盘选择“退出”才终止进程。

## 4. 总体架构

```text
React Control UI
  ├─ 网易云登录
  ├─ 用户歌单选择
  ├─ 歌单导入
  ├─ 下载进度
  ├─ 参数设置
  └─ 预览
        │ Tauri Commands / Events
        ▼
Rust Application Core
  ├─ Auth Session
  ├─ Provider 抽象
  │    └─ NetEaseProvider
  ├─ Artwork Pipeline
  ├─ Cache Repository
  ├─ Settings Repository
  ├─ Credential Store
  ├─ Wallpaper Session
  └─ Windows Desktop Adapter
        │
        ├─ 本地元数据与封面缓存
        └─ WorkerW / 显示器 / 系统事件

Wallpaper WebView
  └─ Canvas Renderer
       ├─ 布局计算
       ├─ 可见项虚拟化
       ├─ 图片解码池
       └─ 帧率与暂停控制
```

必须坚持依赖方向：

- UI 不直接请求网易云。
- 登录凭据不进入 React 状态、IPC 返回值或普通日志。
- Renderer 不理解网易云数据结构。
- Provider 不操作窗口。
- Windows Adapter 不包含业务状态。
- 所有外部返回值先转换为内部领域模型。

## 5. 领域模型与接口

### 5.1 核心数据模型

```ts
type ProviderKind = "netease";

interface UserProfile {
  provider: ProviderKind;
  userId: string;
  nickname: string;
  avatarUrl: string | null;
}

interface PlaylistSummary {
  id: string;
  provider: ProviderKind;
  name: string;
  coverUrl: string | null;
  trackCount: number;
  ownerUserId: string;
  ownership: "created" | "subscribed";
  privacy: "public" | "private";
}

interface Playlist {
  id: string;
  provider: ProviderKind;
  name: string;
  trackCount: number;
  tracks: Track[];
  importedAt: string;
}

interface Track {
  id: string;
  title: string;
  albumId: string;
  albumName: string;
  artists: string[];
  artworkUrl: string | null;
  artworkKey: string | null;
}

interface ArtworkAsset {
  key: string;
  originalUrl: string;
  localPath: string;
  width: number;
  height: number;
  byteSize: number;
  status: "ready" | "failed";
}

interface WallpaperSettings {
  speedPxPerSecond: number;
  coverSizePx: number;
  gapPx: number;
  targetFps: 30 | 60;
  paused: boolean;
}
```

Rust 端建立等价结构，并通过 Tauri IPC 返回稳定 DTO。第三方接口原始 JSON 不允许直接透传给 React。

### 5.2 Provider 契约

```text
MusicProvider
  begin_qr_login() -> QrLoginChallenge
  poll_qr_login(challenge) -> QrLoginStatus
  validate_session() -> UserProfile
  logout()
  list_user_playlists(user_id) -> PlaylistSummary[]
  fetch_playlist(playlist_id) -> Playlist
  validate_playlist(playlist) -> ValidationReport
```

Provider 错误必须归一化：

- `QrExpired`
- `LoginCancelled`
- `SessionExpired`
- `AuthenticationFailed`
- `PlaylistNotFound`
- `PlaylistPrivate`
- `LoginRequired`
- `RateLimited`
- `ProviderChanged`
- `NetworkUnavailable`
- `PartialData`

UI 根据错误码显示用户可执行的下一步，不展示 Rust 堆栈或第三方原始错误。

## 6. 网易云数据接入方案

### 6.1 先做技术 Spike，不直接进入产品开发

网易云没有面向该用途的稳定公开 API。扫码登录、会话 Cookie、用户歌单和歌曲详情通常依赖社区实现所模拟的客户端协议，可能遇到接口变更、风控、会话失效和平台规则风险。因此第一个开发任务必须同时验证“登录链路”和“登录后的歌单链路”。

按以下优先级验证：

1. 生成二维码、轮询扫码状态、取得登录会话、校验当前用户。
2. 使用登录会话获取“我创建的”和“我收藏的”歌单。
3. 使用同一会话读取公开及当前账号有权访问的私密歌单详情。
4. 社区维护实现中与“二维码登录/登录状态/用户歌单/歌曲详情”有关的协议，仅作为实现参考。
5. 本地 JSON 导入作为开发测试和故障降级 Provider，不作为对外主流程。

Spike 不接触音频 URL、解灰、评论、歌单修改等无关接口，也不实现账号密码登录。

### 6.2 Spike 样本集

准备至少 10 个固定样本：

- 至少 2 个测试账号，验证首次登录、会话恢复、退出登录和会话过期。
- 20 首以内小歌单 2 个。
- 100～300 首普通歌单 3 个。
- 500 首以上大歌单 2 个。
- 包含下架/缺失歌曲的歌单 1 个。
- 中文、英文及混合元数据歌单各至少 1 个。
- 当前账号创建的私密歌单至少 1 个。
- 当前账号收藏的歌单至少 1 个。
- 一个不存在的歌单和一个无权访问的私密歌单作为负样本。

将脱敏样本和预期结果放入测试夹具。真实会话只允许保存在开发者本机的系统凭据存储中，禁止提交到仓库、夹具或 CI。

### 6.3 Spike 验收与停止条件

通过条件：

- 二维码生成、扫码确认、登录成功和二维码过期状态均可可靠区分。
- 登录成功后可以取得当前用户资料，并在重启应用后恢复有效会话。
- 能完整列出当前用户创建和收藏的歌单，并标记归属关系。
- 当前账号有权访问的私密歌单可以导入，无权访问时返回明确错误。
- 能分页或分批补齐完整歌曲详情。
- 至少 90% 曲目可得到可访问的封面 URL。
- 连续运行样本集 3 次，不出现持续封禁。
- 错误可以区分“二维码过期、会话失效、无权访问、频控、接口结构变化”。

停止条件：

- 扫码登录需要在应用内收集账号密码或绕过网易云安全校验。
- 会话无法在本机安全保存，或必须上传到自有服务器才能工作。
- 登录接口频繁失效，无法形成可接受的用户流程。
- 必须绕过平台安全控制或长期维护复杂加密对抗。
- 合理低频请求仍频繁触发封禁。
- 平台条款经审查不允许该用法。

触发停止条件后，不应继续堆叠抓取逻辑。产品选择应改为“用户导入本地 JSON/图片目录”，或正式寻求平台授权。

### 6.4 请求策略

- 登录二维码默认 2 秒轮询一次，过期后停止轮询并要求用户刷新，禁止无休止请求。
- 客户端设置明确的请求超时，建议连接 5 秒、总请求 15 秒。
- 单歌单详情补全采用小批量并发，初始并发数 4。
- 对 `429`、`460`、`503` 等限流/风控响应做指数退避，最多重试 2 次。
- 同一歌单短时间内优先读取本地结果，避免重复请求。
- 不伪造用户 IP、不内置代理池、不向自有服务器上传会话信息。
- 会话 Cookie 仅由 Rust HTTP 客户端持有；前端只得到 `authenticated/user/expired` 等摘要状态。
- Provider 响应结构校验失败时记录脱敏诊断并返回 `ProviderChanged`。

### 6.5 登录与会话安全

MVP 只采用二维码登录：

```text
应用向网易云申请登录 challenge
  -> 本地生成/展示二维码
  -> 用户用官方网易云 App 扫码
  -> Rust 端低频轮询状态
  -> 用户在手机确认
  -> Rust 端取得会话并立即写入系统凭据存储
  -> 前端只接收用户资料与“已登录”状态
```

具体约束：

- 不提供手机号、邮箱、密码登录输入框。
- 不允许用户粘贴 Cookie，避免诱导用户暴露凭据。
- Cookie、CSRF Token 等认证材料不得写入 `settings.json`、歌单缓存、崩溃报告或前端 LocalStorage。
- Windows 上优先使用 Credential Manager；若最终使用 DPAPI，密文必须绑定当前 Windows 用户。
- 认证材料只能在 Rust 进程内解密并注入网易云请求。
- 应用启动时先校验会话；校验失败就清除失效会话并进入登录页。
- 收到明确的未登录响应时只触发一次 `auth://session-expired`，停止相关请求，避免重试风暴。
- 用户退出登录时删除系统凭据中的会话、清空内存 Cookie Jar，并取消正在执行的网易云请求。
- 退出登录不删除已缓存壁纸，使当前壁纸可继续离线运行；但不能继续同步或访问用户歌单。
- 不实现跨设备同步会话，不把凭据发送给开发者服务器。

## 7. 封面下载与缓存

### 7.1 图片策略

- 优先请求 512×512 的服务端缩略图；不盲目下载所有原始大图。
- 下载后读取真实尺寸，不信任 URL 参数或响应头声明。
- 默认渲染尺寸限制在 160～320 px，初始值 220 px。
- 小于实际显示尺寸的图片不继续放大获取；前端使用轻度模糊或占位降级。
- 非方形图片采用中心裁切，不拉伸。
- 失败封面使用本地生成的中性色占位图，并显示专辑名首字，不阻塞整个歌单。

### 7.2 缓存键与目录

```text
AppData/Roaming/<app-id>/
  settings.json
  playlists/
    netease-<playlist-id>.json
  artwork/
    <sha256-prefix>/<sha256>.webp
  logs/
    app.log
```

缓存键由规范化后的封面 URL 生成 SHA-256。歌单中重复专辑只保存一份封面。

### 7.3 下载管线

```text
去重 URL
  -> 并发下载（默认 4）
  -> 校验状态码、Content-Type、体积上限
  -> 解码验证
  -> 中心裁切
  -> 生成 512px WebP 缓存
  -> 原子写入临时文件并 rename
  -> 更新歌单索引
```

约束：

- 单图下载上限建议 10 MB。
- 缓存写入必须原子化，应用崩溃后不留下被误认为有效的半文件。
- 每次启动清理超时临时文件。
- MVP 提供“清理缓存”按钮和当前缓存占用显示。
- 默认最大缓存 1 GB；超出后按最近使用时间清理未被当前歌单引用的素材。

## 8. 专辑墙渲染方案

### 8.1 MVP 视觉布局

- 3～5 行，根据屏幕高度和封面尺寸动态计算。
- 相邻行水平错位半个卡片宽度。
- 奇偶行使用相同方向、不同初始偏移；避免视觉过乱。
- 背景使用纯色或从封面采样后的低饱和平均色；MVP 不做全屏大图模糊。
- 封面采用轻微圆角和统一透明度，不使用高成本实时阴影。
- 首尾循环必须无跳变。

### 8.2 布局与动画

位置不能按“每帧增加固定像素”计算，应基于时间：

```text
offset = (elapsedSeconds × speedPxPerSecond + rowInitialOffset) % loopWidth
```

这样在掉帧后不会变慢，也能保证不同刷新率下速度一致。

### 8.3 虚拟化

Renderer 只维护：

- 当前可视区域内的封面。
- 左右各一个屏幕宽度的预加载缓冲区。
- 固定上限的解码图片 LRU。

不为 500 首歌创建 500 个 DOM 节点，也不一次解码全部图片。Canvas 绘制列表由“当前 offset + 行布局”实时推导。

### 8.4 图片加载

- Rust 返回经授权的本地资源 URL，不允许任意文件系统访问。
- Renderer 使用 `createImageBitmap` 异步解码；不可用时回退 `HTMLImageElement.decode()`。
- 同一 `artworkKey` 只创建一个活跃解码对象。
- Canvas 尺寸乘 `devicePixelRatio`，CSS 尺寸保持逻辑像素，避免高 DPI 模糊。
- 窗口分辨率变化时防抖重建布局。

### 8.5 帧率与功耗

- 默认 30 FPS，通过时间戳跳帧控制。
- 用户可选择 60 FPS，但标注“更高功耗”。
- 暂停时停止 `requestAnimationFrame` 循环，不只是把速度设为 0。
- 全屏应用自动暂停放到后续增量，首版先提供手动暂停。
- WebView2 可能对后台或被遮挡窗口节流，壁纸窗口不得被最小化或隐藏；需在真实 WorkerW 环境验证动画持续性，不预先依赖非标准 Chromium 启动参数。

## 9. Windows 动态壁纸实现

### 9.1 WorkerW 适配器职责

`WindowsDesktopAdapter` 只负责：

- 定位 `Progman`、`SHELLDLL_DefView` 和目标 `WorkerW`。
- 必要时向 `Progman` 发送创建 WorkerW 的消息。
- 将 `wallpaper` 窗口通过 `SetParent` 挂载到正确层级。
- 设置窗口样式、尺寸、位置和非激活行为。
- 解除挂载并恢复普通窗口。
- 探测父窗口失效并重新挂载。

不得在 UI 组件中直接调用 Win32。

### 9.2 实现策略

第一步可使用开源 Tauri wallpaper 插件快速验证；正式 MVP 应评估后再决定：

- 插件覆盖 Windows 10/11、Explorer 恢复和目标 Tauri 版本：保留依赖并锁定版本。
- 插件无法满足恢复和多显示器要求：将核心 WorkerW 逻辑收归项目，通过 `windows` crate 自行维护。

不能只验证“成功调用 `SetParent`”。必须验证窗口层级、桌面图标可见、任务切换不出现壁纸窗口、桌面仍可正常操作。

### 9.3 恢复状态机

```text
Detached
  -> Attaching
  -> Attached
  -> Lost
  -> Reattaching
  -> Attached / Failed
```

触发重新探测：

- Explorer 进程重启。
- WorkerW 句柄失效。
- 显示器拓扑改变。
- 系统解锁。
- 壁纸窗口收到异常位置/尺寸变化。

连续恢复失败时停止重试风暴，进入 `Failed`，托盘提示用户打开控制台并“一键恢复”。

### 9.4 Windows 兼容矩阵

至少人工验证：

- Windows 10 22H2。
- Windows 11 23H2/24H2 或开发时主流稳定版本。
- 100%、125%、150% DPI。
- 单屏 1080p、单屏 2K。
- Win+D、Alt+Tab、任务视图、锁屏/解锁。
- Explorer 手动重启。
- 修改系统静态壁纸/主题。
- 睡眠唤醒。

WorkerW 属于未公开机制，Windows 更新可能改变窗口树，因此兼容性探测应依据窗口结构，不只按系统版本号写死分支。

## 10. 多显示器增量

首个可用版本仅要求主显示器。完成单屏稳定性后再实现：

### V0.1.1

- 枚举全部显示器和虚拟桌面边界。
- 每个显示器创建独立 wallpaper 窗口。
- 所有屏幕使用同一歌单和参数，但独立布局。
- 支持用户选择启用哪些显示器。

### 后续版本

- 跨屏连续画布。
- 每屏不同歌单或主题。

多窗口会增加 WebView2 进程和内存成本；若每屏一个 WebView 超过内存目标，再评估覆盖整个虚拟桌面的单窗口方案。

## 11. UI 与用户流程

### 11.1 首次启动

1. 显示产品说明和“登录凭据及歌单缓存不会上传到我们的服务器”。
2. 点击“登录网易云音乐”，显示二维码。
3. 用户使用手机网易云音乐 App 扫码并确认。
4. 登录成功后显示当前账号昵称和头像。
5. 加载“我创建的歌单”和“我收藏的歌单”。
6. 用户选择一个歌单并点击“生成壁纸”。
7. 显示阶段进度：获取歌曲、下载封面、生成预览。
8. 部分封面失败时允许继续，并显示成功/失败数量。
9. 进入预览页。

### 11.2 登录与歌单页

- 二维码具有明确倒计时或过期状态，并提供“刷新二维码”。
- 扫码后显示“请在手机上确认”，禁止用户重复触发登录。
- 顶部显示当前网易云账号和“退出登录”。
- 歌单按“我创建的”“我收藏的”分组，支持按名称搜索。
- 每项显示封面、名称和歌曲数；私密歌单显示私密标识。
- 会话失效时保留已缓存壁纸，但要求重新登录后才能刷新歌单。
- 退出登录只清除认证会话，不自动删除本地封面和壁纸缓存；删除缓存是独立操作。

### 11.3 预览页

- 顶部：歌单名称、歌曲数、有效封面数。
- 中部：与壁纸相同渲染器的缩放预览。
- 下部：速度、大小、间距。
- 主操作：“设置为壁纸”。
- 次操作：“重新导入”“清理缓存”。

参数建议范围：

- 速度：5～80 px/s，默认 20。
- 封面尺寸：120～320 px，默认 220。
- 间距：8～64 px，默认 24。

### 11.4 错误反馈

错误必须回答三件事：

- 发生了什么。
- 已完成的数据是否保留。
- 用户下一步能做什么。

示例：

> 歌单可以访问，但 12 张封面下载失败。已保留其余 184 张封面，你可以继续生成壁纸或稍后重试失败项。

## 12. Tauri IPC 设计

建议 Commands：

```text
begin_netease_qr_login()
poll_netease_qr_login(challenge_id)
cancel_netease_qr_login(challenge_id)
get_auth_status()
get_current_user()
logout_netease()
list_my_playlists()
import_playlist(playlist_id)
get_import_status(job_id)
cancel_import(job_id)
get_cached_playlist(playlist_id)
list_cached_playlists()
delete_cached_playlist(playlist_id)
get_cache_stats()
clear_unused_cache()
get_settings()
save_settings(settings)
start_wallpaper(settings)
stop_wallpaper()
pause_wallpaper()
resume_wallpaper()
get_wallpaper_status()
repair_wallpaper()
```

长任务不能让一次 IPC 一直等待。`import_playlist` 返回 `job_id`，Rust 通过事件推送：

```text
auth://qr-status-changed
auth://session-expired
import://progress
import://completed
import://failed
wallpaper://status-changed
```

事件 Payload 必须版本化或至少保持字段向后兼容。

## 13. 推荐目录结构

```text
music-wallpaper/
  docs/
    architecture.md
    provider-research.md
    test-matrix.md
  src/
    app/
      App.tsx
      routes.tsx
    features/
      auth/
      playlist-library/
      import-playlist/
      preview/
      settings/
      tray-status/
    renderer/
      AlbumWallCanvas.tsx
      engine/
        animation.ts
        layout.ts
        image-pool.ts
        renderer.ts
        types.ts
    ipc/
      commands.ts
      events.ts
      dto.ts
    styles/
  src-tauri/
    src/
      app/
        commands.rs
        events.rs
        state.rs
      domain/
        auth.rs
        user.rs
        playlist.rs
        artwork.rs
        settings.rs
        error.rs
      providers/
        mod.rs
        netease.rs
        fixtures.rs
      auth/
        session.rs
        credential_store.rs
      artwork/
        downloader.rs
        processor.rs
        cache.rs
      wallpaper/
        session.rs
        windows_desktop.rs
        monitor.rs
        recovery.rs
      storage/
        playlist_repo.rs
        settings_repo.rs
      telemetry/
        logging.rs
      lib.rs
      main.rs
    capabilities/
    Cargo.toml
    tauri.conf.json
  tests/
    fixtures/
  plandoc/
    1.md
    2-execution-plan.md
```

## 14. 分阶段执行计划

以下工期按 1 名熟悉 TypeScript、正在学习或熟悉 Rust 的开发者估算，仅用于排序和控制范围。

### 阶段 0：项目基线（1～2 人日）

任务：

- 初始化 Tauri 2 + React + TypeScript + Vite。
- 建立 lint、format、Vitest、Rust test。
- 建立双窗口空壳和托盘。
- 定义认证、歌单、壁纸 DTO，错误码和日志规范。

交付物：

- 开发环境可一键启动。
- CI 能完成前端检查、Rust 检查和构建。
- `control` 与 `wallpaper` 窗口可独立创建。

退出标准：

- 新机器按 README 可以完成开发构建。
- 没有依赖网易云或 WorkerW 的业务代码。

### 阶段 1：网易云登录与 Provider Spike（4～7 人日）

任务：

- 调研并实现二维码创建、状态轮询、登录确认和二维码过期。
- 实现会话校验、恢复和退出登录。
- 实现用户资料及“我创建/我收藏”歌单列表。
- 验证当前账号私密歌单和无权限歌单的行为。
- 验证会话 Cookie 的系统凭据安全存储。
- 建立 10 个样本的夹具与自动化探测脚本。
- 输出字段覆盖率、失败类型和请求次数。
- 形成 `provider-research.md`。

退出标准：

- 满足第 6.3 节通过条件。
- 若不满足，按停止条件调整产品，不进入阶段 3。

### 阶段 2：WorkerW Spike（2～4 人日，可与阶段 1 并行）

任务：

- 创建纯色/计数器 wallpaper 测试窗口。
- 完成挂载、解除挂载、窗口样式和主屏适配。
- 验证 Win+D、锁屏、Explorer 重启和退出清理。
- 记录 Windows 版本差异。

退出标准：

- Windows 10/11 至少各一台真实机器通过核心场景。
- Explorer 重启后 10 秒内自动恢复。
- 失败不会影响桌面图标和系统操作。

### 阶段 3：封面缓存管线（3～5 人日）

依赖：阶段 1 通过。

任务：

- 去重、限并发下载、重试和取消。
- 图片解码校验、裁切、WebP 转换。
- 原子缓存、索引、空间统计和清理。
- 导入任务进度事件。

退出标准：

- 500 首样本可中断、恢复或重新导入。
- 重复导入主要命中缓存。
- 损坏图片不会导致任务整体失败。

### 阶段 4：专辑墙 Renderer（4～6 人日）

任务：

- 实现时间驱动动画和无缝循环。
- 实现多行错位布局。
- 实现可见项计算和图片 LRU。
- 支持速度、大小、间距和 DPI。
- 加入 FPS、帧耗时、活跃图片数调试面板。

退出标准：

- 20、200、500 首三个数据规模视觉一致。
- 连续运行 2 小时无明显内存增长。
- 1080p 默认配置达到性能目标。

### 阶段 5：完整产品流程（3～5 人日）

任务：

- 导入页、进度、失败重试、预览页。
- 设置保存与重启恢复。
- 控制窗口、托盘和壁纸窗口联动。
- 空状态、离线状态和错误文案。

退出标准：

- 新用户无需命令行即可完成“粘贴链接到设置壁纸”。
- 有缓存时断网重启仍可恢复最后壁纸。

### 阶段 6：恢复、稳定性和安装包（4～6 人日）

任务：

- WorkerW 恢复状态机。
- 崩溃与异常退出后的下次启动修复。
- Windows 兼容矩阵测试。
- NSIS 安装/卸载。
- 日志导出和问题诊断入口。
- 第三方依赖许可证清单。

退出标准：

- 完成第 2.3 节所有完成条件。
- 严重缺陷为 0，高优先级缺陷有明确处理结果。

### 阶段 7：V0.1.1 多显示器（3～6 人日）

依赖：单显示器版本稳定。

任务：

- 显示器枚举、DPI 和热插拔。
- 每屏独立窗口。
- 显示器选择 UI。
- 双屏/异构 DPI 测试。

预计 MVP 总工期：21～35 人日；登录与会话安全比匿名公开歌单方案增加约 2～3 人日，不包含法律审查、代码签名证书申请和商店上架。

## 15. 测试方案

### 15.1 单元测试

前端：

- 布局在不同屏幕尺寸下的行列计算。
- offset 循环边界。
- 可见项计算。
- 设置合法范围与迁移。

Rust：

- 二维码登录状态映射、超时和取消。
- 会话序列化、加密存储、恢复和清除。
- 用户歌单分页、归属分类和去重。
- Provider JSON 到领域模型映射。
- 错误归一化。
- 缓存键、LRU 和原子写入。
- 下载限流、重试和取消。
- Wallpaper 状态机。

### 15.2 集成测试

- 使用录制并脱敏的 Provider 响应测试，不让普通 CI 依赖网易云在线状态。
- 使用本地 HTTP 测试服务器模拟超时、限流、截断图片和错误 Content-Type。
- 模拟二维码等待扫码、等待确认、成功、过期，以及会话过期响应。
- IPC 命令测试正常、取消、并发导入和应用关闭。

### 15.3 人工系统测试

- 首次安装、升级安装、卸载。
- 扫码登录、取消、二维码过期、重启恢复、会话过期和退出登录。
- 我创建的、我收藏的、私密的和无权访问的歌单。
- 导入小/中/大歌单。
- 网络断开和恢复。
- Win+D、锁屏、睡眠、Explorer 重启。
- 高 DPI 和分辨率变化。
- 快速重复设置/取消壁纸。
- 缓存满、磁盘空间不足、缓存文件损坏。

### 15.4 性能测试

记录：

- 平均/峰值 CPU。
- 应用与 WebView2 总内存。
- FPS、P95 帧耗时。
- 图片解码数和 LRU 命中率。
- 冷启动与缓存启动耗时。
- 100/500/1000 个唯一封面的导入耗时。

## 16. 安全、隐私、版权与合规

- 默认不收集遥测；日志仅保存在本机。
- Cookie、Token、CSRF、二维码登录 key 等认证材料只保存在 Rust 内存和 Windows 系统凭据存储中。
- 日志不得记录认证材料、完整响应体、用户目录或敏感请求头；网络日志必须默认关闭 Header/Body 输出。
- React、WebView DevTools、LocalStorage、IPC Payload 和前端错误追踪中不得出现认证材料。
- 卸载程序应询问或明确说明是否删除系统凭据与本地素材；“退出登录”必须立即删除系统凭据。
- Tauri capability 使用最小权限；前端不能读取任意本地路径、执行任意命令或访问任意网络域。
- 仅允许网易云相关域名和本地资源协议。
- 图片响应执行体积、类型和解码校验，防止恶意大文件或伪造内容。
- 不下载或缓存音频。
- 不把封面上传到自有服务器，也不提供封面再分发/分享市场。
- 设置页和隐私说明中明确：素材来自用户指定的第三方歌单，版权归权利人所有。
- 商业发布前必须审查网易云服务条款、专辑封面使用权和品牌标识使用方式。
- “本地处理”可以降低数据与再分发风险，但不能自动消除版权和平台条款风险。

## 17. 风险清单与应对

### R1：网易云接口变化

- 概率：高；影响：致命。
- 应对：认证与数据 Provider 隔离、响应夹具、结构校验、明确 `ProviderChanged`、保留本地 JSON 导入。
- 触发器：样本通过率低于 90%。

### R2：登录协议或会话机制变化

- 概率：高；影响：致命。
- 应对：二维码登录单独封装、状态码映射测试、会话校验、禁止密码登录降级。
- 触发器：登录成功率下降、频繁要求重新扫码、无法安全取得或续用会话。

### R3：认证材料泄漏

- 概率：低；影响：致命。
- 应对：系统凭据存储、Rust-only Cookie Jar、日志脱敏、前端零接触、退出登录彻底清除。
- 触发器：任何日志、IPC 或前端状态中发现 Cookie/Token。

### R4：WorkerW 在 Windows 更新后变化

- 概率：中高；影响：高。
- 应对：窗口结构探测、多路径查找、恢复状态机、兼容矩阵、预览模式降级。
- 触发器：挂载失败或 Explorer 重启后无法恢复。

### R5：WebView2 后台节流

- 概率：中；影响：高。
- 应对：壁纸窗口保持可见且不最小化；真实桌面层压测；必要时评估 WebView2 参数或原生渲染。
- 触发器：前台预览流畅、挂载后 FPS 显著下降。

### R6：大量封面导致内存和 CPU 偏高

- 概率：中；影响：高。
- 应对：512px 缓存、Canvas、虚拟化、解码 LRU、30 FPS、暂停。
- 触发器：500 首样本超过性能预算。

### R7：封面清晰度不一致

- 概率：高；影响：中。
- 应对：真实尺寸检测、限制显示尺寸、占位图、禁止过度放大。

### R8：版权或平台条款限制

- 概率：未知；影响：致命。
- 应对：本地处理、不缓存音频、不做素材分享、商业化前法律审查。

## 18. 发布门禁

V0.1 发布前必须完成：

- 扫码登录、会话恢复、会话过期和退出登录测试通过。
- 认证材料未进入日志、IPC、前端存储或普通配置文件。
- Provider 样本通过率达到目标。
- Windows 兼容矩阵完成并留档。
- 2 小时稳定性与性能测试通过。
- 安装、卸载、退出清理通过。
- 缓存和日志不包含敏感信息。
- 第三方依赖许可证核对完成。
- 用户可查看隐私说明、缓存位置和清理方式。
- 已知限制写入发行说明：需要网易云扫码登录、仅支持当前账号可访问的歌单、仅 Windows、网易云接口可能变化、首版仅主显示器。

建议先发布给 10～20 名测试用户，至少观察一周，再决定公开发布。

## 19. 后续路线

严格按验证结果推进，不提前开发：

- V0.1.1：多显示器、全屏应用自动暂停、缓存管理增强。
- V0.2：更多主题、颜色采样、布局预设、用户手动同步歌单。
- V0.3：登录有效时定时同步所选歌单、更新提示。
- V0.4：QQ 音乐 Provider。
- V1.0 之后：当前播放状态、音乐人格化、歌词或音频响应。

新增 Provider 时只允许新增 Provider 实现和 UI 选项，不应修改 Renderer、Cache 或 Wallpaper Core 的核心模型。

## 20. 开工顺序

立即执行的顺序如下：

1. 初始化项目基线。
2. 同时开展“网易云 Provider Spike”和“WorkerW Spike”。
3. 两个 Spike 都通过后，再开发封面缓存与 Renderer。
4. Renderer 达到性能目标后，再接完整 UI。
5. 最后完成恢复、安装包和兼容性测试。

最重要的管理规则是：**两个高风险 Spike 未通过前，不投入时间打磨正式 UI、主题和扩展功能。**

## 21. 参考依据

- Tauri 官方项目与文档：Windows 使用 WebView2，支持 Windows 安装包、托盘和原生 Rust 扩展。
- Microsoft WebView2 性能文档：WebView2 为多进程架构，隐藏/挂起和缓存策略会影响 CPU、内存与动画。
- Windows WorkerW 社区实践：通常通过定位 `Progman`、`SHELLDLL_DefView`、`WorkerW` 并调用 `SetParent` 实现；该机制未公开，Windows 版本变化需要兼容与恢复设计。
- 网易云社区 API 项目与历史问题：接口可能要求 Cookie、触发频控或发生结构变化，只适合作为协议研究参考，不能当作稳定官方服务。

以上外部信息只用于技术决策。进入开发时应把最终采用的接口、依赖版本、许可证和测试结果记录到 `docs/provider-research.md` 与 `docs/test-matrix.md`，以实际验证替代假设。
