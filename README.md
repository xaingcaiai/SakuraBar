<div align="center">
<img src="assets/flowers/lit.png" width="54" alt="樱花">

# SakuraBar · 樱花任务栏

**让你的任务栏，多一点可爱。**

[English](README_EN.md) · [下载最新版](https://github.com/xaingcaiai/SakuraBar/releases/latest) · [反馈问题](https://github.com/xaingcaiai/SakuraBar/issues)

[![构建](https://github.com/xaingcaiai/SakuraBar/actions/workflows/check.yml/badge.svg)](https://github.com/xaingcaiai/SakuraBar/actions/workflows/check.yml)
[![版本](https://img.shields.io/github/v/release/xaingcaiai/SakuraBar)](https://github.com/xaingcaiai/SakuraBar/releases)
![下载量](https://img.shields.io/github/downloads/xaingcaiai/SakuraBar/total)
[![源码许可](https://img.shields.io/github/license/xaingcaiai/SakuraBar)](LICENSE)

<img src="docs/images/demo.gif" width="640" alt="两位伙伴依次点亮计数，激活、熄灭、收起和恢复">
</div>

樱桃猫趴在任务栏上数樱花，银羽侦探收集紫色羽毛。每多打开一个应用就点亮一枚图案，第六枚亮起时角色恢复彩色。上图由应用渲染器用模拟计数和任务栏位置生成。

## Windows 快速开始

1. 在[发行页](https://github.com/xaingcaiai/SakuraBar/releases/latest)下载带 **portable.zip** 的附件，解压后双击 SakuraBar.exe。也可以选择 x64.msi 安装到当前账户。Source code 是开发源码。
2. 按住角色水平拖动。右键打开轮盘，可切换角色、调大小、改透明度或进入完整设置。想直接看激活动画，在「角色与皮肤」点「点亮第六朵」或「点亮第六枚」。
3. 打开穿透或隐藏后，从系统托盘的樱花图标恢复。要退出，请用托盘菜单。只关闭设置面板会继续在后台运行。

| 樱桃猫 · 樱花 | 银羽侦探 · 羽毛 |
| --- | --- |
| ![樱桃猫的轮盘](docs/images/wheel-cat.png) | ![银羽侦探的轮盘](docs/images/detective-111.png) |

上图为 1.1.1 测试桌面实际轮盘。默认按运行中的应用合并计数，也可按窗口计数或手动模拟。图标模式为近似统计。任务栏收起时保留真实数量，展开后恢复。

## 更新与社区

![关于与更新](docs/images/about.png)

点击 GitHub 卡片打开本项目，点击 QQ 卡片复制群号 **1012024540**。仅主动检查更新时访问 GitHub Releases，不自动执行远程文件。核心功能离线可用，无广告、无付费功能、无需登录。

- 升级前退出旧版并备份 %LOCALAPPDATA%\SakuraBar。便携版也使用该目录。旧版 MSI 请先卸载再安装。安装程序没有自定义路径选项。
- 发布目标为 Windows x64。Windows 10/11 各版本尚未全面覆盖。程序未签名，请核对 SHA256SUMS.txt，不要关闭系统安全保护。macOS 为实验性源码，未提供正式安装包。
- 静止时按需绘制，提供节能模式。本版本没有可公布的长期 CPU 和内存基准。

## 开发与贡献

稳定版 Rust、Git、PowerShell 7、Windows x64 的 .NET Framework 4.x WPF 编译器和 Windows Installer 是 Windows 构建所需工具。

~~~powershell
cargo fmt --all --check
cargo clippy --locked --all-targets
cargo test --locked --release
./scripts/windows.ps1
~~~

产物位于 dist。macOS 13+ 安装 Xcode 与 Rust 后可用 bash scripts/macos.sh 尝试构建。CI 中 macOS 检查限于 Rust 核心。

[自制角色与本地导入](docs/characters.md) · [参与贡献](CONTRIBUTING.md) · [安全问题](SECURITY.md) · [更新日志](CHANGELOG.md)

欢迎提交问题和改进。计划继续验证多屏自动隐藏、macOS 原生宿主及升级体验。请先隐去截图中的私人信息。

原创程序源码采用 [MIT](LICENSE)。角色及其他美术[单独管理](ASSETS_LICENSE.md)，不适用 MIT。参见[第三方许可](THIRD_PARTY_NOTICES.md)。
