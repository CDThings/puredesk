# PureDesk v0.4.0

> 本文件为 GitHub Release 的发布说明（release.yml 通过 `body_path` 读取）。
> 每次发版前由发版流程更新此文件；完整历史见 [CHANGELOG.md](CHANGELOG.md)。

## 📝 本版本说明

**v0.4.0：双平台（Windows + macOS）+ 月台增强 + 环境健壮性加固。**

- **🍎 macOS 支持**：收纳盒置底、一键/自动整理、撤销/还原、月台胶囊全平台可用。平台差异 `#[cfg]` 门控；CI 新增 macOS 任务产出 DMG。
- **默认收纳目录改名** `桌面\纯净桌面\收纳月台`（原 `桌面整理\收纳盒`），老用户升级自动迁移（幂等、同名冲突降级合并）。
- **僵尸 WebView2 启动自愈**：根治「资源在使用中」（0x800700AA）导致的窗口创建失败。
- **代理环境变量健壮性审计**（「死代理」事故复盘）：启动自检 + 主面板死代理诊断横幅 + 修复指引；所有子进程统一不继承代理变量（陈旧死代理不外泄）。
- **环境自检增强**：数据目录降级、低完整性令牌、OneDrive 重定向、死代理，均启动即提示。

> 如果你已安装 v0.3.x，本版本**强烈建议升级**（新增 macOS + 目录改名自动迁移 + 多项环境自愈）。

## 📦 下载

| 文件 | 适用 |
| --- | --- |
| `PureDesk_0.4.0_x64-setup.exe` | Windows 安装版（推荐）：双击安装，含开始菜单与卸载器 |
| `PureDesk_v0.4.0_x64_portable.zip` | Windows 便携版：解压即用 |
| `PureDesk_0.4.0_*.dmg` / `.app` | macOS：拖进「应用程序」（未签名，首次打开请在 系统设置 → 隐私与安全性 里「仍要打开」） |
| `SHA256SUMS.txt` | 校验和：Windows `certutil -hashfile <文件> SHA256`，macOS/Linux `shasum -a 256 <文件>` |

安装时若遇 SmartScreen「Windows 已保护你的电脑」：**更多信息 → 仍要运行**（应用未做付费签名，属正常提示）。

## 🧪 质量

- 36 项单元测试全绿（含目录迁移 ×2、代理审计 ×6）+ TypeScript 类型检查干净
- 双平台 CI（`build.yml` Windows + macOS lane）
