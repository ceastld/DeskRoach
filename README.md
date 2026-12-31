# 桌面宠物 · DeskRoach

用 Rust 和 Win32 写的桌面宠物动画。默认从三只蟑螂开始。右键托盘图标，选择「切换宠物 → 四种混养」，就能看到蜘蛛、蚂蚁、苍蝇和蟑螂一起在屏幕上活动。

[下载 Windows x64 版 1.2.1（EXE）](https://github.com/ceastld/DeskRoach/releases/download/v1.2.1/DeskRoach.exe) · [ZIP](https://github.com/ceastld/DeskRoach/releases/download/v1.2.1/cea.deskroach.1.2.1.zip) · [安装 Quicker 动作](https://getquicker.net/Sharedaction?code=dde003ee-e8e6-4edb-9840-5a63b4fb166f) · [历史版本](https://github.com/ceastld/DeskRoach/releases) · [MIT 许可证](LICENSE)

独立使用时，下载 EXE 或解压 ZIP 后双击 **DeskRoach.exe** 即可运行，无需安装 Quicker。**按 Ctrl + Alt + Q 或再次双击程序即可退出**。若快捷键已被其他程序占用，可用托盘菜单退出。

使用 Quicker 时，首次触发「桌面宠物」（原「桌面小强」）会自动下载程序，之后复用本机缓存。再次触发动作即可退出。已安装旧版时，更新原动作即可。

**1.2.1**　狼蛛、黑园蚁和家蝇换上了独立的微距纹理，苍蝇比上一版预览稍大。少数蜘蛛长大后，伸开腿能有一只蟑螂那么长。[查看更新内容](release-notes/1.2.1.md)

**开发版新增角落织网和捕食**。上方的 1.2.1 和 Quicker 动作尚未包含这两项功能。用 `pwsh ./build.ps1 -HuntPreview` 构建混养预览版，启动时已有一张网，约 1 秒后会放飞一只苍蝇。想从搭网开始看，可以用 `pwsh ./build.ps1 -SpiderPreview`。

<details>
<summary>查看苍蝇触网、挣扎和蜘蛛缠丝进食的特写</summary>

![蜘蛛循着蛛丝振动接近苍蝇，用前足抓住并裹丝进食](assets/hunt.gif)

</details>

<details>
<summary>查看蜘蛛搭网、牵丝和回到网心的加速动图</summary>

![蜘蛛在屏幕右上角逐步织出一张网](assets/web.gif)

</details>

<details>
<summary>查看四种宠物同屏活动的动图（包含写实蜘蛛和昆虫）</summary>

![蜘蛛停伏，蚂蚁巡路，苍蝇飞停，蟑螂沿边穿行](assets/mixed.gif)

</details>

<details>
<summary>查看配对与孵化动图（包含写实昆虫）</summary>

![两只成虫相遇后留下卵鞘，三只幼虫从中钻出来](assets/preview.gif)

</details>

## 使用

宠物显示在普通窗口上方，鼠标可以直接点穿。跨屏模式按 Windows 的显示器排列行走，高度错开的屏幕只有在两边相接的区域才能通过。所有宠物统一按启动时鼠标所在显示器的缩放比例绘制，过屏时不会忽大忽小。

在 Windows 任务栏的通知区域找到橙色虫子图标。图标可能在向上箭头展开的区域里。悬停查看成体、幼体、残骸数量和繁殖状态。

| 操作 | 效果 |
| --- | --- |
| 左键单击托盘图标 | 暂停并隐藏所有宠物，再点一次继续 |
| 右键 → 切换宠物 | 重新开始单独饲养或四种混养。默认混养时每种 2 只 |
| 右键 → 添加一只 | 保留当前群体，添加指定物种。子菜单显示各物种的数量 |
| 右键 → 自动繁殖 | 默认开启。关闭后会完成正在进行的这一窝，已有幼虫也会继续长大 |
| 右键 → 蜘蛛织网（开发版） | 蜘蛛和混养模式下可开关自动织网、立即织网或清除蛛网 |
| 右键 → 蜘蛛织网 → 捕食苍蝇 | 默认开启。关掉后蜘蛛仍可织网，苍蝇可以自由飞过 |
| 右键 → 蜘蛛织网 → 放飞一只苍蝇 | 在网外放出一只成蝇。需要完整的网、能捕食的网主和空余名额 |
| 右键 → 立即配对 | 让两只同种成体配对一次。关闭自动繁殖后也可使用 |
| 右键 → 繁殖上限 | 6、12 或 24 只，默认 24 只。调低上限会限制新出生的数量，保留已有个体 |
| 右键 → 跨屏活动 | 默认开启。关闭后只在启动时鼠标所在的屏幕上活动 |
| 右键 → 蟑螂生命周期 | 单独控制自然死亡和同类取食，也可以模拟一只死亡、清理残骸 |
| 右键 → 重设数量 | 清空群体、卵和残骸，重新放出 1、2、3、6 或 12 只成体 |
| 右键 → 大小 | 小号 70%、标准 100% 或巨型 150% |
| 右键 → 躲避鼠标 | 开关鼠标靠近时的惊逃反应 |
| 右键 → 炸窝 | 让所有宠物突然四散，打断配对并结束暂停。已经产下的卵仍会孵化 |
| 右键 → 退出 | 关闭程序并移除图标 |

适用 64 位 Windows 10、11 的普通桌面。独占全屏应用和系统安全桌面可能遮住动画。所有素材都嵌在 EXE 里，无需安装。EXE 不联网，不添加开机启动项，只在当前会话保留设置。程序未做数字签名。

## 观察不同物种

标准大小下，成体的基准体长分别为蟑螂 72、蜘蛛 22、苍蝇 14、蚂蚁 8 个逻辑像素。普通蜘蛛伸开腿约 50 个逻辑像素。每只蜘蛛有约 1/32 的机会长成大个体，成年后躯干长约 31–34 个逻辑像素，腿展可接近蟑螂的体长。Windows 显示缩放和托盘里的「大小」会让所有物种一起缩放。

- **蜘蛛**短距离冲刺后会停伏，偶尔伸前足试探。每条腿单独计算落点、屈伸和投影。幼蛛会从丝质卵囊里钻出来。
- **蚂蚁**交替迈动六足，用两根触角左右探路，转弯时腹部轻摆。附近的同伴会循着它留下的气味轨迹跟上来。
- **苍蝇**停下时偶尔搓前脚、擦复眼，起飞时收腿振翅。透明翅膜在不同角度会泛出很淡的彩光。
- **蟑螂**会贴边、躲藏、受惊逃跑。老去后翻肚蜷腿，附近的成年蟑螂有机会过来取食。没有被吃掉的残骸会在约 16 秒后消失。

自然死亡和同类取食仅作用于蟑螂，默认都开启。蟑螂只会取食已经死亡的同类。想直接查看效果，可点「蟑螂生命周期 → 模拟一只死亡」。想把群体保持在固定数量，可同时关闭自然死亡、自动繁殖和开发版的「捕食苍蝇」。最后一只死亡后，可以用「添加一只」或「重设数量」重新开始。

## 角落织网（开发版）

有空闲成年蜘蛛时，程序会优先挑选它能走到的上方外角，避开两台显示器的接缝。蜘蛛先搭框架，再来回拉出辐射丝，最后从外到内绕圈。它会在网心停留几秒，离开后网再保留约 48 秒，最后淡出。桌面上同时最多有一张网，鼠标可以点穿。

想马上看，可以右键托盘图标，选择「蜘蛛织网 → 立即织网」。关闭「自动织网」仍可手动织一次。点「清除蛛网」可立即中止并移除蛛网。开启「躲避鼠标」时，鼠标靠近会惊走蜘蛛，扫过织好的网心会让蛛丝轻颤。暂停时蛛网和宠物一起隐藏，继续后恢复。切换物种、重设数量或更改显示布局会清理旧网。

### 蜘蛛捕食（开发版）

混养时，成蝇偶尔会向屏幕边缘长距离飞行。只有飞行中碰到成网的螺旋丝才会被困住，擦过外框、从网眼穿过或落在附近都可能躲过。一次只能困住一只。蚂蚁、蟑螂和幼蝇可以穿过蛛网。

苍蝇挣扎时会带动蛛网颤动。网主会循着振动赶回来，靠近后用前足抓住苍蝇，缠上丝再进食。要是蜘蛛迟迟赶不到，苍蝇就有机会挣脱。吃完前惊走蜘蛛、炸窝、关掉捕食或清网，也能救下苍蝇。蜘蛛吃完后会歇一会儿，约 18 秒内不会再捕猎。

已捕获的苍蝇仍占一个名额，吃完才从群体中移除。开启自动繁殖的混养群体会优先让数量较少的物种配对，尤其是被捕食的苍蝇和会老去的蟑螂。繁殖仍然需要两只空闲的同种成体和空余名额。若苍蝇不足，可在「添加一只」里补充。手动放飞也计入上限，并为正在进行的配对或孵化保留最后一个空位。

## 观察一窝小强

想单独看一对，可以关闭「自动繁殖」，将「重设数量」调到 2 只成虫，再点「立即配对」。两只成虫会先碰触角，再转身留下一枚棕色卵鞘。移动鼠标从它们身上扫过会把它们惊散。如果想靠近观察，可以先关掉「躲避鼠标」。

约 4 秒后，卵鞘颤动、裂开，最多 3 只幼虫接连钻出来，朝不同方向跑开。幼虫初生时约为成熟体长的三分之一，背甲偏浅，随后颜色加深，翅盖逐渐长出。每只大约经过 28–36 秒就能长成并参加配对。这里采用加快的动画时间。

四种宠物都能繁殖，只有同种成体才能配对，同一时间只进行一窝。达到上限、没有合适的配对对象、正在配对或孵化时，「立即配对」会暂时变灰。暂停会同时冻结成长、繁殖、寿命和残骸计时。动画简化了生命周期，幼体会直接长大。

## 重新构建

每次推送到 main 后，[Windows CI](https://github.com/ceastld/DeskRoach/actions/workflows/ci.yml) 都会测试并保留 Windows x64 制品。发布时可由本机脚本触发 GitHub Release 并用现有 Quicker 登录分发同一份 ZIP，详见[发布流程](RELEASE.md)。

在 Windows x64 上安装 Rust MSVC 工具链、Visual Studio 的 C++ 构建工具及 Windows SDK。已在 Rust 1.90.0 上测试。第一次构建时 Cargo 会下载锁定的依赖。在本目录运行以下 PowerShell 命令。

```powershell
cargo build --release --locked
cargo test --release --locked
cargo clippy --all-targets --locked -- -D warnings
```

产物为 `target\release\deskroach.exe`。`.cargo/config.toml` 为 x86_64-pc-windows-msvc 启用了静态运行库。发布用的 [build.ps1](build.ps1) 额外重映射构建路径并输出 SHA-256。另见 [Quicker 依赖打包与发布](quicker/README.md)。

## 验证与预览

| 预览内容 | 构建命令 | 窗口测试脚本 |
| --- | --- | --- |
| 一只狼蛛 | `pwsh ./build.ps1 -SpiderPreview` | `tests/windows-spider.ps1` |
| 四种混养，直接观察蜘蛛捕食 | `pwsh ./build.ps1 -HuntPreview` | 常规版的 `tests/windows-web.ps1` 覆盖手动放飞和捕食 |
| 一只蚂蚁和一只苍蝇，从鼠标附近开始活动 | `pwsh ./build.ps1 -InsectPreview` | `tests/windows-insects.ps1` |

预览版与常规版共用输出路径，重新运行 `pwsh ./build.ps1` 即可恢复常规版。预览中也可以通过托盘切换物种、改变大小或开启混养。

要验证真实窗口，请运行下面的测试。测试会短暂显示宠物，再自动退出。

```powershell
.\tests\windows-smoke.ps1 -Exe (Get-Item -LiteralPath '.\target\release\deskroach.exe').FullName
.\tests\windows-breeding.ps1 -Exe (Get-Item -LiteralPath '.\target\release\deskroach.exe').FullName
.\tests\windows-displays.ps1 -Exe (Get-Item -LiteralPath '.\target\release\deskroach.exe').FullName
.\tests\windows-species.ps1 -Exe (Get-Item -LiteralPath '.\target\release\deskroach.exe').FullName
.\tests\windows-web.ps1 -Exe (Get-Item -LiteralPath '.\target\release\deskroach.exe').FullName
```

下面的 13 秒离屏预览使用程序本身的运动和绘图代码，采用浅色背景，模拟 185% 显示缩放，展示第一次配对和孵化。导出 MP4 需要 FFmpeg，导出 PNG 和直接运行桌面程序均无需 FFmpeg。导出时请使用新的文件名。

```powershell
cargo run --release --locked --example preview -- demo.mp4 28 1.85
cargo run --release --locked --example preview -- still.png 28 1.85 530
cargo run --release --locked --example preview -- mixed.mp4 70 1.8 0 mixed
cargo run --release --locked --example preview -- web.mp4 28 2 0 web
cargo run --release --locked --example preview -- hunt.mp4 28 4 0 hunt
cargo run --release --locked --example preview -- meal.mp4 8 2 0 meal
```

## 源码导览

- `src/motion.rs` 控制试探、快跑、停顿、贴边、短暂躲藏和惊逃。
- `src/life.rs` 负责挑选配对个体、相遇、孵化和成长节奏。
- `src/colony.rs` 管理混养、蚂蚁气味轨迹、蟑螂寿命和同类取食。
- `src/desktop.rs` 计算显示器连接关系，处理真实边界、屏幕间的空隙和跨屏路径。
- `src/web.rs` 控制蜘蛛选角、织网、守网以及蛛丝颤动。`src/art/silk.rs` 生成丝线走向并绘制半透明蛛网。
- `src/web/hunt.rs` 管理飞行、触网、挣脱、捕食和饱食休息，使用 `src/art/silk.rs` 的捕获丝曲线检测飞行轨迹。
- `src/art/juvenile.rs` 负责幼虫分节背甲、翅盖过渡和卵鞘破壳。
- `src/art/cuticle.rs` 负责蚂蚁、苍蝇的体节转动和表面反光。`ant.rs` 和 `fly.rs` 分别绘制足、触角和翅膀。
- `src/lib.rs` 处理个体差异、互相避让、步态与屏幕缩放。
- `src/art/` 绘制六足关节、刺毛、触角、甲壳高光和投影。
- `src/platform.rs` 管理 Win32 透明窗口、通知区图标、快捷键和单实例退出。
- `assets/ART.md` 记录图像素材来源和完整生成提示词。
