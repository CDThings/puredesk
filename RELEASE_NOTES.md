# PureDesk v0.3.1

> 本文件为 GitHub Release 的发布说明（release.yml 通过 `body_path` 读取）。
> 每次发版前由发版流程更新此文件；完整历史见 [CHANGELOG.md](CHANGELOG.md)。

## 📝 本版本说明

维护性版本：**无代码改动**，引擎与 UI 与 v0.3.0 完全一致。创意池 `docs/IDEAS.md` 新增 3 条功能创意：

- **单文件稍后整理**：临时文件/正在用的文件一键挂起，下轮自动收纳
- **CLI 无头接口**：`puredesk organize` 式命令行，方便脚本与高级用户
- **轻量标签系统**：跨盒子的文件标签与按标签筛选

> 如果你已安装 v0.3.0，本版本可以不升级；新用户直接装最新版即可。

## 🏝 v0.3.0 回顾

月台——屏幕顶部常驻状态胶囊（收起态计数徽章、悬停展开明细与快捷操作、整理活动动画；由「收纳岛」更名，老配置自动兼容）。

## 📦 下载

| 文件 | 适用 |
| --- | --- |
| `PureDesk_0.3.1_x64-setup.exe` | 安装版（推荐）：双击安装，含开始菜单与卸载器 |
| `PureDesk_v0.3.1_x64_portable.zip` | 便携版：解压即用 |
| `SHA256SUMS.txt` | 校验和：`certutil -hashfile <文件> SHA256` 核对 |

安装时若遇 SmartScreen「Windows 已保护你的电脑」：**更多信息 → 仍要运行**（应用未做付费签名，属正常提示）。

## 🧪 质量

- 23 项单元测试全绿 + TypeScript 类型检查干净
- 完整引擎能力（防自环 / 撤销 / 自愈 / OneDrive 检测）见 [CHANGELOG](CHANGELOG.md)
