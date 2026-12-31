# PureDesk v0.5.39

> 本文件为 GitHub Release 的发布说明（release.yml 通过 `body_path` 读取）。
> 每次发版前由发版流程更新此文件；完整历史见 [CHANGELOG.md](CHANGELOG.md)。

## 📝 本版本说明

**v0.5.39：月台化（收纳盒并入灵动月台）+ 两轮交互增强 + 启动故障根治。**

- **盒子窗口并入月台**：收纳入口统一收敛到屏幕顶部「灵动月台」；月台新增第三页「收纳架」（分类文件卡片架，拖入即收纳、双击打开、右键三件套）。主面板与托盘仍保留完整管理功能。
- **两轮交互增强（吸纳岛仔交互层）**：月台外观自定义（位置 / 主副色 / 透明度）、行为开关（鼠标穿透 / 截屏隐藏 / 多屏跟随）、点击展开模式、边缘停靠自动隐藏（贴边残影 + 热区滑出）、穿透时自动低透明度、危险操作两阶段确认、拖入去重反馈、全局快捷键 `Ctrl+Alt+O`。收纳架无图标 bug 修复（`GetDIBits` 前补 `SelectObject`，含回归测试）。
- **启动「经典故障」0x800700AA 根治**：低完整性（Low-IL）进程在 No-Write-Up 策略下写不进任何 Medium 目录——WebView2 数据目录降级到 exe 同级 `puredesk-low/`、配置降级到 exe 同级 `puredesk-config.json`（首次自动迁移），启动完整性级别日志 + 僵尸清理后 1.5s 锁释放等待。`dev:copy` 热启动副本工作流。
- **主面板 / 月台全出任务栏**（`skip_taskbar`），时钟旁系统托盘为唯一呼出与退出入口。
- **品牌视觉重做**：深石板 / 米白 / 鼠尾草绿 / 珊瑚调色板，全平台图标重生成，`build.rs` 把图标加入 Cargo 重建依赖。
- 单测 47 项全绿；Low-IL 原地连启（含缓存复用）与 Medium-IL 副本回归均通过。

> 若你已在 0.4.x / 0.5.x 之间：本版**强烈建议升级**（启动故障根治 + 月台化 + 交互增强 + 品牌视觉）。

## 📦 下载

| 文件 | 适用 |
| --- | --- |
| `PureDesk_0.5.39_x64-setup.exe` | Windows 安装版（推荐）：双击安装，含开始菜单与卸载器 |
| `PureDesk_v0.5.39_x64_portable.zip` | Windows 便携版：解压即用 |
| `PureDesk_0.5.39_aarch64.dmg` | macOS（Apple Silicon）：拖进「应用程序」（未签名，首次打开请在 系统设置 → 隐私与安全性 里「仍要打开」） |
| `SHA256SUMS.txt` | 校验和：Windows `certutil -hashfile <文件> SHA256`，macOS/Linux `shasum -a 256 <文件>` |

安装时若遇 SmartScreen「Windows 已保护你的电脑」：**更多信息 → 仍要运行**（应用未做付费签名，属正常提示）。

## 🧪 质量

- 47 项单元测试全绿（含完整性级别分类、收纳安全边界、月台纯函数、图标提取回归）+ TypeScript 类型检查干净
- 双平台 CI（`build.yml` Windows + macOS lane；`release.yml` 出 NSIS / 便携 zip / DMG + SHA256SUMS）
