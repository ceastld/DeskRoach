#requires -Version 7.4
# Run after building. The sample EXE is read as data only. All commands and
# staging files used by the release scripts live in a disposable fixture.
[CmdletBinding()]
param([string]$Exe = 'target/release/deskroach.exe')
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Get-LocalFixtureFile([string]$Path) {
    $file = Get-Item -LiteralPath $Path
    if ($file.PSIsContainer -or ($file.Attributes -band 0x441400) -or
        $file.FullName -match '[\\/](OneDrive[^\\/]*|Dropbox|iCloud[^\\/]*)[\\/]') {
        throw 'Release tests require local files.'
    }
    return $file
}

$sample = Get-LocalFixtureFile $Exe
$version = $sample.VersionInfo.FileVersion
$repo = Split-Path $PSScriptRoot -Parent
$caseData = @{ calls = [Collections.Generic.List[string]]::new(); sha = 'a' * 40 }
$LASTEXITCODE = 0
function git {
    if (($args -join ' ') -ne 'rev-parse HEAD') { throw 'Unexpected git command.' }
    return $caseData.sha
}
function gh {
    if ($args[0] -eq 'api' -and $args[1] -like '*actions/workflows/ci.yml/runs*') {
        return @{workflow_runs = @(@{
            id = 123; run_attempt = 1; html_url = 'https://example.invalid/123'
            head_sha = $caseData.sha; head_branch = 'main'; event = 'push'; conclusion = 'success'
        })} | ConvertTo-Json -Depth 4
    }
    if ($args[0] -eq 'api' -and $args[1] -like '*/git/ref/tags/*') {
        $sha = if ($caseData.test -eq 'bad-tag') { 'b' * 40 } else { $caseData.sha }
        return @{object = @{type = 'commit'; sha = $sha}} | ConvertTo-Json
    }
    if (($args[0..1] -join ' ') -eq 'release view') {
        return @{isDraft=$false; isPrerelease=($caseData.test -eq 'prerelease'); assets=@(1,2,3,4)} | ConvertTo-Json
    }
    if (($args[0..1] -join ' ') -notin 'run download','release download' -or $args[-2] -ne '--dir') {
        throw 'Unexpected gh command.'
    }
    $dir = $args[-1]
    New-Item -ItemType Directory -Path $dir | Out-Null
    foreach ($item in Get-ChildItem -LiteralPath artifact) {
        Copy-Item -LiteralPath (Get-LocalFixtureFile $item.FullName).FullName -Destination $dir
    }
    if ($caseData.test -eq 'bad-sha') {
        Set-Content -LiteralPath (Join-Path $dir 'SHA256SUMS.txt') -Value ('0' * 64)
    }
}

function Invoke-FixtureCli([string[]]$Arguments) {
    $caseData.calls.Add($Arguments[1])
    if ($Arguments[1] -eq 'upload') {
        if ($Arguments -notcontains '--dry-run') { throw 'Upload attempted without --dry-run.' }
        return '{}'
    }
    if ($Arguments[1] -ne 'find') { throw 'Unexpected Quicker command.' }
    if ($caseData.test -in 'default','verify-missing') {
        return '{"isSuccess":false,"errorCode":1,"message":"未找到符合条件的包","data":null}'
    }
    return @{isSuccess = $true; data = @{
        name = 'cea.deskroach'; version = $version
        downloadLinks = @('https://files.getquicker.net/offline-test.zip')
    }} | ConvertTo-Json -Depth 4
}

function Test-LocalRelease($Name, $Options, $Calls, $ExpectedError = '') {
    $caseData.test = $Name
    $caseData.calls.Clear()
    $message = ''
    try { & ./scripts/Release.ps1 @Options | Out-Null }
    catch { $message = $_.Exception.Message }
    if (($caseData.calls -join ',') -cne $Calls -or
        ($ExpectedError -and $message -notmatch $ExpectedError) -or (!$ExpectedError -and $message)) {
        throw "Failed $Name. CLI calls [$($caseData.calls -join ',')] Error [$message]"
    }
    Write-Host "PASS $Name"
}

$sandbox = [IO.Directory]::CreateTempSubdirectory('deskroach-ci-').FullName
$oldPath = $env:PATH
$oldSummary = $env:GITHUB_STEP_SUMMARY
Push-Location -LiteralPath $sandbox
try {
    # No fallback to real CLI programs, credentials, or the CI step summary.
    $env:PATH = $sandbox
    $env:GITHUB_STEP_SUMMARY = $null
    New-Item -ItemType Directory -Path scripts,quicker,target/release | Out-Null
    foreach ($name in 'Release.ps1','Package.ps1','Get-CiPackage.ps1') {
        $file = Get-LocalFixtureFile (Join-Path $repo "scripts/$name")
        Copy-Item -LiteralPath $file.FullName -Destination scripts
    }
    # Replace just the process and HTTP transports in this copy. Keep the
    # actual package layout, digest checks and dry-run command construction.
    $file = Get-LocalFixtureFile (Join-Path $repo 'quicker/Publish-QuickerDependency.ps1')
    $code = Get-Content -LiteralPath $file.FullName -Raw
    $code = $code -replace '(?ms)^function Invoke-DeskRoachCli\(.*?^}', ''
    $code = $code.Replace('Invoke-DeskRoachCli ', 'Invoke-FixtureCli ').Replace(
        '$client.GetByteArrayAsync($Uri).GetAwaiter().GetResult()', '$caseData.remote')
    if ($code -match 'Get-Command quicker|GetByteArrayAsync|Invoke-DeskRoachCli' -or
        !$code.Contains('$caseData.remote')) { throw 'Review the offline transport stubs.' }
    Set-Content -LiteralPath quicker/Publish-QuickerDependency.ps1 -Value $code
    Set-Content -LiteralPath Cargo.toml -Value "version = `"$version`""
    Set-Content -LiteralPath build.ps1 -Value '# The fixture is already built.'
    Copy-Item -LiteralPath $sample.FullName -Destination target/release/deskroach.exe
    $p = & ./scripts/Package.ps1 -Directory artifact
    $caseData.remote = [byte[]]@(1,2,3)
    Test-LocalRelease default @{Version=$version} 'find,upload'
    Test-LocalRelease bad-sha @{Version=$version} '' 'SHA256SUMS'
    Test-LocalRelease bad-version @{Version=($version + '1')} '' 'Requested version'
    Test-LocalRelease conflict @{Version=$version;Mode='Publish'} 'find' 'published ZIP differs'
    Test-LocalRelease bad-tag @{Version=$version;Mode='Verify'} '' 'exact local tag commit'
    Test-LocalRelease prerelease @{Version=$version;Mode='Verify'} '' 'Expected a public release'
    Test-LocalRelease verify-missing @{Version=$version;Mode='Verify'} 'find' 'No remote package'
    $zip = Get-LocalFixtureFile (Join-Path artifact $p.zip)
    $caseData.remote = [IO.File]::ReadAllBytes($zip.FullName)
    Test-LocalRelease verify @{Version=$version;Mode='Verify'} 'find'
} finally {
    $env:PATH = $oldPath
    $env:GITHUB_STEP_SUMMARY = $oldSummary
    Pop-Location
    $target = Get-Item -LiteralPath $sandbox
    if ($target.Parent.FullName -eq [IO.Path]::TrimEndingDirectorySeparator([IO.Path]::GetTempPath()) -and
        $target.Name.StartsWith('deskroach-ci-') -and !($target.Attributes -band 0x441400)) {
        Remove-Item -LiteralPath $target.FullName -Recurse -Force
    }
}
