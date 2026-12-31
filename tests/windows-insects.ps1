# Run against the build produced by build.ps1 -InsectPreview.
param([Parameter(Mandatory = $true)][string]$Exe)

$ErrorActionPreference = 'Stop'
$probe = Get-Item -LiteralPath (Join-Path $PSScriptRoot 'windows-probe.ps1')
if ($probe.Attributes -band 0x441400) { throw 'Expected a local test helper.' }
& $probe.FullName -Exe $Exe -Seconds 8 -InitialCount 2 -Run {
    param($child, $ctrl, $initial)
    $ant = $initial.Smallest
    $fly = $initial.Largest
    if ($fly -le $ant * 1.45 -or $fly -ge $ant * 1.85) {
        throw "Unexpected ant and fly widths ($ant and $fly)."
    }
    [DeskRoachProbe]::Command($child, $ctrl, 402)
    $null = Wait-DeskRoachState 1 -MinWidth ($ant - 1) -MaxWidth ($ant + 1)
    [DeskRoachProbe]::Command($child, $ctrl, 403)
    $null = Wait-DeskRoachState 1 -MinWidth ($fly - 1) -MaxWidth ($fly + 1)
    [DeskRoachProbe]::Command($child, $ctrl, 404)
    $null = Wait-DeskRoachState 8
    Write-Output "PASS preview pair, single ant, single fly and mixed population."
}
