# SakuraBar · 樱花任务栏

**A little companion for your taskbar.**

[简体中文](README.md) · [Latest download](https://github.com/xaingcaiai/SakuraBar/releases/latest) · [Issues](https://github.com/xaingcaiai/SakuraBar/issues)

![Renderer demo with simulated counts and taskbar movement](docs/images/demo.gif)

Cherry Cat counts blossoms and Silver Detective collects feathers. Open six apps to bring your companion to life. The overlay follows the Windows taskbar and remembers the real count while the bar retracts. Choose grouped apps, separate windows, approximate icons or a manual count.

## Get started

Download the portable ZIP from [Releases](https://github.com/xaingcaiai/SakuraBar/releases/latest), extract it and run SakuraBar.exe. The x64 MSI installs for the current user in a fixed location. Source archives require a build. These binaries are unsigned. Check SHA256SUMS.txt and keep system protections on.

Drag horizontally. Right-click to switch skins, adjust opacity or size, preview effects and open settings. The tray menu restores hidden or click-through companions and exits the app. Closing settings leaves the companion running. The UI is in Chinese.

![Radial menu on the 1.1.1 test desktop](docs/images/detective-111.png)

Settings and imported packs live under %LOCALAPPDATA%\SakuraBar even in portable mode. Exit and back up this folder before updating. Uninstall an older MSI first. The app works offline without ads or sign-in. Only manual update checks query GitHub Releases. About links to this repository and copies QQ group **1012024540**.

## Compatibility and development

Windows x64 is the release target. Coverage across Windows 10 and 11 builds is incomplete. Rendering is demand-driven with an energy saver option. Long-term benchmarks are pending. The experimental macOS host is source only. CI checks its Rust core.

Use stable Rust, Git, PowerShell 7, Windows Installer and the .NET Framework 4.x WPF compiler on Windows. Run cargo fmt --all --check, cargo clippy --locked --all-targets, cargo test --locked --release, then ./scripts/windows.ps1 for dist. On macOS 13+ with Xcode and Rust try bash scripts/macos.sh.

See the [skin guide](docs/characters.md) for PNG layers and local imports. [Contributions](CONTRIBUTING.md) and sanitized bug reports are welcome. Upcoming work includes multi-monitor behavior, native macOS validation and upgrades.

[MIT code](LICENSE) · [Separate artwork terms](ASSETS_LICENSE.md) · [Third-party notices](THIRD_PARTY_NOTICES.md) · [Security](SECURITY.md) · [Changelog](CHANGELOG.md)
