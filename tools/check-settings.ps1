<#
.SYNOPSIS
Checks the settings page of meiga.exe, with the mouse and with the keyboard:
where it opens, what each change draws, what it writes in config.toml, and
the keys that it keeps from the program.

.DESCRIPTION
Starts meiga.exe with its frame log (--trace-frames), with an APPDATA and a
LOCALAPPDATA of its own, without a config.toml, and in its first tab a
PowerShell script that does one step at a time, when this check tells it to,
and reports it in a file. The check posts mouse and key messages to the
window, at the places of the layouts of the bar and of the page, which it
computes as meiga does (ADR 0020 and ADR 0066): only the size of the cells of
their text, which depends on the font, comes from what the pointer lights. It
reads the pixels that the window has, as check-config.ps1 does. It checks
that (subphase 10.1):

- a click on the button of the settings, the gear on the right of the bar,
  opens the page, over the terminal, and the frame draws only the page and
  the button, which lets the mouse go; while it is open, nothing is drawn
  when nothing changes, nor when the program writes under it; Esc closes it,
  and then the terminal shows what the program wrote;
- Ctrl+Comma opens it too, and closes it; while it is open, the program gets
  none of the keys, neither going down nor going up, but it gets Ctrl going
  up, which went down for it before the page opened;
- the pointer draws only the item that it lights: a section, and the card of
  a theme, where the layout of the page says;
- without a config.toml, a click on the card of another theme creates it,
  with the example of meiga and the theme below the line that has it
  commented, and the window takes its colours at once; from there, Left
  chooses the theme before;
- a config.toml that the user writes shows in the page when the window gets
  the focus back, without closing it; then Down and Right, which repeats,
  give the font another size: only its value changes in the file, with its
  comments and the rest as they were, and nothing else stays in its folder;
  once the page closes, the characters of the terminal are higher;
- in the section of the shortcuts, which a click opens, the arrows and Enter
  ask for the keys of a new one, for a new tab: Esc only stops asking, and
  Ctrl+Shift+Y, which the file did not have, is written in it, in a new
  table at its end; when the page closes, Ctrl+Shift+Y opens a tab, with the
  profile that the file says;
- the wheel scrolls the rows, and draws only their part of the page, as far
  as they go; and the page stays open, in its new place, when the window
  changes size;
- a click on a tab closes the page, and shows that tab; the button of the
  explorer closes the page too, and opens its panel; and then the button of
  the settings only closes the panel, as any click out of it does;
- a config.toml that another program keeps open, and does not let anybody
  change, stays as it is, and so do the colours of the window; once it can
  change, the same click works;
- closing the window with the page open ends meiga.exe with exit code 0.

As check-tabbar.ps1 does, the check moves the pointer out of the window,
posts its messages while the thread of the window is suspended, and does not
count on the highlights that the pointer makes staying. It types each key
with the key state that it needs, which it shares with the thread of the
window (see check-tabs.ps1).

It needs PowerShell 7 (pwsh) in the PATH, for the script in the terminal.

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
# The example that meiga writes, as the repository has it.
$example = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '..\crates\meiga-core\src\config.example.toml')).Replace("`r`n", "`n")

if (-not ('Meiga.Tools.SettingsCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name SettingsCheck -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct RECT { public int Left, Top, Right, Bottom; }

[StructLayout(LayoutKind.Sequential)]
public struct POINT { public int X, Y; }

[StructLayout(LayoutKind.Sequential)]
public struct MSG { public IntPtr hwnd; public uint message; public UIntPtr wParam; public IntPtr lParam; public uint time; public int x, y; }

[StructLayout(LayoutKind.Sequential)]
public struct GUITHREADINFO
{
    public int cbSize;
    public uint flags;
    public IntPtr hwndActive, hwndFocus, hwndCapture, hwndMenuOwner, hwndMoveSize, hwndCaret;
    public RECT rcCaret;
}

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

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool GetGUIThreadInfo(uint thread, ref GUITHREADINFO info);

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

// The window that has the mouse captured in the thread `thread`, or zero.
public static IntPtr CaptureOf(uint thread)
{
    GUITHREADINFO info = new GUITHREADINFO();
    info.cbSize = Marshal.SizeOf(typeof(GUITHREADINFO));
    if (!GetGUIThreadInfo(thread, ref info)) throw new System.ComponentModel.Win32Exception();
    return info.hwndCapture;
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
$api = [Meiga.Tools.SettingsCheck]

$WM_SETFOCUS = 0x0007
$WM_KILLFOCUS = 0x0008
$WM_CLOSE = 0x0010
$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_MOUSEMOVE = 0x0200
$WM_LBUTTONDOWN = 0x0201
$WM_LBUTTONUP = 0x0202
$WM_MOUSEWHEEL = 0x020A
$MK_LBUTTON = 0x0001
$WHEEL_DELTA = 120
$MAPVK_VK_TO_VSC = 0
$VK_RETURN = 0x0D
$VK_ESCAPE = 0x1B
$VK_LEFT = 0x25
$VK_RIGHT = 0x27
$VK_DOWN = 0x28
$VK_X = 0x58
$VK_Z = 0x5A
# The keys that a keyboard sends with the bit of the extended keys.
$extendedKeys = $VK_LEFT, $VK_RIGHT, $VK_DOWN
# The modifier keys of the chords: the key whose messages go down and up,
# and the keys that it sets down in the key state.
$chordKeys = @{
    Ctrl = @{ Code = 0x11; Down = 0x11, 0xA2 }
    Shift = @{ Code = 0x10; Down = 0x10, 0xA0 }
}
# SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS
$SWP_RESIZE_ONLY = 0x0002 -bor 0x0004 -bor 0x0010 -bor 0x4000
# The console of each tab: the one of the ConPTY of meiga, or the one of
# Windows if the ConPTY is not next to meiga.exe.
$consoles = 'OpenConsole.exe', 'conhost.exe'

# The themes that the check chooses, as crates/meiga-core/src/theme.rs has
# them: their background and their text. fraga is the one by default.
$fraga = @{ Background = 0x0f2f2d; Text = 0xeef5f3 }
$noite = @{ Background = 0x111317; Text = 0xf2f3f5 }
$queimada = @{ Background = 0x16142b; Text = 0xefedfb }

# The script of the first tab. Each time the check sets the event
# <Name>-go, it does its next step and reports it in $Log, and sets
# <Name>-done. The tab that the check opens later runs it too, with the same
# arguments.
$program = @'
param([Parameter(Mandatory)][string]$Name, [Parameter(Mandatory)][string]$Log)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$e = [char]27
$block = [char]0x2588
$out = [Console]::Out
# The second tab only gets a title, and waits until it closes.
$created = $false
$first = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::ManualReset, "$Name-first", [ref]$created)
if (-not $created) {
    $out.Write("$e[?25l$e]0;meiga-settings-2$e\")
    $null = $first.WaitOne()
    exit
}
$go = [Threading.EventWaitHandle]::OpenExisting("$Name-go")
$done = [Threading.EventWaitHandle]::OpenExisting("$Name-done")
Add-Type -Namespace MeigaCheck -Name Console -MemberDefinition @"
[DllImport("kernel32.dll")] public static extern System.IntPtr GetStdHandle(int handle);
[DllImport("kernel32.dll")] public static extern bool ReadConsoleInputW(System.IntPtr handle, [System.Runtime.InteropServices.Out] byte[] records, uint count, out uint read);
"@
$in = [MeigaCheck.Console]::GetStdHandle(-10)
# Up to 64 INPUT_RECORD of 20 bytes: the type of the event in the first two
# and, for a key, whether it goes down from byte 4, and its virtual-key code
# from byte 10.
$records = [byte[]]::new(20 * 64)
# The keys that reach the program until Z goes up: the virtual-key code of
# each one, with + when it goes down and - when it goes up.
function Read-Keys {
    $keys = [Collections.Generic.List[string]]::new()
    while ($true) {
        $read = 0
        $null = [MeigaCheck.Console]::ReadConsoleInputW($in, $records, 64, [ref]$read)
        for ($at = 0; $at -lt 20 * $read; $at += 20) {
            if ([BitConverter]::ToUInt16($records, $at) -ne 1) { continue }
            $down = [BitConverter]::ToInt32($records, $at + 4) -ne 0
            $key = [BitConverter]::ToUInt16($records, $at + 10)
            $keys.Add("$key$(if ($down) { '+' } else { '-' })")
            if ($key -eq 0x5A -and -not $down) { return $keys -join ' ' }
        }
    }
}
$steps = @(
    # Hide the cursor, so that it never blinks, give the tab a title, write a
    # full block in the first cell, and tell the process.
    { $out.Write("$e[?25l$e]0;meiga-settings-1$e\$e[2J$e[H$block"); "ready $PID" },
    # And another block on the third row, while the page covers it.
    { $out.Write("$e[3;1H$block"); 'wrote' },
    { "keys $(Read-Keys)" },
    { "keys $(Read-Keys)" }
)
foreach ($step in $steps) {
    if (-not $go.WaitOne(120000)) { exit 1 }
    [IO.File]::AppendAllText($Log, "$(& $step)`n")
    $null = $done.Set()
}
# Until the tab closes, which ends this script.
$null = $go.WaitOne()
'@

$name = "meiga-check-settings-$PID"
$temp = [IO.Path]::GetTempPath()
$log = Join-Path $temp "$name.csv"
$reports = Join-Path $temp "$name.txt"
$work = Join-Path $temp $name
$script = Join-Path $work 'program.ps1'
# meiga reads its configuration from %APPDATA%\meiga\config.toml, whose
# folder is not there yet, as for a new user. And it saves its session in
# %LOCALAPPDATA%\meiga\session.toml (ADR 0049), and restores it (ADR 0050).
# With folders of its own, the check leaves the files of the user as they
# are, and does not use them. The programs in the tabs get those folders too.
$appdata = Join-Path $work 'appdata'
$localappdata = Join-Path $work 'local'
$config = Join-Path $appdata 'meiga\config.toml'
$null = New-Item -ItemType Directory -Force -Path $appdata, $localappdata
Set-Content -LiteralPath $script -Value $program -Encoding utf8NoBOM
Remove-Item -LiteralPath $reports -ErrorAction SilentlyContinue
$go = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-go")
$done = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-done")

# The config.toml that the check writes later, as a user does: with comments
# of its own, and without the ones of the example. New tabs run the script.
$mine = @"
# The settings of the check.
default_profile = 'Check' # for the new tabs

[appearance]
size = 14 # large
theme = "queimada" # dark

[[profiles]]
name = "Check"
command = 'pwsh -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$script" -Name $name -Log "$reports"'

"@.Replace("`r`n", "`n")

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
    $point = [Meiga.Tools.SettingsCheck+POINT]::new()
    if (-not $api::GetCursorPos([ref]$point)) { return }
    $inside = [Meiga.Tools.SettingsCheck+POINT]::new()
    $inside.X = $point.X
    $inside.Y = $point.Y
    $rect = [Meiga.Tools.SettingsCheck+RECT]::new()
    if (-not $api::ScreenToClient($window, [ref]$inside) -or -not $api::GetClientRect($window, [ref]$rect) -or
        $inside.X -lt 0 -or $inside.Y -lt 0 -or $inside.X -ge $rect.Right -or $inside.Y -ge $rect.Bottom) {
        return
    }
    if ($null -eq $script:pointer) { $script:pointer = $point }
    $title = [Meiga.Tools.SettingsCheck+POINT]::new()
    $title.X = [Math]::Floor($rect.Right / 2)
    $title.Y = -8
    $null = $api::ClientToScreen($window, [ref]$title)
    if (-not $api::SetCursorPos($title.X, $title.Y)) {
        throw "Could not move the pointer out of the window: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# The client area of the window.
function Get-Client {
    $client = [Meiga.Tools.SettingsCheck+RECT]::new()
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
    $rect = [Meiga.Tools.SettingsCheck+RECT]::new()
    $corner = [Meiga.Tools.SettingsCheck+POINT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect) -or -not $api::ClientToScreen($window, [ref]$corner)) {
        throw "Could not read where the window of $exe is."
    }
    if ($corner.Y -ne $rect.Top) { return 0 }
    # SM_CXPADDEDBORDER and SM_CYSIZEFRAME.
    $api::GetSystemMetricsForDpi(92, $dpi) + $api::GetSystemMetricsForDpi(33, $dpi)
}

# The layout of the bar with $Count tabs, as meiga computes it (see
# crates/meiga-core/src/ui/tabbar.rs): the band where the window is resized
# above the row of tabs, the tabs a gap below it, after the button of the
# explorer, and on the right of the bar the buttons of the window, the ones
# of the mode and of the settings before them, and the room to drag it.
function Get-Bar([int]$Count) {
    $client = Get-Client
    $band = Get-Band
    $row = Get-Scaled 32
    $height = $band + $row
    $gap = Get-Scaled 4
    $top = $band + $gap
    $newSide = Get-Scaled 28
    $profilesSide = Get-Scaled 24
    # The button of the explorer, with a gap on each side, before the tabs.
    $explorerSide = Get-Scaled 28
    $lead = 2 * $gap + $explorerSide
    # The buttons of the mode and of the settings, each one with a gap on its
    # right, before the buttons of the window.
    $settingsSide = Get-Scaled 28
    $captions = 3 * (Get-Scaled 46)
    $fixed = $lead + 2 * $gap + $newSide + $profilesSide + (Get-Scaled 45) + 2 * ($settingsSide + $gap) + $captions
    $width = [int][Math]::Min((Get-Scaled 240), [Math]::Floor([Math]::Max(0, $client.Right - $fixed) / $Count))
    $tabs = foreach ($index in 0..($Count - 1)) {
        New-Rect ($lead + $index * $width) $top ($lead + ($index + 1) * $width) $height
    }
    $settingsRight = $client.Right - $captions - $gap
    $modeRight = $settingsRight - $settingsSide - $gap
    [pscustomobject]@{
        Rect = New-Rect 0 0 $client.Right $height
        Height = $height
        Explorer = New-Rect $gap $top ($gap + $explorerSide) $height
        Tabs = @($tabs)
        Mode = New-Rect ($modeRight - $settingsSide) $top $modeRight $height
        Settings = New-Rect ($settingsRight - $settingsSide) $top $settingsRight $height
    }
}

# The layout of the settings page, as meiga computes it (see
# crates/meiga-core/src/ui/settings.rs): all that is below the bar, with a
# column on the left, and the rows on its right, under a line. In the column,
# the highlights of the four sections, below the title; in the rows, the
# cards of the four dark themes, in the third row, below its name and its
# note, a line each, as the ones of the second row, the mode; the first one,
# the language, has no note, and is as high as its list. $Cell is how
# wide the cells of the text of the bar are, and $Line, how high.
function Get-Page([int]$Cell, [int]$Line) {
    $client = Get-Client
    $top = (Get-Band) + (Get-Scaled 32)
    $side = Get-Scaled 4
    # As wide as its longest item, "Open config.toml", of 16 characters.
    $column = 16 * $Cell + 2 * ($side + (Get-Scaled 11))
    $between = Get-Scaled 2
    $item = Get-Scaled 28
    $sections = foreach ($index in 0..3) {
        $at = $top + (Get-Scaled 40) + $index * ($item + 2 * $between) + $between
        New-Rect $side $at ($column - $side) ($at + $item)
    }
    $view = New-Rect ($column + (Get-Scaled 1)) $top $client.Right $client.Bottom
    $left = $view.Left + (Get-Scaled 16)
    $right = [Math]::Min($client.Right - (Get-Scaled 16), $left + (Get-Scaled 640))
    $gap = Get-Scaled 8
    $columns = [Math]::Floor(($right - $left + $gap) / ((Get-Scaled 136) + $gap))
    $width = [Math]::Min([Math]::Floor(($right - $left + $gap) / $columns) - $gap, (Get-Scaled 160))
    # The language, with a gap above its list and another one below; the
    # mode, the same with its text, below a line; and the cards below
    # another line, a gap and their text.
    $list = [Math]::Max((Get-Scaled 26), $Line)
    $below = $top + (Get-Scaled 2) + 2 * (Get-Scaled 10) + $list +
    (Get-Scaled 1) + 2 * (Get-Scaled 10) + [Math]::Max((Get-Scaled 26), 2 * $Line) +
    (Get-Scaled 1) + (Get-Scaled 10) + 2 * $Line + $gap
    $cards = foreach ($index in 0..3) {
        $x = $left + ($index % $columns) * ($width + $gap)
        $y = $below + [Math]::Floor($index / $columns) * ((Get-Scaled 56) + $gap)
        New-Rect $x $y ($x + $width) ($y + (Get-Scaled 56))
    }
    [pscustomobject]@{
        Rect = New-Rect 0 $top $client.Right $client.Bottom
        Sections = @($sections)
        View = $view
        Cards = @($cards)
    }
}

# The middle of a rectangle.
function Get-Middle($Rect) {
    [pscustomobject]@{ X = [Math]::Floor(($Rect.Left + $Rect.Right) / 2); Y = [Math]::Floor(($Rect.Top + $Rect.Bottom) / 2) }
}

# A point of a tab, on its title, away from its close button.
function Get-TabPoint($Tab) {
    [pscustomobject]@{ X = $Tab.Left + (Get-Scaled 8) + 4; Y = [Math]::Floor(($Tab.Top + $Tab.Bottom) / 2) }
}

# A mouse message at a point: the message, its wParam and its lParam.
function Get-Mouse([int]$Message, [long]$WParam, $Point) {
    $Message, $WParam, (([int]$Point.X -band 0xFFFF) -bor (([int]$Point.Y -band 0xFFFF) -shl 16))
}

# A turn of the wheel by $Notches, forward if positive, with the pointer at
# $Point of the client area, which Windows gives on the screen.
function Get-Wheel([int]$Notches, $Point) {
    $screen = [Meiga.Tools.SettingsCheck+POINT]::new()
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

# A click at $Point: the pointer moves there, and the left button goes down
# and up.
function Send-Click($Point) {
    Send-Mouse @(
        Get-Mouse $WM_MOUSEMOVE 0 $Point
        Get-Mouse $WM_LBUTTONDOWN $MK_LBUTTON $Point
        Get-Mouse $WM_LBUTTONUP 0 $Point
    )
}

# Opens the settings page with a click on its button.
function Open-Page {
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $bar.Settings)
    Assert-Drawn $start @($page.Rect, $bar.Settings) 'A click on the button of the settings'
}

# Gives the window the focus again: it loses it, and gets it back, as when
# the user goes to another window and comes back.
function Send-Focus {
    foreach ($message in $WM_KILLFOCUS, $WM_SETFOCUS) {
        if (-not $api::PostMessageW($window, $message, [UIntPtr]::Zero, [IntPtr]::Zero)) {
            throw "PostMessageW failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
        }
    }
}

# Shares the input of this thread with the one of the window, whose key
# state PostAll sets: SetKeyboardState sets the key state of the thread
# that calls it. This thread needs a message queue, which PeekMessageW
# creates.
function Join-Input {
    $message = [Meiga.Tools.SettingsCheck+MSG]::new()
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
# keys for the ones that a keyboard sends so. With $Repeat, it goes down
# again, as Windows repeats a key that stays down.
function Get-Key([int]$Code, [bool]$Down, [bool]$Repeat) {
    $scan = $api::MapVirtualKeyExW($Code, $MAPVK_VK_TO_VSC, $api::GetKeyboardLayout($thread))
    [long]$bits = 1 -bor ($scan -shl 16)
    if ($Code -in $extendedKeys) { $bits = $bits -bor 0x01000000L }
    if ($Down) {
        # The key was down (bit 30).
        if ($Repeat) { $bits = $bits -bor 0x40000000L }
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

# Holds $Code: it goes down $Times times, as Windows repeats a key that stays
# down, and then up.
function Send-Held([int]$Code, [int]$Times) {
    $messages = @(foreach ($time in 1..$Times) { Get-Key $Code $true ($time -gt 1) }) + @(Get-Key $Code $false)
    $api::PostAll($window, $thread, [long[]]$messages, [byte[]]::new(256))
}

# Types $Chord, such as "Ctrl+Shift+Y" or "Ctrl+OemComma", as a keyboard
# does: its modifier keys go down, its key goes down and up, and its modifier
# keys go up, the other way round. The thread of the window gets the key
# state of the chord while it reads them (see PostAll).
function Send-Chord([string]$Chord) {
    $parts = $Chord -split '\+'
    $modifiers = @(foreach ($part in ($parts | Select-Object -SkipLast 1)) { $chordKeys[$part] })
    $key = $parts[-1]
    $code = if ($key -cmatch '^[0-9A-Z]$') { [int][char]$key } else { [int][ConsoleKey]$key }
    $messages = @(
        foreach ($modifier in $modifiers) { Get-Key $modifier.Code $true }
        Get-Key $code $true
        Get-Key $code $false
        for ($index = $modifiers.Count - 1; $index -ge 0; $index--) { Get-Key $modifiers[$index].Code $false }
    )
    $state = [byte[]]::new(256)
    foreach ($down in $modifiers | ForEach-Object { $_.Down }) { $state[$down] = 0x80 }
    $api::PostAll($window, $thread, [long[]]$messages, $state)
}

# Checks that the program of the first tab got the keys $Expected, as the
# codes of their keys, with + going down and - going up, ending with Z, which
# the check types; otherwise throws what $What says.
function Assert-Keys([string]$Expected, [string]$What) {
    Send-Press $VK_Z
    $keys = (Invoke-Step 'read the keys') -replace '^keys ', ''
    if ($keys -ne $Expected) {
        throw "$What, the program got the keys '$keys' instead of '$Expected'."
    }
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
        $script:shotHeight = $height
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

# What is wrong with the bar in the last capture, with $Theme, or nothing: it
# has the colour that meiga derives from the background, as Ui::derive does,
# before the button of the mode, where the window is dragged from.
function Get-BarProblem($Theme, [string]$When) {
    $bar = Get-Bar 1
    Get-ColourProblem ($bar.Mode.Left - (Get-Scaled 16)) ([Math]::Floor($bar.Height / 2)) `
        (Get-Mix $Theme.Background 0 102) "$When, the bar"
}

# What is wrong with the page in the last capture, with $Theme, or nothing:
# the bar, and the column of the sections, below the last one, whose colour
# is a little of the text over the background.
function Get-PageProblem($Theme, [string]$When) {
    $problem = Get-BarProblem $Theme $When
    if ($problem) { return $problem }
    $column = (Get-Page 7 15).Sections[3]
    Get-ColourProblem ($column.Left + (Get-Scaled 8)) ($column.Bottom + (Get-Scaled 12)) `
        (Get-Mix $Theme.Background $Theme.Text 13) "$When, the page"
}

# What is wrong with the terminal of the first tab in the last capture, with
# $Theme, or nothing: the bar; the margin on the left of the grid, with the
# background; and the block in its first cell, with the text.
function Get-TerminalProblem($Theme, [string]$When) {
    $problem = Get-BarProblem $Theme $When
    if ($problem) { return $problem }
    $client = Get-Client
    $top = (Get-Band) + (Get-Scaled 32)
    $problem = Get-ColourProblem 1 ($top + [Math]::Floor(($client.Bottom - $top) / 2)) $Theme.Background "$When, the margin of the terminal"
    if ($problem) { return $problem }
    if ((Get-BlockHeight $Theme.Text) -eq 0) { "$When, the block in the first cell is not there." }
}

# The height of the block in the first cell of the terminal, in the colour
# $Text, at its left edge: the rows of pixels of that colour from the top of
# the grid, $Down rows of pixels lower. Zero if the first one is not.
function Get-BlockHeight([int]$Text, [int]$Down = 0) {
    $x = (Get-Scaled 8) + 1
    $y = (Get-Band) + (Get-Scaled 32) + (Get-Scaled 8) + $Down
    $height = 0
    while ($y + $height -lt $shotHeight -and (Get-Pixel $x ($y + $height)) -eq $Text) { $height++ }
    $height
}

# $Text with $New in a line of its own below the line $Line, as the page
# writes a value in the file: below the line that has it commented.
function Add-Line([string]$Text, [string]$Line, [string]$New) {
    $at = $Text.IndexOf("`n$Line`n", [StringComparison]::Ordinal)
    if ($at -lt 0) { throw "The example has no line '$Line'." }
    $Text.Insert($at + $Line.Length + 2, "$New`n")
}

# Waits until meiga stops drawing, and checks that config.toml has $Text,
# and that its folder has nothing else: meiga writes a file next to it, and
# puts it in its place.
function Assert-Config([string]$Text, [string]$What) {
    Wait-Quiet 400
    if (-not (Test-Path -LiteralPath $config)) { throw "$What did not create config.toml." }
    $found = [IO.File]::ReadAllText($config)
    if ($found -cne $Text) {
        throw "$What left this config.toml:`n$found`ninstead of this one:`n$Text"
    }
    $others = @(Get-ChildItem -LiteralPath (Split-Path $config) -Force | Where-Object Name -NE 'config.toml')
    if ($others.Count -gt 0) {
        throw "$What left $($others.Name -join ' and ') next to config.toml."
    }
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
$locked = $null
$shot = $null
$shotWidth = 0
$shotHeight = 0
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

    # 1. The button of the settings opens the page, over the terminal: the
    # frame draws the page and the button, lit. While it is open, nothing is
    # drawn when nothing changes, nor when the program writes under it. Esc
    # closes it, and the terminal shows what the program wrote: a block in
    # the third row, two rows below the first one.
    $first = [int]((Invoke-Step 'start') -split ' ')[1]
    Wait-Title 'meiga-settings-1' 'With one tab'
    Move-Pointer
    Wait-Quiet 400
    $bar = Get-Bar 1
    # The size of the cells comes in step 3: until then, only what does not
    # depend on it is right.
    $page = Get-Page 7 15
    Wait-Capture { Get-TerminalProblem $fraga 'Without config.toml' }
    $small = Get-BlockHeight $fraga.Text
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $bar.Settings)
    Assert-Drawn $start @($page.Rect, $bar.Settings) 'A click on the button of the settings'
    if ($api::CaptureOf($thread) -ne [IntPtr]::Zero) {
        throw 'The window kept the mouse after a click on the button of the settings.'
    }
    $invariant = [Globalization.CultureInfo]::InvariantCulture
    $opened = @(Get-Frames $start | Where-Object { @(Get-Areas $_ | Where-Object { Test-Inside $page.Rect $_ }).Count -gt 0 })[0]
    $took = (([double]$opened.compose_us + [double]$opened.present_us) / 1000).ToString('0.00', $invariant)
    Wait-Capture { Get-PageProblem $fraga 'With the page open' }
    $start = @(Get-Log).Count
    Start-Sleep -Seconds 1
    Assert-Nothing $start 'While the page was open and nothing changed'
    $null = Invoke-Step 'write under the page'
    Assert-Nothing $start 'While the page was open, the program wrote under it'
    Send-Press $VK_ESCAPE
    Assert-Drawn $start @($page.Rect, $bar.Settings) 'Esc'
    Wait-Capture {
        $problem = Get-TerminalProblem $fraga 'With the page closed'
        if ($problem) { return $problem }
        if ((Get-BlockHeight $fraga.Text (2 * $small)) -ne $small) { 'With the page closed, the block that the program wrote under it is not there.' }
    }
    Write-Host "OK: the button of the settings opens the page over the terminal, and draws only the page and the button ($took ms to compose and present); while it is open, nothing is drawn when nothing changes (1 s), nor when the program writes under it; Esc closes it, and the terminal shows what the program wrote."

    # 2. Ctrl+Comma opens it, and closes it. The program gets Ctrl going down
    # and up the first time, and nothing else: not even Ctrl going up the
    # second time, which went down for the page.
    $start = @(Get-Log).Count
    Send-Chord 'Ctrl+OemComma'
    Assert-Drawn $start @($page.Rect, $bar.Settings) 'Ctrl+Comma'
    $start = @(Get-Log).Count
    Send-Press $VK_X
    Assert-Nothing $start 'X on the page'
    Send-Chord 'Ctrl+OemComma'
    Assert-Drawn $start @($page.Rect, $bar.Settings) 'Ctrl+Comma on the page'
    Assert-Keys '17+ 17- 90+ 90-' 'After Ctrl+Comma, X and Ctrl+Comma'
    Write-Host 'OK: Ctrl+Comma opens the page too, and closes it; the program gets none of the keys of the page, neither going down nor going up, but it gets Ctrl going up, which went down for it before the page opened.'

    # 3. The pointer draws only what it lights: the second section, whose
    # highlight tells how wide the cells of the text are, and the second
    # card, whose top tells how high they are. With both, the layout of the
    # page is the one that meiga has.
    Open-Page
    $start = @(Get-Log).Count
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 ([pscustomobject]@{ X = Get-Scaled 20; Y = (Get-Middle $page.Sections[1]).Y }))
    Wait-Quiet 400
    $lit = @(Get-Areas (Get-Frames $start))
    if ($lit.Count -eq 0) { throw 'The pointer on the second section drew nothing.' }
    $cell = ($lit[0].Right + (Get-Scaled 4) - 2 * ((Get-Scaled 4) + (Get-Scaled 11))) / 16
    if ($cell -lt 1 -or $cell -ne [Math]::Floor($cell)) {
        throw "The highlight of the second section goes from $(Show-Rect $lit[0]): its text has not 16 cells."
    }
    $guess = Get-Scaled 15
    $page = Get-Page $cell $guess
    Assert-Drawn $start @($page.Sections[1]) 'The pointer on the second section'
    $start = @(Get-Log).Count
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 (Get-Middle $page.Cards[1]))
    Wait-Quiet 400
    $lit = @(Get-Areas (Get-Frames $start) | Where-Object { $_.Left -ge $page.View.Left })
    if ($lit.Count -eq 0) { throw 'The pointer on the second card drew nothing.' }
    $line = $guess + ($lit[0].Top - $page.Cards[1].Top) / 4
    if ($line -lt 1 -or $line -ne [Math]::Floor($line)) {
        throw "The second card goes from $(Show-Rect $lit[0]): it is not below four lines of text."
    }
    $page = Get-Page $cell $line
    Assert-Drawn $start @($page.Cards[1]) 'The pointer on the second card' @($page.Sections[1])
    Write-Host "OK: the pointer draws only the item that it lights, where the layout of the page says: the second section and the second card, with cells of $cell x $line pixels."

    # 4. Without config.toml, a click on the card of noite, the second one,
    # creates it, with the example and the theme below its line, and the
    # window takes its colours at once. Left goes to the one before, fraga.
    if (Test-Path -LiteralPath (Split-Path $config)) { throw 'The page created the folder of config.toml before any change.' }
    Send-Click (Get-Middle $page.Cards[1])
    $changed = Add-Line $example '#theme = "fraga"' 'theme = "noite"'
    Assert-Config $changed 'A click on the card of noite'
    Wait-Capture { Get-PageProblem $noite 'After a click on the card of noite' }
    Send-Press $VK_LEFT
    Assert-Config ($changed.Replace("`ntheme = `"noite`"`n", "`ntheme = `"fraga`"`n")) 'Left, on the card of noite'
    Wait-Capture { Get-PageProblem $fraga 'After Left on the card of noite' }
    Write-Host 'OK: without config.toml, a click on the card of noite creates it, with the example of meiga and the theme below the line that has it commented, and the window takes its colours at once; Left chooses fraga, the theme before.'

    # 5. The config.toml of the user, with the focus back: the page stays
    # open, with its colours. Four times Down go from the dark theme to the
    # size of the font, and Right, which goes down four times, adds 4 points.
    # The rest of the file stays as it was. Once the page closes, the block
    # is higher.
    [IO.File]::WriteAllText($config, $mine)
    Send-Focus
    Wait-Capture { Get-PageProblem $queimada 'With the config.toml of the user and the focus back' }
    Send-Press $VK_DOWN, $VK_DOWN, $VK_DOWN, $VK_DOWN
    Send-Held $VK_RIGHT 4
    $changed = $mine.Replace('size = 14 # large', 'size = 18 # large')
    Assert-Config $changed 'Right four times on the size of the font'
    Send-Press $VK_ESCAPE
    Wait-Capture {
        $problem = Get-TerminalProblem $queimada 'With the size 18'
        if ($problem) { return $problem }
        $large = Get-BlockHeight $queimada.Text
        if ($large -lt 1.3 * $small -or $large -gt 1.7 * $small) {
            "With the size 18, the block is $large pixels high, instead of one time and a half $small."
        }
    }
    Write-Host 'OK: the config.toml that the user writes shows in the page when the window gets the focus back; Down and Right change the size of the font, also while Right repeats, and nothing else in the file: its comments and its other values stay; once the page closes, the characters of the terminal are higher.'

    # 6. A click on the last section shows the shortcuts. Right goes to the
    # chord of the first one, New tab, and to its button +, and Enter asks
    # for the keys: Esc only stops that. Ctrl+Shift+Y goes to the file, in a
    # table at its end, and does nothing else. When the page closes, it opens
    # a tab.
    Open-Page
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $page.Sections[3])
    $null = Assert-Inside $start $page.Rect 'A click on the last section'
    Send-Press $VK_RIGHT, $VK_RIGHT, $VK_RETURN
    Send-Press $VK_ESCAPE
    Assert-Config $changed 'Esc, while the page asked for the keys of a shortcut'
    Wait-Capture { Get-PageProblem $queimada 'After Esc, while the page asked for the keys of a shortcut' }
    Send-Press $VK_RETURN
    Send-Chord 'Ctrl+Shift+Y'
    $changed += "`n[shortcuts]`n`"ctrl+shift+y`" = `"new_tab`"`n"
    Assert-Config $changed 'Ctrl+Shift+Y, while the page asked for the keys of a shortcut'
    if (@(Get-Shells).Count -ne 1) { throw 'Ctrl+Shift+Y opened a tab while the page asked for the keys of a shortcut.' }
    Send-Press $VK_ESCAPE
    Wait-Capture { Get-TerminalProblem $queimada 'With the page closed, after a new shortcut' }
    Send-Chord 'Ctrl+Shift+Y'
    Wait-For { @(Get-Shells).Count -eq 2 } { 'Ctrl+Shift+Y, which the page gave to a new tab, did not open one.' }
    Wait-Title 'meiga-settings-2' 'After Ctrl+Shift+Y'
    $second = @(Get-Shells | Where-Object ProcessId -NE $first)[0].ProcessId
    Write-Host 'OK: in the section of the shortcuts, the arrows and Enter ask for the keys of a new one: Esc only stops asking, and Ctrl+Shift+Y is written in config.toml, in a new table at its end; once the page closes, it opens a tab, with the profile that the file says.'

    # 7. The wheel, on the shortcuts, which do not fit: each turn draws only
    # the part of the rows, down and up again, and no more once they are at
    # the top. The page stays open when the window changes size.
    Wait-Quiet 400
    Open-Page
    $point = Get-Middle $page.View
    foreach ($notches in -1, 1) {
        $start = @(Get-Log).Count
        Send-Mouse (Get-Wheel $notches $point)
        Assert-Drawn $start @($page.View) "The wheel, $notches"
    }
    $start = @(Get-Log).Count
    Send-Mouse (Get-Wheel 1 $point)
    Assert-Nothing $start 'The wheel up, with the first row at the top'
    $rect = [Meiga.Tools.SettingsCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect)) {
        throw "Could not read the size of the window of $exe."
    }
    $start = @(Get-Log).Count
    if (-not $api::SetWindowPos($window, [IntPtr]::Zero, 0, 0, $rect.Right - $rect.Left - 90, $rect.Bottom - $rect.Top - 60, $SWP_RESIZE_ONLY)) {
        throw 'SetWindowPos could not change the size of the window.'
    }
    Wait-For { @(Get-Log | Select-Object -Skip $start | Where-Object kind -EQ 'compose').Count -gt 0 } `
    { 'The window was not composed at its new size.' }
    Wait-Quiet 400
    $bar = Get-Bar 2
    $page = Get-Page $cell $line
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    Assert-Drawn $start @($page.Rect, $bar.Settings) 'Esc, after the window changed size'
    Write-Host 'OK: the wheel scrolls the rows, and draws only their part of the page, as far as they go; the page stays open, in its new place, when the window changes size.'

    # 8. A click on the first tab closes the page, and shows the tab. The
    # button of the explorer closes the page too, and opens the panel, a third
    # of the window wide: the frame draws both, and the two buttons. With the
    # panel open, the button of the settings only closes it, as any click out
    # of it (ADR 0038); then another click opens the page. Of all the keys
    # since the step 2, the program gets only Ctrl and Shift going down for
    # the shortcut of the step 6, before its new tab was shown.
    Open-Page
    Send-Click (Get-TabPoint $bar.Tabs[0])
    Wait-Title 'meiga-settings-1' 'After a click on the first tab, with the page open'
    Wait-Capture { Get-TerminalProblem $queimada 'After a click on the first tab, with the page open' }
    Wait-Quiet 400
    Open-Page
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $bar.Explorer)
    Assert-Drawn $start @($page.Rect, $bar.Settings, $bar.Explorer) 'The button of the explorer, with the page open'
    $width = [Math]::Min([Math]::Max([Math]::Floor($page.Rect.Right / 3), (Get-Scaled 240)), (Get-Scaled 480))
    $panel = New-Rect 0 $page.Rect.Top $width $page.Rect.Bottom
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $bar.Settings)
    Assert-Drawn $start @($panel, $bar.Explorer) 'The button of the settings, with the explorer open' @($bar.Settings)
    Open-Page
    Send-Press $VK_ESCAPE
    Assert-Keys '17+ 16+ 90+ 90-' 'After the page, the explorer and the tabs'
    Write-Host 'OK: a click on a tab closes the page, and shows the tab; the button of the explorer closes the page and opens the panel, and then the button of the settings only closes the panel, as any click out of it; and the program got none of the keys of the page.'

    # 9. While another program keeps config.toml open and does not let
    # anybody change it, a click on the card of noite changes nothing. The
    # first click opens the section of the themes: the page keeps the last
    # one that it had.
    $locked = [IO.File]::Open($config, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    Open-Page
    Send-Click (Get-Middle $page.Sections[0])
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $page.Cards[1])
    $null = Assert-Inside $start $page.Rect 'A click on the card of noite, which config.toml does not take'
    Assert-Config $changed 'A click on the card of noite, with config.toml open in another program,'
    Wait-Capture { Get-PageProblem $queimada 'With config.toml open in another program' }
    $locked.Dispose()
    $locked = $null
    Send-Click (Get-Middle $page.Cards[1])
    $changed = $changed.Replace('theme = "queimada" # dark', 'theme = "noite" # dark')
    Assert-Config $changed 'A click on the card of noite'
    Wait-Capture { Get-PageProblem $noite 'After a click on the card of noite again' }
    Write-Host 'OK: while another program keeps config.toml open, a click on a theme leaves the file and the colours as they were, and draws only the page; then the same click changes them.'

    # 10. With the page open, closing the window ends meiga.
    if (-not $api::PostMessageW($window, $WM_CLOSE, [UIntPtr]::Zero, [IntPtr]::Zero)) {
        throw "Could not ask the window of $exe to close."
    }
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after its window closed with the page open."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0."
    }
    Wait-Ended $first 'The program of the first tab'
    Wait-Ended $second 'The program of the second tab'
    Write-Host 'OK: with the page open, closing the window ends meiga.exe with exit code 0.'
    $passed = $true
}
finally {
    Split-Input
    if ($locked) { $locked.Dispose() }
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
