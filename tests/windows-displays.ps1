# Optional live check for two side-by-side Windows displays.
param([Parameter(Mandatory = $true)][string]$Exe)

$ErrorActionPreference = 'Stop'
$probe = Get-Item -LiteralPath (Join-Path $PSScriptRoot 'windows-probe.ps1')
if ($probe.Attributes -band 0x441400) { throw 'Expected a local test helper.' }

if (-not ('DeskRoachDisplays' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public static class DeskRoachDisplays {
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect {
        public int Left, Top, Right, Bottom;
        public bool Contains(long center) {
            int x = (int)(center >> 32), y = unchecked((int)center);
            return x >= Left && x < Right && y >= Top && y < Bottom;
        }
    }
    [StructLayout(LayoutKind.Sequential)] struct Point { public int x, y; }
    delegate bool Visitor(IntPtr monitor, IntPtr dc, ref Rect bounds, IntPtr data);
    [DllImport("user32")] static extern bool EnumDisplayMonitors(
        IntPtr dc, IntPtr clip, Visitor visit, IntPtr data);
    [DllImport("user32")] static extern bool GetCursorPos(out Point p);
    [DllImport("user32")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

    public static Rect[] Screens() {
        var result = new List<Rect>();
        if (!EnumDisplayMonitors(IntPtr.Zero, IntPtr.Zero,
            delegate(IntPtr monitor, IntPtr dc, ref Rect r, IntPtr data) {
                if (r.Left < r.Right && r.Top < r.Bottom && !result.Contains(r)) result.Add(r);
                return true;
            }, IntPtr.Zero)) throw new Exception("Cannot enumerate monitors.");
        result.Sort((a,b) => a.Left.CompareTo(b.Left));
        return result.ToArray();
    }
    public static int CursorScreen(Rect[] screens) {
        Point p;
        if (GetCursorPos(out p)) {
            long center = ((long)p.x << 32) | (uint)p.y;
            for (int i = 0; i < screens.Length; ++i)
                if (screens[i].Contains(center)) return i;
        }
        return -1;
    }
}
'@
}

# Use the same coordinate system for monitor bounds, cursor and the probe's
# GetWindowRect calls. Restore the host thread's previous DPI context on exit.
$oldDpi = [DeskRoachDisplays]::SetThreadDpiAwarenessContext([IntPtr](-4))
try {
    $screens = [DeskRoachDisplays]::Screens()
    if ($screens.Length -ne 2 -or $screens[0].Right -ne $screens[1].Left -or
        [Math]::Min($screens[0].Bottom, $screens[1].Bottom) - [Math]::Max($screens[0].Top, $screens[1].Top) -lt 200) {
        Write-Output 'SKIP requires two horizontally adjacent displays sharing a vertical edge of at least 200 px.'
        return
    }
    $startupScreen = [DeskRoachDisplays]::CursorScreen($screens)
    & $probe.FullName -Exe $Exe -Seconds 14 -Run {
        param($child, $ctrl, $initial)
        $nowScreen = [DeskRoachDisplays]::CursorScreen($screens)
        [DeskRoachProbe]::Command($child, $ctrl, 2) # ignore the pointer
        [DeskRoachProbe]::Command($child, $ctrl, 6) # disable breeding
        $seam = $screens[0].Right
        $crossed = $false
        $both = $false
        # A collision can deflect the first insect. Reset to retry, keeping
        # observations within each run so a reset cannot count as a crossing.
        for ($try = 0; $try -lt 3 -and -not ($crossed -and $both); $try++) {
            [DeskRoachProbe]::Command($child, $ctrl, 101)
            $null = Wait-DeskRoachState 1
            [DeskRoachProbe]::Command($child, $ctrl, 103)
            $previous = Wait-DeskRoachState 3
            $watch = [Diagnostics.Stopwatch]::StartNew()
            do {
                Start-Sleep -Milliseconds 18
                $current = [DeskRoachProbe]::Scan($child)
                if ($current.Visible -ne 3 -or $current.Centers.Count -ne 3) { continue }
                $left = $false
                $right = $false
                foreach ($h in $current.Centers.Keys) {
                    $pt = $current.Centers[$h]
                    if ($screens[0].Contains($pt)) { $left = $true }
                    if (-not $screens[1].Contains($pt)) { continue }
                    $right = $true
                    if (-not $previous.Centers.ContainsKey($h)) { continue }
                    $last = $previous.Centers[$h]
                    $x0 = $last -shr 32
                    $x1 = $pt -shr 32
                    if (-not $crossed -and $screens[0].Contains($last) -and
                        $x0 -lt $seam -and $x1 -ge $seam -and $x1 - $x0 -lt $current.Largest) {
                        $crossed = $true
                        Write-Output "PASS same HWND $h crossed left to right, x $x0 -> $x1 at seam $seam."
                    }
                }
                $both = $both -or ($left -and $right)
                $previous = $current
            } while ($watch.ElapsedMilliseconds -lt 1600 -and -not ($crossed -and $both))
        }
        if (-not $both) { throw 'Did not see visible sprite centers on both screens at once.' }
        if (-not $crossed) { throw 'Did not observe the same sprite crossing the shared edge.' }
        Write-Output 'PASS simultaneous visible sprites on both displays.'

        [DeskRoachProbe]::Command($child, $ctrl, 8) # single screen
        [DeskRoachProbe]::Command($child, $ctrl, 101)
        $null = Wait-DeskRoachState 1
        [DeskRoachProbe]::Command($child, $ctrl, 103)
        $single = Wait-DeskRoachState 3
        $screen = -1
        foreach ($pt in $single.Centers.Values) {
            if ($screens[0].Contains($pt)) { $index = 0 }
            elseif ($screens[1].Contains($pt)) { $index = 1 }
            else { throw 'Single-screen reset spawned an insect off screen.' }
            if ($screen -ge 0 -and $index -ne $screen) { throw 'Single-screen reset still used both displays.' }
            $screen = $index
        }
        if ($startupScreen -ge 0 -and $startupScreen -eq $nowScreen -and $screen -ne $startupScreen) {
            throw 'Single-screen mode did not return to the startup display.'
        }
        Write-Output "PASS single-screen mode restored all three sprites on display $($screen+1)."
    }
} finally {
    if ($oldDpi -ne [IntPtr]::Zero) {
        [void][DeskRoachDisplays]::SetThreadDpiAwarenessContext($oldDpi)
    }
}
