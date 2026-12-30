<#
.SYNOPSIS
Checks that meiga.exe moves the text that scrolls instead of drawing it again,
that the window always shows what it should, and that it draws fewer frames
while the output goes by too fast to read.

.DESCRIPTION
Starts meiga.exe with its frame log (--trace-frames) and, in its terminal, a
PowerShell script that writes to the screen one step at a time, when this
check tells it to. The script shows a steady cursor while it writes, and hides
it at the end of each step. The check reads the log and the pixels of the
window as Windows composes them (PrintWindow), and checks that (ADR 0060):

- each line more on a full screen scrolls the window, and composes and
  presents only a small part of it;
- so do the lines in a scrolling region, between rows that stay;
- and a program that writes all its rows again, one row higher or lower;
- with a part of the window out of the screen, and with a menu over the
  terminal, whose rows do not move then, the window is right too;
- while a program writes as fast as it can, the frames come every 100 ms, at
  most, and the last lines are on the screen at the end.

After each step, what the window shows has to be what the framebuffer has:
Windows asks to paint all of it again, and nothing changes; and what the
framebuffer has, what meiga draws when it draws everything: it is minimized
and restored, and nothing changes either.

Do not use the mouse nor the keyboard while it runs: the frames come at their
usual pace while the user does something in the window. It needs PowerShell 7
(pwsh) in the PATH, for the script in the terminal.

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
public static extern uint GetDpiForWindow(IntPtr window);

[DllImport("user32.dll")]
public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool PrintWindow(IntPtr window, IntPtr dc, uint flags);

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

// The pixels of the client area of the window, as Windows composes them
// (PW_CLIENTONLY and PW_RENDERFULLCONTENT): 0x00RRGGBB, row after row, from
// the top. Null if Windows does not give them.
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
    if (PrintWindow(window, dc, 3)) {
        pixels = new int[width * height];
        Marshal.Copy(bits, pixels, 0, pixels.Length);
        for (int i = 0; i < pixels.Length; i++) { pixels[i] &= 0xFFFFFF; }
    }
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
$WM_LBUTTONDOWN = 0x0201
$WM_LBUTTONUP = 0x0202
$WM_RBUTTONDOWN = 0x0204
$WM_RBUTTONUP = 0x0205
$SM_CXSCREEN = 0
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
    # row higher, and then one row lower, with the tenth one on another
    # background, as the line of the cursor of an editor, which stays in its
    # place.
    {
        $out.Write($show)
        foreach ($first in 400..407 + 406..399) {
            $text = ($first..($first + $rows - 2) | ForEach-Object {
                    $line = Get-Line $_
                    if ($_ -eq $first + 9) { "`e[44m" + $line.Replace("`e[m", "`e[K`e[m") } else { "$line`e[K" }
                }) -join "`r`n"
            $out.Write("`e[?2026h`e[H$text`e[?2026l")
            Start-Sleep -Milliseconds 80
        }
        $out.Write("`e[${rows};1H$hide")
    },
    # With a part of the window out of the screen, with a menu open, and with
    # the panel of the explorer.
    { $out.Write($show); Write-Lines 500 6; $out.Write($hide) },
    { $out.Write($show); Write-Lines 550 6; $out.Write($hide) },
    { $out.Write($show); Write-Lines 600 6; $out.Write($hide) },
    # As fast as it can, for more than a second and a half.
    {
        $block = ((700..1699 | ForEach-Object { Get-Line $_ }) -join "`r`n") + "`r`n"
        $clock = [Diagnostics.Stopwatch]::StartNew()
        while ($clock.ElapsedMilliseconds -lt 1600) { $out.Write($block) }
        $out.Write("`e[7mthe end`e[m$hide")
    }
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

    # The lines of the log, as objects. meiga writes each line at once.
    function Get-Log {
        if (-not (Test-Path -LiteralPath $log)) { return }
        Get-Content -LiteralPath $log | ConvertFrom-Csv
    }

    # Waits until meiga has written nothing for 0.4 s, more than 10 frame
    # intervals, and returns the lines that it wrote after the first $From.
    function Wait-Quiet([int]$From) {
        $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
        $count = -1
        $since = [DateTime]::UtcNow
        while ($true) {
            $lines = @(Get-Log)
            if ($lines.Count -ne $count) {
                $count = $lines.Count
                $since = [DateTime]::UtcNow
            }
            elseif (([DateTime]::UtcNow - $since).TotalMilliseconds -ge 400) {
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

    # Below the bar, whose buttons can change under the pointer: the tab bar
    # has 40 pixels at 100 %, and at most two rows.
    function Compare-Picture($Before, $After) {
        $top = [Math]::Min([int]($Before.Height / 5), 160)
        $api::Difference($Before.Pixels, $After.Pixels, $Before.Width, $top)
    }

    # Whether the window shows what the framebuffer has, and the framebuffer
    # has what meiga draws when it draws everything.
    function Test-Picture([string]$After) {
        $shown = Get-Picture
        if ($api::Colours($shown.Pixels, $shown.Width, [int]($shown.Height / 5)) -lt 20) {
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
        while (-not $api::IsIconic($window)) { Start-Sleep -Milliseconds 20 }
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
    # composed and presented a small part of it. A line can come with the one
    # before it, in the same frame, on a busy machine. Only one frame can
    # compose much more, the first one, if it does not have the text of the
    # step before.
    function Test-Scrolled($Frames, [string]$What) {
        $scrolled = @($Frames | Where-Object { [long]$_.scrolled -gt 0 })
        if ($scrolled.Count -lt 4) {
            Show-Lines $Frames
            throw "With $What, only $($scrolled.Count) frames scrolled the window."
        }
        $whole = @($Frames | Where-Object { 4 * [long]$_.composed -gt [long]$_.width * [long]$_.height })
        if ($whole.Count -gt 1) {
            Show-Lines $Frames
            throw "With $What, $($whole.Count) frames composed more than a quarter of the window."
        }
        foreach ($frame in $scrolled) {
            $all = [long]$frame.width * [long]$frame.height
            if (4 * [long]$frame.composed -gt $all -or 4 * [long]$frame.pixels -gt $all) {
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

    # 4. All the rows again, one row higher, and then one row lower.
    $frames = Invoke-Step 'write all the rows again'
    $count, $share = Test-Scrolled $frames 'all the rows written again'
    Test-Picture 'After writing all the rows again'
    Write-Host "OK: and all the rows written again one row higher, or lower: $count of $($frames.Count) frames, $share %."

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
    # tab at 36. A click on the text closes both.
    $scale = $api::GetDpiForWindow($window) / 96
    $client = [Meiga.Tools.ScrollCheck+RECT]::new()
    $null = $api::GetClientRect($window, [ref]$client)
    # Whether something was drawn after a click there.
    function Send-Click([int]$X, [int]$Y, [switch]$Right) {
        $start = @(Get-Log).Count
        $at = [IntPtr]::new(($Y -shl 16) -bor $X)
        $down, $up, $button = if ($Right) { $WM_RBUTTONDOWN, $WM_RBUTTONUP, 2 } else { $WM_LBUTTONDOWN, $WM_LBUTTONUP, 1 }
        $null = $api::PostMessageW($window, $down, [UIntPtr]::new($button), $at)
        $null = $api::PostMessageW($window, $up, [UIntPtr]::Zero, $at)
        [bool](Wait-Quiet $start | Where-Object kind -EQ 'frame')
    }
    foreach ($cover in 'the menu of the tab', 'the panel of the explorer') {
        $right = $cover -eq 'the menu of the tab'
        $x = if ($right) { 60 } else { 18 }
        if (-not (Send-Click ([int]($x * $scale)) ([int](20 * $scale)) -Right:$right)) { throw "$cover did not open." }
        $frames = Invoke-Step "write lines below $cover"
        if (-not $frames -or ($frames | Where-Object { [long]$_.scrolled -gt 0 -or [long]$_.composed -lt [long]$_.pixels })) {
            Show-Lines $frames
            throw "With $cover over the terminal, its rows moved, or nothing was drawn."
        }
        if (-not (Send-Click ($client.Right - 80) ($client.Bottom - 60))) { throw "$cover did not close." }
        Test-Picture "After some lines with $cover open"
        Write-Host "OK: with $cover over the terminal, its rows do not move, and the window is right once it closes ($($frames.Count) frames)."
    }

    # 7. As fast as it can. The user has not touched the window for a second.
    Start-Sleep -Milliseconds 1100
    $frames = Invoke-Step 'write as fast as it can'
    $times = @($frames | ForEach-Object { [double]::Parse($_.time_ms, [cultureinfo]::InvariantCulture) })
    $slow = @($frames | Where-Object { [double]::Parse($_.interval_ms, [cultureinfo]::InvariantCulture) -ge 100 })
    $seconds = ($times[-1] - $times[0]) / 1000
    # Ten per second, the ones that come before it knows, and a margin for
    # the end of the output.
    $most = 10 * $seconds + 8
    if ($slow.Count -lt 5 -or $frames.Count -gt $most) {
        Show-Lines $frames
        throw "In $($seconds.ToString('0.0', [cultureinfo]::InvariantCulture)) s of output as fast as possible there were $($frames.Count) frames, $($slow.Count) of them with a longer interval."
    }
    Test-Picture 'After writing as fast as it can'
    Write-Host "OK: while the output goes by too fast to read, the frames come every 100 ms: $($frames.Count) in $($seconds.ToString('0.0', [cultureinfo]::InvariantCulture)) s."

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
