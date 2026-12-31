# 更新日志 Changelog

PureDesk 遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 格式，版本号遵循 [语义化版本](https://semver.org/lang/zh-CN/)。
完整版本发布（含安装包下载与 SHA256 校验）见 [GitHub Releases](https://github.com/CDThings/puredesk/releases)。

## [0.5.39] —— 2026-12-31

### 版本
- 版本号 0.4.0 → 0.5.39（用户指定跳号发版；本轮含月台化大改造 + 两轮交互增强 + 启动故障根治）

### 变更（月台化：盒子窗口并入月台）
- **彻底移除盒子窗口（`box-*`）**：收纳入口统一收敛到屏幕顶部「灵动月台」，主面板与托盘仍保留完整管理功能；老配置自动兼容（`boxes`/`showBox` 字段保留但失效，无副作用）
- **月台新增第三页「收纳架」**：选中分类的文件卡片架（5 卡/行、滚轮翻页、双击打开、右键三件套「打开 / 在资源管理器中显示 / 复制完整路径」，外加 移入其他盒 / 还原到桌面 / 删除进回收站）；拖放蒙层「松开以收纳」
- **月台「拖入即收纳」双路兜底**：① wry 原生拖放事件（前端 `onDragDropEvent` drop → 新命令 `deck_drop_organize`：桌面文件按扩展名分类归位、未命中兜底进收纳月台）；② 后端 OLE `IDropTarget` 补注（`deckdrop.rs`，窗口稳定后递归遍历整棵 Chrome 子窗口树注册，覆盖晚出现的渲染窗）
- **启动失败显性化**：release 无控制台，原 `expect` 静默 panic 改为主弹窗（`show_fatal`）写明失败阶段 + 日志位置 + 处置建议（原地低权限运行是最常见诱因），随后非零码退出
- **全屏避让修 UWP 隐形窗误判**：`fullscreen_covers_primary` 显式按 `DWMWA_CLOAKED` 排除「可见但 cloaked」的 UWP/CoreWindow 窗口（设置、输入体验等几何铺满全屏的隐形窗），月台不再被它们误触发让位
- **月台外观自定义（新增）**：设置页「月台外观」区可配 **位置**（左上角 x/y，留 0,0=顶部居中；已有窗口即时重定位）、**主题主色/副色**（实时预览，`--moonaccent`/`--moonaccent2`）、**透明度**（0.2–1.0 滑块，实时预览）。新命令 `set_deck_appearance` 落盘 + 已有窗口即时重定位；`DeckCfg` 增 `accent`/`accent2`/`opacity`（老配置缺省=不透明，向后兼容）
- **月台行为开关（吸纳岛仔交互层 C/D，新增）**：设置页「月台行为」区三个开关——**鼠标穿透**（`WS_EX_TRANSPARENT|WS_EX_LAYERED`，月台可见但点击穿过到下层）、**截屏/录屏隐藏**（`SetWindowDisplayAffinity` WDA_EXCLUDEFROMCAPTURE，月台不出现在系统截屏/录屏中，旧系统无此 API 时自动降级）、**多屏跟随**（光标在另一屏停留 ~0.45s 月台自动平移过去，dwell 三段式防误触）；新命令 `set_deck_behavior` 落盘 + 即时生效（启动时按配置 `apply_behavior` 套一遍，幂等）；`DeckCfg` 增 `passthrough`/`captureHidden`/`followDisplay`（老配置缺省全关，向后兼容）
- **全局快捷键 Ctrl+Alt+O**：展开/收起月台（岛仔「全局呼出快捷键」吸纳），与既有 Ctrl+Alt+G（一键整理）/ Ctrl+Alt+D（主面板显隐）并列
- **危险操作两阶段确认（吸纳岛仔）**：月台「还原」按钮与收纳架右键「删除（进回收站）」改为 3s 内二次点击才生效（变红脉冲提示「再点确认」），防误触不可撤销/进回收站操作
- **拖入收纳去重反馈**：drop/organize toast 显示「已收纳 N 项 · 跳过 M」（`OrganizeReport.skipped` 透出）；右键「打开」失效路径提示「文件已移动或删除」（岛仔同款文案）
- 新增单测：`organize_paths` 分类归位 + inbox 兜底 + 来源安全边界（收纳区外 / 桌面外的路径拒绝）；`DeckCfg` round-trip 覆盖新字段；`cursor_on_screen`（多屏光标归属判定，含负坐标/边界）与 `dwell_decision`（跟随停留阈值）纯函数
- **月台第二轮交互增强（吸纳需求 #1/#2/#3）**：
  - **点击展开模式**（`DeckCfg.clickExpand`）：开启后月台**悬停不自动展开**，点月台才展开面板、再点收起；设置页「月台行为」开关 + 月台面板底部「点击」快切按钮，`config-changed` 事件即时刷新生效（无需重启）
  - **边缘停靠自动隐藏**（`DeckCfg.edgeDock`：none/left/right/top/bottom）：月台贴边只留 8px 残影，鼠标移到边缘热区（12px）滑出，离开 ~1.2s 滑回隐藏；`spawn_edge_dock` 线程 + `edge_dock_revealed`/`edge_dock_hidden`/`cursor_in_edge_zone` 纯函数单测；设置页「边缘停靠」下拉选择
  - **穿透自动低透明度**（`DeckCfg.passthroughOpacity`，缺省 0.4）：开启鼠标穿透时月台自动降到「幽灵浮层」透明度（可单独调 0.1–1.0），关闭穿透时仍用常规透明度；前端按当前模式套用 `--deck-opacity`
- **修复收纳架无图标（根因）**：图标提取 `GetDIBits` 前漏了 `SelectObject`（位图必须先选中到内存 DC 才能读像素），导致所有文件/应用图标提取失败、收纳架卡片全退化为扩展名文字徽章；新增 `test_icon_extraction_returns_png` 回归测试锁死
- **启动「经典故障」0x800700AA 双根因加固（本次定位）**：
  - **低完整性快速失败诊断**：`E:\codespace` 等源码树被打 **Low Mandatory Label** 时，dev exe 原地运行即低完整性进程，WebView2 拒绝初始化**任何**用户数据目录（主目录/temp 降级/自定义路径全报「资源在使用中」，且系统里**没有**僵尸 `msedgewebview2` 进程——`kill_stale_webview2` 恒报 killed 0，12×600ms 盲重试全败后 panic）。现启动时 `current_integrity_level()` 检测令牌 IL（复用 `Win32_Security` 既有依赖、非 Windows 存根 0），日志记录 IL 供诊断
  - **Low-IL 专用 WebView2 数据目录（决定性实验定位的真根因修复）**：MIC No-Write-Up 下 Low 进程**写不进任何 Medium 标签目录**（`%TEMP%` 根、`%LOCALAPPDATA%`、共享 temp EBWebView 均为 Medium 创建），且残留的 Medium 标签旧文件/锁 Low 进程**连删除都做不了**——授 SACL（`icacls /setintegritylevel L/OI/CI`）对已存在的 Medium 文件无效（实测证伪 SACL 路线）。现 `resolve_webview_data_dir` 检测到低完整性时**绕开全部共享候选**，落到 exe 同级的 `puredesk-low/` 专用目录（源码树本身 Low 标签、本进程创建的一切自动 Low 可写），重启复用同一目录（缓存稳定）；Medium-IL（正常安装 / `dev:copy` 副本）不走此分支零改动。决定性实验：Low-IL 原地连启两次（含重启复用缓存）+ Medium-IL 回归均通过
  - **修复 `probe_writable` 历史潜伏 bug**：探测可写时 `OpenOptions` 漏 `.write(true)`，Windows 上「建文件」无写权限位恒失败 → 所有候选目录被误判不可写、静默全落到 temp 兜底（此前 `PUREDESK_DATA_DIR` 传参「不生效」的真相）。现补上写权限位
  - **僵尸清理后 1.5s 锁释放等待**：刚杀僵尸/刚崩溃退出时 WebView2 句柄释放有延迟，立即建窗仍可能撞 0x800700AA，补一行等待日志（仅 Windows）
  - **dev 热启动副本工作流**：新增 `scripts/dev.bat`（`npm run dev:copy`）——编译 debug + 复制到 `E:\PureDesk-Test`（Medium 完整性）启动，vite 前端热重载不变；普通 Windows 环境与 macOS 仍直接 `npm run tauri dev`
- 新增单测：`test_il_category` 完整性级别阈值分类（Low=0x1000 / Medium=0x2000 / High=0x3000 / System=0x4000）与「非 0 且 < 0x2000」判定式
- **Low-IL 设置保存修复**：配置路径不再只靠 `create_dir_all` 判定，而会实测配置文件/目录的写权限；Low-IL 或 AppData 写失败时自动使用 exe 同级 `puredesk-config.json`，首次降级迁移已有配置避免重置。保存/读取错误带路径记录，启动迁移与几何落盘错误也不再静默丢弃
- **任务栏图标更新修复**：`build.rs` 将 `icon.ico` 等资源加入 Cargo 重建依赖，`npm run icon` 更换图标后自动重编译 `puredesk.exe`；已验证 exe 内嵌 32×32 图标与新资源逐像素一致
- **主面板不进任务栏（skip_taskbar）**：主面板窗口补上 `.skip_taskbar(true)`（月台窗口原本就有），关闭/隐藏后彻底靠时钟旁的系统托盘呼出（左键「显示主面板」/ Ctrl+Alt+D）与退出（右键「退出 PureDesk」），消除「窗口关不掉、进程只能靠任务栏 X 结束」的死局；已用 `ITaskbarList::WindowToTab` 只读探测验证两窗 `pTab=NULL`（无任务栏按钮）
- **Low-IL 托盘图标不可见（观测 + 处置）**：Low-IL 原地运行（`E:\codespace` 树，IL=0x1000）时 `setup: tray ok` 照常打出但 Explorer 不渲染托盘图标（`Shell_NotifyIcon` 被低完整性限制），主面板又已 skip_taskbar → 一度出现「既无任务栏按钮、也无托盘图标」的退出死局。Medium-IL 副本（`npm run dev:copy`，`E:\PureDesk-Test`，IL=0x2000）托盘图标正常。dev 工作流以 `dev:copy` 为准，Low-IL 原地仅作快速编译验证

### 计划（下一轮）
- **MCP 能力分析**：评估 PureDesk 作为 MCP 服务端（把「扫描/整理/收纳/还原/月台控制」暴露为 MCP tools 供 Claude/Cursor 等调用）的可行性——现有 `tauri::command` 命令面与 MCP 工具集高度同构，缺的只是一层 stdio JSON-RPC 适配；结论与方案见本轮交付说明

### 修复
- **应用「无响应 / 经常卡死」根因**：拖入文件时 OLE `Drop` 回调运行在**主线程**（Win32 消息泵线程），此前在回调里**同步**完成文件搬移（`move_into_box`，跨盘复制大目录可达分钟级）→ 主线程被堵死 → 系统判定「无响应」，任务栏的关闭/结束请求也进不来。现改为：回调只取文件列表（毫秒级），真正的搬移交到后台线程执行（`droptarget.rs`），UI 全程保持可响应。
- **任务栏无法关闭 / 结束进程**：与上条同根因——主线程被搬移堵死时，点任务栏 X / 「结束进程」全部无响应。修复主线程阻塞后，随时可从任务栏正常关闭或结束；托盘「退出 PureDesk」路径不受影响。
- **月台（收纳岛）样式重做**：改为**月光色**主题（月白玻璃渐变 + 微光内晕）与**灵动月台形象**——月牙徽记（微光呼吸）+ 整枚月台轻微起落悬浮 + hover 上浮辉光；展开面板同步改月光玻璃卡。纯 CSS/图标改动，交互逻辑不变。

### 计划新增
- **检查更新 / 全量下载更新**：集成 `tauri-plugin-updater`（签名校验 + `latest.json` 托管），启动静默检查（24h 间隔）+ 设置页「检查更新」按钮；发布流水线自动产出 updater 签名产物
- 整理前预览确认（dry-run：先看将怎么分，确认后才执行）
- 整理报告面板（逐条 from → to 与失败原因，不再只有 toast 一行）
- 自动整理稳定态保护期（60 秒无写入才搬移，替代固定 8 秒）

## [0.4.0] —— 2026-12-12

### 新增
- **🍎 macOS 支持**：收纳盒置底（桌面层）、一键/自动整理、撤销/还原、月台胶囊全平台可用；平台差异 `#[cfg]` 门控（`windows-sys` 全部隔离在 Windows 目标下，`droptarget` 整模块 Windows 专属）。CI `build.yml` 新增 `build-macos` 任务（test + release + 未签名 app/dmg + 产物上传）；`tauri.conf.json` 图标列表补入 `icon.icns`
- **默认收纳目录改名** `桌面\纯净桌面\收纳月台`（原 `桌面\桌面整理\收纳盒`）：老用户升级一次性迁移（rename 优先、同名冲突降级合并、幂等），迁移完成打 `migratedStorageRename` 标记
- **僵尸 WebView2 启动自愈**：`kill_stale_webview2` 按命令行含 `puredesk` 识别孤儿 `msedgewebview2`，根治 0x800700AA「资源在使用中」导致的 12 次重试全败
- **代理环境变量健壮性审计**（「死代理」事故复盘）：`proxy.rs` 启动自检读入 `HTTP(S)_PROXY` 系变量，清洗首尾空白、协议限 http/https（其他协议记诊断不 panic）、2s TCP 可达性探测；不可达时记录降级诊断（不瘫痪，纯本地收纳不受影响）；主面板新增死代理诊断横幅 + 修复指引；**所有子进程统一 `strip_proxy_env`**（陈旧死代理不向外传播）

### 变更
- 运行自检增强：`get_runtime_info` 新增 `webviewDirPrimary`（数据目录是否已降级）与 `proxyAudit` 字段
- 版本号 0.3.1 → 0.4.0（新增 macOS 平台 + 月台增强 + 代理审计，语义化版本 minor 升位）
- 单元测试增至 36 项（新增迁移 ×2、代理审计 ×6 等）

## [0.3.1] —— 2026-11-29

### 变更
- 创意池 `docs/IDEAS.md` 新增 3 条：单文件稍后整理、CLI 无头接口（脚本化整理）、轻量标签系统
- 无代码改动（纯文档发版，引擎与 UI 与 0.3.0 完全一致）

## [0.3.0] —— 2026-11-22

### 新增
- **🚉 月台**：屏幕顶部常驻置顶的状态胶囊——平时收起只显示「已收纳/待整理」计数徽章，悬停展开分类明细、待整理预览与快捷操作（一键整理 / 撤销 / 全部还原 / 打开收纳夹），整理动作到达时播放活动动画；顶部居中锚定、贴边自动重排；设置页可开关，托盘菜单可显示/隐藏；锚定逻辑含单元测试
- **创意池 docs/IDEAS.md**：每日维护流程持续沉淀产品创意（每条含用户价值 / 可行性评估 / 优先级），本轮收录 12 条（Explorer 右键送入、图标位置快照复原、配置导出导入、重复文件感知、整理风格预设、i18n 英文化等）；经用户裁定移除「定时/阈值触发自动整理」

### 变更
- 版本号 0.2.2 → 0.3.0（含新功能，语义化版本 minor 升位）

## [0.2.2] —— 2026-11-17

### 修复
- **严重缺陷：无限递归目录**。此前把目录搬进它自身子树的移动请求在 rename 失败后会走「复制+删除」兜底，而复制无环检测 → 源目录被不断复制进自身（实测曾产生 306 层嵌套空目录，资源管理器无法删除也无法看到底部）。现在：
  - `move_path` 移动前硬性拒绝「目标位于源内部」（canonicalize + 字符串双重判定）
  - `copy_dir_recursive` 增加 128 层深度保险丝 + 子树内自环拒绝
- **警告横幅常显**：CSS `.warn-banner{display:flex}` 压制了 HTML `hidden` 属性，导致低完整性/OneDrive 横幅在一切正常时也显示。新增全局 `[hidden]{display:none!important}`
- **公共桌面噪音**：机器级快捷方式（`C:\Users\Public\Desktop`）在「整理公共桌面」关闭时不可能被整理，却一直占据「待整理」列表。现在仅在开启时参与展示

### 新增
- **撤销上次整理**（⏪）：所有收纳移动按批次写入移动日志（配置目录 `moves.jsonl`，保留最近 50 批），一键反向搬回最近一批；原位被占用时自动改名放回，绝不覆盖
- **全部还原**（↩️）：主面板按钮 + 托盘菜单「一键还原桌面」，把所有启用盒子里的内容放回桌面根目录
- **启动自愈**：自动检测并清理分类文件夹里与存储根同名的嵌套目录——空骨架直接删除；含真实文件的副本搬到桌面交还用户，绝不误删数据；规模异常时保守跳过并留日志
- **OneDrive 桌面重定向检测**：桌面被网盘接管（KFM）时主面板显示风险横幅与恢复指引（整理类软件最大翻车源，行业首创处理）
- **junction / 软链接隔离**：reparse point 一律不参与扫描、整理与复制，杜绝成环路径进入收纳流
- **发布工程**：GitHub Actions `release.yml`——推送 `v*` 标签自动构建 NSIS 安装包 + 便携版 zip + SHA256SUMS 并创建 Release；`docs/release-plan.md` 发布总纲（签名策略 / 官网 / winget 路线）

### 变更
- README 全面翻新：真机截图 4 张（主面板 / 设置页 / 桌面整理前后对比）、安装三方式、七步上手教程、FAQ 增补（反悔通道 / OneDrive / 卸载不删数据 / 防自环说明）
- `.gitignore` 补充运行时本地文件（`webview-data/`、`*.local.json`、`moves.jsonl`）
- LICENSE 版权行更新为 `CDThings and PureDesk contributors`

### 测试
- 单元测试增至 19 项，全覆盖：自环拒绝（回归测试）、嵌套骨架自愈、一键还原、撤销批次、junction 跳过等新场景

## [0.2.1] —— 2026-11-16

### 修复
- 低完整性令牌（SmartScreen「仍要运行」）下启动崩溃——WebView 数据目录与日志改为「可写才用」逐级降级
- 收纳移动失败时复制+删除兜底路径可能误覆盖同名目标（加存在性校验，宁报错不覆盖）
- 内置预设分类（含默认「收纳盒」）此前可被误删，现在不可删、可停用/隐藏；用户自定义盒仍可删（文件自动还原）

### 新增
- 盒子内多选（Ctrl/Shift）+ 批量删除 / 移入其他盒 / 还原
- 盒子窗口创建失败不再是启动级故障，主面板可一键「重建盒子窗口」

### 变更
- 发布前安全清理（本地签名私钥不入库）、脚本安全化（计划任务与全局 SmartScreen 修改均改为显式 opt-in）

## [0.2.0] —— 2026-11-16

- 首个公开整理版本：一键整理、桌面收纳盒（无边框透明置底窗）、自动整理（监听 + 8 秒保护期）、还原、排除规则、自定义盒子、托盘 + 全局快捷键、单盒模型迁移
