# Quicker 依赖发布

[安装「桌面宠物」动作](https://getquicker.net/Sharedaction?code=dde003ee-e8e6-4edb-9840-5a63b4fb166f) · [查看动作的两步执行逻辑](action-program.json)

仓库中的 JSON 是从 Quicker V2 发布源提取的 `operationPayload`，供审阅和维护。安装时使用上面的分享链接即可。

桌面宠物使用 Quicker 官方依赖库中的公开包 `cea.deskroach`。Quicker 1.x 和 2.0 共用同一份独立 Windows x64 程序。ZIP 根目录仅包含 `DeskRoach.exe`，不需要 .NET 启动器或第二个依赖包。

动作中用 `sys:dependencycheck` 查询包名和三段最低版本（例如 `1.2.1`），从返回的依赖目录启动 `DeskRoach.exe`，并允许动作在启动后立即结束。客户端负责下载和缓存。不要把某一次上传的下载地址写死在动作中。再次运行动作会触发程序本身的单实例退出逻辑。

## 准备

正式版本使用[仓库发布流程](../RELEASE.md)。推荐在仓库根目录运行 `pwsh ./scripts/Release.ps1 -Version X.Y.Z -Mode Publish`。它会等待 GitHub 发布并回读附件，再用本机登录上传同一份 ZIP。仅需检查时省略 `-Mode Publish`。下面的底层命令用于联调和故障恢复，恢复上传时使用已核验的原始文件。

在 Windows x64 上使用 PowerShell 7.4 及以上版本。在项目根目录执行下列命令，将 `$script` 改为此脚本的实际路径。联网步骤需要已通过 `quicker login` 登录、有相应权限且支持 `quicker dep` 的独立 CLI。脚本不读取或保存登录凭据。

```powershell
./build.ps1
$script = './quicker/Publish-QuickerDependency.ps1'
$exe = './target/release/deskroach.exe'
$hash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
& $script -Mode Pack -Exe $exe -ExpectedSha256 $hash
& $script -Mode Check -Exe $exe -ExpectedSha256 $hash
```

默认模式 `Pack` 只在本机生成 `target/quicker-dep/cea.deskroach.<版本>.zip`。版本来自 EXE 的三段文件版本。脚本核对文件原名、架构和摘要，并固定 ZIP 时间戳。可用 `-OutputDirectory` 指定其他暂存目录。已有 ZIP 只有在字节相同时才能复用。

`Check` 先查官方库。未找到时执行 CLI 的 `--dry-run` 表单预检，不上传文件。已有同版时，脚本下载并核验 ZIP 和其中的 EXE。官方查询按最低版本匹配，发布脚本只接受精确版本。

## 发布和回读

先确认待发版本、EXE 的 SHA-256 与已测试的制品一致。沿用上一步的文件和摘要，避免在检查与发布之间重编译。

```powershell
& $script -Mode Publish -Exe $exe -ExpectedSha256 $hash
& $script -Mode Verify -Exe $exe -ExpectedSha256 $hash
```

只有显式选择 `Publish` 并传入 EXE 的预期 SHA-256 才会尝试上传。此模式最多调用一次公开上传。已经发布且内容完全相同时复用已有文件。如发生超时或回执不明，请保留原 EXE 和 ZIP，先用只读模式 `Verify` 回查。不要反复提交或用不同内容覆盖相同版本。

确认 JSON 回执中的 `verified` 为 `true` 后再发布使用该依赖的动作。回执包括包名、版本、下载地址、ZIP 和 EXE 的 SHA-256。依赖发布不会自动修改账号动作、公开分享或任何设备。
