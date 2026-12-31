param([Parameter(Mandatory = $true)][string]$Exe)

$ErrorActionPreference = 'Stop'
$probe = Get-Item -LiteralPath (Join-Path $PSScriptRoot 'windows-probe.ps1')
if ($probe.Attributes -band 0x441400) { throw 'Expected a local test helper.' }
& $probe.FullName -Exe $Exe -Seconds 22 -Run {
    param($child, $ctrl, $initial)
    # Manual pairing must also work when automatic breeding is off.
    [DeskRoachProbe]::Command($child, $ctrl, 6)   # disable auto
    [DeskRoachProbe]::Command($child, $ctrl, 2)   # ignore the pointer
    [DeskRoachProbe]::Command($child, $ctrl, 306) # cap at six
    [DeskRoachProbe]::Command($child, $ctrl, 103) # start with three adults
    [DeskRoachProbe]::Command($child, $ctrl, 7)   # pair now

    $egg = Wait-DeskRoachState 4 -TimeoutMs 8500
    if ($egg.Smallest -ge 0.55 * $initial.Smallest) {
        throw 'The fourth window did not look like an egg case.'
    }
    Write-Output "PASS egg case appeared ($($egg.Smallest) px) alongside three adults."

    # Six windows can briefly include a case and only two hatchlings.
    # Wait for the last hatch and verify that no small case window remains.
    $null = Wait-DeskRoachState 6 -TimeoutMs 7200
    Start-Sleep -Milliseconds 950
    $hatched = Wait-DeskRoachState 6
    if ($hatched.Smallest -lt 0.55 * $initial.Smallest) {
        throw 'An egg case remained after hatching.'
    }
    Write-Output 'PASS case replaced by three nymph windows, total six.'

    [DeskRoachProbe]::Command($child, $ctrl, 1)
    $null = Wait-DeskRoachState 0
    [DeskRoachProbe]::Command($child, $ctrl, 1)
    $null = Wait-DeskRoachState 6
    [DeskRoachProbe]::Command($child, $ctrl, 6) # re-enable auto
    [DeskRoachProbe]::Command($child, $ctrl, 101)
    $null = Wait-DeskRoachState 1
    Write-Output 'PASS pause, resume and reset to a single adult after hatching.'
}
