# PureDesk · 桌面收纳

<p align="center">
  <a href="https://github.com/CDThings/puredesk/releases/latest"><img src="https://img.shields.io/github/v/release/CDThings/puredesk?include_prereleases&label=%E6%9C%80%E6%96%B0%E7%89%88&color=608478" alt="Release"></a>
  <a href="https://github.com/CDThings/puredesk/actions/workflows/build.yml"><img src="https://img.shields.io/github/actions/workflow/status/CDThings/puredesk/build.yml?branch=main&label=CI" alt="CI"></a>
  <a href="https://github.com/CDThings/puredesk/releases"><img src="https://img.shields.io/github/downloads/CDThings/puredesk/total?label=%E4%B8%8B%E8%BD%BD&color=F26B50" alt="Downloads"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20%C2%B7%20macOS-0078d4" alt="Platform">
  <a href="LICENSE"><img src="https://img.shields.io/github/license/CDThings/puredesk" alt="License"></a>
</p>

<p align="center">
  <a href="README.md">简体中文</a> ·
  <a href="#english">English</a>
</p>

<p align="center">
  <img src="docs/screenshot-main.png" width="820" alt="PureDesk 主面板" />
</p>

<p align="center">
  <b>轻量、本地、不打扰的桌面收纳工具</b><br>
  Windows 10/11 · macOS · Tauri 2 (Rust) + 原生 TypeScript · 无广告 · 无账号 · 零联网 · 单进程 ~10MB 内存
</p>

---

把桌面上的东西收进屏幕顶部的「月台」。月台平时是一枚小胶囊，只显示已收纳/待整理计数；鼠标靠近展开三页面板：**收纳架**（已收纳文件卡片，右键管理）、**待整理**（一键归位）、**盒子分类**。文件真实落进 `桌面\纯净桌面\<分类>`，关掉软件文件照旧在，资源管理器随时能用。

手滑了有「撤销上次整理」；想全搬回来有「全部还原」。

程序本身不出任务栏按钮，也不占桌面——主面板靠托盘或快捷键唤出，月台常驻屏幕顶部。退程序只有一个入口：**托盘右键 → 退出 PureDesk**。

**目录**：[功能](#-功能) · [界面速览](#-界面速览) · [安装](#-安装) · [使用](#-使用) · [常见问题](#-常见问题) · [技术栈](#-技术栈) · [开发指南](#-开发) · [脚本说明](#-脚本说明) · [更新记录](#-更新记录) · [English](#english)

## ✨ 功能

| | |
| --- | --- |
| 🚉 **月台** | 屏幕顶部常驻胶囊：收起只显示计数徽章，展开三页面板。文件**直接拖到月台上即收纳**（按扩展名归位，未命中进收纳月台兜底）；整理动作到达时胶囊播放活动动画；全屏应用在前台时自动让位 |
| 🗂 **收纳架** | 月台第一页：选中分类的文件卡片（5 卡/行、滚轮翻页、双击打开），右键「打开 / 在资源管理器中显示 / 复制完整路径」+ 移入其他分类 / 还原到桌面 / 删除（进回收站）。图标从文件真实 Shell 图标提取 |
| ⚡ **一键整理** | 按扩展名规则把桌面文件归入对应分类；收纳文件夹可自动隐藏（设置开关，退出时恢复可见）；失败逐条报告真实原因 |
| 🖱 **月台行为开关** | 设置页可配：鼠标穿透（点穿到下层）、截屏/录屏隐藏（截屏里不出现月台）、多屏跟随（光标去另一屏月台平移过去）、点击展开（不悬停自动弹）、边缘停靠（贴边只留 8px 残影，移到边缘热区滑出）、穿透时自动降透明度 |
| ↩️ **还原到桌面** | 收纳架/盒内文件右键还原；主面板「全部还原」一键把所有分类内容放回桌面根目录；还原自动挂 8 秒保护，避免被自动整理马上搬回去 |
| ⏪ **撤销上次整理** | 每次收纳/拖入按批次写移动日志（`moves.jsonl`，保留最近 50 批），一键反向搬回原位；原位被占用自动改名放回，绝不覆盖 |
| 📏 **危险操作两阶段确认** | 月台「还原」、收纳架「删除」都要 3 秒内二次点击才生效（按钮变红脉冲提示「再点确认」），防手滑 |
| 🩹 **启动自愈** | 启动自动清僵尸 WebView2 进程、清理「目录被搬进自身子树」的历史嵌套骨架；移动前硬性拒绝自环目标；junction/软链接不参与扫描整理；低完整性（Low-IL）环境下数据目录/配置目录自动降级到 exe 同级并迁移旧配置，启动日志写明诊断 |
| 🛡 **环境自检** | 低完整性令牌、桌面被 OneDrive/网盘接管、环境里残留「死代理」变量，启动即横幅提示并给修复指引 |
| 🤖 **自动整理**（可选） | 监听桌面目录，新文件落地自动归位；8 秒保护期，正在写入的文件不搬 |
| ➕ **自定义分类** | 任意新建/命名/配色/停用/删除分类（工作、开发、娱乐…）；勾选扩展名参与自动归类，留空则纯手动拖入；重命名文件夹后文件自动跟随 |
| 🔍 **快速搜索** | 主面板搜桌面 + 所有已收纳内容 |
| ⌨ **全局快捷键** | `Ctrl+Alt+G` 一键整理 · `Ctrl+Alt+D` 显隐主面板 · `Ctrl+Alt+O` 展开/收起月台 · `Ctrl+Alt+P` 翻转月台穿透 |
| 📌 **托盘常驻** | 主面板与月台均不出任务栏，关闭 = 隐藏到托盘；退出只走托盘右键「退出 PureDesk」 |
| 🔒 **纯本地** | 零联网、零遥测；配置就是一个 JSON，收纳物就是普通文件夹 |

## 🖼 界面速览

**主面板**（`Ctrl+Alt+D` 或点托盘唤出）：待整理/已收纳统计、一键整理、撤销、全部还原，下方是分类盒子卡片。

**设置页**：扩展名规则、排除通配、收纳位置、自动整理、开机自启、关闭行为，以及月台外观（位置/主副色/透明度）与行为开关（穿透/隐屏/多屏跟随/点击展开/边缘停靠）。

| 主面板 | 设置页 |
| --- | --- |
| ![主面板](docs/screenshot-main.png) | ![设置页](docs/screenshot-settings.png) |

**整理前后**：文件物理归入 `桌面\纯净桌面`，桌面本身只留图标入口，收纳文件夹可隐藏。

| 整理前 | 整理后 |
| --- | --- |
| ![整理前](docs/screenshot-desktop.jpg) | ![整理后](docs/screenshot-organized.jpg) |

## 📦 安装

### 方式一：下载安装包（推荐）

1. 打开 [GitHub Releases](../../releases/latest)；
2. **Windows**：`PureDesk_vX.Y.Z_x64-setup.exe`（安装版）或 `PureDesk_vX.Y.Z_x64_portable.zip`（便携版，解压双击即用）；
   **macOS**：`PureDesk_X.Y.Z_aarch64.dmg` / `PureDesk_X.Y.Z_x86_64.dmg`，拖进「应用程序」（未签名，首次打开在「系统设置 → 隐私与安全性」点「仍要打开」）；
3. Windows SmartScreen 提示「已保护你的电脑」属正常（应用未做付费代码签名）：点**更多信息 → 仍要运行**。发布页附 `SHA256SUMS.txt` 可核对哈希。

### 方式二：包管理器（规划中）

- `winget install PureDesk`（manifest 提交进行中）
- Scoop bucket（规划中）

### 方式三：从源码构建

```bash
git clone https://github.com/CDThings/puredesk.git puredesk
cd puredesk
npm install
# Windows：
npm run tauri build          # 产物: src-tauri/target/release/puredesk.exe (+ NSIS 安装包)
# macOS：
npm run tauri build -- --target app   # 产物: src-tauri/target/release/bundle/macos/PureDesk.app（DMG 加 --target dmg）
```

> Windows 10 1809+/11 需要 Node 18+ 与 Rust stable（MSVC）；没装 WebView2 Runtime 的机器会提示用微软在线引导程序安装（`webviewInstallMode: downloadBootstrapper`）。
> macOS（Intel / Apple Silicon）需要 Node 18+、Rust stable、Xcode Command Line Tools；系统自带 WebKit，无需额外运行时。

**在 Windows 上构建的贡献者**：低完整性令牌环境（某些沙箱/IDE 终端）里构建出的 exe 会被打 `Low Mandatory Level` 标签，启动后写不了桌面。管理员或普通 PowerShell 执行 `icacls <exe 所在目录>\puredesk.exe /setintegritylevel M` 修复（`scripts/install.ps1` 已内置）。

## 🚀 使用

### 第一次启动

1. 主面板直接弹出（或按 `Ctrl+Alt+D`）。屏幕顶部出现月台胶囊——这是软件的常驻部分。
2. 桌面右侧默认有一个「收纳月台」分类（兜底箱：没匹配上任何规则的文件进这里）。预设分类默认停用，在「设置 → 盒子与分类」里随时启用。
3. 把桌面图标**拖到月台上**（或直接拖进收纳架卡片区），文件立即归位；或者点主面板 ⚡「一键整理」，整桌面一次归位。

### 月台三页

- **收纳架**：点顶部分类标签切换，5 卡一行滚轮翻页。卡片双击打开文件；右键「打开 / 资源管理器中显示 / 复制完整路径」，还有「移入其他分类 / 还原到桌面 / 删除（回收站）」。
- **待整理**：当前桌面还没归位的东西，配「整理 / 撤销 / 还原 / 打开收纳夹」四个快捷按钮。
- **盒子分类**：各分类的收纳数量与开关。

月台支持图钉保持展开（连续拖放用）、拖动改位置（重启沿用）、悬停自动展开（或设置里改点击展开）。

### 管理已收纳文件

- 收纳架卡片右键：打开、显示位置、改名（资源管理器里改）、移入其他分类、还原到桌面、删除进回收站。
- 主面板「⏪ 撤销上次整理」反悔最近一批；「↩️ 全部还原」清空所有分类回到桌面。

### 建自己的分类

「设置 → 新建」起个名字（工作、开发…），可勾选扩展名预设。勾了的分类自动收纳桌面同类文件；不勾就是纯手动箱，只靠拖入。文件夹名改了，里面的文件自动跟着迁移。

### 行为开关（设置页「月台行为」区）

| 开关 | 作用 |
| --- | --- |
| 鼠标穿透 | 月台看得见但点穿到下层窗口；开启时月台自动降到幽灵透明度（可单独调 0.1–1.0）。开启后月台点不到，用 `Ctrl+Alt+P` 切回 |
| 截屏/录屏隐藏 | 月台不出现在系统截屏/录屏里（旧系统缺该 API 时自动降级，不影响使用） |
| 多屏跟随 | 光标在另一屏停留 ~0.45s，月台平移过去 |
| 点击展开 | 关掉悬停自动弹，点月台才展开、再点收起 |
| 边缘停靠 | 月台贴左/右/上/下边只留 8px 残影，鼠标移到边缘 12px 热区滑出，离开 1.2s 滑回 |

外观区：胶囊位置（左上角坐标，留 0,0 = 顶部居中）、主色/副色（实时预览）、整体透明度。

### 自动整理与开机自启

设置里勾「自动整理」：桌面新文件静默 0.9s 去抖后自动归位，8 秒保护期内的不搬。勾「开机自启」按你选的启动方式生效。

### 退程序

主面板的 × 是**隐藏**（设置里可改「结束进程」）。平时退程序：任务栏时钟旁托盘 → 右键 →「退出 PureDesk」。这是唯一的退出入口——程序本身没有任务栏按钮。

## ❓ 常见问题

**Q: 任务栏里怎么找不到 PureDesk？关不掉？**
故意的。主面板和月台都不出任务栏（`skip_taskbar`），关窗 = 隐藏到托盘。退程序走**托盘右键 → 退出 PureDesk**。若托盘图标也看不到（见下条），临时用任务管理器结束 `puredesk.exe`。

**Q: 托盘里看不到 PureDesk 图标？**
两种情况：
1. 图标在时钟左侧的 `^` 折叠区里——点开找一下，拖出来或任务栏设置里勾「始终显示」；
2. **低完整性环境原地运行**（比如从某些 IDE/沙箱直接跑源码树里的 exe）：Explorer 在这种 Low-IL 进程下可能不渲染托盘图标（WebView2 数据目录已自动降级到 exe 同级可正常启动，但托盘链路不受控）。解决办法：从安装目录/`E:\PureDesk-Test` 这类 Medium 完整性位置运行，或正常双击安装包启动。

**Q: 启动报 `0x800700AA 请求的资源在使用中`？**
历史故障，已修。旧版本在低完整性环境下 WebView2 初始化全败（No-Write-Up 策略下 Low 进程写不进任何 Medium 标签目录）。现在启动自动检测完整性级别：Low-IL 时数据目录落到 exe 同级 `puredesk-low/`（本进程创建的目录自动可写），重启复用同一目录。仍复发的场景（极少）：先杀残留的 `msedgewebview2` 进程（程序启动时也会自动清），或修复 WebView2 Runtime（`winget install Microsoft.EdgeWebView` 重装）。

**Q: 保存设置/主面板提示失败？**
旧版在低完整性环境下 `create_dir_all` 能成功但实际写不进（No-Write-Up），静默全落到 temp 兜底导致配置「不生效」。现在保存前实测写权限：AppData 写不进就自动降级到 exe 同级 `puredesk-config.json`，首次降级时迁移已有配置，日志写明路径。再失败看 exe 同目录 `puredesk.log` 里的具体行。

**Q: 双击 exe 弹「Windows 已保护你的电脑」？**
未签名应用的正常提示，点「更多信息 → 仍要运行」。想彻底消：管理员 PowerShell `Set-ItemProperty "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer" -Name SmartScreenEnabled -Value "Off"`，或用受信任证书签名。

**Q: 桌面被 OneDrive 接管了怎么办？**
OneDrive「桌面备份」接管桌面路径后，整理与网盘同步会互相搬文件。OneDrive 设置 → 同步和备份 → 停止「桌面」备份，恢复本机路径；或把收纳位置改到非桌面路径，并谨慎开自动整理。

**Q: 会把文件弄丢吗？**
不会。收纳 = 移动到普通文件夹（重名自动加「(2)」；被占用自动重试，仍失败逐条报告，绝不删除）。还原校验路径必须在收纳区内。删分类会先把里面文件全部还原回桌面再删。防自环硬保护：拒绝把目录搬进它自己的子树（历史上某些整理工具因此产生过 300 多层删不掉的嵌套目录，这个引擎层直接堵死）。junction/软链接不参与整理，复制内置 128 层深度保险丝。

**Q: 主面板提示「检测到死代理环境变量」？**
PureDesk 零联网，自身不受影响。提示只是发现进程环境里残留 `HTTP(S)_PROXY` 且端口没人听——常是从旧 explorer 继承的陈旧值。按横幅里的步骤：改端口/删变量，或重启 explorer。程序的所有子进程都不继承代理变量，不会外传。

**Q: 杀毒软件报毒？**
未签名应用常见误报，加白名单。Release 页 SHA-256 可核对。

**Q: macOS 能用吗？**
可以（v0.4.0 起）。功能与 Windows 一致；月台 OLE 系统级拖放是 Windows 专属（macOS 用盒内右键/拖拽），桌面隐藏走 `chflags`。未签名，首次运行需放行。

## 🛠 技术栈

- **Rust + Tauri 2**：多窗口（主面板 + 月台胶囊）、托盘、全局快捷键、文件监听（notify）、Shell 图标提取、自建 OLE `IDropTarget`（月台拖放）；Windows/macOS 双平台，平台差异 `#[cfg]` 门控
- **原生 TypeScript**：无框架，主面板与月台共用一个 bundle（js ≈ 16KB gzip / css ≈ 4KB gzip）
- 配置：单个 JSON（Windows `%APPDATA%\com.puredesk.app\config.json`，macOS `~/Library/Application Support/com.puredesk.app/config.json`；`PUREDESK_CONFIG` 可重定向；低完整性环境自动降级 exe 同级）

```
src-tauri/src/
├── lib.rs        应用装配：托盘 / 窗口事件 / 关闭行为 / 完整性级别诊断 / 数据目录选择
├── config.rs     配置模型 + 默认分类（写权限探针 + 低完整性 exe 同级降级 + 迁移）
├── scan.rs       桌面扫描、分类匹配、通配排除
├── organize.rs   整理引擎（冲突改名、保护期、互斥、分类归位 + inbox 兜底、单分类迁移）
├── deckwin.rs    月台窗口：置顶胶囊 / 全屏避让 / 拖动记忆 / 行为开关（穿透/隐屏/跟随/点击展开/边缘停靠）
├── deckdrop.rs   月台 OLE IDropTarget（递归遍历 WebView 子窗注册，拖入即收纳）
├── proxy.rs      代理环境变量审计（死代理诊断，子进程统一不继承）
├── watcher.rs    桌面监听 + 去抖自动整理
├── icons.rs      Shell 图标 → PNG（带缓存；图标提取含 SelectObject 回归测试）
├── commands.rs   全部 tauri 命令面
├── state.rs      全局状态：配置读写锁、移动互斥、几何落盘
├── winutil.rs    完整性级别 / HWND 钉底 / 隐藏属性 / 僵尸 WebView2 清理 / show_fatal
└── logging.rs    文件日志 + panic 钩子（写不了 exe 目录时降级 TEMP/用户目录）
```

## 🗺 Roadmap

- [ ] 整理前预览确认（dry-run：先看怎么分，确认再执行）
- [ ] 整理报告面板（逐条 from → to 与失败原因，不只 toast）
- [ ] 自动整理稳定态保护期（60 秒无写入才搬，替代固定 8 秒）
- [ ] 自动更新（tauri-plugin-updater，签名 + latest.json）
- [ ] 双击桌面空白处显隐图标（可关、防误触）
- [ ] 多显示器拓扑变化时月台/分类位置恢复
- [ ] 映射文件夹分类（分类直接映射现有文件夹，免搬移）
- [ ] Everything `es.exe` 集成搜索
- [ ] MCP 服务端（把扫描/整理/收纳/还原/月台控制暴露成 MCP tools，给 Claude/Cursor 等调用；引擎已与 UI 解耦、命令面与工具集近 1:1，缺的只是一层 stdio JSON-RPC 适配，详见创意池第 29 条）
- [x] 盒子窗口并入月台（v0.5.39 月台化）
- [x] 月台交互层：点击展开 / 边缘停靠 / 穿透低透明 / 两阶段危险确认 / 拖入去重反馈 / 收纳架图标修复
- [x] 启动 0x800700AA 根治（低完整性数据目录 + 配置降级 + 快速诊断）
- [x] 主面板/月台全出任务栏，托盘为唯一呼出与退出入口

> 发布工程（安装包 CI、签名策略、官网下载页、winget 上架）见 [docs/release-plan.md](docs/release-plan.md)；产品创意池（含每日维护沉淀的规则）见 [docs/IDEAS.md](docs/IDEAS.md)。

## 🛠 开发

### 环境准备

| 依赖 | 用途 |
| --- | --- |
| Node 18+ | 前端（vite + TypeScript） |
| Rust stable (MSVC) | 后端（Tauri 2） |
| WebView2 Runtime | Win10 1809+/Win11 自带，否则装 [WebView2](https://developer.microsoft.com/microsoft-edge/webview2) |
| Visual Studio Build Tools | Rust MSVC 编译，勾选「使用 C++ 的桌面开发」 |

### 常用命令

```bash
npm install                 # 前端依赖
npm run tauri dev           # 开发模式：vite 热重载 + cargo 增量编译（macOS / 普通 Windows 直接这样）
npm run dev:copy            # 源码树带 Low 完整性标签时的热启动副本：编译 + 复制到 E:\PureDesk-Test（Medium）启动
npm run icon                # 重新生成全平台图标（build.rs 已把图标加入 Cargo 重建依赖，生成后自动重编 exe）
npm run tauri build         # 发布构建
cd src-tauri && cargo test  # Rust 单元测试（47 条）
npm run build               # 前端类型检查 + 产物构建
```

### 开发环境的两个坑（务必知道）

1. **低完整性（Low-IL）源码树**：本机 `E:\codespace` 整树被打过 Low Mandatory Label，树内直接跑的 dev 进程是 Low-IL。现在数据目录已自动降级到 exe 同级 `puredesk-low/`，能正常启动；但 **Explorer 在 Low-IL 进程下可能不渲染托盘图标**——验证托盘/退出路径一律走 `npm run dev:copy` 的 Medium-IL 副本（`E:\PureDesk-Test`，日志 `integrity level 0x2000`）。
2. **跑 `cargo test` 的 TMP/TEMP**：Low-IL 终端下 `tempfile` 落到系统 TEMP 会被拒。指到可写目录再跑：
   ```bash
   cmd /c "set TMP=E:\codespace\other\_pd_rescue\tmp & set TEMP=E:\codespace\other\_pd_rescue\tmp & cargo test"
   ```

### 新增一个后端命令

1. `src-tauri/src/commands.rs` 写 `#[tauri::command] pub fn my_cmd(app: AppHandle, ...) -> Result<...>`；
2. `lib.rs` 的 `tauri::generate_handler![...]` 注册；
3. `src/api.ts` 加 `myCmd: (...) => invoke("my_cmd", {...})`（入参 camelCase，Rust 侧自动映射 snake_case）；
4. 需要新权限改 `src-tauri/capabilities/default.json`；
5. `cargo test` + `npm run build` 全绿再合。

## 📜 脚本说明

| 脚本 | 用途 | 权限 |
| --- | --- | --- |
| `scripts/install.ps1` | 装 release exe 到 `%LOCALAPPDATA%\Programs\PureDesk`、修完整性标签、建桌面快捷方式；`-ScheduledTask` 才注册计划任务（默认不注册） | 普通用户 |
| `scripts/fix-smartscreen.ps1` | 定位本机 exe：清网络标记、修 Low 标签、打印各候选位置日志；`-QuietAllSmartScreen` 才动全局 SmartScreen（默认不动） | 普通用户 / 可选管理员 |
| `scripts/gen-icon.mjs` | `npm run icon` 的图标生成器：1024 主图 → 全平台尺寸（iOS 按文件名 `@scalex` 还原像素） | 无 |
| `scripts/dev.bat` | `npm run dev:copy` 的热启动副本工作流（Low-IL 源码树专用） | 开发 |
| `scripts/drag-experiment.ps1` | 模拟鼠标拖桌面图标进月台，验证 OLE 拖放链路（调试用） | 开发 |

## 📌 更新记录

> 完整日志见 [CHANGELOG.md](CHANGELOG.md)；安装包与校验和见 [Releases](https://github.com/CDThings/puredesk/releases)。

**v0.5.39**（2026-12-31，当前）

- 月台化收尾与两轮交互增强（吸纳交互层，2026-12-31）：
  - 点击展开模式、边缘停靠（none/left/right/top/bottom，贴边 8px 残影 + 12px 热区滑出）、穿透时自动低透明度（缺省 0.4）——全部设置页可配、月台面板底部快切，`config-changed` 事件即时生效免重启
  - 全局快捷键 `Ctrl+Alt+O`（展开/收起月台）、`Ctrl+Alt+P`（翻转穿透）
  - 危险操作两阶段确认（月台「还原」/收纳架「删除」3 秒内二次点击才生效）
  - 拖入去重反馈（toast 显示「已收纳 N 项 · 跳过 M」）、右键打开失效路径提示「文件已移动或删除」
  - 收纳架无图标 bug 修复（图标提取 `GetDIBits` 前漏 `SelectObject`，加回归测试锁死）
- 启动「经典故障」0x800700AA 根治：
  - 根因定位：低完整性（Low-IL）进程在 No-Write-Up 策略下写不进任何 Medium 标签目录（含 `%TEMP%` 根与 `%LOCALAPPDATA%`），WebView2 数据目录 12 次重试全败；授 SACL 路线实测证伪（对已存在的 Medium 文件无效）
  - 修复：Low-IL 时数据目录落 exe 同级 `puredesk-low/`（本进程创建、自动可写、重启复用）；修 `probe_writable` 漏 `.write(true)` 的潜伏 bug（此前所有候选目录被误判不可写、`PUREDESK_DATA_DIR` 传参不生效的真相）
  - 启动完整性级别日志（`integrity level 0x1000 (low)` 等）+ 僵尸清理后 1.5s 锁释放等待
  - 配置保存同根因修复：写权限实测探针，Low-IL/AppData 写失败降级 exe 同级 `puredesk-config.json` 并迁移已有配置；保存/落盘错误带路径记录，不再静默丢弃
- 主面板/月台全出任务栏（`skip_taskbar`），托盘为唯一呼出与退出入口；退出路径 = 托盘右键「退出 PureDesk」
- 品牌视觉重做：深石板/米白/鼠尾草绿/珊瑚调色板，`npm run icon` 重生成全平台图标；`build.rs` 把图标加入 Cargo 重建依赖，换图标后自动重编 exe 更新任务栏图标（已验证 exe 内嵌 32×32 逐像素一致）
- 单测 47 条全绿；Low-IL 原地连启（含缓存复用）与 Medium-IL 副本回归均通过

**v0.4.0**（2026-12-12）

- macOS 支持（置底/整理/撤销/月台全平台，CI 出 DMG；平台差异 `#[cfg]` 门控）
- 默认收纳目录改名 `桌面\纯净桌面\收纳月台`，老用户自动迁移
- 僵尸 WebView2 启动自愈 + 数据目录降级自检
- 代理环境变量健壮性审计（死代理诊断横幅，子进程统一不继承代理变量）

**v0.3.1** — 创意池 3 条；纯文档发版。**v0.3.0** — 月台首次登场（顶部胶囊，设置页可开关）+ 创意池流程。**v0.2.2** — 修复无限递归目录缺陷（306 层嵌套事故）；撤销上次整理 / 全部还原 / 启动自愈 / junction 隔离 / OneDrive 重定向检测。**v0.2.1** — 低完整性启动崩溃修复、防覆盖、预设分类不可误删、盒内多选批量操作。

## 🙏 致谢

设计与交互参考了同类开源项目的公开实践：[DeskBox](https://github.com/Tianyu199509/DeskBox)、[desktop-organizer 主题下的各项目](https://github.com/topics/desktop-organizer)。

## 📄 License

[MIT](LICENSE)

---

<a name="english"></a>

# PureDesk (EN)

A lightweight, local-first desktop organizer for Windows and macOS. Files are physically moved into plain folders under `Desktop\纯净桌面\<category>`; the app itself is a small always-on-top "deck" capsule on top of the screen — drag files onto it to file them away, hover to expand a three-page panel (shelved files / pending items / category list). No cloud, no account, no network calls.

**Highlights**: tray-resident (no taskbar button), drag-to-organize, undo/restore-all with move journal, auto-organize with 8s write-protection, category management, global hotkeys (`Ctrl+Alt+G/D/O/P`), zero telemetry.

Exit is one thing: tray right-click → 退出 PureDesk (the menu item is hardcoded Chinese: "Quit PureDesk" in plain terms). Built with **Tauri 2 (Rust)** + vanilla **TypeScript**. Full docs above are Chinese; the model is simple — the deck is a pretty front-end for plain folders.
