# Run against the single-spider preview build.
param([Parameter(Mandatory = $true)][string]$Exe)

$ErrorActionPreference = 'Stop'
$probe = Get-Item -LiteralPath (Join-Path $PSScriptRoot 'windows-probe.ps1')
if ($probe.Attributes -band 0x441400) { throw 'Expected a local test helper.' }
& $probe.FullName -Exe $Exe -Seconds 8 -InitialCount 1 -Run {
    param($child, $ctrl, $initial)
    [DeskRoachProbe]::Command($child, $ctrl, 400)
    $roach = Wait-DeskRoachState 1 -MinWidth ($initial.Width * 1.9) -MaxWidth ($initial.Width * 3.4)
    [DeskRoachProbe]::Command($child, $ctrl, 401)
    # A new spider is a new size draw, not necessarily the original adult.
    $null = Wait-DeskRoachState 1 -MinWidth ($roach.Width * 0.29) -MaxWidth ($roach.Width * 0.53)
    [DeskRoachProbe]::Command($child, $ctrl, 404)
    $null = Wait-DeskRoachState 8
    Write-Output "PASS single spider ($($initial.Width)), roach ($($roach.Width)), spider, mixed."
}
