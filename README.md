# 桌面小强 · DeskRoach

用 Rust 和 Win32 写的桌面蟑螂动画。三只小强会贴着屏幕边缘爬，在光标靠近时四散，安静一会儿又会凑在一起。它们能穿过相邻显示器的接缝，还会配对、产卵、孵出下一窝。

[下载 Windows x64 单文件版](https://github.com/ceastld/DeskRoach/releases/latest/download/DeskRoach.exe) · [安装 Quicker 动作](https://getquicker.net/Sharedaction?code=dde003ee-e8e6-4edb-9840-5a63b4fb166f) · [版本记录](https://github.com/ceastld/DeskRoach/releases) · [MIT 许可证](LICENSE)

双击 **DeskRoach.exe** 即可运行。**按 Ctrl + Alt + Q 或再次双击程序即可退出**。若快捷键已被其他程序占用，可用托盘菜单退出。

使用 Quicker 时，首次触发「桌面小强」会自动下载程序，之后复用本机缓存。再次触发动作即可退出。

<details>
<summary>查看配对与孵化动图（包含写实昆虫）</summary>

![两只成虫相遇后留下卵鞘，三只幼虫从中钻出来](assets/preview.gif)

</details>

## 使用

蟑螂在普通窗口上方爬行，鼠标可以直接点穿。跨屏模式按 Windows 的显示器排列行走，高度错开的屏幕只有在两边相接的区域才能通过。所有虫子统一按启动时鼠标所在显示器的缩放比例绘制，过屏时不会忽大忽小。

在 Windows 任务栏的通知区域找到橙色虫子图标。图标可能在向上箭头展开的区域里。把鼠标停在图标上，可以查看有多少成虫、多少幼虫，以及是否正在配对或孵化。

| 操作 | 效果 |
| --- | --- |
| 左键单击托盘图标 | 暂停并隐藏所有蟑螂，再点一次继续 |
| 右键 → 自动繁殖 | 默认开启。关闭后会完成正在进行的这一窝，已有幼虫也会继续长大 |
| 右键 → 立即配对 | 让两只成虫配对一次。关闭自动繁殖后也可使用 |
| 右键 → 繁殖上限 | 6、12 或 24 只，默认 24 只。调低上限会限制新出生的数量，保留已有个体 |
| 右键 → 跨屏爬行 | 默认开启。关闭后只在启动时鼠标所在的屏幕上活动 |
| 右键 → 重设数量 | 清空当前虫群和卵鞘，重新放出 1、2、3、6 或 12 只成虫 |
| 右键 → 大小 | 小号 70%、标准 100% 或巨型 150% |
| 右键 → 躲避鼠标 | 开关鼠标靠近时的惊逃反应 |
| 右键 → 炸窝 | 让所有蟑螂突然四散，打断配对并结束暂停。已经产下的卵鞘仍会孵化 |
| 右键 → 退出 | 关闭程序并移除图标 |

适用 64 位 Windows 10、11 的普通桌面。独占全屏应用和系统安全桌面可能遮住动画。所有素材都嵌在 EXE 里，无需安装。EXE 不联网，不添加开机启动项，只在当前会话保留设置。程序未做数字签名。

## 观察一窝幼虫

想单独看一对，可以关闭「自动繁殖」，将「重设数量」调到 2 只成虫，再点「立即配对」。两只成虫会先碰触角，再转身留下一枚棕色卵鞘。移动鼠标从它们身上扫过会把它们惊散。如果想靠近观察，可以先关掉「躲避鼠标」。

约 4 秒后，卵鞘颤动、裂开，最多 3 只幼虫接连钻出来，朝不同方向跑开。幼虫初生时约为成熟体长的三分之一，背甲偏浅，随后颜色加深，翅盖逐渐长出。每只大约经过 28–36 秒就能长成并参加配对。这里采用加快的动画时间。

任意两只成虫都能配对，同一时间只进行一窝。达到上限、成虫不足两只、正在配对或孵化时，「立即配对」会暂时变灰。暂停会同时冻结配对、孵化和成长计时。

## 重新构建

在 Windows x64 上安装 Rust MSVC 工具链、Visual Studio 的 C++ 构建工具及 Windows SDK。已在 Rust 1.90.0 上测试。第一次构建时 Cargo 会下载锁定的依赖。在本目录运行以下 PowerShell 命令。

```powershell
cargo build --release --locked
cargo test --release --locked
cargo clippy --all-targets --locked -- -D warnings
```

产物为 `target\release\deskroach.exe`。`.cargo/config.toml` 为 x86_64-pc-windows-msvc 启用了静态运行库。发布用的 [build.ps1](build.ps1) 额外重映射构建路径并输出 SHA-256。另见 [Quicker 依赖打包与发布](quicker/README.md)。

## 验证与预览

要验证真实窗口，请运行下面的测试。测试会短暂显示蟑螂，再自动退出。

```powershell
.\tests\windows-smoke.ps1 -Exe (Get-Item -LiteralPath '.\target\release\deskroach.exe').FullName
.\tests\windows-breeding.ps1 -Exe (Get-Item -LiteralPath '.\target\release\deskroach.exe').FullName
.\tests\windows-displays.ps1 -Exe (Get-Item -LiteralPath '.\target\release\deskroach.exe').FullName
```

下面的 13 秒离屏预览使用程序本身的运动和绘图代码，采用浅色背景，模拟 185% 显示缩放，展示第一次配对和孵化。导出 MP4 需要 FFmpeg，导出 PNG 和直接运行桌面程序均无需 FFmpeg。导出时请使用新的文件名。

```powershell
cargo run --release --locked --example preview -- demo.mp4 28 1.85
cargo run --release --locked --example preview -- still.png 28 1.85 530
```

## 源码导览

- `src/motion.rs` 控制试探、快跑、停顿、贴边、短暂躲藏和惊逃。
- `src/life.rs` 负责挑选配对个体、相遇、孵化和成长节奏。
- `src/desktop.rs` 计算显示器连接关系，处理真实边界、屏幕间的空隙和跨屏路径。
- `src/art/juvenile.rs` 负责幼虫分节背甲、翅盖过渡和卵鞘破壳。
- `src/lib.rs` 处理个体差异、互相避让、步态与屏幕缩放。
- `src/art/` 绘制六足关节、刺毛、触角、甲壳高光和投影。
- `src/platform.rs` 管理 Win32 透明窗口、通知区图标、快捷键和单实例退出。
- `assets/ART.md` 记录图像素材来源和完整生成提示词。
