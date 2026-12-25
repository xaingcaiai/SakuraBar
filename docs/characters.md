# 制作第三款角色

1. 复制 assets/characters/original 到新文件夹，例如 plum。先改 manifest.json 的 id 为 plum，只用小写英文、数字、横杠或下划线，最长 48 字符，禁止与已有角色重名。name 为展示名，最长 30 字。维护 author、version 和配色。
2. active.png 和 inactive.png 固定 720 × 384，使用带 alpha 的 RGBA PNG。设计坐标 240 × 128，每个设计像素对应源图 3 像素。双手基准 y=124，手指下缘可多出 2–3 像素。两手应处于同一水平线，运行时读取第一只手的 y。建议使用与内置包相同的 offset [0,0]。非零偏移限制 ±10，当前命中遮罩以标准原点为准。
3. 分开绘制暗态。layers/ 下保留 outline、hair、face、features、hands、clothes、accessory、shadow、glow，masks/face.png 为可编辑脸部范围。脸部填色透明度建议约 22%，轮廓与暗色发束采用不同透明度。不要把暗态合成为不透明的黑块。运行时读取预合成 PNG，源图层留给美术迭代。
4. effects/friend.png 为右上伙伴，图像比例约 56 比 50。preview.png 建议 240 × 128。图像单文件最多 4 MiB，边长最多 1200，配置单文件最多 16 KiB。安装后禁止运行任何脚本。默认导入两个 JSON 与四个指定 PNG，自带计数图案时再导入两张 PNG，源图层留在你的工作目录。
5. flowers 为 [首花中心 x, 中心 y, 间距]。范围依次为 211–250、60–112、25–32。color 为 RGB 发光颜色。未声明 counter 时使用共享樱花。animations/timing.json 的 rise、fall、light、dim 分别为角色进入、退出、花亮、花灭毫秒数，允许 50–2000。stagger 为多朵依次点亮间隔，允许 0–200。easing 取 cubicOut 或 linear，exit_easing 取 smoothstep 或 linear。动画配置文件使用固定路径。
6. 在 Windows 设置中点击“导入本地角色包”，选择 manifest 所在目录。切换后用手动模式测试 0、5、6，再从托盘还原自动计数。导入同名包被拒绝。更新已有自定义包时先退出应用并备份，再手动更换 characters 下对应目录。无须修改 Rust 逻辑。
7. 将角色编入内置发行版还需扩展 core/pack.rs 的内置列表、平台菜单、设置页内置 ID 和资源缓存逻辑。macOS 没有图形化导入器，尚待实现。

## 专属计数图案

在 manifest.json 的 counter 中设置 name、unit、count（固定 6）、icons、motion、glow、size、dim_size、accent、spark、layout。参考 silver_detective 的清单。icons 取 local 时必须附 counter/lit.png 和 counter/dim.png，取 sakura 时使用共享樱花。motion 取 bloom 或 quill。glow 在 0–2，size 和 dim_size 在 12–40。accent 与 spark 为 RGB，影响轮盘主题和闪光。layout 与 flowers 的范围相同。不要覆盖内置 ID。分享时请换成自己的图像并确认授权。
