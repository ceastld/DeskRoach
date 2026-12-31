#requires -Version 7.4
<#
.SYNOPSIS
Install the pinned Windows x64 release CLI and return the full path to quicker.exe.
.DESCRIPTION
Use a new directory under RUNNER_TEMP. The optional login is for disposable
GitHub-hosted runners. Run "& $cli logout" in an always() cleanup step.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$OutputDirectory,
    [switch]$Login
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# The assembly bundled in this release predates the release tag.
$tag = 'v0.1.1'
$sha256 = '9281585532e12cebea60792bf1dd6c3abfb987a86cc9ad66e86ab65eab2b7356'
$asset = 'quicker-win-x64.zip'

if (!$IsWindows) { throw 'The Quicker release CLI requires Windows.' }
if ($Login -and ($env:GITHUB_ACTIONS -cne 'true' -or $env:RUNNER_ENVIRONMENT -cne 'github-hosted')) {
    throw 'Use -Login only on a disposable GitHub-hosted runner.'
}
if ([string]::IsNullOrWhiteSpace($env:QUICKER_CLI_READ_TOKEN)) {
    throw 'QUICKER_CLI_READ_TOKEN must have read access to QuickerHub/quicker.'
}
if ($Login -and ([string]::IsNullOrWhiteSpace($env:QUICKER_USERNAME) -or
                 [string]::IsNullOrWhiteSpace($env:QUICKER_PASSWORD))) {
    throw 'Set QUICKER_USERNAME and QUICKER_PASSWORD for -Login.'
}

function Invoke-QuickerSetupTool([string]$Path, [string[]]$Arguments, [string]$Operation) {
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardInput = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $info.StandardInputEncoding = [Text.UTF8Encoding]::new($false)
    foreach ($arg in $Arguments) { $info.ArgumentList.Add($arg) }
    foreach ($name in 'QUICKER_CLI_READ_TOKEN','QUICKER_USERNAME','QUICKER_PASSWORD','GH_TOKEN','GITHUB_TOKEN') {
        [void]$info.Environment.Remove($name)
    }
    if ($Operation -eq 'download') {
        $info.Environment['GH_HOST'] = 'github.com'
        $info.Environment['GH_TOKEN'] = $env:QUICKER_CLI_READ_TOKEN
        $info.Environment['GH_PROMPT_DISABLED'] = '1'
    }
    $process = [Diagnostics.Process]::new()
    $process.StartInfo = $info
    try {
        if (!$process.Start()) { throw 'Not started' }
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        if ($Operation -eq 'login') { $process.StandardInput.WriteLine($env:QUICKER_PASSWORD) }
        $process.StandardInput.Close()
        if (!$process.WaitForExit(90000)) {
            $process.Kill($true)
            throw 'Timed out'
        }
        [void]$stderr.GetAwaiter().GetResult()
        if ($process.ExitCode -ne 0) { throw 'Command failed' }
        if ($Operation -eq 'help') { return $stdout.GetAwaiter().GetResult() }
    } catch {
        # Do not echo account details, arguments or remote error bodies in CI.
        throw "Quicker CLI $Operation failed."
    } finally {
        $process.Dispose()
    }
}

$destination = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
if (Test-Path -LiteralPath $destination) { throw 'OutputDirectory must be a new directory.' }
$gh = (Get-Command gh.exe -CommandType Application | Select-Object -First 1).Source
$archive = Join-Path $destination $asset
New-Item -ItemType Directory -Path $destination | Out-Null
try {
    Invoke-QuickerSetupTool $gh @('release','download',$tag,'--repo','QuickerHub/quicker',
        '--pattern',$asset,'--dir',$destination) 'download'
    if ((Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash -ne $sha256) {
        throw 'Quicker CLI archive SHA-256 mismatch.'
    }
    Expand-Archive -LiteralPath $archive -DestinationPath $destination
} finally {
    if (Test-Path -LiteralPath $archive -PathType Leaf) { Remove-Item -LiteralPath $archive -Force }
}

$bin = Join-Path $destination 'win-x64'
foreach ($file in 'quicker.exe','quicker.dll','quicker.deps.json','quicker.runtimeconfig.json') {
    if (!(Test-Path -LiteralPath (Join-Path $bin $file) -PathType Leaf)) { throw 'Incomplete Quicker CLI bundle.' }
}
$identity = [Reflection.AssemblyName]::GetAssemblyName((Join-Path $bin 'quicker.dll'))
if ($identity.Name -cne 'quicker' -or $identity.Version.ToString() -ne '0.1.0.0') {
    throw 'Unexpected Quicker CLI assembly.'
}
$cli = Join-Path $bin 'quicker.exe'
$help = Invoke-QuickerSetupTool $cli @('--help') 'help'
foreach ($required in 'quicker dep find','quicker dep upload','--password-stdin') {
    if (!$help.Contains($required)) { throw "Quicker CLI missing command or option: $required" }
}
if ($Login) {
    Invoke-QuickerSetupTool $cli @('login','--username',$env:QUICKER_USERNAME,'--password-stdin') 'login'
}
$cli
