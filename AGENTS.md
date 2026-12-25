# 维护指南

当前是无素材审阅分支，禁止提交私人工作树、角色、原始录屏、生成记录、账户设置、证书、日志和本地路径。发行名单需先确认。禁止从私人历史合并。

core 管理配置迁移、包加载和 Swift 桥接。animation 处理实际应用数、可见计数、六槽和可中断动画。renderer 使用预乘 BGRA。platform/windows 管理任务栏、透明窗口和轮盘。settings/Panel.cs 负责编译后按需加载的 WPF 面板。platform/macos 是 AppKit 宿主，功能不对等。

保持 schema 未知字段、用户位置和旧 manifest 回退。测试 5→6→5、6→7→6、收起恢复、DPI 和轮盘资源释放。静止时避免重绘。严禁执行角色包内程序。

无美术检查运行 cargo fmt --check，再按 .github/workflows/check.yml 在临时工作区创建空 assets 目录，仅运行检查与无素材测试。不要分发空资源构建。完整包就绪后恢复 cargo test --locked --release 及 scripts/windows.ps1 和 bash scripts/macos.sh。同步 VERSION、Cargo.toml、锁文件、Info.plist、面板和更新日志。公开前复核历史、许可证、真实截图、安装卸载、产物摘要。未经确认不打标签或发布。
