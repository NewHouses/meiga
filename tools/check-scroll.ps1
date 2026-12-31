<#
.SYNOPSIS
Checks that meiga.exe moves the text that scrolls instead of drawing it again,
that the window always shows what it should, and that it draws fewer frames
while the output goes by too fast to read.

.DESCRIPTION
Starts meiga.exe with its frame log (--trace-frames) and, in its terminal, a
PowerShell script that writes to the screen one step at a time, when this
check tells it to. The script shows a steady cursor while it writes, unless it
writes as fast as it can, and hides it at the end of each step. The check reads
the log and the pixels that the window has (from its device context: with
PrintWindow, meiga would paint them again), and checks that (ADR 0060):

- each line more on a full screen scrolls the window, and composes and
  presents only a small part of it;
- so do the lines in a scrolling region, between rows that stay;
- and a program that writes all its rows again, one row lower or higher;
- with a part of the window out of the screen, and with a menu or the panel of
  the explorer over the terminal, whose rows do not move then, nor in the
  frame in which it closes, the window is right too;
- while a program writes as fast as it can, the frames come every 100 ms, at
  most, and the last lines are on the screen at the end;
- with a tooltip over the terminal, the one of the button that opens a tab or
  the one of a link above a region that scrolls, it is as with the menu.

After each step, what the window shows has to be what the framebuffer has:
Windows asks to paint all of it again, and nothing changes; and what the
framebuffer has, what meiga draws when it draws everything: it is minimized
and restored, and nothing changes either.

Do not use the mouse nor the keyboard while it runs: the frames come at their
usual pace while the user does something in the window, and the check moves
the pointer of the system, out of the window and, for the tooltips, to what
has them; it puts it back at the end. Where Windows does not let a program
move it, as with the client of the Remote Desktop minimized, it says that it
did not check the tooltips. It needs PowerShell 7 (pwsh) in the PATH, for the
script in the terminal.

If a check fails, the script ends meiga.exe and keeps the frame log.

.PARAMETER Path
The executable to check. Defaults to target\release\meiga.exe.

.PARAMETER TimeoutSeconds
How long to wait for the window, for each step, and for the process to end.
#>
[CmdletBinding()]
param(
    [string]$Path,

    [ValidateRange(1, 600)]
    [int]$TimeoutSeconds = 15
)

# Windows PowerShell 5.1 can read this file but not run it: tell how to run
# it with PowerShell 7. tools/check-powershell.ps1 checks that this works.
if ($PSVersionTable.PSVersion.Major -lt 7) {
    $command = "pwsh -File $(Resolve-Path -Relative $PSCommandPath)"
    if ($PSBoundParameters.Count -gt 0) { $command += ' <the same parameters>' }
    Write-Host "This script needs PowerShell 7. Run it with: $command" -ForegroundColor Yellow
    exit 1
}

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

# Not in param(): there, Windows PowerShell 5.1 leaves $PSScriptRoot empty and
# fails before the check above.
if (-not $Path) {
    $Path = Join-Path $PSScriptRoot '..\target\release\meiga.exe'
}
$Path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path)
if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
    throw "$Path does not exist. Build it first with: cargo build --release"
}
$exe = Split-Path -Leaf $Path

if (-not ('Meiga.Tools.ScrollCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name ScrollCheck -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct RECT { public int Left, Top, Right, Bottom; }

[StructLayout(LayoutKind.Sequential)]
public struct POINT { public int X, Y; }

[StructLayout(LayoutKind.Sequential)]
struct BITMAPINFOHEADER {
    public uint Size; public int Width, Height; public ushort Planes, BitCount;
    public uint Compression, SizeImage; public int XPelsPerMeter, YPelsPerMeter;
    public uint ClrUsed, ClrImportant;
}

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool ShowWindowAsync(IntPtr window, int command);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsIconic(IntPtr window);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetWindowRect(IntPtr window, out RECT rect);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetClientRect(IntPtr window, out RECT rect);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool InvalidateRect(IntPtr window, IntPtr rect, [MarshalAs(UnmanagedType.Bool)] bool erase);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool PostMessageW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);

[DllImport("user32.dll")]
public static extern int GetSystemMetrics(int index);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool ClientToScreen(IntPtr window, ref POINT point);

[DllImport("user32.dll")]
public static extern IntPtr WindowFromPoint(POINT point);

[DllImport("user32.dll")]
public static extern IntPtr GetAncestor(IntPtr window, uint which);

[DllImport("user32.dll")]
public static extern IntPtr MonitorFromPoint(POINT point, uint which);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetCursorPos(out POINT point);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetCursorPos(int x, int y);

[DllImport("user32.dll")]
public static extern uint GetDpiForWindow(IntPtr window);

[DllImport("user32.dll")]
public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

[DllImport("user32.dll")]
public static extern uint GetWindowThreadProcessId(IntPtr window, IntPtr process);

[DllImport("kernel32.dll", SetLastError = true)]
static extern IntPtr OpenThread(uint access, [MarshalAs(UnmanagedType.Bool)] bool inherit, uint id);

[DllImport("kernel32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool CloseHandle(IntPtr handle);

[DllImport("kernel32.dll", SetLastError = true)]
static extern uint SuspendThread(IntPtr thread);

[DllImport("kernel32.dll")]
static extern uint ResumeThread(IntPtr thread);

[DllImport("kernel32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool GetThreadContext(IntPtr thread, IntPtr context);

[DllImport("user32.dll")]
static extern IntPtr GetDC(IntPtr window);

[DllImport("user32.dll")]
static extern int ReleaseDC(IntPtr window, IntPtr dc);

[DllImport("gdi32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool BitBlt(IntPtr target, int x, int y, int width, int height, IntPtr source, int left, int top, uint operation);

[DllImport("gdi32.dll")]
static extern IntPtr CreateCompatibleDC(IntPtr dc);

[DllImport("gdi32.dll")]
static extern IntPtr CreateDIBSection(IntPtr dc, ref BITMAPINFOHEADER header, uint usage, out IntPtr bits, IntPtr section, uint offset);

[DllImport("gdi32.dll")]
static extern IntPtr SelectObject(IntPtr dc, IntPtr bitmap);

[DllImport("gdi32.dll")]
static extern bool DeleteObject(IntPtr bitmap);

[DllImport("gdi32.dll")]
static extern bool DeleteDC(IntPtr dc);

[DllImport("gdi32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool GdiFlush();

// Suspends a thread, and returns its handle, for Resume.
public static IntPtr Suspend(uint thread) {
    // THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT
    IntPtr handle = OpenThread(0x0002 | 0x0008, false, thread);
    if (handle == IntPtr.Zero) { throw new System.ComponentModel.Win32Exception(); }
    if (SuspendThread(handle) == uint.MaxValue) {
        CloseHandle(handle);
        throw new System.ComponentModel.Win32Exception();
    }
    // SuspendThread does not wait until the thread stops; reading its context
    // does: 1232 bytes on x64, aligned to 16, with CONTEXT_CONTROL as its
    // ContextFlags.
    IntPtr memory = Marshal.AllocHGlobal(1232 + 16);
    IntPtr context = new IntPtr((memory.ToInt64() + 15) & ~15L);
    Marshal.WriteInt32(context, 0x30, 0x00100001);
    bool stopped = GetThreadContext(handle, context);
    Marshal.FreeHGlobal(memory);
    if (!stopped) {
        Resume(handle);
        throw new System.ComponentModel.Win32Exception();
    }
    return handle;
}

public static void Resume(IntPtr handle) {
    ResumeThread(handle);
    CloseHandle(handle);
}

// The pixels that the client area of the window has, which are the ones that
// DWM shows: 0x00RRGGBB, row after row, from the top. Null if Windows does
// not give them.
public static int[] Capture(IntPtr window, out int width, out int height) {
    RECT rect;
    width = 0;
    height = 0;
    if (!GetClientRect(window, out rect)) { return null; }
    width = rect.Right - rect.Left;
    height = rect.Bottom - rect.Top;
    if (width <= 0 || height <= 0) { return null; }
    var header = new BITMAPINFOHEADER();
    header.Size = (uint)Marshal.SizeOf(typeof(BITMAPINFOHEADER));
    header.Width = width;
    // Negative: from the top row.
    header.Height = -height;
    header.Planes = 1;
    header.BitCount = 32;
    IntPtr dc = CreateCompatibleDC(IntPtr.Zero);
    IntPtr bits;
    IntPtr bitmap = CreateDIBSection(dc, ref header, 0, out bits, IntPtr.Zero, 0);
    if (bitmap == IntPtr.Zero) { DeleteDC(dc); return null; }
    IntPtr previous = SelectObject(dc, bitmap);
    int[] pixels = null;
    IntPtr shown = GetDC(window);
    // SRCCOPY
    if (shown != IntPtr.Zero && BitBlt(dc, 0, 0, width, height, shown, 0, 0, 0x00CC0020)) {
        GdiFlush();
        pixels = new int[width * height];
        Marshal.Copy(bits, pixels, 0, pixels.Length);
        for (int i = 0; i < pixels.Length; i++) { pixels[i] &= 0xFFFFFF; }
    }
    if (shown != IntPtr.Zero) { ReleaseDC(window, shown); }
    SelectObject(dc, previous);
    DeleteObject(bitmap);
    DeleteDC(dc);
    return pixels;
}

// Where two pictures of the same width differ, from the row "top" down, or
// null if they are the same.
public static string Difference(int[] before, int[] after, int width, int top) {
    if (before.Length != after.Length) { return "they have different sizes"; }
    int count = 0, left = int.MaxValue, right = -1, first = -1, last = -1;
    for (int i = top * width; i < before.Length; i++) {
        if (before[i] == after[i]) { continue; }
        count++;
        left = Math.Min(left, i % width);
        right = Math.Max(right, i % width);
        if (first < 0) { first = i / width; }
        last = i / width;
    }
    if (count == 0) { return null; }
    return count + " pixels, from (" + left + ", " + first + ") to (" + right + ", " + last + ")";
}

// How many colours the pixels have from the row "top" down, up to 100.
public static int Colours(int[] pixels, int width, int top) {
    var seen = new System.Collections.Generic.HashSet<int>();
    for (int i = top * width; i < pixels.Length && seen.Count < 100; i++) { seen.Add(pixels[i]); }
    return seen.Count;
}
'@
}
$api = [Meiga.Tools.ScrollCheck]

$SW_MINIMIZE = 6
$SW_RESTORE = 9
# SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS
$SWP_MOVE_ONLY = 0x0001 -bor 0x0004 -bor 0x0010 -bor 0x4000
$HWND_TOPMOST = [IntPtr]::new(-1)
# SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE
$SWP_ORDER_ONLY = 0x0001 -bor 0x0002 -bor 0x0010
$WM_LBUTTONDOWN = 0x0201
$WM_LBUTTONUP = 0x0202
$WM_RBUTTONDOWN = 0x0204
$WM_RBUTTONUP = 0x0205
$SM_CYSCREEN = 1

# The script that runs in the terminal. Each time the check sets the event
# <Name>-go, it writes the next step and sets <Name>-done.
$program = @'
param([Parameter(Mandatory)][string]$Name)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$go = [Threading.EventWaitHandle]::OpenExisting("$Name-go")
$done = [Threading.EventWaitHandle]::OpenExisting("$Name-done")
$out = [Console]::Out
$rows = [Console]::WindowHeight
$columns = [Console]::WindowWidth
# A steady block for the cursor, which never blinks.
$show = "`e[2 q`e[?25h"
$hide = "`e[?25l"
# The line of a number: in one of six colours, and of a length of its own.
function Get-Line([int]$Number) {
    $text = "line $Number " + ('some words ' * ($Number * 7 % 9))
    "`e[3$(1 + $Number % 6)m" + $text.Substring(0, [Math]::Min($text.Length, $columns - 1)) + "`e[m"
}
# Some lines, slowly: a frame for each one.
function Write-Lines([int]$From, [int]$Count) {
    foreach ($number in $From..($From + $Count - 1)) {
        $out.Write("`r`n" + (Get-Line $number))
        Start-Sleep -Milliseconds 80
    }
}
$steps = @(
    # A full screen, with some history.
    { $out.Write("$show`e[2J`e[H" + ((1..($rows + 5) | ForEach-Object { Get-Line $_ }) -join "`r`n") + $hide) },
    { $out.Write($show); Write-Lines 200 8; $out.Write($hide) },
    # A title and a status that stay, and a region that scrolls between them.
    {
        $out.Write("$show`e[1;1Hthe title`e[K`e[$($rows - 1);1Hthe status`e[K`e[${rows};1Hand its second row`e[K")
        $out.Write("`e[3;$($rows - 3)r`e[$($rows - 3);1H")
        Write-Lines 300 8
        $out.Write("`e[r`e[${rows};1H$hide")
    },
    # All the rows but the last one, again and again, at once, each time one
    # row lower, and then one row higher, with the fourth one on another
    # background, as the line of the cursor of an editor, which stays in its
    # place.
    {
        $out.Write($show)
        foreach ($first in 411..400 + 401..408) {
            $text = ($first..($first + $rows - 2) | ForEach-Object {
                    $line = Get-Line $_
                    if ($_ -eq $first + 3) { "`e[44m" + $line.Replace("`e[m", "`e[K`e[m") } else { "$line`e[K" }
                }) -join "`r`n"
            $out.Write("`e[?2026h`e[H$text`e[?2026l")
            Start-Sleep -Milliseconds 80
        }
        $out.Write("`e[${rows};1H$hide")
    },
    # With a part of the window out of the screen.
    { $out.Write($show); Write-Lines 500 6; $out.Write($hide) },
    # With a menu open, and, at once, three lines more above, as it closes:
    # the text goes down, from below the menu. And the same with the panel of
    # the explorer.
    { $out.Write($show); Write-Lines 550 6; $out.Write($hide) },
    { $out.Write("$show`e[H`eM`eM`eM$((560..562 | ForEach-Object { Get-Line $_ }) -join "`r`n")`e[${rows};1H$hide") },
    { $out.Write($show); Write-Lines 600 6; $out.Write($hide) },
    { $out.Write("$show`e[H`eM`eM`eM$((610..612 | ForEach-Object { Get-Line $_ }) -join "`r`n")`e[${rows};1H$hide") },
    # As fast as it can, for more than two seconds.
    {
        $block = ((700..1699 | ForEach-Object { Get-Line $_ }) -join "`r`n") + "`r`n"
        $clock = [Diagnostics.Stopwatch]::StartNew()
        while ($clock.ElapsedMilliseconds -lt 2200) { $out.Write($block) }
        $out.Write("`e[7mthe end`e[m$hide")
    },
    # With the tooltip of a button over the first rows, as with the menu.
    { $out.Write($show); Write-Lines 650 6; $out.Write($hide) },
    { $out.Write("$show`e[H`eM`eM`eM$((660..662 | ForEach-Object { Get-Line $_ }) -join "`r`n")`e[${rows};1H$hide") },
    # A link in the first row, which stays, and the other ones in a region
    # that scrolls, below its tooltip.
    { $out.Write("$show`e[1;1H`e]8;;https://example.com/`e\a link`e]8;;`e\`e[K`e[2;${rows}r`e[${rows};1H$hide") },
    { $out.Write($show); Write-Lines 670 6; $out.Write($hide) },
    { $out.Write("$show`e[2;1H`eM`eM`eM$((680..682 | ForEach-Object { Get-Line $_ }) -join "`r`n")`e[r`e[${rows};1H$hide") }
)
foreach ($step in $steps) {
    if (-not $go.WaitOne(60000)) { exit 1 }
    & $step
    $null = $done.Set()
}
# Until the window closes, which ends this script.
$null = $go.WaitOne()
'@

$name = "meiga-check-scroll-$PID"
$log = Join-Path ([IO.Path]::GetTempPath()) "$name.csv"
$script = Join-Path ([IO.Path]::GetTempPath()) "$name.ps1"
Set-Content -LiteralPath $script -Value $program -Encoding utf8NoBOM
# Folders of its own instead of the ones of the user, as in
# tools\check-present.ps1: the default configuration, and no saved session.
$appdata = Join-Path ([IO.Path]::GetTempPath()) "$name-appdata"
$null = New-Item -ItemType Directory -Force -Path $appdata
$localappdata = Join-Path ([IO.Path]::GetTempPath()) "$name-local"
$null = New-Item -ItemType Directory -Force -Path $localappdata
$go = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-go")
$done = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-done")

# As per monitor (v2), the same as meiga, the size of the window is in pixels,
# as in its log.
$previousDpi = $api::SetThreadDpiAwarenessContext([IntPtr]::new(-4))

# Where the pointer of the system is, to put it back at the end; or nothing
# if Windows does not let a program read it, as with the client of the
# Remote Desktop minimized: then the check cannot show the tooltips.
$pointer = [Meiga.Tools.ScrollCheck+POINT]::new()
if (-not $api::GetCursorPos([ref]$pointer)) { $pointer = $null }

# Puts the window above the other ones, without activating it, as
# tools\check-theme.ps1: another one would get the pointer.
function Set-OnTop {
    if (-not $api::SetWindowPos($window, $HWND_TOPMOST, 0, 0, 0, 0, $SWP_ORDER_ONLY)) {
        throw "Could not put the window of $exe above the other ones: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# Moves the pointer of the system to the point ($X, $Y) of the client area,
# which has to be on the window, and not under another one.
function Set-Pointer([int]$X, [int]$Y) {
    $point = [Meiga.Tools.ScrollCheck+POINT]::new()
    $point.X, $point.Y = $X, $Y
    if (-not $api::ClientToScreen($window, [ref]$point)) {
        throw "Could not read where the window of $exe is."
    }
    # GA_ROOT: the window of the point, not a child of it.
    if ($api::GetAncestor($api::WindowFromPoint($point), 2) -ne $window) {
        throw "Another window covers the point ($X, $Y) of the window of $exe."
    }
    if (-not $api::SetCursorPos($point.X, $point.Y)) {
        throw "Could not move the pointer: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# Moves the pointer of the system out of the window, to the first place next
# to it that is on a monitor: above it, on its left, on its right or below
# it. Without a pointer, there is nothing to move.
function Move-Out {
    if ($null -eq $pointer) { return }
    $rect = [Meiga.Tools.ScrollCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect)) {
        throw "Could not read where the window of $exe is."
    }
    $middleX = [int][Math]::Floor(($rect.Left + $rect.Right) / 2)
    $middleY = [int][Math]::Floor(($rect.Top + $rect.Bottom) / 2)
    foreach ($place in @($middleX, ($rect.Top - 20)), @(($rect.Left - 20), $middleY),
        @(($rect.Right + 20), $middleY), @($middleX, ($rect.Bottom + 20))) {
        $point = [Meiga.Tools.ScrollCheck+POINT]::new()
        $point.X, $point.Y = $place
        # MONITOR_DEFAULTTONULL: zero out of the monitors.
        if ($api::MonitorFromPoint($point, 0) -eq [IntPtr]::Zero) { continue }
        if ($api::GetAncestor($api::WindowFromPoint($point), 2) -eq $window) { continue }
        if ($api::SetCursorPos($point.X, $point.Y)) { return }
    }
    throw "There is no place on a monitor next to the window of $exe for the pointer."
}

$info = [Diagnostics.ProcessStartInfo]::new($Path)
$info.UseShellExecute = $false
$info.Environment['APPDATA'] = $appdata
$info.Environment['LOCALAPPDATA'] = $localappdata
foreach ($argument in '--trace-frames', $log, 'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive',
    '-ExecutionPolicy', 'Bypass', '-File', $script, '-Name', $name) {
    $info.ArgumentList.Add($argument)
}
$process = $null
$passed = $false
try {
    $process = [Diagnostics.Process]::Start($info)
    $idle = try { $process.WaitForInputIdle($TimeoutSeconds * 1000) } catch { $false }
    if (-not $idle) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) before it opened its window."
        }
        throw "$exe did not open its window within $TimeoutSeconds s."
    }
    $process.Refresh()
    $window = $process.MainWindowHandle
    # Nothing of the window under the pointer of the system.
    Move-Out
    # The tab bar has 40 pixels at 100 %.
    $scale = $api::GetDpiForWindow($window) / 96
    $bar = [int][Math]::Ceiling(40 * $scale)

    # The lines of the log, as objects. meiga writes each line at once.
    function Get-Log {
        if (-not (Test-Path -LiteralPath $log)) { return }
        Get-Content -LiteralPath $log | ConvertFrom-Csv
    }

    # Waits until meiga has written nothing for $For milliseconds, by default
    # four times the longest interval between frames, and returns the lines
    # that it wrote after the first $From.
    function Wait-Quiet([int]$From, [int]$For = 400) {
        $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
        $count = -1
        $since = [DateTime]::UtcNow
        while ($true) {
            $lines = @(Get-Log)
            if ($lines.Count -ne $count) {
                $count = $lines.Count
                $since = [DateTime]::UtcNow
            }
            elseif (([DateTime]::UtcNow - $since).TotalMilliseconds -ge $For) {
                return $lines | Select-Object -Skip $From
            }
            if ([DateTime]::UtcNow -gt $deadline) {
                throw "$exe kept writing frames for $TimeoutSeconds s."
            }
            Start-Sleep -Milliseconds 50
        }
    }

    # Tells the script in the terminal to write its next step, waits until it
    # has written it, and returns the frames that it made.
    function Invoke-Step([string]$What) {
        $start = @(Get-Log).Count
        $null = $go.Set()
        if (-not $done.WaitOne($TimeoutSeconds * 1000)) {
            if ($process.HasExited) {
                throw "$exe ended with exit code $($process.ExitCode) before the script in its terminal could $What."
            }
            throw "The script in the terminal did not $What within $TimeoutSeconds s."
        }
        @(Wait-Quiet $start | Where-Object kind -EQ 'frame')
    }

    function Show-Lines($Lines) {
        $Lines | Select-Object -Last 40 | Format-Table frame, time_ms, kind, cause, interval_ms, rects, pixels, composed, scrolled, areas -AutoSize | Out-Host
    }

    function Get-Picture {
        $width = $height = 0
        $pixels = $api::Capture($window, [ref]$width, [ref]$height)
        if (-not $pixels) { throw "Windows did not give the pixels of the window of $exe." }
        [pscustomobject]@{ Width = $width; Height = $height; Pixels = $pixels }
    }

    # Below the tab bar, whose buttons can change under the pointer.
    function Compare-Picture($Before, $After) {
        $api::Difference($Before.Pixels, $After.Pixels, $Before.Width, $bar)
    }

    # Whether the window shows what the framebuffer has, and the framebuffer
    # has what meiga draws when it draws everything.
    function Test-Picture([string]$After) {
        $shown = Get-Picture
        if ($api::Colours($shown.Pixels, $shown.Width, $bar) -lt 20) {
            throw "$After, the window does not show the text."
        }
        $start = @(Get-Log).Count
        $null = $api::InvalidateRect($window, [IntPtr]::Zero, $false)
        $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
        while (-not (Get-Log | Select-Object -Skip $start | Where-Object kind -EQ 'paint')) {
            if ([DateTime]::UtcNow -gt $deadline) { throw "$After, the window was not painted when it was asked to." }
            Start-Sleep -Milliseconds 50
        }
        Start-Sleep -Milliseconds 50
        $difference = Compare-Picture $shown (Get-Picture)
        if ($difference) { throw "$After, the window did not show what the framebuffer had: $difference." }

        $start = @(Get-Log).Count
        $null = $api::ShowWindowAsync($window, $SW_MINIMIZE)
        $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
        while (-not $api::IsIconic($window)) {
            if ([DateTime]::UtcNow -gt $deadline) { throw "$After, the window was not minimized within $TimeoutSeconds s." }
            Start-Sleep -Milliseconds 20
        }
        $null = $api::ShowWindowAsync($window, $SW_RESTORE)
        $lines = @(Wait-Quiet $start)
        if (-not ($lines | Where-Object kind -EQ 'compose')) {
            Show-Lines $lines
            throw "$After, restoring the window did not compose all of it."
        }
        $difference = Compare-Picture $shown (Get-Picture)
        if ($difference) { throw "$After, the window did not show what meiga draws when it draws everything: $difference." }
    }

    # That enough of the frames scrolled the window, and each of those ones
    # composed and presented a small part of it, less than a third. On a busy
    # machine, some lines can come in the same frame, up to four. Only one
    # frame can compose more, as the first one does if it does not have the
    # text of the step before.
    function Test-Scrolled($Frames, [string]$What) {
        $scrolled = @($Frames | Where-Object { [long]$_.scrolled -gt 0 })
        if ($scrolled.Count -lt 4) {
            Show-Lines $Frames
            throw "With $What, only $($scrolled.Count) frames scrolled the window."
        }
        $whole = @($Frames | Where-Object { 3 * [long]$_.composed -gt [long]$_.width * [long]$_.height })
        if ($whole.Count -gt 1) {
            Show-Lines $Frames
            throw "With $What, $($whole.Count) frames composed more than a third of the window."
        }
        foreach ($frame in $scrolled) {
            $all = [long]$frame.width * [long]$frame.height
            if (3 * [long]$frame.composed -gt $all -or 3 * [long]$frame.pixels -gt $all) {
                Show-Lines $Frames
                throw "With $What, a frame that scrolled the window composed $($frame.composed) pixels and presented $($frame.pixels), of $all."
            }
        }
        $share = ($scrolled | ForEach-Object { 100 * [long]$_.composed / ([long]$_.width * [long]$_.height) } | Measure-Object -Average).Average
        $scrolled.Count, $share.ToString('0.0', [cultureinfo]::InvariantCulture)
    }

    # 1. A full screen.
    $null = Invoke-Step 'fill the screen'
    Test-Picture 'With a full screen'
    Write-Host 'OK: the window shows a full screen of text.'

    # 2. Some lines more, one at a time.
    $frames = Invoke-Step 'write some lines more'
    $count, $share = Test-Scrolled $frames 'a line more each time'
    Test-Picture 'After some lines more'
    Write-Host "OK: a line more scrolls the window: $count of $($frames.Count) frames, which composed $share % of it on average."

    # 3. In a scrolling region.
    $frames = Invoke-Step 'scroll a region'
    $count, $share = Test-Scrolled $frames 'a scrolling region'
    Test-Picture 'After scrolling a region'
    Write-Host "OK: so do the lines in a scrolling region, between rows that stay: $count of $($frames.Count) frames, $share %."

    # 4. All the rows again, one row lower, and then one row higher.
    $frames = Invoke-Step 'write all the rows again'
    $count, $share = Test-Scrolled $frames 'all the rows written again'
    Test-Picture 'After writing all the rows again'
    Write-Host "OK: and all the rows written again one row lower, or higher: $count of $($frames.Count) frames, $share %."

    # 5. A third of the window out of the screen, on its left and below.
    $rect = [Meiga.Tools.ScrollCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect)) { throw "Could not read where the window of $exe is." }
    $width, $height = ($rect.Right - $rect.Left), ($rect.Bottom - $rect.Top)
    $bottom = $api::GetSystemMetrics($SM_CYSCREEN)
    $null = $api::SetWindowPos($window, [IntPtr]::Zero, -[int]($width / 3), $bottom - [int](2 * $height / 3), 0, 0, $SWP_MOVE_ONLY)
    Start-Sleep -Milliseconds 300
    $frames = Invoke-Step 'write lines out of the screen'
    $null = $api::SetWindowPos($window, [IntPtr]::Zero, $rect.Left, $rect.Top, 0, 0, $SWP_MOVE_ONLY)
    Start-Sleep -Milliseconds 300
    Test-Picture 'After some lines with a part of the window out of the screen'
    $count = @($frames | Where-Object { [long]$_.scrolled -gt 0 }).Count
    Write-Host "OK: with a part of the window out of the screen, the window is right too ($count of $($frames.Count) frames scrolled it)."

    # 6. With something over the terminal: the menu of the tab, which opens
    # with a right click on it, and the panel of the explorer, with a click on
    # its button. At 100 %, the button is at 4 pixels from the left, and the
    # tab at 36. A click on the text closes both. They open twice: the second
    # time, they close in the same frame in which the text goes down: the
    # thread of the window stops until the terminal has it.
    $client = [Meiga.Tools.ScrollCheck+RECT]::new()
    $null = $api::GetClientRect($window, [ref]$client)
    function Send-Click([int]$X, [int]$Y, [switch]$Right) {
        $at = [IntPtr]::new(($Y -shl 16) -bor $X)
        $down, $up, $button = if ($Right) { $WM_RBUTTONDOWN, $WM_RBUTTONUP, 2 } else { $WM_LBUTTONDOWN, $WM_LBUTTONUP, 1 }
        $null = $api::PostMessageW($window, $down, [UIntPtr]::new($button), $at)
        $null = $api::PostMessageW($window, $up, [UIntPtr]::Zero, $at)
    }
    # Whether something was drawn after the line $From of the log, once
    # nothing is for $For milliseconds.
    function Test-Drawn([int]$From, [int]$For = 400) {
        [bool](Wait-Quiet $From $For | Where-Object kind -EQ 'frame')
    }
    # The script in the terminal writes below $Cover, which $Open opens and
    # $Close closes: its rows do not move, and the window is right. A tooltip
    # opens some time after the pointer stops, 400 ms by default.
    function Test-Covered([string]$Cover, [scriptblock]$Open, [scriptblock]$Close) {
        $start = @(Get-Log).Count
        & $Open
        if (-not (Test-Drawn $start 1000)) { throw "$Cover did not open." }
        $frames = Invoke-Step "write lines below $Cover"
        if (-not $frames -or ($frames | Where-Object { [long]$_.scrolled -gt 0 -or [long]$_.composed -lt [long]$_.pixels })) {
            Show-Lines $frames
            throw "With $Cover over the terminal, its rows moved, or nothing was drawn."
        }
        $start = @(Get-Log).Count
        & $Close
        if (-not (Test-Drawn $start)) { throw "$Cover did not close." }
        Test-Picture "After some lines with $Cover open"

        $start = @(Get-Log).Count
        & $Open
        if (-not (Test-Drawn $start 1000)) { throw "$Cover did not open again." }
        $start = @(Get-Log).Count
        $stopped = $api::Suspend($thread)
        try {
            & $Close
            $null = Invoke-Step "write lines above as $Cover closes"
        }
        finally { $api::Resume($stopped) }
        if (-not (Test-Drawn $start)) { throw "$Cover did not close with the lines above." }
        Test-Picture "After some lines above as $Cover closed"
        Write-Host "OK: with $Cover over the terminal, its rows do not move, and the window is right once it closes ($($frames.Count) frames), also in the frame in which the text goes down."
    }
    $thread = $api::GetWindowThreadProcessId($window, [IntPtr]::Zero)
    $barY = [int](20 * $scale)
    $closeOnText = { Send-Click ($client.Right - 80) ($client.Bottom - 60) }
    Test-Covered 'the menu of the tab' { Send-Click ([int](60 * $scale)) $barY -Right } $closeOnText
    Test-Covered 'the panel of the explorer' { Send-Click ([int](18 * $scale)) $barY } $closeOnText

    # 7. As fast as it can. The user has not touched the window for a second.
    Start-Sleep -Milliseconds 1100
    $frames = Invoke-Step 'write as fast as it can'
    $times = @($frames | ForEach-Object { [double]::Parse($_.time_ms, [cultureinfo]::InvariantCulture) })
    $intervals = @($frames | ForEach-Object { [double]::Parse($_.interval_ms, [cultureinfo]::InvariantCulture) })
    # How many frames say that the next one has to wait, and how many of the
    # next ones did not. The first frames come at their usual pace, more of
    # them the longer the output takes to go fast.
    $slow = $early = 0
    for ($index = 0; $index -lt $frames.Count; $index++) {
        if ($intervals[$index] -lt 100) { continue }
        $slow++
        if ($index + 1 -lt $frames.Count -and $times[$index + 1] - $times[$index] -lt 90) { $early++ }
    }
    $seconds = (($times[-1] - $times[0]) / 1000).ToString('0.0', [cultureinfo]::InvariantCulture)
    if ($slow -lt 5 -or $early) {
        Show-Lines $frames
        throw "In $seconds s of output as fast as possible, $slow of $($frames.Count) frames had a longer interval, and $early came before it."
    }
    Test-Picture 'After writing as fast as it can'
    Write-Host "OK: while the output goes by too fast to read, the frames come every 100 ms: $slow of $($frames.Count) in $seconds s."

    # 8. With a tooltip over the terminal, which shows while the pointer of
    # the system stays on what has it. At 100 %, the button that opens a tab
    # is a square of 28 pixels, 280 from the left, after the only tab; and the
    # text starts 8 pixels from the left and 48 from the top.
    if ($null -ne $pointer) {
        Set-OnTop
        Test-Covered 'the tooltip of the button that opens a tab' { Set-Pointer ([int](294 * $scale)) $barY } { Move-Out }
        $null = Invoke-Step 'write a link'
        Test-Covered 'the tooltip of a link' { Set-Pointer ([int](20 * $scale)) ([int](56 * $scale)) } { Move-Out }
    }
    else {
        Write-Host 'Not checked here: the tooltips over the terminal. They need the pointer of the system, which Windows does not let a program move.'
    }

    # CloseMainWindow sends WM_CLOSE, as the X button does.
    if (-not $process.CloseMainWindow()) {
        throw "Could not ask the window of $exe to close."
    }
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after its window was asked to close."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0."
    }
    Write-Host 'OK: it ends with exit code 0 when its window closes.'
    $passed = $true
}
finally {
    if ($null -ne $pointer) { $null = $api::SetCursorPos($pointer.X, $pointer.Y) }
    $null = $api::SetThreadDpiAwarenessContext($previousDpi)
    if ($process) {
        if (-not $process.HasExited) {
            $process.Kill()
        }
        $process.Dispose()
    }
    $go.Dispose()
    $done.Dispose()
    Remove-Item -LiteralPath $script -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $appdata -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $localappdata -Recurse -Force -ErrorAction SilentlyContinue
    if ($passed) {
        Remove-Item -LiteralPath $log -ErrorAction SilentlyContinue
    }
    elseif (Test-Path -LiteralPath $log) {
        Write-Host "The frame log is in $log"
    }
}
