param([Parameter(Mandatory = $true)][string]$Exe)

$ErrorActionPreference = 'Stop'
$probe = Get-Item -LiteralPath (Join-Path $PSScriptRoot 'windows-probe.ps1')
if ($probe.Attributes -band 0x441400) { throw 'Expected a local test helper.' }

if (-not ('DeskRoachWebProbe' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;

public static class DeskRoachWebProbe {
    delegate bool Visitor(IntPtr h, IntPtr unused);
    [DllImport("user32")] static extern bool EnumThreadWindows(int tid, Visitor visit, IntPtr arg);
    [DllImport("user32")] static extern int GetWindowThreadProcessId(IntPtr h, out int pid);
    [DllImport("user32", CharSet=CharSet.Unicode, ExactSpelling=true)]
    static extern int GetClassNameW(IntPtr h, StringBuilder name, int size);
    [DllImport("user32")] static extern int GetWindowLongW(IntPtr h, int key);
    [DllImport("user32")] static extern bool IsWindowVisible(IntPtr h);

    public static string Scan(Process child, IntPtr controller) {
        int pid;
        int thread = GetWindowThreadProcessId(controller, out pid);
        if (thread == 0 || child.HasExited || pid != child.Id)
            throw new Exception("Lost the test process.");
        string state = "absent";
        EnumThreadWindows(thread, delegate(IntPtr h, IntPtr unused) {
            int owner;
            if (GetWindowThreadProcessId(h, out owner) != thread || owner != child.Id) return true;
            var name = new StringBuilder(80);
            GetClassNameW(h, name, name.Capacity);
            if (name.ToString() != "DeskRoach.Web.1") return true;
            const int required = 0x80000 | 0x20 | 0x8000000; // layered, transparent, no activation
            state = !IsWindowVisible(h) ? "hidden" :
                (GetWindowLongW(h, -20) & required) == required ? "visible" : "bad styles";
            return false;
        }, IntPtr.Zero);
        return state;
    }
}
'@
}

& $probe.FullName -Exe $Exe -Seconds 30 -Run {
    param($child, $ctrl, $initial)
    function Wait-DeskRoachWeb([string]$Expected, [int]$TimeoutMs = 1500) {
        $clock = [Diagnostics.Stopwatch]::StartNew()
        do {
            $state = [DeskRoachWebProbe]::Scan($child, $ctrl)
            if ($state -eq $Expected) { return }
            Start-Sleep -Milliseconds 40
        } while ($clock.ElapsedMilliseconds -lt $TimeoutMs)
        throw "Expected web $Expected, found $state."
    }

    # Disable breeding and mouse avoidance, then select a single spider.
    foreach ($id in 6, 2, 101, 401, 13) { [DeskRoachProbe]::Command($child, $ctrl, $id) }
    $null = Wait-DeskRoachState 1 -MaxWidth ($initial.Smallest * 0.80)
    Wait-DeskRoachWeb absent
    [DeskRoachProbe]::Command($child, $ctrl, 14)
    Wait-DeskRoachWeb visible 15000
    Write-Output 'PASS manual web appears with click-through styles.'
    [DeskRoachProbe]::Command($child, $ctrl, 1)
    $null = Wait-DeskRoachState 0
    Wait-DeskRoachWeb absent
    [DeskRoachProbe]::Command($child, $ctrl, 1)
    $null = Wait-DeskRoachState 1
    Wait-DeskRoachWeb visible
    [DeskRoachProbe]::Command($child, $ctrl, 15)
    Wait-DeskRoachWeb absent
    $null = Wait-DeskRoachState 1
    Write-Output 'PASS pause, resume and clear the web while keeping the spider.'
}
