<#
.SYNOPSIS
Checks the tabs of meiga.exe in a column on the left of the window: where they
and the terminal go, what each change draws, and what the edge of the column
and the settings page write in config.toml.

.DESCRIPTION
Starts meiga.exe with its frame log (--trace-frames), with an APPDATA and a
LOCALAPPDATA of its own, where config.toml puts the tabs in a column. In the
first tab, a PowerShell script does one step at a time, when this check tells
it to, and reports it in a file; the other tabs, which the check opens, run it
too, only to have a title. The check posts mouse and key messages to the
window, at the places of the bar, the column and the settings page, which it
computes as meiga does (ADR 0066 and ADR 0069), and reads the pixels that the
window has, as check-config.ps1 does. It checks that (subphase 10.4):

- the window opens with the tabs in the column, which has the colour of the
  bar, and with the terminal on its right, with the cells that fit there;
  while nothing changes, nothing is drawn;
- the button +, in the bar, next to the one of the explorer, opens each tab
  below the last one; the pointer on a tab draws only its row of the column,
  and a click shows the tab;
- a tab that the pointer drags below another one takes its place when the
  button goes up, and only the column is drawn meanwhile;
- on the edge of the column, the pointer is a double arrow; dragged, the edge
  changes the width of the column, and the terminal goes with it; when the
  button goes up, the width goes to config.toml, at a scale of 100 %, and not
  before; Esc puts it back, and writes nothing;
- the settings page gives each tab a second line, for its folder, and writes
  it in config.toml; two clicks at the same point of the button + of the width
  of the column change it twice, although the column moves the page; the
  folder that the program of a hidden tab says draws nothing out of the row of
  that tab;
- in a window too low for the tabs, the wheel scrolls them from one end to
  the other, with the pointer on the column, and the button above them, a tab;
  only the column is drawn;
- the settings page puts the tabs in the bar and in the column again, at once,
  and only that value changes in config.toml; the terminal has the cells that
  fit each time;
- closing the window ends the programs of its tabs, and meiga.exe with exit
  code 0.

As check-tabbar.ps1 does, the check moves the pointer out of the window,
posts its messages while the thread of the window is suspended, and does not
count on the highlights that the pointer makes staying.

It needs PowerShell 7 (pwsh) in the PATH, for the scripts in the terminal.

If a check fails, the script ends meiga.exe and keeps the frame log and the
reports of the script.

.PARAMETER Path
The executable to check. Defaults to target\release\meiga.exe.

.PARAMETER TimeoutSeconds
How long to wait for the window, for each step, and for the processes to
end.
#>
[CmdletBinding()]
param(
    [string]$Path,

    [ValidateRange(1, 600)]
    [int]$TimeoutSeconds = 10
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

if (-not ('Meiga.Tools.VerticalTabsCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name VerticalTabsCheck -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct RECT { public int Left, Top, Right, Bottom; }

[StructLayout(LayoutKind.Sequential)]
public struct POINT { public int X, Y; }

[StructLayout(LayoutKind.Sequential)]
public struct MSG { public IntPtr hwnd; public uint message; public UIntPtr wParam; public IntPtr lParam; public uint time; public int x, y; }

[StructLayout(LayoutKind.Sequential)]
struct BITMAPINFOHEADER {
    public uint Size; public int Width, Height; public ushort Planes, BitCount;
    public uint Compression, SizeImage; public int XPelsPerMeter, YPelsPerMeter;
    public uint ClrUsed, ClrImportant;
}

[DllImport("user32.dll")]
public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);

[DllImport("kernel32.dll")]
public static extern uint GetCurrentThreadId();

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool PeekMessageW(out MSG message, IntPtr window, uint first, uint last, uint remove);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool AttachThreadInput(uint thread, uint to, [MarshalAs(UnmanagedType.Bool)] bool attach);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetKeyboardState(byte[] state);

[DllImport("user32.dll")]
public static extern IntPtr GetKeyboardLayout(uint thread);

[DllImport("user32.dll")]
public static extern uint MapVirtualKeyExW(uint code, uint type, IntPtr layout);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetClientRect(IntPtr window, out RECT rect);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetWindowRect(IntPtr window, out RECT rect);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsZoomed(IntPtr window);

[DllImport("user32.dll")]
public static extern int GetSystemMetricsForDpi(int index, uint dpi);

[DllImport("user32.dll")]
public static extern uint GetDpiForWindow(IntPtr window);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetCursorPos(out POINT point);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetCursorPos(int x, int y);

[DllImport("user32.dll")]
public static extern IntPtr GetCursor();

[DllImport("user32.dll", SetLastError = true)]
public static extern IntPtr LoadCursorW(IntPtr instance, IntPtr name);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool ScreenToClient(IntPtr window, ref POINT point);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool ClientToScreen(IntPtr window, ref POINT point);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool PostMessageW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);

[DllImport("user32.dll")]
public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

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

// Posts messages to a window: each one is three numbers, the message, its
// wParam and its lParam. The thread of the window is suspended meanwhile,
// so it reads all of them before the input that Windows makes: a thread
// reads the posted messages first. If `state` is not null, the thread of
// the window gets it as its key state, which this thread shares: the key
// state changes as the thread reads its input, so it is set while the
// thread is suspended, for the keys of the messages.
public static void PostAll(IntPtr window, uint thread, long[] messages, byte[] state)
{
    // THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT
    IntPtr handle = OpenThread(0x0002 | 0x0008, false, thread);
    if (handle == IntPtr.Zero) throw new System.ComponentModel.Win32Exception();
    // A CONTEXT of x64: 1232 bytes, aligned to 16.
    IntPtr memory = Marshal.AllocHGlobal(1232 + 16);
    try
    {
        if (SuspendThread(handle) == uint.MaxValue) throw new System.ComponentModel.Win32Exception();
        try
        {
            // SuspendThread does not wait until the thread stops; reading its
            // context does. ContextFlags: CONTEXT_CONTROL of x64.
            IntPtr context = new IntPtr((memory.ToInt64() + 15) & ~15L);
            Marshal.WriteInt32(context, 0x30, 0x00100001);
            if (!GetThreadContext(handle, context)) throw new System.ComponentModel.Win32Exception();
            if (state != null && !SetKeyboardState(state)) throw new System.ComponentModel.Win32Exception();
            for (int i = 0; i + 2 < messages.Length; i += 3)
            {
                if (!PostMessageW(window, (uint)messages[i], new UIntPtr((ulong)messages[i + 1]), new IntPtr(messages[i + 2])))
                    throw new System.ComponentModel.Win32Exception();
            }
        }
        finally { ResumeThread(handle); }
    }
    finally
    {
        Marshal.FreeHGlobal(memory);
        CloseHandle(handle);
    }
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
'@
}
$api = [Meiga.Tools.VerticalTabsCheck]

$WM_CLOSE = 0x0010
$WM_SETCURSOR = 0x0020
$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_MOUSEMOVE = 0x0200
$WM_LBUTTONDOWN = 0x0201
$WM_LBUTTONUP = 0x0202
$WM_MOUSEWHEEL = 0x020A
$MK_LBUTTON = 0x0001
$WHEEL_DELTA = 120
$MAPVK_VK_TO_VSC = 0
$HTCLIENT = 1
# The pointers of Windows: the arrow, the one of a text, and the double arrow
# that changes a width.
$IDC_ARROW = 32512
$IDC_IBEAM = 32513
$IDC_SIZEWE = 32644
$VK_RETURN = 0x0D
$VK_ESCAPE = 0x1B
$VK_SPACE = 0x20
$VK_UP = 0x26
$VK_RIGHT = 0x27
$VK_DOWN = 0x28
# The keys that a keyboard sends with the bit of the extended keys.
$extendedKeys = $VK_UP, $VK_RIGHT, $VK_DOWN
# SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS
$SWP_RESIZE_ONLY = 0x0002 -bor 0x0004 -bor 0x0010 -bor 0x4000
# The console of each tab: the one of the ConPTY of meiga, or the one of
# Windows if the ConPTY is not next to meiga.exe.
$consoles = 'OpenConsole.exe', 'conhost.exe'

# The background of fraga, the theme by default, as
# crates/meiga-core/src/theme.rs has it.
$background = 0x0f2f2d

# The script of the tabs. The first one that runs is the one of the first
# tab: each time the check sets the event <Name>-go, it does its next step
# and reports it in $Log, and sets <Name>-done. The others only give their
# tab a title, with their number.
$program = @'
param([Parameter(Mandatory)][string]$Name, [Parameter(Mandatory)][string]$Log)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$e = [char]27
$out = [Console]::Out
$number = 0
do {
    $number++
    $created = $false
    $own = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::ManualReset, "$Name-$number", [ref]$created)
} until ($created)
# Hide the cursor, so that it never blinks.
$out.Write("$e[?25l$e[2J$e[H$e]0;meiga-vertical-$number$e\")
if ($number -gt 1) {
    $null = $own.WaitOne()
    exit
}
$go = [Threading.EventWaitHandle]::OpenExisting("$Name-go")
$done = [Threading.EventWaitHandle]::OpenExisting("$Name-done")
$script:columns = 0
# The columns of cells of the terminal, once they are not the last ones that
# it reported: the console takes the new size a little after the window.
function Read-Columns {
    $limit = [DateTime]::UtcNow.AddSeconds(5)
    while ([Console]::WindowWidth -eq $script:columns -and [DateTime]::UtcNow -lt $limit) { Start-Sleep -Milliseconds 20 }
    $script:columns = [Console]::WindowWidth
    $script:columns
}
$steps = @(
    { "ready $PID $(Read-Columns)" },
    { "columns $(Read-Columns)" },
    # The folder of the tab, as a prompt says it.
    { $out.Write("$e]9;9;C:\Windows$e\"); 'folder' },
    { "columns $(Read-Columns)" },
    { "columns $(Read-Columns)" }
)
foreach ($step in $steps) {
    if (-not $go.WaitOne(120000)) { exit 1 }
    [IO.File]::AppendAllText($Log, "$(& $step)`n")
    $null = $done.Set()
}
# Until the tab closes, which ends this script.
$null = $go.WaitOne()
'@

$name = "meiga-check-verticaltabs-$PID"
$temp = [IO.Path]::GetTempPath()
$log = Join-Path $temp "$name.csv"
$reports = Join-Path $temp "$name.txt"
$work = Join-Path $temp $name
$script = Join-Path $work 'program.ps1'
# meiga reads its configuration from %APPDATA%\meiga\config.toml. And it
# saves its session in %LOCALAPPDATA%\meiga\session.toml (ADR 0049), and
# restores it (ADR 0050). With folders of its own, the check leaves the files
# of the user as they are, and does not use them. The programs in the tabs
# get those folders too.
$appdata = Join-Path $work 'appdata'
$localappdata = Join-Path $work 'local'
$config = Join-Path $appdata 'meiga\config.toml'
$null = New-Item -ItemType Directory -Force -Path (Split-Path $config), $localappdata
Set-Content -LiteralPath $script -Value $program -Encoding utf8NoBOM
Remove-Item -LiteralPath $reports -ErrorAction SilentlyContinue
$go = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-go")
$done = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-done")

# The config.toml of the window, as a user writes it: with the tabs in a
# column, and new tabs that run the script.
$mine = @"
# The settings of the check.
default_profile = 'Check' # for the new tabs

[tabs]
layout = "vertical" # beside the terminal

[[profiles]]
name = "Check"
command = 'pwsh -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$script" -Name $name -Log "$reports"'

"@.Replace("`r`n", "`n")
[IO.File]::WriteAllText($config, $mine)

# As per monitor (v2), the same as meiga, the size of the window is in pixels.
$previousDpi = $api::SetThreadDpiAwarenessContext([IntPtr]::new(-4))

# Waits until $Condition is true, or throws what $Failure says.
function Wait-For([scriptblock]$Condition, [scriptblock]$Failure) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while (-not (& $Condition)) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode): $(& $Failure)"
        }
        if ([DateTime]::UtcNow -gt $deadline) { throw (& $Failure) }
        Start-Sleep -Milliseconds 20
    }
}

# The lines of the frame log, as objects. meiga writes each line at once.
function Get-Log {
    if (-not (Test-Path -LiteralPath $log)) { return }
    Get-Content -LiteralPath $log | ConvertFrom-Csv
}

# The frames after the first $From lines of the log.
function Get-Frames([int]$From) {
    @(Get-Log | Select-Object -Skip $From | Where-Object kind -EQ 'frame')
}

# Waits until meiga has written nothing in its log for $Milliseconds.
function Wait-Quiet([int]$Milliseconds) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    $count = -1
    $since = [DateTime]::UtcNow
    while ($true) {
        $lines = @(Get-Log).Count
        if ($lines -ne $count) {
            $count = $lines
            $since = [DateTime]::UtcNow
        }
        elseif (([DateTime]::UtcNow - $since).TotalMilliseconds -ge $Milliseconds) {
            return
        }
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) while the check waited for it to stop drawing."
        }
        if ([DateTime]::UtcNow -gt $deadline) {
            throw "$exe kept drawing for $TimeoutSeconds s."
        }
        Start-Sleep -Milliseconds 50
    }
}

function Show-Lines($Lines) {
    $Lines | Format-Table frame, time_ms, kind, cause, width, height, rects, pixels, areas -AutoSize | Out-Host
}

# A rectangle, from its left and top, included, to its right and bottom,
# excluded.
function New-Rect([int]$Left, [int]$Top, [int]$Right, [int]$Bottom) {
    [pscustomobject]@{ Left = $Left; Top = $Top; Right = $Right; Bottom = $Bottom }
}

function Show-Rect($Rect) {
    "($($Rect.Left), $($Rect.Top)) to ($($Rect.Right), $($Rect.Bottom))"
}

# Whether $Inner is inside $Outer.
function Test-Inside($Inner, $Outer) {
    $Inner.Left -ge $Outer.Left -and $Inner.Top -ge $Outer.Top -and
    $Inner.Right -le $Outer.Right -and $Inner.Bottom -le $Outer.Bottom
}

# The smallest rectangle around $Rects.
function Get-Union($Rects) {
    $all = @($Rects)
    New-Rect ($all | Measure-Object -Property Left -Minimum).Minimum ($all | Measure-Object -Property Top -Minimum).Minimum `
    ($all | Measure-Object -Property Right -Maximum).Maximum ($all | Measure-Object -Property Bottom -Maximum).Maximum
}

# The areas that the frames of $Lines presented: "x y w h;x y w h".
function Get-Areas($Lines) {
    foreach ($line in $Lines) {
        foreach ($area in ($line.areas -split ';' | Where-Object { $_ })) {
            $x, $y, $w, $h = [int[]]($area -split ' ')
            New-Rect $x $y ($x + $w) ($y + $h)
        }
    }
}

# Waits until meiga stops drawing, and returns the frames after the first
# $From lines of the log, which have to be some, all of them inside $Rect;
# otherwise throws $What.
function Assert-Inside([int]$From, $Rect, [string]$What) {
    Wait-Quiet 400
    $frames = @(Get-Frames $From)
    $outside = @(Get-Areas $frames | Where-Object { -not (Test-Inside $_ $Rect) })
    if ($frames.Count -eq 0 -or $outside.Count -gt 0) {
        Show-Lines $frames
        throw "$What`: the window did not draw only inside $(Show-Rect $Rect)."
    }
    $frames
}

# Waits until meiga stops drawing, and checks that the frames after the first
# $From lines of the log drew all of $Rects, and nothing outside them but
# $Optional, which they may draw or not; otherwise throws $What.
function Assert-Drawn([int]$From, $Rects, [string]$What, $Optional = @()) {
    Wait-Quiet 400
    $frames = @(Get-Frames $From)
    # What may be drawn: the rectangles that touch go together, as the
    # frames put them.
    $blocks = [Collections.Generic.List[object]]::new()
    foreach ($rect in @(@($Rects) + @($Optional) | Sort-Object Top, Left)) {
        $last = if ($blocks.Count -gt 0) { $blocks[$blocks.Count - 1] } else { $null }
        if ($last -and $last.Left -eq $rect.Left -and $last.Right -eq $rect.Right -and $last.Bottom -ge $rect.Top) {
            $blocks[$blocks.Count - 1] = Get-Union @($last, $rect)
        }
        else {
            $blocks.Add($rect)
        }
    }
    $areas = @(Get-Areas $frames)
    $stray = @($areas | Where-Object { $area = $_; -not @($blocks | Where-Object { Test-Inside $area $_ }) })
    # Each rectangle, whole: the areas over it, which may come in several
    # frames, cover it.
    $missing = @($Rects | Where-Object {
            $rect = $_
            $over = @($areas | Where-Object {
                    $_.Left -lt $rect.Right -and $_.Right -gt $rect.Left -and $_.Top -lt $rect.Bottom -and $_.Bottom -gt $rect.Top
                })
            $over.Count -eq 0 -or -not (Test-Inside $rect (Get-Union $over))
        })
    if ($areas.Count -eq 0 -or $stray.Count -gt 0 -or $missing.Count -gt 0) {
        Show-Lines $frames
        $may = if (@($Optional).Count -gt 0) { ", but for $((@($Optional) | ForEach-Object { Show-Rect $_ }) -join ' and '), which it may draw" } else { '' }
        throw "$What`: the window did not draw $((@($Rects) | ForEach-Object { Show-Rect $_ }) -join ' and '), and only that$may."
    }
}

# Waits until meiga stops drawing, and checks that it drew nothing after the
# first $From lines of the log; otherwise throws $What.
function Assert-Nothing([int]$From, [string]$What) {
    Wait-Quiet 400
    $lines = @(Get-Log | Select-Object -Skip $From)
    if ($lines.Count -gt 0) {
        Show-Lines $lines
        throw "$What`: the window drew."
    }
}

# The reports of the script of the first tab.
function Get-Reports {
    if (-not (Test-Path -LiteralPath $reports)) { return @() }
    @(Get-Content -LiteralPath $reports)
}

# Tells the script of the first tab to do its next step, waits until it has
# done it, and returns its report.
function Invoke-Step([string]$What) {
    $null = $go.Set()
    if (-not $done.WaitOne($TimeoutSeconds * 1000)) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) before the script of the first tab could $What."
        }
        throw "The script of the first tab did not $What within $TimeoutSeconds s."
    }
    @(Get-Reports)[-1]
}

# The programs of the tabs: the processes that meiga started, but for the
# consoles. A process that ended before meiga started may have had a
# process with the same number as its parent.
function Get-Shells {
    @(Get-CimInstance Win32_Process -Filter "ParentProcessId = $($process.Id)" |
            Where-Object { $_.Name -notin $consoles -and $_.CreationDate -ge $started })
}

# Waits until the process $Id has ended, also after meiga.
function Wait-Ended([int]$Id, [string]$What) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while (Get-Process -Id $Id -ErrorAction Ignore) {
        if ([DateTime]::UtcNow -gt $deadline) {
            throw "$What was still running after $TimeoutSeconds s."
        }
        Start-Sleep -Milliseconds 20
    }
}

function Get-Title {
    $process.Refresh()
    $process.MainWindowTitle
}

# Waits until the title of the window is $Title.
function Wait-Title([string]$Title, [string]$What) {
    Wait-For { (Get-Title) -eq $Title } { "$What`: the title of the window is '$(Get-Title)' instead of '$Title'." }
}

# If the pointer is over the window, moves it out, above the window: the
# moves that Windows makes at its place would reach the bar.
function Move-Pointer {
    $point = [Meiga.Tools.VerticalTabsCheck+POINT]::new()
    if (-not $api::GetCursorPos([ref]$point)) { return }
    $inside = [Meiga.Tools.VerticalTabsCheck+POINT]::new()
    $inside.X = $point.X
    $inside.Y = $point.Y
    $rect = [Meiga.Tools.VerticalTabsCheck+RECT]::new()
    if (-not $api::ScreenToClient($window, [ref]$inside) -or -not $api::GetClientRect($window, [ref]$rect) -or
        $inside.X -lt 0 -or $inside.Y -lt 0 -or $inside.X -ge $rect.Right -or $inside.Y -ge $rect.Bottom) {
        return
    }
    if ($null -eq $script:pointer) { $script:pointer = $point }
    $title = [Meiga.Tools.VerticalTabsCheck+POINT]::new()
    $title.X = [Math]::Floor($rect.Right / 2)
    $title.Y = -8
    $null = $api::ClientToScreen($window, [ref]$title)
    if (-not $api::SetCursorPos($title.X, $title.Y)) {
        throw "Could not move the pointer out of the window: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# The client area of the window.
function Get-Client {
    $client = [Meiga.Tools.VerticalTabsCheck+RECT]::new()
    if (-not $api::GetClientRect($window, [ref]$client)) {
        throw "Could not read the size of the window of $exe."
    }
    $client
}

# `$Pixels` at a scale of 100 %, at the scale of the window, as meiga does:
# rounded, and at least one.
function Get-Scaled([int]$Pixels) {
    [int][Math]::Max(1, [Math]::Floor(($Pixels * $dpi + 48) / 96))
}

# The band above the row of tabs, where the pointer resizes the window, as
# meiga computes it (see crates/meiga-win/src/window.rs): as high as the
# frame that Windows gives a window to resize it, while the window has the
# title bar of meiga and is not maximized, and none otherwise. With the
# title bar of meiga, the client area goes up to the top of the window.
function Get-Band {
    if ($api::IsZoomed($window)) { return 0 }
    $rect = [Meiga.Tools.VerticalTabsCheck+RECT]::new()
    $corner = [Meiga.Tools.VerticalTabsCheck+POINT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect) -or -not $api::ClientToScreen($window, [ref]$corner)) {
        throw "Could not read where the window of $exe is."
    }
    if ($corner.Y -ne $rect.Top) { return 0 }
    # SM_CXPADDEDBORDER and SM_CYSIZEFRAME.
    $api::GetSystemMetricsForDpi(92, $dpi) + $api::GetSystemMetricsForDpi(33, $dpi)
}

# The buttons of the bar that the check uses, as meiga places them (see
# crates/meiga-core/src/ui/tabbar.rs), and the height of the bar: below the
# band where the window is resized, with a gap on each side, the button of the
# explorer on the left, and the button + after it, where it is when the tabs
# are in the column; on the right, the buttons of the window, with the one of
# the settings before them.
function Get-Bar {
    $band = Get-Band
    $gap = Get-Scaled 4
    $top = $band + $gap
    $side = Get-Scaled 28
    $height = $band + (Get-Scaled 32)
    $new = 2 * $gap + $side
    $settings = (Get-Client).Right - 3 * (Get-Scaled 46) - $gap - $side
    [pscustomobject]@{
        Height = $height
        New = New-Rect $new $top ($new + $side) ($top + $side)
        Settings = New-Rect $settings $top ($settings + $side) $height
    }
}

# The layout of the column of $Count tabs, as meiga computes it (see
# crates/meiga-core/src/ui/tabbar.rs): from the bar to the bottom of the
# window, $columnWidth pixels wide at a scale of 100 %, as far as the terminal
# keeps its narrowest width on its right; and the row of each tab, of one
# line or, if $folders, of two, with half of the gap between two tabs above
# it, and half below it. Its edge, which the mouse drags, is on its right.
function Get-Column([int]$Count) {
    $client = Get-Client
    $top = (Get-Band) + (Get-Scaled 32)
    $width = [Math]::Min((Get-Scaled $columnWidth), $client.Right - (Get-Scaled 200))
    $gap = Get-Scaled 4
    $row = if ($folders) { (Get-Scaled 44) + $gap } else { Get-Scaled 32 }
    # The first row has the rest of the gap above it.
    $first = $top + $gap - [Math]::Floor($gap / 2)
    $rows = foreach ($index in 0..($Count - 1)) {
        New-Rect 0 ($first + $index * $row) $width ($first + ($index + 1) * $row)
    }
    [pscustomobject]@{
        Rect = New-Rect 0 $top $width $client.Bottom
        Rows = @($rows)
        Edge = New-Rect ($width - (Get-Scaled 6)) $top $width $client.Bottom
        Terminal = New-Rect $width $top $client.Right $client.Bottom
    }
}

# The middle of a rectangle.
function Get-Middle($Rect) {
    [pscustomobject]@{ X = [Math]::Floor(($Rect.Left + $Rect.Right) / 2); Y = [Math]::Floor(($Rect.Top + $Rect.Bottom) / 2) }
}

# A point of a tab, on its title, away from its close button: $Row is its row
# of the column.
function Get-TabPoint($Row) {
    [pscustomobject]@{ X = $Row.Left + (Get-Scaled 24); Y = [Math]::Floor(($Row.Top + $Row.Bottom) / 2) }
}

# A mouse message at a point: the message, its wParam and its lParam.
function Get-Mouse([int]$Message, [long]$WParam, $Point) {
    $Message, $WParam, (([int]$Point.X -band 0xFFFF) -bor (([int]$Point.Y -band 0xFFFF) -shl 16))
}

# A turn of the wheel by $Notches, forward if positive, with the pointer at
# $Point of the client area, which Windows gives on the screen.
function Get-Wheel([int]$Notches, $Point) {
    $screen = [Meiga.Tools.VerticalTabsCheck+POINT]::new()
    $screen.X = $Point.X
    $screen.Y = $Point.Y
    if (-not $api::ClientToScreen($window, [ref]$screen)) {
        throw "Could not read where the window of $exe is."
    }
    Get-Mouse $WM_MOUSEWHEEL ((($Notches * $WHEEL_DELTA) -band 0xFFFF) -shl 16) $screen
}

# Posts mouse messages at once: see PostAll.
function Send-Mouse([long[]]$Messages) {
    $api::PostAll($window, $thread, $Messages, $null)
}

# A click at $Point, or $Times at once: the pointer moves there, and the left
# button goes down and up.
function Send-Click($Point, [int]$Times = 1) {
    Send-Mouse @(foreach ($click in 1..$Times) {
            Get-Mouse $WM_MOUSEMOVE 0 $Point
            Get-Mouse $WM_LBUTTONDOWN $MK_LBUTTON $Point
            Get-Mouse $WM_LBUTTONUP 0 $Point
        })
}

# The left button goes down at $Point, and stays down.
function Send-Down($Point) {
    Send-Mouse @(
        Get-Mouse $WM_MOUSEMOVE 0 $Point
        Get-Mouse $WM_LBUTTONDOWN $MK_LBUTTON $Point
    )
    Wait-Quiet 400
}

# The pointer moves to ($X, $Y), with the left button down.
function Send-Drag([int]$X, [int]$Y) {
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE $MK_LBUTTON ([pscustomobject]@{ X = $X; Y = $Y }))
    Wait-Quiet 400
}

# The left button goes up at ($X, $Y).
function Send-Up([int]$X, [int]$Y) {
    Send-Mouse (Get-Mouse $WM_LBUTTONUP 0 ([pscustomobject]@{ X = $X; Y = $Y }))
}

# The wheel turns by $Notches with the pointer at $Point.
function Send-Wheel([int]$Notches, $Point) {
    Send-Mouse @(
        Get-Mouse $WM_MOUSEMOVE 0 $Point
        Get-Wheel $Notches $Point
    )
}

# Shares the input of this thread with the one of the window, whose key
# state PostAll sets: SetKeyboardState sets the key state of the thread
# that calls it. GetCursor gives the pointer of the input of the thread too.
# This thread needs a message queue, which PeekMessageW creates.
function Join-Input {
    $message = [Meiga.Tools.VerticalTabsCheck+MSG]::new()
    $null = $api::PeekMessageW([ref]$message, [IntPtr]::Zero, 0, 0, 0)
    if (-not $api::AttachThreadInput($api::GetCurrentThreadId(), $thread, $true)) {
        throw "AttachThreadInput failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    $script:attached = $true
}

# Stops sharing the input with the thread of the window, with no key down.
function Split-Input {
    if ($script:attached) {
        $null = $api::SetKeyboardState([byte[]]::new(256))
        $null = $api::AttachThreadInput($api::GetCurrentThreadId(), $thread, $false)
        $script:attached = $false
    }
}

# The message of $Code going down, or up: the message, its wParam and its
# lParam, with the scan code of the key, and with the bit of the extended
# keys for the ones that a keyboard sends so.
function Get-Key([int]$Code, [bool]$Down) {
    $scan = $api::MapVirtualKeyExW($Code, $MAPVK_VK_TO_VSC, $api::GetKeyboardLayout($thread))
    [long]$bits = 1 -bor ($scan -shl 16)
    if ($Code -in $extendedKeys) { $bits = $bits -bor 0x01000000L }
    if ($Down) {
        $message = $WM_KEYDOWN
    }
    else {
        # The key was down (bit 30), and goes up (bit 31).
        $bits = $bits -bor 0xC0000000L
        $message = $WM_KEYUP
    }
    $message, $Code, $bits
}

# Types each of $Codes: it goes down and up, with no other key down. The
# input has to be shared with the thread of the window: see Join-Input.
function Send-Press([int[]]$Codes) {
    $messages = @(foreach ($code in $Codes) { Get-Key $code $true; Get-Key $code $false })
    $api::PostAll($window, $thread, [long[]]$messages, [byte[]]::new(256))
}

# Checks that the pointer at $Point is $Cursor, the number of one of Windows.
# Windows asks the window for it with WM_SETCURSOR each time that the mouse
# moves over it: as the pointer is out of the window, the check posts that
# message too. The input has to be shared with the thread of the window: see
# Join-Input.
function Assert-Cursor($Point, [int]$Cursor, [string]$What) {
    Send-Mouse @(
        Get-Mouse $WM_MOUSEMOVE 0 $Point
        $WM_SETCURSOR, $window.ToInt64(), ($HTCLIENT -bor ($WM_MOUSEMOVE -shl 16))
    )
    $wanted = $api::LoadCursorW([IntPtr]::Zero, [IntPtr]::new($Cursor))
    if ($wanted -eq [IntPtr]::Zero) { throw "Could not load the pointer $Cursor of Windows." }
    Wait-For { $api::GetCursor() -eq $wanted } { "$What, the pointer is $($api::GetCursor()) instead of $wanted, the one that Windows has as $Cursor." }
}

# Opens the settings page with a click on its button, and its section "Tabs",
# the second one, with a click on it: the page is over the terminal, $Area.
function Open-Tabs($Area) {
    Send-Click (Get-Middle $bar.Settings)
    Wait-Quiet 400
    # The sections are below the title of the page, one below another.
    Send-Click ([pscustomobject]@{
            X = $Area.Left + (Get-Scaled 20)
            Y = $Area.Top + (Get-Scaled 40) + (Get-Scaled 28) + 2 * (Get-Scaled 2) + [Math]::Floor((Get-Scaled 28) / 2)
        })
    Wait-Quiet 400
}

# The middle of the button + of the number below the row of the settings page
# where the keyboard is, which goes to that number. Where it is depends on the
# lines that the text of the rows needs, but the page draws a line around the
# number when the keyboard comes to it, at 3 pixels from it, and the button,
# 26 pixels wide, is at its right end (see
# crates/meiga-core/src/ui/settings.rs). The first time, the rows may scroll
# too.
function Get-More {
    Send-Press $VK_DOWN
    Wait-Quiet 400
    $from = @(Get-Log).Count
    Send-Press $VK_UP, $VK_DOWN
    Wait-Quiet 400
    $frames = @(Get-Frames $from)
    $around = Get-Areas $frames | Sort-Object Top | Select-Object -Last 1
    $line = Get-Scaled 3
    $side = Get-Scaled 26
    if (-not $around -or $around.Right - $around.Left -ne (Get-Scaled 116) + 2 * $line -or
        $around.Bottom - $around.Top -ne $side + 2 * $line) {
        Show-Lines $frames
        throw 'The settings page did not draw the line around a number when the keyboard came to it.'
    }
    [pscustomobject]@{ X = $around.Right - $line - [Math]::Floor($side / 2); Y = (Get-Middle $around).Y }
}

# The colour $Amount of the way from $From to $To, out of 255, rounded, as
# Rgb::mix does.
function Get-Mix([int]$From, [int]$To, [int]$Amount) {
    $color = 0
    foreach ($shift in 16, 8, 0) {
        $a = ($From -shr $shift) -band 0xFF
        $b = ($To -shr $shift) -band 0xFF
        $color = $color -bor ([int][Math]::Floor(($a * (255 - $Amount) + $b * $Amount + 127) / 255) -shl $shift)
    }
    $color
}

function Format-Colour([int]$Pixel) { '#{0:x6}' -f $Pixel }

# The pixel at ($X, $Y) of the last capture.
function Get-Pixel([int]$X, [int]$Y) {
    $shot[$Y * $shotWidth + $X]
}

# Captures the window until $Problem gives nothing for the capture, and
# fails with what it gives if that does not happen in time.
function Wait-Capture([scriptblock]$Problem) {
    $found = 'No capture of the window.'
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while ($true) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) during the check."
        }
        $width = 0
        $height = 0
        $script:shot = $api::Capture($window, [ref]$width, [ref]$height)
        $script:shotWidth = $width
        if ($shot) {
            $found = & $Problem
            if (-not $found) { return }
        }
        if ([DateTime]::UtcNow -gt $deadline) { throw $found }
        Start-Sleep -Milliseconds 50
    }
}

# What is wrong with the colour at ($X, $Y) of the last capture, or nothing:
# $What has to be $Colour.
function Get-ColourProblem([int]$X, [int]$Y, [int]$Colour, [string]$What) {
    $pixel = Get-Pixel $X $Y
    if ($pixel -ne $Colour) {
        "$What is $(Format-Colour $pixel) at ($X, $Y), instead of $(Format-Colour $Colour)."
    }
}

# What is wrong with the column of $Count tabs, whose tab at $Shown is the one
# that is shown, in the last capture, or nothing: below its tabs, it has the
# colour that meiga derives from the background, as Ui::derive does; the tab
# that is shown, next to its left side, the background of the terminal; the
# others, the colour of the column; and next to the column, the margin of the
# terminal has the background.
function Get-ColumnProblem([int]$Count, [int]$Shown, [string]$When) {
    $column = Get-Column $Count
    $below = $column.Rows[-1].Bottom
    $colour = Get-Mix $background 0 102
    $problem = Get-ColourProblem (Get-Scaled 24) ([Math]::Floor(($below + $column.Rect.Bottom) / 2)) $colour "$When, the column"
    if ($problem) { return $problem }
    foreach ($index in 0..($Count - 1)) {
        $y = (Get-Middle $column.Rows[$index]).Y
        $own = if ($index -eq $Shown) { $background } else { $colour }
        $problem = Get-ColourProblem ((Get-Scaled 4) + 2) $y $own "$When, the tab at $index"
        if ($problem) { return $problem }
    }
    Get-ColourProblem ($column.Rect.Right + 1) (Get-Middle $column.Rows[0]).Y $background "$When, the margin of the terminal"
}

# Checks that the terminal has the $Columns that its program reported, if its
# area is $Area: as many cells as fit there, without the margin on the left
# and the strip of the scroll bar on the right. How wide a cell is depends on
# the font, and is the same for all the areas: $cells are the widths that fit
# the ones until now.
function Assert-Columns([string]$Columns, $Area, [string]$What) {
    $count = [int]($Columns -split ' ')[-1]
    $room = $Area.Right - $Area.Left - (Get-Scaled 8) - (Get-Scaled 12)
    $script:cells = @($cells | Where-Object { [Math]::Floor($room / $_) -eq $count })
    if ($cells.Count -eq 0) {
        throw "$What, the terminal has $count columns, which are not the ones that fit in its $room pixels with cells as wide as before."
    }
    $count
}

# Checks that the tabs of the column have the titles of $Numbers, in order: a
# click on each one shows it, and the title of the window is its own.
function Assert-Order([int[]]$Numbers, [string]$What) {
    $column = Get-Column $Numbers.Count
    for ($index = 0; $index -lt $Numbers.Count; $index++) {
        Send-Click (Get-TabPoint $column.Rows[$index])
        Wait-Title "meiga-vertical-$($Numbers[$index])" "$What, after a click on the tab at $index"
    }
    Wait-Quiet 400
}

# Waits until meiga stops drawing, and checks that config.toml has $Text.
function Assert-Config([string]$Text, [string]$What) {
    Wait-Quiet 400
    $found = [IO.File]::ReadAllText($config)
    if ($found -cne $Text) {
        throw "$What left this config.toml:`n$found`ninstead of this one:`n$Text"
    }
}

# Gives the client area of the window the height $Height.
function Set-Height([int]$Height) {
    $client = Get-Client
    $rect = [Meiga.Tools.VerticalTabsCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect)) {
        throw "Could not read the size of the window of $exe."
    }
    $outer = $rect.Bottom - $rect.Top - $client.Bottom + $Height
    if (-not $api::SetWindowPos($window, [IntPtr]::Zero, 0, 0, $rect.Right - $rect.Left, $outer, $SWP_RESIZE_ONLY)) {
        throw 'SetWindowPos could not change the size of the window.'
    }
    Wait-For { (Get-Client).Bottom -eq $Height } { "The client area of the window is $((Get-Client).Bottom) pixels high instead of $Height." }
    Wait-Quiet 400
}

$info = [Diagnostics.ProcessStartInfo]::new($Path)
$info.UseShellExecute = $false
$info.Environment['APPDATA'] = $appdata
$info.Environment['LOCALAPPDATA'] = $localappdata
foreach ($argument in '--trace-frames', $log, 'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive',
    '-ExecutionPolicy', 'Bypass', '-File', $script, '-Name', $name, '-Log', $reports) {
    $info.ArgumentList.Add($argument)
}
$process = $null
$pointer = $null
$attached = $false
$passed = $false
$shot = $null
$shotWidth = 0
# How wide the column is in config.toml, and whether its tabs have two lines.
$columnWidth = 200
$folders = $false
# How wide a cell of the terminal may be: see Assert-Columns.
$cells = 4..60
try {
    $process = [Diagnostics.Process]::Start($info)
    $started = $process.StartTime
    $idle = try { $process.WaitForInputIdle($TimeoutSeconds * 1000) } catch { $false }
    if (-not $idle) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) before it opened its window."
        }
        throw "$exe did not open its window within $TimeoutSeconds s."
    }
    $process.Refresh()
    $window = $process.MainWindowHandle
    $processId = [uint32]0
    $thread = $api::GetWindowThreadProcessId($window, [ref]$processId)
    $dpi = $api::GetDpiForWindow($window)
    Join-Input

    # 1. The window opens with the tab in the column, and the terminal on its
    # right. While nothing changes, nothing is drawn.
    $ready = Invoke-Step 'start'
    $first = [int]($ready -split ' ')[1]
    Wait-Title 'meiga-vertical-1' 'With one tab'
    Move-Pointer
    Wait-Quiet 400
    $column = Get-Column 1
    $wide = $column.Rect.Right
    $narrow = Assert-Columns $ready $column.Terminal 'With the tab in the column'
    Wait-Capture { Get-ColumnProblem 1 0 'With one tab' }
    $start = @(Get-Log).Count
    Start-Sleep -Seconds 1
    Assert-Nothing $start 'While nothing changed'
    Write-Host "OK: with layout = `"vertical`" in config.toml, the window opens with its tab in a column of $wide pixels, which has the colour of the bar, and the terminal on its right, with the $narrow columns that fit there; while nothing changes, nothing is drawn (1 s)."

    # 2. The button +, next to the one of the explorer, opens each tab below
    # the last one. The pointer on a tab draws only its row; and a click on
    # it shows it.
    $bar = Get-Bar
    foreach ($number in 2, 3) {
        Send-Click (Get-Middle $bar.New)
        Wait-Title "meiga-vertical-$number" 'After a click on the button +'
    }
    Wait-Quiet 400
    $column = Get-Column 3
    Wait-Capture { Get-ColumnProblem 3 2 'With three tabs' }
    $start = @(Get-Log).Count
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 (Get-TabPoint $column.Rows[1]))
    Assert-Drawn $start @($column.Rows[1]) 'The pointer on the second tab'
    Send-Click (Get-TabPoint $column.Rows[0])
    Wait-Title 'meiga-vertical-1' 'After a click on the first tab'
    Wait-Quiet 400
    Wait-Capture { Get-ColumnProblem 3 0 'After a click on the first tab' }
    Write-Host 'OK: the button + opens each tab below the last one; the pointer on a tab draws only its row of the column, and a click on a tab shows it.'

    # 3. The first tab, which is shown, follows the pointer over the second
    # one: only the column is drawn. When the button goes up, it goes there.
    # The button goes down away from the click that showed the tab: in the same
    # place, and so soon, it would be a double click, which edits the name of
    # the tab, and drags nothing.
    $start = @(Get-Log).Count
    $from = Get-Middle $column.Rows[0]
    $row = $column.Rows[1].Top - $column.Rows[0].Top
    Send-Down $from
    foreach ($down in [Math]::Floor($row / 2), $row) { Send-Drag $from.X ($from.Y + $down) }
    $dragged = @(Assert-Inside $start $column.Rect 'The first tab, dragged over the second one')
    Send-Up $from.X ($from.Y + $row)
    $null = Assert-Inside $start $column.Rect 'The first tab, dropped over the second one'
    Wait-Capture { Get-ColumnProblem 3 1 'After the first tab was dropped over the second one' }
    Assert-Order 2, 1, 3 'After the first tab was dropped over the second one'
    Write-Host "OK: a tab dragged over the next one takes its place when the button goes up, and its $($dragged.Count) frames draw only the column."

    # 4. On the edge, the pointer is the double arrow, and not on a tab, nor
    # over the terminal. The edge, dragged to the left: the terminal of the
    # tab that is shown, the first one, follows it, with more cells.
    # config.toml gets the width when the button goes up, and not before; and
    # with Esc, the edge goes back, and nothing is written.
    Send-Click (Get-TabPoint $column.Rows[1])
    Wait-Title 'meiga-vertical-1' 'After a click on the second tab of the column'
    $edge = Get-Middle $column.Edge
    Assert-Cursor $edge $IDC_SIZEWE 'On the edge of the column'
    Assert-Cursor (Get-TabPoint $column.Rows[0]) $IDC_ARROW 'On a tab of the column'
    Assert-Cursor (Get-Middle $column.Terminal) $IDC_IBEAM 'Over the terminal'
    $by = Get-Scaled 40
    Send-Down $edge
    foreach ($left in [Math]::Floor($by / 2), $by) { Send-Drag ($edge.X - $left) $edge.Y }
    Assert-Config $mine 'The edge of the column, while the button was down,'
    $columnWidth = [int][Math]::Round(($column.Rect.Right - $by) * 96 / $dpi)
    Send-Up ($edge.X - $by) $edge.Y
    $changed = $mine.Replace("# beside the terminal`n", "# beside the terminal`nwidth = $columnWidth`n")
    Assert-Config $changed 'The edge of the column, once the button went up,'
    $column = Get-Column 3
    $wider = Assert-Columns (Invoke-Step 'tell its columns') $column.Terminal 'With a narrower column'
    Wait-Capture { Get-ColumnProblem 3 1 'With a narrower column' }
    $edge = Get-Middle $column.Edge
    Send-Down $edge
    Send-Drag ($edge.X + $by) $edge.Y
    Send-Press $VK_ESCAPE
    Wait-Quiet 400
    Send-Up ($edge.X + $by) $edge.Y
    Assert-Config $changed 'Esc, while the mouse dragged the edge of the column,'
    Wait-Capture { Get-ColumnProblem 3 1 'After Esc, while the mouse dragged the edge of the column' }
    Write-Host "OK: on the edge of the column, the pointer is a double arrow; the edge, dragged $by pixels to the left, gives the terminal $wider columns instead of $narrow; config.toml gets width = $columnWidth when the button goes up, and not before; and Esc puts the edge back, and writes nothing."

    # 5. In the section "Tabs" of the settings page, Right goes to the first
    # row, the layout; Down, to the next one, the second line of the tabs,
    # which the space bar turns on. The next one is the width of the column,
    # which moves the page: its button + stays under the pointer, so two
    # clicks at the same point change it twice. They go at once, since after
    # them Windows tells the window that the pointer, which is not there, left
    # it. The page closes, and the tabs are higher. The folder that the
    # program of the first tab says, which is the second one and hidden, draws
    # nothing out of its row.
    Open-Tabs $column.Terminal
    Send-Press $VK_RIGHT, $VK_DOWN, $VK_SPACE
    $changed = $changed.Replace("width = $columnWidth`n", "width = $columnWidth`nfolders = true`n")
    Assert-Config $changed 'The switch of the folders, on the settings page,'
    Send-Click (Get-More) 2
    $changed = $changed.Replace("width = $columnWidth`n", "width = $($columnWidth + 40)`n")
    $columnWidth += 40
    Assert-Config $changed 'Two clicks on the button + of the width of the column, on the settings page,'
    Send-Press $VK_ESCAPE
    Wait-Quiet 400
    $folders = $true
    $column = Get-Column 3
    Wait-Capture { Get-ColumnProblem 3 1 'With the folders' }
    Assert-Order 2, 1, 3 'With the folders'
    $start = @(Get-Log).Count
    $null = Invoke-Step 'tell its folder'
    $null = Assert-Inside $start $column.Rows[1] 'The folder of a hidden tab'
    Write-Host 'OK: the settings page gives each tab a second line, for its folder, and writes folders = true in config.toml; two clicks at the same point of its button + make the column 40 pixels wider; the folder that the program of a hidden tab says draws nothing out of the row of the tab.'

    # 6. In a window where a tab and a half fit, between the buttons that
    # scroll them, the last tab, which is shown, is in view. The wheel
    # scrolls them to the first one, with the pointer on the column, and the
    # other way round, to the last one; then, the button above them scrolls
    # them until the tab before the last one is whole. Each time, only the
    # column is drawn, and a click where a tab has to be shows it.
    $height = (Get-Client).Bottom
    $button = Get-Scaled 24
    $row = $column.Rows[1].Top - $column.Rows[0].Top
    Set-Height ($column.Rect.Top + 2 * $button + [Math]::Floor($row * 3 / 2))
    $column = Get-Column 3
    $middle = (Get-Middle $column.Rect).X
    $top = $column.Rect.Top + $button
    $onButton = [pscustomobject]@{ X = $middle; Y = $top - [Math]::Floor($button / 2) }
    $atTop = [pscustomobject]@{ X = $middle; Y = $top + [Math]::Floor($row / 2) }
    $atBottom = [pscustomobject]@{ X = $middle; Y = $column.Rect.Bottom - $button - [Math]::Floor($row / 2) }
    $start = @(Get-Log).Count
    Send-Wheel 3 $atTop
    $null = Assert-Inside $start $column.Rect 'The wheel, turned forward on the column'
    Send-Click $atTop
    Wait-Title 'meiga-vertical-2' 'After the wheel scrolled the column to its start, and a click'
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Wheel -3 $atTop
    $null = Assert-Inside $start $column.Rect 'The wheel, turned backward on the column'
    Send-Click $atBottom
    Wait-Title 'meiga-vertical-3' 'After the wheel scrolled the column to its end, and a click'
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Click $onButton
    $null = Assert-Inside $start $column.Rect 'A click on the button above the tabs'
    Send-Click $atTop
    Wait-Title 'meiga-vertical-1' 'After a click on the button above the tabs, and another one on the first place'
    Set-Height $height
    Write-Host 'OK: in a window too low for the tabs, the wheel scrolls them from one end to the other, with the pointer on the column, and the button above them, a tab; only the column is drawn.'

    # 7. On the page again, Enter on the first row opens the list of the
    # layouts, where Up goes to the bar and Down to the column. The tabs go
    # there at once, with the page open, and the terminal below it gets the
    # cells that fit. Only that value changes in the file.
    $column = Get-Column 3
    Open-Tabs $column.Terminal
    Send-Press $VK_RIGHT, $VK_RETURN
    Wait-Quiet 400
    Send-Press $VK_UP, $VK_RETURN
    Assert-Config ($changed.Replace('"vertical" # beside', '"horizontal" # beside')) 'The layout "horizontal", on the settings page,'
    $client = Get-Client
    $whole = New-Rect 0 $bar.Height $client.Right $client.Bottom
    $most = Assert-Columns (Invoke-Step 'tell its columns') $whole 'With the tabs in the bar'
    Send-Press $VK_RETURN
    Wait-Quiet 400
    Send-Press $VK_DOWN, $VK_RETURN
    Assert-Config $changed 'The layout "vertical", on the settings page,'
    $column = Get-Column 3
    $again = Assert-Columns (Invoke-Step 'tell its columns') $column.Terminal 'With the tabs in the column again'
    Send-Press $VK_ESCAPE
    Wait-Quiet 400
    Assert-Order 2, 1, 3 'With the tabs in the column again'
    Write-Host "OK: the settings page puts the tabs in the bar, where the terminal has $most columns, and in the column again, where it has $again; only that value changes in config.toml."

    # 8. Closing the window ends the programs of its tabs, and meiga.
    $programs = @(Get-Shells | ForEach-Object ProcessId)
    if ($programs.Count -ne 3 -or $first -notin $programs) {
        throw "$exe has the programs $($programs -join ', '), and not the 3 of its tabs, with $first."
    }
    if (-not $api::PostMessageW($window, $WM_CLOSE, [UIntPtr]::Zero, [IntPtr]::Zero)) {
        throw "Could not ask the window of $exe to close."
    }
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after its window closed."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0."
    }
    foreach ($program in $programs) { Wait-Ended $program "The program $program of a tab" }
    Write-Host 'OK: closing the window ends the programs of its tabs, and meiga.exe with exit code 0.'
    $passed = $true
}
finally {
    Split-Input
    if ($process) {
        if (-not $process.HasExited) {
            $process.Kill()
        }
        $process.Dispose()
    }
    if ($null -ne $pointer) {
        $null = $api::SetCursorPos($pointer.X, $pointer.Y)
    }
    $null = $api::SetThreadDpiAwarenessContext($previousDpi)
    $go.Dispose()
    $done.Dispose()
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    if ($passed) {
        Remove-Item -LiteralPath $log, $reports -ErrorAction SilentlyContinue
    }
    else {
        foreach ($file in $log, $reports) {
            if (Test-Path -LiteralPath $file) { Write-Host "Kept $file" }
        }
    }
}
