# Exercise only the test process that windows-probe launches and verifies.
param([Parameter(Mandatory = $true)][string]$Exe)

$ErrorActionPreference = 'Stop'
$probe = Get-Item -LiteralPath (Join-Path $PSScriptRoot 'windows-probe.ps1')
if ($probe.Attributes -band 0x441400) { throw 'Expected a local test helper.' }
& $probe.FullName -Exe $Exe -Seconds 15 -Run {
    param($child, $ctrl, $initial)
    [DeskRoachProbe]::Command($child, $ctrl, 6)
    [DeskRoachProbe]::Command($child, $ctrl, 2)
    [DeskRoachProbe]::Command($child, $ctrl, 401)
    # The probe sums three window widths. Each has four pixels of padding
    # plus rounding, so allow a small margin around the body-length ratios.
    # A rare large adult can have a body length of up to 34 logical pixels.
    $spiders = Wait-DeskRoachState 3 -MinWidth ($initial.Width * 0.30) -MaxWidth ($initial.Width * 0.54)
    [DeskRoachProbe]::Command($child, $ctrl, 402)
    $ants = Wait-DeskRoachState 3 -MinWidth ($initial.Width * 0.105) -MaxWidth ($initial.Width * 0.17)
    [DeskRoachProbe]::Command($child, $ctrl, 403)
    $flies = Wait-DeskRoachState 3 -MinWidth ($initial.Width * 0.197) -MaxWidth ($initial.Width * 0.25)
    Write-Output "PASS species widths $($initial.Width) -> $($spiders.Width) -> $($ants.Width) -> $($flies.Width)"
    [DeskRoachProbe]::Command($child, $ctrl, 404)
    $mixed = Wait-DeskRoachState 8
    if ($mixed.Largest -lt 1.8*$mixed.Smallest) {throw 'Expected more than one body size.'}
    Write-Output 'PASS mixed population of eight'
    [DeskRoachProbe]::Command($child, $ctrl, 411)
    $null = Wait-DeskRoachState 9
    Write-Output 'PASS add one spider without replacing group'
    [DeskRoachProbe]::Command($child, $ctrl, 400)
    $null = Wait-DeskRoachState 3 -MinWidth ($initial.Width * 0.94)
    [DeskRoachProbe]::Command($child, $ctrl, 10)
    [DeskRoachProbe]::Command($child, $ctrl, 11)
    Start-Sleep -Milliseconds 300
    $null = Wait-DeskRoachState 3
    [DeskRoachProbe]::Command($child, $ctrl, 12)
    $null = Wait-DeskRoachState 2
    Write-Output 'PASS simulated death leaves a removable body and two live insects'
}
