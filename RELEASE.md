# Windows x64 发布流程

[Windows CI](https://github.com/ceastld/DeskRoach/actions/workflows/ci.yml) 负责检查和打包，[Release](https://github.com/ceastld/DeskRoach/actions/workflows/release.yml) 负责核对和分发。普通推送、合并、创建标签都不会公开发布。日常提交可沿用 `[skip release]` 标记。

## 1. 准备版本

正式发版时将 `Cargo.toml` 的包版本递增为 `X.Y.Z`，运行 `cargo check` 并一并提交 `Cargo.lock`。已通过 Quicker 分发的 1.2.0 保留原包。新版本必须高于 1.2.0。可在 `release-notes/X.Y.Z.md` 写入本版更新说明。发布标签统一用 `vX.Y.Z`，由 Release 流程生成。

PR 和 main 推送都会在 Windows 上用 Rust 1.90.0 检查格式、Clippy、锁定依赖的测试和打包。只有 main 推送才保留可分发的制品，保留期 30 天。CI 构建常规版，各预览版仅供调试。

| 文件 | 核对内容 |
| --- | --- |
| `DeskRoach.exe` | Windows x64、文件版本、原始文件名 |
| `cea.deskroach.X.Y.Z.zip` | 根目录唯一文件为同一份 EXE，压缩包时间戳固定 |
| `SHA256SUMS.txt` | EXE 和 ZIP 的 SHA-256 |
| `release.json` | 提交号、平台、版本、文件名和两项摘要 |

## 2. 从本机发版（推荐）

在 Windows 上使用 PowerShell 7.4 或更高版本，沿用 `gh` 和独立 `quicker` CLI 的现有登录。CI 负责构建和发布 GitHub Release，只有 Quicker 上传在本机执行。这条路径无需设置仓库 Secrets。

等 main 的 Windows CI 成功后，在对应提交的仓库根目录执行。下面的 `1.3.0` 仅为版本号示例。

```powershell
# 默认只进行预检。未发布的包会调用 quicker dep upload --dry-run
pwsh ./scripts/Release.ps1 -Version 1.3.0

# 正式发布，会自动执行相同的预检
pwsh ./scripts/Release.ps1 -Version 1.3.0 -Mode Publish

# 只回读已发布的 GitHub 和 Quicker 文件，不会尝试补传
pwsh ./scripts/Release.ps1 -Version 1.3.0 -Mode Verify
```

脚本先核对当前提交的 CI 制品和 Quicker 同名包。正式发布时自动触发 `github` 模式，等待本次工作流成功，再下载公开的四份附件，核对标签、版本和摘要，最后用本机 Quicker CLI 上传同一份 ZIP。已有公开 Release 时会复用并核验。若 ZIP 与已发布的同版本包不同，预检会中止。

每次操作的制品和回执保存在 `target/local-release/<本次目录>/`，不写入仓库。若 GitHub 已公开而 Quicker 上传结果不明，先在对应提交执行 `-Mode Verify`，确认缺包后再用 `-Mode Publish` 补传。验证已发布版本无需保留 CI 制品。

## 3. 单独验证 CI 或从网页发布

等当前 main 的 Windows CI 成功。在 Release 页面选择 main，填写三段版本号，按需选择模式。默认的 `verify` 也适合日常演练。

| 模式 | 行为 |
| --- | --- |
| `verify` | 只下载并检查当前提交对应的 CI 制品，不创建标签、草稿或公开包 |
| `github` | 检查制品，创建 GitHub 草稿，下载并比对全部附件，再公开并核对标签 |
| `github-and-quicker` | 增加 Quicker 官方依赖预检。草稿附件核对后上传同一份 ZIP，回读核验后公开 GitHub Release |

命令行也可以运行演练。将 `1.3.0` 换成当前版本。

```powershell
gh workflow run release.yml --ref main -f version=1.3.0 -f mode=verify
```

需要验证真实桌面时，在对应提交的干净工作树使用以下命令。下载目录须为空且尚未创建。窗口测试会短暂显示桌面宠物并自动退出。双屏测试要求相邻的两块横向排列的显示器。

```powershell
$p = ./scripts/Get-CiPackage.ps1 -Version 1.3.0
$exe = (Get-Item -LiteralPath "target/publication/$($p.exe)").FullName
./tests/windows-smoke.ps1 -Exe $exe
./tests/windows-species.ps1 -Exe $exe
./tests/windows-breeding.ps1 -Exe $exe
./tests/windows-displays.ps1 -Exe $exe
./tests/windows-web.ps1 -Exe $exe
```

本地离线检查打包逻辑时可用 `./scripts/Package.ps1 -Directory target/local-check`，再对同一目录加 `-Verify`。正式流程只接受 main 同一提交成功的 Windows CI 产物，不接收本地重编译的文件。

## 4. 可选的云端 Quicker 分发

GitHub 分发使用工作流内置令牌。只有 `github-and-quicker` 需要以下 [Actions Secrets](https://github.com/ceastld/DeskRoach/settings/secrets/actions)，仅在临时 Windows runner 安装和登录 Quicker CLI 时注入。

| 名称 | 用途 |
| --- | --- |
| `QUICKER_CLI_READ_TOKEN` | 只读下载 QuickerHub/quicker 的固定版本 CLI，安装前比对 SHA-256 |
| `QUICKER_USERNAME` | 有依赖上传权限的 Quicker 账号 |
| `QUICKER_PASSWORD` | 通过标准输入登录，不写入命令行参数 |

检查工作流摘要中的来源运行、提交、两项摘要及发布链接。Quicker 上传回执 `quicker-upload.json` 单独留存 30 天。更新动作的最低依赖版本、分享说明和 1.x / 2.0 双格式动作属于独立操作，见 [Quicker 说明](quicker/README.md)。

## 中断恢复

- main 前进、标签指向不符、文件缺失或摘要不同都会阻止发布。先核对原运行记录。已公开的版本不覆盖。
- 草稿已存在时仅复用附件完全一致的版本。部分上传或附件冲突需先检查草稿，脚本不会删除或替换附件。
- Quicker 上传结果不明时，保留原始制品，先用下列命令回读，再决定是否重试。避免重新编译或重复上传。

```powershell
$p = ./scripts/Package.ps1 -Verify
./quicker/Publish-QuickerDependency.ps1 -Mode Verify -Exe "target/publication/$($p.exe)" -OutputDirectory target/publication -ExpectedSha256 $p.exeSha256
```
