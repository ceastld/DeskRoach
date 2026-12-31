param([Parameter(Mandatory = $true)][string]$Exe)

$ErrorActionPreference = 'Stop'
$probe = Get-Item -LiteralPath (Join-Path $PSScriptRoot 'windows-probe.ps1')
if ($probe.Attributes -band 0x441400) { throw 'Expected a local test helper.' }
& $probe.FullName -Exe $Exe -Seconds 8 -Run {
    param($child, $ctrl, $initial)
    $moving = @{}
    for ($i = 0; $i -lt 20 -and $moving.Count -lt 3; $i++) {
        Start-Sleep -Milliseconds 60
        $current = [DeskRoachProbe]::Scan($child)
        foreach ($key in $initial.Centers.Keys) {
            if ($current.Centers.ContainsKey($key) -and $current.Centers[$key] -ne $initial.Centers[$key]) {
                $moving[$key] = $true
            }
        }
    }
    if ($moving.Count -ne 3) { throw "Only $($moving.Count)/3 sprites moved." }
    Write-Output 'PASS all three windows moved.'

    [DeskRoachProbe]::Command($child, $ctrl, 1)
    $null = Wait-DeskRoachState 0
    [DeskRoachProbe]::Command($child, $ctrl, 1)
    $null = Wait-DeskRoachState 3
    Write-Output 'PASS pause hides all sprites, resume restores three.'
    [DeskRoachProbe]::Command($child, $ctrl, 106)
    $null = Wait-DeskRoachState 6
    [DeskRoachProbe]::Command($child, $ctrl, 112)
    $null = Wait-DeskRoachState 12
    [DeskRoachProbe]::Command($child, $ctrl, 102)
    $null = Wait-DeskRoachState 2
    [DeskRoachProbe]::Command($child, $ctrl, 101)
    $standard = Wait-DeskRoachState 1
    [DeskRoachProbe]::Command($child, $ctrl, 200)
    $small = Wait-DeskRoachState 1 -MaxWidth ($standard.Width * 0.87)
    [DeskRoachProbe]::Command($child, $ctrl, 202)
    $large = Wait-DeskRoachState 1 -MinWidth ($standard.Width * 1.23)
    Write-Output "PASS counts 3 -> 6 -> 12 -> 2 -> 1, widths $($standard.Width) -> $($small.Width) -> $($large.Width) px."
    [DeskRoachProbe]::Command($child, $ctrl, 1)
    $null = Wait-DeskRoachState 0
    [DeskRoachProbe]::Command($child, $ctrl, 3)
    $null = Wait-DeskRoachState 1
    Write-Output 'PASS scatter wakes paused scene.'
}
