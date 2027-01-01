<#
.SYNOPSIS
Checks the ring that meiga.exe turns in a tab while something works in it:
when it shows and when it goes, that each of its steps draws only the ring,
and that nothing is drawn once nothing works.

.DESCRIPTION
Starts meiga.exe with its frame log (--trace-frames), with an APPDATA and a
LOCALAPPDATA of its own, and with PowerShell 7 in its first tab, whose shell
integration tells when a command runs. The second tab runs a PowerShell
script, of which no shell tells anything, and which writes what the check
asks it to, as a program that says what it does. The check types commands in
the first tab, computes where the tabs are as meiga does (ADR 0020), reads in
the frame log what each frame draws, and looks at the pixels that the window
has. It checks that (subphase 10.3, ADR 0068):

- at the prompt of the shell, and after a command that ends at once, nothing
  is drawn in the bar;
- while a command runs that takes longer, and writes nothing, its tab has a
  ring before its title, also if it is the one that the window shows: half a
  second after the command starts, one frame draws the title, and then each
  frame draws only the ring, at another step of its turn, 12.5 times per
  second at most;
- once the command ends, one frame draws the title, without the ring, and then
  nothing is drawn in the bar;
- a program that says nothing, and that no shell tells of, has no ring; but it
  has one while it says that it has done a part of its work (OSC 9;4), or that
  it works (OSC 7501), although it writes no text;
- the ring of a tab that the window does not show turns too, and goes when its
  command ends;
- while the window is minimized, nothing is drawn; once it is restored, the
  ring turns again;
- with spinner = false in config.toml, the ring goes when the window gets the
  focus, and nothing is drawn although the program still works; with spinner
  = true, it turns again;
- closing the window ends meiga.exe with exit code 0, and its programs,
  without asking, because nothing works in them.

The ring turns also where Windows has its animations off, as it often has
them over Remote Desktop.

The commands that the check types do not go to the history of PowerShell: the
first one tells PSReadLine not to save any, and PSReadLine does not save that
one, because it has a secret (see check-state.ps1). At the end, the check
makes sure that the history of the user did not change.

As check-tabbar.ps1 does, the check moves the pointer out of the window, and
posts its keys while the thread of the window is suspended, with the key
state that they need, which it shares with the thread of the window (see
check-tabs.ps1).

It needs PowerShell 7 (pwsh) in the PATH, for the tabs; and the ConPTY of
meiga next to meiga.exe, which tools\package.ps1 copies there: the console of
Windows does not pass on all that the programs say.

If a check fails, the script ends meiga.exe and keeps the frame log.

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
# The ConPTY of meiga, next to it: only it passes on all that the programs
# say.
$bundled = (Test-Path -LiteralPath (Join-Path (Split-Path $Path) 'conpty.dll')) -and
(Test-Path -LiteralPath (Join-Path (Split-Path $Path) 'OpenConsole.exe'))
if (-not $bundled) {
    throw "The check of the ring needs the ConPTY of meiga next to $exe, which tools\package.ps1 copies there: the console of Windows does not pass on all that the programs say."
}

if (-not ('Meiga.Tools.SpinnerCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name SpinnerCheck -MemberDefinition @'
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
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsIconic(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool ShowWindowAsync(IntPtr window, int command);

[DllImport("user32.dll")]
public static extern int GetSystemMetricsForDpi(int index, uint dpi);

[DllImport("user32.dll")]
public static extern uint GetDpiForWindow(IntPtr window);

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
$api = [Meiga.Tools.SpinnerCheck]

$WM_SETFOCUS = 0x0007
$WM_KILLFOCUS = 0x0008
$WM_CLOSE = 0x0010
$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_CHAR = 0x0102
$MAPVK_VK_TO_VSC = 0
$SW_MINIMIZE = 6
$SW_RESTORE = 9
$VK_TAB = 0x09
$VK_RETURN = 0x0D
$VK_T = 0x54
# The modifier keys of the chords: the key whose messages go down and up,
# and the keys that it sets down in the key state.
$chordKeys = @{
    Ctrl = @{ Code = 0x11; Down = 0x11, 0xA2 }
    Shift = @{ Code = 0x10; Down = 0x10, 0xA0 }
}
# The console of each tab, of the ConPTY of meiga.
$consoles = 'OpenConsole.exe', 'conhost.exe'

# How long a step of the ring lasts, and how many pictures it has in a turn,
# as crates/meiga-core/src/ui/spinner.rs has them.
$step = 80
$steps = 12

# The script of the second tab: each time that the check sets the event
# <Name>-go, it writes the next one of these, and sets <Name>-done.
$program = @'
param([Parameter(Mandatory)][string]$Name)
$ErrorActionPreference = 'Stop'
$go = [Threading.EventWaitHandle]::OpenExisting("$Name-go")
$done = [Threading.EventWaitHandle]::OpenExisting("$Name-done")
$e = [char]27
# Without the cursor, which would blink.
[Console]::Out.Write("$e[?25l$e]0;meiga-spinner-2$e\")
foreach ($said in '9;4;3;0', '9;4;0;0', '7501;state=working', '7501;state=idle', '7501;state=working', '7501;state=idle') {
    if (-not $go.WaitOne(120000)) { exit 1 }
    [Console]::Out.Write("$e]$said$e\")
    $null = $done.Set()
}
$null = $go.WaitOne(120000)
'@

$name = "meiga-check-spinner-$PID"
$temp = [IO.Path]::GetTempPath()
$log = Join-Path $temp "$name.csv"
$work = Join-Path $temp $name
$script = Join-Path $work 'program.ps1'
# meiga reads its configuration from %APPDATA%\meiga\config.toml. And it
# saves its session in %LOCALAPPDATA%\meiga\session.toml (ADR 0049), and
# restores it (ADR 0050). With folders of its own, the check leaves the files
# of the user as they are, and does not use them. The programs in the tabs get
# those folders too.
$appdata = Join-Path $work 'appdata'
$localappdata = Join-Path $work 'local'
$config = Join-Path $appdata 'meiga\config.toml'
$null = New-Item -ItemType Directory -Force -Path (Split-Path $config), $localappdata
Set-Content -LiteralPath $script -Value $program -Encoding utf8NoBOM
# The events of the script, and the ones of the command that takes long.
$go, $done, $end, $began = foreach ($event in 'go', 'done', 'end', 'began') {
    [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-$event")
}

# The config.toml: new tabs run the script. With $Spinner, it has a line for
# the ring too.
function Set-Config([string]$Spinner) {
    $lines = @('# Written by tools/check-spinner.ps1.', "default_profile = 'Check'")
    if ($Spinner) { $lines += "spinner = $Spinner" }
    $lines += '', '[[profiles]]', "name = 'Check'",
    "command = 'pwsh -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File `"$script`" -Name $name'", ''
    [IO.File]::WriteAllText($config, ($lines -join "`n"), [Text.UTF8Encoding]::new($false))
}
Set-Config

# The history file of PSReadLine, as check-shell.ps1 reads it.
$history = Join-Path ([Environment]::GetFolderPath('ApplicationData')) 'Microsoft\Windows\PowerShell\PSReadLine\ConsoleHost_history.txt'
function Get-HistoryState {
    $file = Get-Item -LiteralPath $history -Force -ErrorAction Ignore
    if ($file -and $file.Length) { "$($file.Length) bytes, written $($file.LastWriteTimeUtc.ToString('o'))" } else { 'empty' }
}
$historyBefore = Get-HistoryState

# The first line in the shell of the first tab: PSReadLine saves no line from
# then on, and not this one either, because it has a secret. Then the command
# that ends at once, and the one that takes long, which ends when the check
# says; each of them sets an event when it starts.
$setup = "`$null = 'secret'; Set-PSReadLineOption -HistorySaveStyle SaveNothing; " +
"`$began, `$end = 'began', 'end' | ForEach-Object { [Threading.EventWaitHandle]::OpenExisting(`"$name-`$_`") }; " +
"function Invoke-Short { `$null = `$began.Set() }; " +
"function Invoke-Long { `$null = `$began.Set(); `$null = `$end.WaitOne(120000) }; Invoke-Short"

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

# The areas that the frames of $Lines presented: "x y w h;x y w h".
function Get-Areas($Lines) {
    foreach ($line in $Lines) {
        foreach ($area in ($line.areas -split ';' | Where-Object { $_ })) {
            $x, $y, $w, $h = [int[]]($area -split ' ')
            New-Rect $x $y ($x + $w) ($y + $h)
        }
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
    $point = [Meiga.Tools.SpinnerCheck+POINT]::new()
    if (-not $api::GetCursorPos([ref]$point)) { return }
    $inside = [Meiga.Tools.SpinnerCheck+POINT]::new()
    $inside.X = $point.X
    $inside.Y = $point.Y
    $rect = [Meiga.Tools.SpinnerCheck+RECT]::new()
    if (-not $api::ScreenToClient($window, [ref]$inside) -or -not $api::GetClientRect($window, [ref]$rect) -or
        $inside.X -lt 0 -or $inside.Y -lt 0 -or $inside.X -ge $rect.Right -or $inside.Y -ge $rect.Bottom) {
        return
    }
    if ($null -eq $script:pointer) { $script:pointer = $point }
    $title = [Meiga.Tools.SpinnerCheck+POINT]::new()
    $title.X = [Math]::Floor($rect.Right / 2)
    $title.Y = -8
    $null = $api::ClientToScreen($window, [ref]$title)
    if (-not $api::SetCursorPos($title.X, $title.Y)) {
        throw "Could not move the pointer out of the window: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# The client area of the window.
function Get-Client {
    $client = [Meiga.Tools.SpinnerCheck+RECT]::new()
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
    $rect = [Meiga.Tools.SpinnerCheck+RECT]::new()
    $corner = [Meiga.Tools.SpinnerCheck+POINT]::new()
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
# of the mode and of the settings before them, and the room to drag it. With
# each tab, the room of its title, up to its close button.
function Get-Bar([int]$Count) {
    $client = Get-Client
    $band = Get-Band
    $height = $band + (Get-Scaled 32)
    $gap = Get-Scaled 4
    $padding = Get-Scaled 8
    # The buttons of the explorer, +, of the mode and of the settings.
    $side = Get-Scaled 28
    # The one of the explorer, with a gap on each side, before the tabs.
    $lead = 2 * $gap + $side
    $captions = 3 * (Get-Scaled 46)
    $fixed = $lead + 2 * $gap + $side + (Get-Scaled 24) + (Get-Scaled 45) + 2 * ($side + $gap) + $captions
    $width = [int][Math]::Min((Get-Scaled 240), [Math]::Floor([Math]::Max(0, $client.Right - $fixed) / $Count))
    $tabs = foreach ($index in 0..($Count - 1)) {
        $left = $lead + $index * $width
        [pscustomobject]@{
            Left = $left
            Top = $band + $gap
            Title = New-Rect ($left + $padding) ($band + $gap) ($left + $width - $gap - (Get-Scaled 24)) $height
        }
    }
    [pscustomobject]@{ Height = $height; Tabs = @($tabs) }
}

# The areas of the bar that $Frame drew: the cursor of the shell may blink
# below it.
function Get-BarAreas($Frame) {
    @(Get-Areas $Frame | Where-Object Top -LT $bar.Height)
}

# The frames after the first $From lines of the log that drew in the bar.
function Get-BarFrames([int]$From) {
    @(Get-Frames $From | Where-Object { @(Get-BarAreas $_).Count -gt 0 })
}

# Whether all that $Frame drew in the bar is $Rect.
function Test-Only($Frame, $Rect) {
    $areas = @(Get-BarAreas $Frame)
    $areas.Count -eq 1 -and (Show-Rect $areas[0]) -eq (Show-Rect $Rect)
}

# Where the ring of $Tab is, if the last three frames in the bar after the
# first $From lines of the log drew only it: at the left of the room of the
# title, as high as the tab, and two cells of the font of the titles wide.
# Otherwise, nothing.
function Get-Ring([int]$From, $Tab) {
    $frames = @(Get-BarFrames $From | Select-Object -Last 3)
    if ($frames.Count -lt 3) { return }
    $ring = @(Get-BarAreas $frames[0])[0]
    $width = $ring.Right - $ring.Left
    if ($ring.Left -eq $Tab.Title.Left -and $ring.Top -eq $Tab.Title.Top -and $ring.Bottom -eq $Tab.Title.Bottom -and
        $width -ge (Get-Scaled 10) -and $width -le (Get-Scaled 20) -and
        @($frames | Where-Object { -not (Test-Only $_ $ring) }).Count -eq 0) {
        $ring
    }
}

# Waits until the ring of $Tab turns, after the first $From lines of the log,
# and returns where it is; otherwise throws $What.
function Wait-Ring([int]$From, $Tab, [string]$What) {
    Wait-For { Get-Ring $From $Tab } {
        Show-Lines (Get-Frames $From | Select-Object -Last 20)
        "$What`: no ring turned at the left of $(Show-Rect $Tab.Title)."
    }
    Get-Ring $From $Tab
}

# Checks that, for more than a second, each frame that draws in the bar draws
# only the ring at $Ring, and that it takes its steps, one each 80 ms: no
# more than that, and some of them also on a busy machine. Returns the
# frames; otherwise throws $What.
function Assert-Turns($Ring, [string]$What) {
    $start = @(Get-Log).Count
    Start-Sleep -Milliseconds 1300
    $frames = @(Get-BarFrames $start)
    $stray = @($frames | Where-Object { -not (Test-Only $_ $Ring) })
    if ($frames.Count -lt 4 -or $stray.Count -gt 0) {
        Show-Lines $frames
        throw "$What`: in 1.3 s, $($frames.Count) frames drew in the bar, and $($stray.Count) of them drew more than the ring at $(Show-Rect $Ring)."
    }
    # A frame that comes late does not move the next ones.
    $took = [double]$frames[-1].time_ms - [double]$frames[0].time_ms
    if ($step * ($frames.Count - 3) -gt $took) {
        Show-Lines $frames
        throw "$What`: the ring took $($frames.Count - 1) steps in $([int]$took) ms, more than one each $step ms."
    }
    $frames
}

# Waits until a frame after the first $From lines of the log draws more than
# the ring at $Ring: the title of $Tab, which no longer has it. Then checks
# that nothing else is drawn in the bar for a second, but for the title again
# if $Times is 2. Otherwise throws $What.
function Assert-Gone([int]$From, $Ring, $Tab, [string]$What, [int]$Times = 1) {
    Wait-For { @(Get-BarFrames $From | Where-Object { -not (Test-Only $_ $Ring) }).Count -gt 0 } { "$What`: the ring kept turning." }
    Start-Sleep -Seconds 1
    $frames = @(Get-BarFrames $From)
    $titles = @($frames | Where-Object { -not (Test-Only $_ $Ring) })
    $stray = @($titles | Where-Object { -not (Test-Only $_ $Tab.Title) })
    if ($stray.Count -gt 0 -or $titles.Count -gt $Times -or $frames[-1].frame -ne $titles[-1].frame -or
        @($frames | Select-Object -Last $titles.Count | Where-Object { Test-Only $_ $Ring }).Count -gt 0) {
        Show-Lines $frames
        throw "$What`: the window did not draw the title, $(Show-Rect $Tab.Title), without the ring, and then nothing in the bar."
    }
}

# Tells the script of the second tab to write the next thing, which is $What,
# and waits until it has.
function Invoke-Step([string]$What) {
    $null = $go.Set()
    if (-not $done.WaitOne($TimeoutSeconds * 1000)) {
        throw "The script of the second tab did not write $What within $TimeoutSeconds s."
    }
}

# Waits until the command that the check typed in the first tab starts.
function Wait-Began([string]$What) {
    if (-not $began.WaitOne($TimeoutSeconds * 1000)) {
        throw "The shell of the first tab did not run $What within $TimeoutSeconds s."
    }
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
    $message = [Meiga.Tools.SpinnerCheck+MSG]::new()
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
# lParam, with the scan code of the key.
function Get-Key([int]$Code, [bool]$Down) {
    $scan = $api::MapVirtualKeyExW($Code, $MAPVK_VK_TO_VSC, $api::GetKeyboardLayout($thread))
    [long]$bits = 1 -bor ($scan -shl 16)
    if ($Down) { return $WM_KEYDOWN, $Code, $bits }
    # The key was down (bit 30), and goes up (bit 31).
    $WM_KEYUP, $Code, ($bits -bor 0xC0000000L)
}

# Types the key $Code with the modifier keys of $Names, as a keyboard does:
# they go down, the key goes down and up, and they go up, the other way
# round. The thread of the window gets the key state of the chord while it
# reads them (see PostAll).
function Send-Chord([string[]]$Names, [int]$Code) {
    $modifiers = @(foreach ($modifier in $Names) { $chordKeys[$modifier] })
    $messages = @(
        foreach ($modifier in $modifiers) { Get-Key $modifier.Code $true }
        Get-Key $Code $true
        Get-Key $Code $false
        for ($index = $modifiers.Count - 1; $index -ge 0; $index--) { Get-Key $modifiers[$index].Code $false }
    )
    $state = [byte[]]::new(256)
    foreach ($down in $modifiers | ForEach-Object { $_.Down }) { $state[$down] = 0x80 }
    $api::PostAll($window, $thread, [long[]]$messages, $state)
}

# Types $Text and Enter: each character as an IME gives it, with WM_CHAR and
# without its key, and then the key Enter, with no other key down.
function Send-Line([string]$Text) {
    $messages = @(
        foreach ($character in $Text.ToCharArray()) { $WM_CHAR, [int]$character, 1 }
        Get-Key $VK_RETURN $true
        Get-Key $VK_RETURN $false
    )
    $api::PostAll($window, $thread, [long[]]$messages, [byte[]]::new(256))
}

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

# What is wrong with the ring at $Ring in the captures so far, or nothing:
# they have at least half of the pictures of its turn, each of them with
# pixels of other colours than the tab and, in its middle, the one of the tab.
function Get-RingProblem($Ring, [string]$When) {
    $tab = Get-Pixel $Ring.Left $Ring.Top
    $picture = @(foreach ($y in $Ring.Top..($Ring.Bottom - 1)) { foreach ($x in $Ring.Left..($Ring.Right - 1)) { Get-Pixel $x $y } })
    $middle = Get-Pixel ([Math]::Floor(($Ring.Left + $Ring.Right) / 2)) ([Math]::Floor(($Ring.Top + $Ring.Bottom) / 2))
    if ($middle -ne $tab) { return "$When, the middle of the ring is not empty." }
    $inked = @($picture | Where-Object { $_ -ne $tab }).Count
    if ($inked -lt ($Ring.Right - $Ring.Left)) { return "$When, the ring has only $inked pixels." }
    $null = $pictures.Add($picture -join ' ')
    if ($pictures.Count -lt $steps / 2) { "$When, the ring had only $($pictures.Count) pictures." }
}

# The middle one of $Numbers.
function Get-Median([double[]]$Numbers) {
    ($Numbers | Sort-Object)[[Math]::Floor($Numbers.Count / 2)]
}

function Format-Number([double]$Number, [string]$Format) {
    $Number.ToString($Format, [Globalization.CultureInfo]::InvariantCulture)
}

$info = [Diagnostics.ProcessStartInfo]::new($Path)
$info.UseShellExecute = $false
$info.Environment['APPDATA'] = $appdata
$info.Environment['LOCALAPPDATA'] = $localappdata
foreach ($argument in '--trace-frames', $log, 'pwsh', '-NoLogo', '-NoProfile') {
    $info.ArgumentList.Add($argument)
}
$process = $null
$pointer = $null
$attached = $false
$passed = $false
$shot = $null
$shotWidth = 0
$shotHeight = 0
$pictures = [Collections.Generic.HashSet[string]]::new()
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
    Move-Pointer

    # 1. Nothing in the bar at the prompt, and with a command that ends at
    # once.
    Send-Line $setup
    Wait-Began 'the first line'
    Start-Sleep -Seconds 1
    $bar = Get-Bar 1
    $first = $bar.Tabs[0]
    $start = @(Get-Log).Count
    Start-Sleep -Seconds 1
    Send-Line 'Invoke-Short'
    Wait-Began 'a command that ends at once'
    Start-Sleep -Seconds 1
    $frames = @(Get-BarFrames $start)
    if ($frames.Count -gt 0) {
        Show-Lines $frames
        throw 'At the prompt of the shell, and with a command that ends at once, the window drew in the bar.'
    }
    Write-Host 'OK: at the prompt of the shell, and with a command that ends at once, nothing is drawn in the bar.'

    # 2. A command that takes longer, in the tab that the window shows: the
    # title, with room for the ring, half a second later, and then only the
    # ring, until the command ends.
    $start = @(Get-Log).Count
    Send-Line 'Invoke-Long'
    Wait-Began 'a command that takes long'
    $ring = Wait-Ring $start $first 'While a command runs'
    $frames = @(Get-BarFrames $start)
    $waited = [double]$frames[0].time_ms - [double]@(Get-Frames $start)[0].time_ms
    if (-not (Test-Only $frames[0] $first.Title) -or @($frames | Select-Object -Skip 1 | Where-Object { -not (Test-Only $_ $ring) }).Count -gt 0) {
        Show-Lines $frames
        throw "While a command runs, the window did not draw the title of its tab, $(Show-Rect $first.Title), and then only its ring, $(Show-Rect $ring)."
    }
    # The first frame is the one of the first letter of the command, or of
    # a letter or two more.
    if ($waited -lt 450) {
        Show-Lines (Get-Frames $start)
        throw "The ring showed $([int]$waited) ms after the command started, instead of half a second."
    }
    $frames = Assert-Turns $ring 'While a command runs'
    Wait-Capture { Get-RingProblem $ring 'While a command runs' }
    $times = @($frames | ForEach-Object { [double]$_.time_ms })
    $every = Get-Median @(foreach ($index in 1..($times.Count - 1)) { $times[$index] - $times[$index - 1] })
    $took = Get-Median @($frames | ForEach-Object { ([double]$_.compose_us + [double]$_.present_us) / 1000 })
    $start = @(Get-Log).Count
    $null = $end.Set()
    Assert-Gone $start $ring $first 'Once the command ends'
    Write-Host "OK: while a command runs in the tab that the window shows, and writes nothing, a ring shows before its title ($([int]$waited) ms after the command), and turns: each step draws only its $($ring.Right - $ring.Left) x $($ring.Bottom - $ring.Top) pixels, each $(Format-Number $every '0') ms, in $(Format-Number $took '0.00') ms; once the command ends, the title goes back to its place, and nothing else is drawn."

    # 3. In a second tab, a program that says nothing.
    Send-Chord 'Ctrl', 'Shift' $VK_T
    Wait-For { @(Get-Shells).Count -eq 2 } { 'Ctrl+Shift+T did not open a second tab.' }
    Wait-Title 'meiga-spinner-2' 'After Ctrl+Shift+T'
    $bar = Get-Bar 2
    $first, $second = $bar.Tabs
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Start-Sleep -Seconds 1
    Assert-Nothing $start 'With a program that says nothing'

    # 4. While it says that it has done a part of its work, with OSC 9;4, and
    # then that it works, with OSC 7501, without any text. The other way
    # round, what it said with OSC 7501 would go before the rest.
    foreach ($case in @('OSC 9 ; 4 ; 3', 'OSC 9 ; 4 ; 0'), @('OSC 7501 ; state=working', 'OSC 7501 ; state=idle')) {
        $start = @(Get-Log).Count
        Invoke-Step $case[0]
        $ring = Wait-Ring $start $second "After $($case[0])"
        $null = Assert-Turns $ring "After $($case[0])"
        $start = @(Get-Log).Count
        Invoke-Step $case[1]
        Assert-Gone $start $ring $second "After $($case[1])"
        Wait-Quiet 400
    }
    Write-Host 'OK: a program that says nothing, and that no shell tells of, has no ring, and nothing is drawn; while it says that it has done a part of its work (OSC 9;4), or that it works (OSC 7501), without any text, its tab has one.'

    # 5. A command that takes long in the first tab, which the window stops
    # showing meanwhile.
    Send-Chord 'Ctrl' $VK_TAB
    Wait-For { (Get-Title) -ne 'meiga-spinner-2' } { 'Ctrl+Tab did not show the first tab.' }
    $start = @(Get-Log).Count
    Send-Line 'Invoke-Long'
    Wait-Began 'a command that takes long, with two tabs'
    $null = Wait-Ring $start $first 'While a command runs, with two tabs'
    Send-Chord 'Ctrl' $VK_TAB
    Wait-Title 'meiga-spinner-2' 'After Ctrl+Tab'
    $start = @(Get-Log).Count
    $ring = Wait-Ring $start $first 'While a command runs in a tab that the window does not show'
    $null = Assert-Turns $ring 'While a command runs in a tab that the window does not show'
    $start = @(Get-Log).Count
    $null = $end.Set()
    # The shell writes its prompt: the mark that says so may come in a frame
    # of its own.
    Assert-Gone $start $ring $first 'Once the command of a tab that the window does not show ends' 2
    Wait-Quiet 400
    Write-Host 'OK: the ring of a tab that the window does not show turns too, in the frames of its steps alone, and goes when its command ends.'

    # 6. A ring while the window is minimized.
    $start = @(Get-Log).Count
    Invoke-Step 'OSC 7501 ; state=working'
    $null = Wait-Ring $start $second 'With a program that works'
    $null = $api::ShowWindowAsync($window, $SW_MINIMIZE)
    Wait-For { $api::IsIconic($window) } { 'The window was not minimized.' }
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Start-Sleep -Seconds 1
    Assert-Nothing $start 'With a ring, while the window is minimized'
    $null = $api::ShowWindowAsync($window, $SW_RESTORE)
    Wait-For { -not $api::IsIconic($window) } { 'The window was not restored.' }
    $ring = Wait-Ring $start $second 'Once the window is restored'
    $null = Assert-Turns $ring 'Once the window is restored'
    Write-Host 'OK: while the window is minimized, nothing is drawn, although a program works; once it is restored, its ring turns again.'

    # 7. Without rings, and with them again, as config.toml says when the
    # window gets the focus.
    Set-Config 'false'
    Send-Focus
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Start-Sleep -Seconds 1
    Assert-Nothing $start 'With spinner = false in config.toml'
    Set-Config 'true'
    Send-Focus
    $ring = Wait-Ring $start $second 'With spinner = true in config.toml'
    $null = Assert-Turns $ring 'With spinner = true in config.toml'
    $start = @(Get-Log).Count
    Invoke-Step 'OSC 7501 ; state=idle'
    Assert-Gone $start $ring $second 'Once the program is done'
    Write-Host 'OK: with spinner = false in config.toml, once the window gets the focus, the ring goes, and nothing is drawn while the program works; with spinner = true, it turns again.'

    # 8. Closing the window ends meiga and its programs, without a question:
    # nothing works in them.
    $shells = @(Get-Shells)
    if (-not $api::PostMessageW($window, $WM_CLOSE, [UIntPtr]::Zero, [IntPtr]::Zero)) {
        throw "Could not ask the window of $exe to close."
    }
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after its window closed."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0."
    }
    foreach ($shell in $shells) { Wait-Ended $shell.ProcessId "$($shell.Name), in a tab," }
    Write-Host 'OK: closing the window ends meiga.exe with exit code 0, and its programs.'

    $historyAfter = Get-HistoryState
    if ($historyAfter -ne $historyBefore) {
        throw "The history file of PSReadLine of the user changed: $historyBefore before the check, $historyAfter after it."
    }
    Write-Host 'OK: the history file of PSReadLine of the user did not change.'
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
    foreach ($event in $go, $done, $end, $began) { $event.Dispose() }
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    if ($passed) {
        Remove-Item -LiteralPath $log -ErrorAction SilentlyContinue
    }
    elseif (Test-Path -LiteralPath $log) {
        Write-Host "Kept $log"
    }
}
