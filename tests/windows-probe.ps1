# Shared launcher. Only the PID created below may receive test commands.
param(
    [Parameter(Mandatory = $true)][string]$Exe,
    [Parameter(Mandatory = $true)][ValidateRange(2, 120)][int]$Seconds,
    [ValidateRange(1, 12)][int]$InitialCount = 3,
    [Parameter(Mandatory = $true)][scriptblock]$Run
)

$ErrorActionPreference = 'Stop'
if ($Exe -notmatch '^[a-z]:[\\/]' -or $Exe -notmatch '\.exe$' -or
    $Exe -match '[\\/](?:OneDrive[^\\/]*|Dropbox|iCloud[^\\/]*)[\\/]') {
    throw 'Supply an absolute path to a local .exe.'
}
$target = Get-Item -LiteralPath $Exe
if ($target.PSIsContainer -or ($target.Attributes -band 0x441400) -or
    [IO.DriveInfo]::new($target.PSDrive.Root).DriveType -eq [IO.DriveType]::Network) {
    throw 'Expected a regular local executable.'
}

if (-not ('DeskRoachProbe' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Text;
using System.Diagnostics;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public class DeskRoachProbe {
    delegate bool Visitor(IntPtr h, IntPtr unused);
    [StructLayout(LayoutKind.Sequential)] struct Point { public int x, y; }
    [StructLayout(LayoutKind.Sequential)] struct Rect { public int left, top, right, bottom; }
    [DllImport("user32")] static extern bool EnumThreadWindows(int tid, Visitor fn, IntPtr unused);
    [DllImport("user32")] static extern int GetWindowThreadProcessId(IntPtr h, out int owner);
    [DllImport("user32", CharSet=CharSet.Unicode, ExactSpelling=true)] static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
    [DllImport("user32")] static extern int GetWindowLongW(IntPtr h, int key);
    [DllImport("user32")] static extern bool GetWindowRect(IntPtr h, out Rect r);
    [DllImport("user32")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32")] static extern IntPtr WindowFromPoint(Point p);
    [DllImport("user32")] static extern bool PostMessageW(IntPtr h, int msg, IntPtr w, IntPtr l);

    const string Test = "DeskRoach.Control.1.Test";
    const int Styles = 0x80000 | 0x8000000 | 0x20 | 0x80 | 8;
    public IntPtr Control;
    public int Visible, GoodStyles, ClickThrough, Width;
    public int Smallest = Int32.MaxValue, Largest;
    public Dictionary<IntPtr, long> Centers = new Dictionary<IntPtr, long>();

    static string ClassOf(IntPtr h, int pid) {
        int owner;
        if (GetWindowThreadProcessId(h, out owner) == 0 || owner != pid) return "";
        var s = new StringBuilder(128);
        GetClassNameW(h, s, s.Capacity);
        return s.ToString();
    }

    public static DeskRoachProbe Scan(Process p) {
        p.Refresh();
        if (p.HasExited) throw new Exception("Premature exit: " + p.ExitCode);
        var result = new DeskRoachProbe();
        foreach (ProcessThread t in p.Threads) {
            EnumThreadWindows(t.Id, delegate(IntPtr h, IntPtr unused) {
                string cls = ClassOf(h, p.Id);
                if (cls == Test) result.Control = h;
                Rect r;
                if (cls != "DeskRoach.Sprite.1" || !GetWindowRect(h, out r)) return true;
                var pt = new Point { x = (r.left + r.right) / 2, y = (r.top + r.bottom) / 2 };
                result.Centers[h] = ((long)pt.x << 32) | (uint)pt.y;
                int side = r.right - r.left;
                result.Width += side;
                result.Smallest = Math.Min(result.Smallest, side);
                result.Largest = Math.Max(result.Largest, side);
                if (IsWindowVisible(h)) result.Visible++;
                if ((GetWindowLongW(h, -20) & Styles) == Styles) result.GoodStyles++;
                var hit = WindowFromPoint(pt);
                if (hit != IntPtr.Zero && ClassOf(hit, p.Id) == "") result.ClickThrough++;
                return true;
            }, IntPtr.Zero);
        }
        return result;
    }

    public static void Command(Process p, IntPtr h, int id) {
        if (p.HasExited || h == IntPtr.Zero || ClassOf(h, p.Id) != Test)
            throw new Exception("Not the test controller.");
        bool sent = id == 1
            ? PostMessageW(h, 0x8001, new IntPtr(1), new IntPtr(0x202))
            : PostMessageW(h, 0x111, new IntPtr(id), IntPtr.Zero);
        if (!sent) throw new Exception("Command failed: " + id);
    }
}
'@
}

function Wait-DeskRoachState {
    param([int]$Count, [double]$MinWidth = -1, [double]$MaxWidth = 1e8, [int]$TimeoutMs = 900)
    $timer = [Diagnostics.Stopwatch]::StartNew()
    do {
        $s = [DeskRoachProbe]::Scan($child)
        if ($s.Control -ne [IntPtr]::Zero -and $s.Centers.Count -eq $Count -and
            $s.Visible -eq $Count -and $s.GoodStyles -eq $Count -and
            $s.Width -gt $MinWidth -and $s.Width -lt $MaxWidth) { return $s }
        Start-Sleep -Milliseconds 25
    } while ($timer.ElapsedMilliseconds -lt $TimeoutMs)
    throw "Expected $Count sprites, width in ($MinWidth,$MaxWidth). Found $($s.Centers.Count), visible $($s.Visible), styles $($s.GoodStyles), width $($s.Width), controller $($s.Control)."
}

$ctrl = [IntPtr]::Zero
$child = Start-Process -FilePath $target.FullName -ArgumentList '--test-seconds',"$Seconds" -PassThru -WindowStyle Hidden
try {
    $initial = Wait-DeskRoachState -Count $InitialCount -TimeoutMs 2300
    if ($child.MainModule.FileName -ne $target.FullName) { throw 'Process path mismatch.' }
    $ctrl = $initial.Control
    if ($initial.ClickThrough -ne $InitialCount) { throw "WindowFromPoint passed $($initial.ClickThrough)/$InitialCount." }
    Write-Output "PASS PID $($child.Id), $InitialCount visible, all five styles and click-through."
    & $Run $child $ctrl $initial
    [DeskRoachProbe]::Command($child, $ctrl, 4)
    if (-not $child.WaitForExit(1200) -or $child.ExitCode -ne 0) { throw 'Clean command exit failed.' }
    Write-Output 'PASS command exit, status 0.'
} finally {
    # If an assertion failed, prefer a normal exit before the safety timer.
    if (-not $child.HasExited -and $ctrl -ne [IntPtr]::Zero) {
        try { [DeskRoachProbe]::Command($child, $ctrl, 4) } catch { Write-Verbose $_ }
    }
    if (-not $child.HasExited -and -not $child.WaitForExit(2000)) {
        $check = Get-Process -Id $child.Id -ErrorAction SilentlyContinue
        if ($check -and $check.StartTime -eq $child.StartTime -and
            $check.MainModule.FileName -eq $target.FullName -and -not $child.HasExited) {
            Stop-Process -InputObject $child -Force
        }
    }
    $child.Dispose()
}
