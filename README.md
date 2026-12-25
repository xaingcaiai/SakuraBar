# SakuraBar · 樱花任务栏

[English](README_EN.md)

让你的任务栏，多一点可爱。

SakuraBar 是一款 Rust 桌宠。角色趴在系统任务栏边缘，六枚计数图案随运行的应用变化。你可以水平拖动角色，或在 Windows 上右键打开半圆轮盘。开启鼠标穿透后可以从系统托盘恢复。

## 源码审阅阶段

当前分支不包含角色、截图、安装程序或可用下载。角色名单待定，尚未发布。请勿将私人角色目录复制进本仓库。普通用户请等待带有平台验证说明的首个版本。

## 开发

使用稳定版 Rust、Cargo、rustfmt 和 Clippy。Windows 设置面板需要 .NET Framework 4.x 和 WPF 编译器。macOS 宿主需要 Xcode，尚未实机确认。源码检查见 [维护指南](AGENTS.md)。不含角色的检查不会生成可分发程序。

Windows 设置保存在本机 %LOCALAPPDATA%\SakuraBar。升级前请备份配置和 characters 文件夹。导入时选择包含 manifest.json 的角色目录。详见[角色规范](docs/characters.md)。

程序源码采用 [MIT](LICENSE)。美术资源和第三方依赖分别见 [资源说明](ASSETS_LICENSE.md) 与 [依赖清单](THIRD_PARTY_NOTICES.md)。
