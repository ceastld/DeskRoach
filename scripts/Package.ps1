#requires -Version 7.4
# Freeze a normal x64 build or verify the four files from a CI artifact.
[CmdletBinding()]
param(
    [switch]$Verify,
    [string]$Directory = 'target/publication'
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $commit = git rev-parse HEAD
    if ($LASTEXITCODE -or $commit -cnotmatch '^[0-9a-f]{40}$') { throw 'Cannot resolve HEAD.' }
    $manifest = Get-Item -LiteralPath 'Cargo.toml'
    if ($manifest.Attributes -band 0x441400) { throw 'Expected a local Cargo manifest.' }
    $version = [regex]::Match([IO.File]::ReadAllText($manifest.FullName),
        '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"').Groups[1].Value
    if (!$version) { throw 'Expected a three-part Cargo version.' }
    $entry = 'DeskRoach.exe'
    $zip = "cea.deskroach.$version.zip"
    $exe = Join-Path $Directory $entry
    if (!$Verify) {
        if (Test-Path -LiteralPath $Directory) { throw 'Use a new directory for each build.' }
        & ./build.ps1 | Out-Host
        New-Item -ItemType Directory -Path $Directory -ErrorAction Stop | Out-Null
        Copy-Item -LiteralPath 'target/release/deskroach.exe' -Destination $exe
    } else {
        $dir = Get-Item -LiteralPath $Directory
        if ($dir.Attributes -band 0x441400) { throw 'Expected a local staging directory.' }
        $files = @(Get-ChildItem -LiteralPath $Directory -Force)
        if ($files.Count -ne 4) { throw 'Expected exactly four release files.' }
        foreach ($f in $files) {
            if ($f.PSIsContainer -or ($f.Attributes -band 0x441400) -or
                $f.Name -cnotin @($entry, $zip, 'release.json', 'SHA256SUMS.txt')) {
                throw 'Unexpected file in release directory.'
            }
        }
    }

    # Pack also checks the embedded name, x64 architecture and existing ZIP.
    $pkg = & ./quicker/Publish-QuickerDependency.ps1 -Mode Pack -Exe $exe -OutputDirectory $Directory |
        ConvertFrom-Json
    if ($pkg.version -cne $version) { throw 'EXE and Cargo versions differ.' }
    $record = [ordered]@{
        version=$version; commit=$commit; platform='windows-x64'
        exe=$entry; exeSha256=$pkg.exeSha256; zip=$zip; zipSha256=$pkg.zipSha256
    }
    $texts = @{
        'release.json' = ($record | ConvertTo-Json -Compress) + "`n"
        'SHA256SUMS.txt' = "$($pkg.exeSha256)  $entry`n$($pkg.zipSha256)  $zip`n"
    }
    foreach ($name in $texts.Keys) {
        $path = Join-Path $Directory $name
        if ($Verify) {
            if ((Get-Content -LiteralPath $path -Raw) -cne $texts[$name]) {
                throw "$name does not match the build or source revision."
            }
        } else {
            Set-Content -LiteralPath $path -Value $texts[$name] -Encoding utf8NoBOM -NoNewline
        }
    }
    [pscustomobject]$record
} finally {
    Pop-Location
}
