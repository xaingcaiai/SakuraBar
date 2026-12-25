# 维护指南

公开版由独立历史构建。仅发布已确认随软件分发的樱桃猫和银羽侦探资源。不要合并私人库、参考视频、原画、生成记录、私人角色草稿、个人配置、构建缓存或签名密钥。用 git ls-files 核对清单。源码 MIT，美术见 ASSETS_LICENSE.md。

- core/config.rs 保留 schema、未知字段和每屏位置。core/pack.rs 验证资源。旧 ID original、silver_detective 必须稳定。动画系统按六槽工作，计数图案、颜色与单位来自 manifest。见 docs/characters.md。
- animation 维护真实应用数与当前显示数，动画允许中断。renderer 合成预乘 BGRA。避免静止重绘和常驻高频轮询。验证 5→6→5、6→7→6、收起恢复、透明命中和高 DPI。
- platform/windows 使用 Win32。wheel 与 vector 在需要时使用 GDI+。用 scripts/WheelCheck.cs 在隔离桌面测试轮盘与资源释放。录屏测试会移动鼠标，禁止在私人桌面直接取图发布。settings/Panel.cs 是按需启动的 WPF 面板。只在主动检查时连接 GitHub，不执行远端内容。
- core/bridge.rs 向 platform/macos 的 AppKit 宿主提供帧和配置。菜单、Dock 跟随与 Windows 有差异。Apple 芯片和 Intel 都需实机验收才能宣称支持。
- 构建见 README。CI 用最低只读权限运行 fmt、clippy、测试、核心库编译。Windows 包含 WPF 和 MSI。macOS 原生脚本另行验证。发版前同步 VERSION、Cargo.toml、Cargo.lock、Info.plist、设置页、Swift、CHANGELOG，测试旧包与配置迁移。不要在普通测试中调用发布接口。
- 推送前复核 git 历史、第三方声明与 ZIP 内容，检查二进制用户路径。先等目标提交的双平台检查成功。使用 vX.Y.Z 标签构建候选附件，核对 SHA256SUMS.txt 与下载文件再发布。仅在项目所有者授权后执行远端发布。勿重新指向已发布的标签。
