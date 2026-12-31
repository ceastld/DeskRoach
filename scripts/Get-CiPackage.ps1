#requires -Version 7.4
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [string]$Directory = 'target/publication'
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-StrictMode -Version Latest
Push-Location (Join-Path $PSScriptRoot '..')
try {
    if (Test-Path -LiteralPath $Directory) { throw 'Download into a fresh directory.' }
    $sha = git rev-parse HEAD
    $endpoint = "repos/{owner}/{repo}/actions/workflows/ci.yml/runs?event=push&branch=main&head_sha=$sha&status=success&per_page=1"
    $runs = (gh api $endpoint | ConvertFrom-Json).workflow_runs
    if (!$runs -or $runs[0].head_sha -cne $sha -or $runs[0].conclusion -cne 'success' -or
        $runs[0].event -cne 'push' -or $runs[0].head_branch -cne 'main') {
        throw "Wait for a successful Windows CI push build of $sha on main."
    }
    $run = $runs[0]
    Write-Host "Downloading $($run.html_url), attempt $($run.run_attempt)"
    gh run download $run.id --name "deskroach-windows-x64-$($run.run_attempt)" --dir $Directory
    $p = & ./scripts/Package.ps1 -Verify -Directory $Directory
    if ($p.version -cne $Version) { throw 'Requested version does not match Cargo and EXE.' }
    if ($env:GITHUB_STEP_SUMMARY) {
        "[Source CI]($($run.html_url)) / $sha / $Version" >> $env:GITHUB_STEP_SUMMARY
        "EXE SHA-256 $($p.exeSha256)" >> $env:GITHUB_STEP_SUMMARY
        "ZIP SHA-256 $($p.zipSha256)" >> $env:GITHUB_STEP_SUMMARY
    }
    $p
} finally {
    Pop-Location
}
