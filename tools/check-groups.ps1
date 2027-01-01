<#
.SYNOPSIS
Checks the groups of tabs in the tab bar of meiga.exe: their labels, which
collapse and expand them, the counter of the tabs that a collapsed group
hides, and Ctrl+1 to Ctrl+9 with a collapsed group.

.DESCRIPTION
Starts meiga.exe with its frame log (--trace-frames), two groups of tabs
from its command line (--group, subphase 6.2) and, in its first tab, a
PowerShell script that hides its cursor and tells its process. After the
first tab go a blue group named "build", with two tabs, and a red group
without a name, with one tab; those three tabs run the default profile of
meiga. The check gives the window a client area 900 pixels wide at a scale
of 100 %, where the four tabs fit, and then one of 500, where they do not,
and posts mouse messages to the bar as check-tabbar.ps1 does.

It walks the row of tabs with the pointer: the pointer on a tab, a label or
a counter draws only its column of the row, which the frame log tells, so
the check learns where each one is, also the label with a name, whose width
depends on the font of the bar. It checks that:

- the row has, in order, the first tab, the label of "build", its two tabs,
  the label of the red group and its tab, and the button + after them; the
  tabs are all as wide as the layout of meiga makes them next to the
  labels; the label without a name is a square of 20 pixels with its
  margins; and the pointer on each label draws only the label (ADR 0045);
- a click on each tab shows it;
- a click on the label of "build" collapses the group, and draws only the
  bar: the row has the first tab, the two labels and the tab of the red
  group;
- with the group collapsed, Ctrl+2 shows the second tab that the bar shows,
  the one of the red group, and not a hidden one; Ctrl+3 does nothing, as
  the bar shows two tabs; Ctrl+1 shows the first tab; and Ctrl+9, the last
  one that the bar shows, as in Firefox and Chrome;
- a click on the label expands the group again, and Ctrl+3 shows its second
  tab;
- a click on the label collapses the group with its active tab: the row has
  its label, that tab and the counter of the other one; the pointer on the
  counter draws only the counter; and a click on it expands the group, and
  draws only the bar;
- a click on the label without a name collapses the red group, the last
  one, whose tab is not shown: the row ends with its label, and Ctrl+9
  shows the last tab that the bar shows, and not the hidden one at the end
  of the window;
- in a narrower window, where the tabs do not fit, each step of the wheel
  scrolls the strip an item, as its buttons: the first tab, then the label
  of "build", which is a step of its own;
- while nothing changes, nothing is drawn;
- the window closes, and meiga.exe ends with exit code 0.

The tab that is shown is the one whose reader thread has the normal
priority, as in check-tabbar.ps1. After a tab of a group is shown, the check
waits until its cursor stops blinking, at the timeout of the caret of
Windows.

It needs PowerShell 7 (pwsh) in the PATH, for the script in the terminal.
The tabs of the groups run the default profile of meiga, which is
PowerShell 7 if meiga finds it, and load the profile of PowerShell: the
check waits until their shells stop using the processor, but a profile
that draws something seconds after the prompt can make the check fail.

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

if (-not ('Meiga.Tools.GroupsCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name GroupsCheck -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct RECT { public int Left, Top, Right, Bottom; }

[StructLayout(LayoutKind.Sequential)]
public struct POINT { public int X, Y; }

[StructLayout(LayoutKind.Sequential)]
public struct MSG { public IntPtr hwnd; public uint message; public UIntPtr wParam; public IntPtr lParam; public uint time; public int x, y; }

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
public static extern uint GetDpiForWindow(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetWindowRect(IntPtr window, out RECT rect);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsZoomed(IntPtr window);

[DllImport("user32.dll")]
public static extern int GetSystemMetricsForDpi(int index, uint dpi);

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
static extern int GetThreadPriority(IntPtr thread);

[DllImport("kernel32.dll")]
static extern int GetThreadDescription(IntPtr thread, out IntPtr description);

[DllImport("kernel32.dll")]
static extern IntPtr LocalFree(IntPtr memory);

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

// The priority of the thread of a process whose name is `name`, or null if
// the process has none, or has ended.
public static int? PriorityOf(int process, string name)
{
    System.Diagnostics.Process target;
    try { target = System.Diagnostics.Process.GetProcessById(process); }
    catch (ArgumentException) { return null; }
    using (target)
    {
        System.Diagnostics.ProcessThreadCollection threads;
        try { threads = target.Threads; }
        catch (InvalidOperationException) { return null; }
        foreach (System.Diagnostics.ProcessThread thread in threads)
        {
            // THREAD_QUERY_LIMITED_INFORMATION
            IntPtr handle = OpenThread(0x0800, false, (uint)thread.Id);
            if (handle == IntPtr.Zero) continue;
            try
            {
                IntPtr text;
                if (GetThreadDescription(handle, out text) < 0) continue;
                string description;
                try { description = Marshal.PtrToStringUni(text); }
                finally { LocalFree(text); }
                if (description == name) return GetThreadPriority(handle);
            }
            finally { CloseHandle(handle); }
        }
    }
    return null;
}
'@
}
$api = [Meiga.Tools.GroupsCheck]

$WM_MOUSEMOVE = 0x0200
$WM_LBUTTONDOWN = 0x0201
$WM_LBUTTONUP = 0x0202
$WM_MOUSEWHEEL = 0x020A
$MK_LBUTTON = 0x0001
$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$MAPVK_VK_TO_VSC = 0
$SWP_NOMOVE = 0x0002
$SWP_NOZORDER = 0x0004
$SWP_NOACTIVATE = 0x0010
# The keys that Ctrl sets down: Ctrl and the left Ctrl.
$ctrlKeys = 0x11, 0xA2
$THREAD_PRIORITY_NORMAL = 0
$THREAD_PRIORITY_BELOW_NORMAL = -1
# The console of each tab: the one of the ConPTY of meiga, or the one of
# Windows if the ConPTY is not next to meiga.exe.
$consoles = 'OpenConsole.exe', 'conhost.exe'

# The script of the first tab: when the check sets the event <Name>-go, it
# hides its cursor, so that it never blinks, gives the tab a title, tells
# its process in $Log, and sets <Name>-done. Then it waits until its tab
# closes.
$source = @'
param([Parameter(Mandatory)][string]$Name, [Parameter(Mandatory)][string]$Log)
$ErrorActionPreference = 'Stop'
$go = [Threading.EventWaitHandle]::OpenExisting("$Name-go")
$done = [Threading.EventWaitHandle]::OpenExisting("$Name-done")
$e = [char]27
if (-not $go.WaitOne(60000)) { exit 1 }
[Console]::Out.Write("$e[?25l$e]0;meiga-groups$e\$e[2J$e[H")
[IO.File]::AppendAllText($Log, "ready $PID`n")
$null = $done.Set()
$null = $go.WaitOne()
'@

$name = "meiga-check-groups-$PID"
$temp = [IO.Path]::GetTempPath()
$log = Join-Path $temp "$name.csv"
$reports = Join-Path $temp "$name.txt"
$script = Join-Path $temp "$name.ps1"
Set-Content -LiteralPath $script -Value $source -Encoding utf8NoBOM
# meiga reads its configuration from %APPDATA%\meiga\config.toml: an empty
# folder instead gives it its default values, whatever the user has there.
# And it saves its session in %LOCALAPPDATA%\meiga\session.toml (ADR
# 0049), and restores it (ADR 0050): a folder of its own keeps the one of
# the user as it is, and does not restore it.
$appdata = Join-Path $temp "$name-appdata"
$null = New-Item -ItemType Directory -Force -Path $appdata
$localappdata = Join-Path $temp "$name-local"
$null = New-Item -ItemType Directory -Force -Path $localappdata
Remove-Item -LiteralPath $reports -ErrorAction SilentlyContinue
$go = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-go")
$done = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-done")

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
function Wait-Quiet([int]$Milliseconds, [int]$Seconds = $TimeoutSeconds) {
    $deadline = [DateTime]::UtcNow.AddSeconds($Seconds)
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
            throw "$exe kept drawing for $Seconds s."
        }
        Start-Sleep -Milliseconds 50
    }
}

# Waits until meiga stops drawing, also a cursor that blinks until the
# timeout of the caret of Windows, 5 s by default.
function Wait-Still {
    Wait-Quiet 1000 ($TimeoutSeconds + 10)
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

# Waits until meiga stops drawing, and returns the frames after the first
# $From lines of the log, which have to be some, all of them inside $Rect;
# otherwise throws $What.
function Assert-Inside([int]$From, $Rect, [string]$What) {
    Wait-Quiet 400
    $frames = @(Get-Frames $From)
    $outside = @(Get-Areas $frames | Where-Object {
            $_.Left -lt $Rect.Left -or $_.Top -lt $Rect.Top -or $_.Right -gt $Rect.Right -or $_.Bottom -gt $Rect.Bottom
        })
    if ($frames.Count -eq 0 -or $outside.Count -gt 0) {
        Show-Lines $frames
        throw "$What`: the window did not draw only inside $(Show-Rect $Rect)."
    }
    $frames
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

# The priority of the reader thread of the tab whose program is $Program,
# or $null if it has none.
function Get-Priority([int]$Program) {
    $api::PriorityOf($process.Id, "conpty reader $Program")
}

# The program of the tab that is shown: the one whose reader has the normal
# priority, if only one has it.
function Get-Shown {
    $shown = @($programs | Where-Object { (Get-Priority $_) -eq $THREAD_PRIORITY_NORMAL })
    if ($shown.Count -eq 1) { $shown[0] } else { $null }
}

# Waits until the tab of $Shown is the one with the reader of normal
# priority, and the others have the lower one.
function Wait-Shown([int]$Shown, [string]$What) {
    $hidden = @($programs | Where-Object { $_ -ne $Shown })
    Wait-For {
        (Get-Priority $Shown) -eq $THREAD_PRIORITY_NORMAL -and
        @($hidden | Where-Object { (Get-Priority $_) -ne $THREAD_PRIORITY_BELOW_NORMAL }).Count -eq 0
    } {
        $all = @($programs | ForEach-Object { "$_ $(Get-Priority $_)" })
        "$What`: the tab of $Shown is not the one that is shown (process and priority of the readers: $($all -join ', '))."
    }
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

# Waits until the process $Id has used no processor time for a second: a
# shell that starts has loaded its profile and written its prompt.
function Wait-Settled([int]$Id, [string]$What) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds + 10)
    $last = -1
    $since = [DateTime]::UtcNow
    while ($true) {
        $running = Get-Process -Id $Id -ErrorAction Ignore
        if (-not $running) { throw "$What ended." }
        $time = $running.TotalProcessorTime.Ticks
        if ($time -ne $last) {
            $last = $time
            $since = [DateTime]::UtcNow
        }
        elseif (([DateTime]::UtcNow - $since).TotalMilliseconds -ge 1000) {
            return
        }
        if ([DateTime]::UtcNow -gt $deadline) {
            throw "$What kept running for $($TimeoutSeconds + 10) s."
        }
        Start-Sleep -Milliseconds 100
    }
}

# If the pointer is over the window, moves it out, above the window: the
# moves that Windows makes at its place would reach the bar.
function Move-Pointer {
    $point = [Meiga.Tools.GroupsCheck+POINT]::new()
    if (-not $api::GetCursorPos([ref]$point)) { return }
    $inside = [Meiga.Tools.GroupsCheck+POINT]::new()
    $inside.X = $point.X
    $inside.Y = $point.Y
    $rect = [Meiga.Tools.GroupsCheck+RECT]::new()
    if (-not $api::ScreenToClient($window, [ref]$inside) -or -not $api::GetClientRect($window, [ref]$rect) -or
        $inside.X -lt 0 -or $inside.Y -lt 0 -or $inside.X -ge $rect.Right -or $inside.Y -ge $rect.Bottom) {
        return
    }
    if ($null -eq $script:pointer) { $script:pointer = $point }
    $title = [Meiga.Tools.GroupsCheck+POINT]::new()
    $title.X = [Math]::Floor($rect.Right / 2)
    $title.Y = -8
    $null = $api::ClientToScreen($window, [ref]$title)
    if (-not $api::SetCursorPos($title.X, $title.Y)) {
        throw "Could not move the pointer out of the window: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# The client area of the window.
function Get-Client {
    $client = [Meiga.Tools.GroupsCheck+RECT]::new()
    if (-not $api::GetClientRect($window, [ref]$client)) {
        throw "Could not read the size of the window of $exe."
    }
    $client
}

# Gives the window a client area of $Width x $Height pixels.
function Resize-Window([int]$Width, [int]$Height) {
    $client = Get-Client
    $outer = [Meiga.Tools.GroupsCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$outer)) {
        throw "Could not read the size of the window of $exe."
    }
    $outerWidth = $Width + ($outer.Right - $outer.Left - $client.Right)
    $outerHeight = $Height + ($outer.Bottom - $outer.Top - $client.Bottom)
    if (-not $api::SetWindowPos($window, [IntPtr]::Zero, 0, 0, $outerWidth, $outerHeight, $SWP_NOMOVE -bor $SWP_NOZORDER -bor $SWP_NOACTIVATE)) {
        throw "SetWindowPos failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    $client = Get-Client
    if ($client.Right -ne $Width -or $client.Bottom -ne $Height) {
        throw "The window of $exe has a client area of $($client.Right) x $($client.Bottom) pixels instead of $Width x $Height."
    }
}

# `$Pixels` at a scale of 100 %, at the scale of the window, as meiga does:
# rounded, and at least one.
function Get-Scaled([int]$Pixels) {
    $dpi = $api::GetDpiForWindow($window)
    [int][Math]::Max(1, [Math]::Floor(($Pixels * $dpi + 48) / 96))
}

# The band above the row of tabs, where the pointer resizes the window, as
# meiga computes it (see crates/meiga-win/src/window.rs): as high as the
# frame that Windows gives a window to resize it, while the window has the
# title bar of meiga and is not maximized, and none otherwise. With the
# title bar of meiga, the client area goes up to the top of the window.
function Get-Band {
    if ($api::IsZoomed($window)) { return 0 }
    $rect = [Meiga.Tools.GroupsCheck+RECT]::new()
    $corner = [Meiga.Tools.GroupsCheck+POINT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect) -or -not $api::ClientToScreen($window, [ref]$corner)) {
        throw "Could not read where the window of $exe is."
    }
    if ($corner.Y -ne $rect.Top) { return 0 }
    $dpi = $api::GetDpiForWindow($window)
    # SM_CXPADDEDBORDER and SM_CYSIZEFRAME.
    $api::GetSystemMetricsForDpi(92, $dpi) + $api::GetSystemMetricsForDpi(33, $dpi)
}

# The sizes of the bar, as meiga computes them (see
# crates/meiga-core/src/ui/tabbar.rs), at the scale of the window: the band
# above the row of tabs; the row, which starts after the button of the
# explorer and a gap on each side of it; the room of the row, which the
# buttons on its right, the room to drag the window, the buttons of the
# mode and of the settings, and the ones of the window leave; the narrowest
# and the widest tab; and the slot of a label without a name, a square chip
# with its margins.
function Get-Sizes {
    $band = Get-Band
    $row = Get-Scaled 32
    $gap = Get-Scaled 4
    $lead = 2 * $gap + (Get-Scaled 28)
    # The buttons of the mode and of the settings, each with a gap on its
    # right, before the buttons of the window.
    $settings = 2 * ((Get-Scaled 28) + $gap)
    $fixed = $lead + 2 * $gap + (Get-Scaled 28) + (Get-Scaled 24) + (Get-Scaled 45) + $settings + 3 * (Get-Scaled 46)
    $client = Get-Client
    [pscustomobject]@{
        Band = $band
        Height = $band + $row
        # The middle of the height of the tabs, below the gap above them.
        Middle = $band + $gap + [Math]::Floor(($row - $gap) / 2)
        Gap = $gap
        Lead = $lead
        Room = $client.Right - $fixed
        Padding = Get-Scaled 8
        MinTab = Get-Scaled 100
        MaxTab = Get-Scaled 240
        Square = (Get-Scaled 20) + 2 * (Get-Scaled 8)
        Bar = New-Rect 0 0 $client.Right ($band + $row)
    }
}

# A mouse message at a point: the message, its wParam and its lParam.
function Get-Mouse([int]$Message, [int]$Keys, $Point) {
    $Message, $Keys, (([int]$Point.X -band 0xFFFF) -bor (([int]$Point.Y -band 0xFFFF) -shl 16))
}

# A point of the client area, on the screen.
function Get-OnScreen($Point) {
    $screen = [Meiga.Tools.GroupsCheck+POINT]::new()
    $screen.X = $Point.X
    $screen.Y = $Point.Y
    if (-not $api::ClientToScreen($window, [ref]$screen)) {
        throw "Could not find a point of the window of $exe on the screen."
    }
    $screen
}

# A turn of the wheel of $Delta 120ths of a step, backward if it is
# negative, at a point of the client area: the message, its wParam and its
# lParam, which has the point on the screen, as Windows gives it.
function Get-Wheel([int]$Delta, $Point) {
    $screen = Get-OnScreen $Point
    $WM_MOUSEWHEEL, (([long]$Delta -band 0xFFFF) -shl 16), (([int]$screen.X -band 0xFFFF) -bor (([int]$screen.Y -band 0xFFFF) -shl 16))
}

# Posts mouse messages at once: see PostAll.
function Send-Mouse([long[]]$Messages) {
    $api::PostAll($window, $thread, $Messages, $null)
}

# A click of the left button at $Point: the pointer goes there, and the
# button down and up.
function Send-Click($Point) {
    Send-Mouse @(
        Get-Mouse $WM_MOUSEMOVE 0 $Point
        Get-Mouse $WM_LBUTTONDOWN $MK_LBUTTON $Point
        Get-Mouse $WM_LBUTTONUP 0 $Point
    )
}

# Moves the pointer below the bar, which takes any highlight off the bar,
# and waits until meiga stops drawing.
function Clear-Highlight($Sizes) {
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 ([pscustomobject]@{ X = 10; Y = $Sizes.Height + 100 }))
    Wait-Quiet 400
}

# Shares the input of this thread with the one of the window, whose key
# state Send-Ctrl sets: SetKeyboardState sets the key state of the thread
# that calls it. This thread needs a message queue, which PeekMessageW
# creates.
function Join-Input {
    $message = [Meiga.Tools.GroupsCheck+MSG]::new()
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

# Types Ctrl+$Key, such as Ctrl+D2, Ctrl+2: posts the messages of $Key
# going down and up, with Ctrl down and no other key (see PostAll). The
# input has to be shared with the thread of the window: see Join-Input.
function Send-Ctrl([string]$Key) {
    $code = [int][ConsoleKey]$Key
    $state = [byte[]]::new(256)
    foreach ($down in $ctrlKeys) { $state[$down] = 0x80 }
    $scan = $api::MapVirtualKeyExW($code, $MAPVK_VK_TO_VSC, $api::GetKeyboardLayout($thread))
    [long]$bits = 1 -bor ($scan -shl 16)
    # Going up: the key was down (bit 30), and goes up (bit 31).
    $api::PostAll($window, $thread, [long[]]@($WM_KEYDOWN, $code, $bits, $WM_KEYUP, $code, ($bits -bor 0xC0000000L)), $state)
}

# Walks the row of tabs with the pointer, from its start, as $Kinds says
# that it is, in order: 'tab', 'label' (with a name), 'square' (a label
# without a name) or 'counter'. For each one, it moves the pointer below the
# bar, and then onto the item, near its left side, which draws only the
# column of the item in the row: the frame log tells it, from the band to
# the bottom of the bar. The column of a tab has the separator on its right
# too, which belongs to the next one. Returns each item, with its kind, its
# left and its right; the last one is where the row ends.
function Read-Row([string[]]$Kinds) {
    $sizes = Get-Sizes
    $x = $sizes.Lead
    $items = foreach ($kind in $Kinds) {
        Clear-Highlight $sizes
        $inset = if ($kind -eq 'tab') { $sizes.Padding + 2 } else { 2 }
        $point = [pscustomobject]@{ X = $x + $inset; Y = $sizes.Middle }
        $start = @(Get-Log).Count
        Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 $point)
        Wait-Quiet 400
        $frames = @(Get-Frames $start)
        $areas = @(Get-Areas $frames | Sort-Object Left, Top, Right, Bottom -Unique)
        if ($areas.Count -ne 1) {
            Show-Lines $frames
            throw "The pointer on the $kind at $($point.X) drew $($areas.Count) areas, and not only the column of the $kind."
        }
        $area = $areas[0]
        $right = if ($kind -eq 'tab') { $area.Right - 1 } else { $area.Right }
        if ($area.Left -ne $x -or $area.Top -ne $sizes.Band -or $area.Bottom -ne $sizes.Height -or $right -le $x + $inset) {
            Show-Lines $frames
            throw "The pointer on the $kind at $($point.X) drew $(Show-Rect $area), which is not the column of a $kind of the row from $x."
        }
        [pscustomobject]@{ Kind = $kind; Left = $x; Right = $right }
        $x = $right
    }
    Clear-Highlight $sizes
    @($items)
}

# Checks the items of $Row, as Read-Row gives them: the tabs are all as wide
# as meiga makes them, as wide as they fit in the room that the labels and
# the counters leave, down to the narrowest, which this check never makes
# them, and up to the widest; a label without a name is a square chip with
# its margins; and a label with a name, or a counter, is wider than it.
function Assert-Row($Row, [string]$What) {
    $sizes = Get-Sizes
    $tabs = @($Row | Where-Object Kind -EQ 'tab')
    $others = @($Row | Where-Object Kind -NE 'tab')
    $fixed = ($others | ForEach-Object { $_.Right - $_.Left } | Measure-Object -Sum).Sum
    $width = [int][Math]::Min($sizes.MaxTab, [Math]::Floor(($sizes.Room - $fixed) / $tabs.Count))
    if ($width -lt $sizes.MinTab) {
        throw "$What`: the tabs do not fit in the window, which the check made wide enough for them."
    }
    foreach ($item in $Row) {
        $wide = $item.Right - $item.Left
        $right = switch ($item.Kind) {
            'tab' { $wide -eq $width }
            'square' { $wide -eq $sizes.Square }
            default { $wide -gt $sizes.Square }
        }
        if (-not $right) {
            throw "$What`: the $($item.Kind) from $($item.Left) is $wide pixels wide (a tab has to be $width, and a label without a name $($sizes.Square))."
        }
    }
}

# Shows the items of $Row: their kinds, and where they start.
function Show-Row($Row) {
    ($Row | ForEach-Object { "$($_.Kind) $($_.Left)-$($_.Right)" }) -join ', '
}

# The middle of an item of a row, where a click goes.
function Get-ItemPoint($Item, $Sizes) {
    [pscustomobject]@{ X = [Math]::Floor(($Item.Left + $Item.Right) / 2); Y = $Sizes.Middle }
}

# A point of a tab of a row, on its title, away from its close button.
function Get-TabPoint($Item, $Sizes) {
    [pscustomobject]@{ X = $Item.Left + $Sizes.Padding + 4; Y = $Sizes.Middle }
}

# Clicks the label or the counter $Item, and checks that only the bar is
# drawn again: the row changes, and the tab that is shown does not.
function Invoke-Toggle($Item, [string]$What) {
    $sizes = Get-Sizes
    $shown = Get-Shown
    $start = @(Get-Log).Count
    Send-Click (Get-ItemPoint $Item $sizes)
    $null = Assert-Inside $start $sizes.Bar $What
    if ($null -ne $shown -and (Get-Shown) -ne $shown) {
        throw "$What`: the tab that is shown changed."
    }
}

$info = [Diagnostics.ProcessStartInfo]::new($Path)
$info.UseShellExecute = $false
$info.Environment['APPDATA'] = $appdata
$info.Environment['LOCALAPPDATA'] = $localappdata
foreach ($argument in '--trace-frames', $log, '--group', 'build', 'blue', '2', '--group', '', 'red', '1',
    'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', $script,
    '-Name', $name, '-Log', $reports) {
    $info.ArgumentList.Add($argument)
}
$process = $null
$pointer = $null
$attached = $false
$passed = $false
$programs = @()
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

    # 1. The first tab tells its process, and the three tabs of the groups
    # start their programs, which load their profiles. The first tab is
    # shown. The window gets a client area of 900 pixels at 100 %.
    $first = [int]((Invoke-Step 'start') -split ' ')[1]
    Wait-For { @(Get-Shells).Count -eq 4 } { "$exe has $(@(Get-Shells).Count) programs instead of the 4 of its tabs." }
    $programs = @(Get-Shells | ForEach-Object { [int]$_.ProcessId })
    foreach ($program in $programs) { Wait-Settled $program "The program $program of a tab" }
    Wait-Shown $first 'At the start'
    Resize-Window (Get-Scaled 900) (Get-Client).Bottom
    Move-Pointer
    Wait-Still

    # 2. The row: the first tab, the label of "build", its two tabs, the
    # square of the red group and its tab, and then the button +.
    $row = Read-Row 'tab', 'label', 'tab', 'tab', 'square', 'tab'
    Assert-Row $row 'The row of tabs'
    $sizes = Get-Sizes
    $plus = [pscustomobject]@{ X = $row[-1].Right + $sizes.Gap + 2; Y = $sizes.Middle }
    $start = @(Get-Log).Count
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 $plus)
    Wait-Quiet 400
    $areas = @(Get-Areas (Get-Frames $start) | Sort-Object Left, Top, Right, Bottom -Unique)
    $new = New-Rect ($row[-1].Right + $sizes.Gap) ($sizes.Band + $sizes.Gap) ($row[-1].Right + $sizes.Gap + (Get-Scaled 28)) $sizes.Height
    if ($areas.Count -ne 1 -or $areas[0].Left -ne $new.Left -or $areas[0].Right -ne $new.Right) {
        Show-Lines (Get-Frames $start)
        throw "The button + is not right after the row of tabs, at $(Show-Rect $new)."
    }
    Clear-Highlight $sizes
    Write-Host "OK: the row of tabs has the first tab, the label of the group 'build' and its two tabs, the label without a name of the red group and its tab, with the button + after them; the tabs are $($row[0].Right - $row[0].Left) pixels wide, as wide as they fit next to the labels, and the pointer on each label draws only the label ($(Show-Row $row))."

    # 3. A click on each tab shows it: the process of the program of each
    # one, in the order of the row. A tab gets the size of the window once
    # it is shown, and its console may draw it again: that has to reach the
    # tab while it is shown, or the tab would tell that its program wrote
    # while it was hidden, and the label of its group, once collapsed, would
    # show it.
    $tabs = @($row | Where-Object Kind -EQ 'tab')
    $order = @($first)
    foreach ($tab in $tabs[1..3]) {
        Send-Click (Get-TabPoint $tab $sizes)
        Wait-For {
            $shown = Get-Shown
            $null -ne $shown -and $shown -notin $order
        } { "A click on the tab from $($tab.Left) did not show another tab." }
        $order += Get-Shown
        Wait-Quiet 400
    }
    Send-Click (Get-TabPoint $tabs[0] $sizes)
    Wait-Shown $first 'After a click on the first tab'
    Wait-Still
    Write-Host "OK: a click on each tab shows it, between the labels (programs $($order -join ', '))."

    # 4. A click on the label of "build" collapses the group: only the bar is
    # drawn again, and the row has no tab of the group.
    Invoke-Toggle $row[1] 'A click on the label of a group'
    $collapsed = Read-Row 'tab', 'label', 'square', 'tab'
    Assert-Row $collapsed 'The row with the group collapsed'
    Write-Host "OK: a click on the label of a group collapses it, and only the bar is drawn again: the row hides its tabs, and the others get their room ($(Show-Row $collapsed))."

    # 5. With the group collapsed, Ctrl+1 to Ctrl+9 count only the tabs that
    # the bar shows: Ctrl+2 shows the tab of the red group, the second one of
    # the bar, and not the second one of the window, hidden; Ctrl+3, nothing;
    # Ctrl+1, the first tab; and Ctrl+9, the last one of the bar.
    Join-Input
    Send-Ctrl 'D2'
    Wait-Shown $order[3] 'After Ctrl+2 with the group collapsed'
    Split-Input
    Wait-Still
    Join-Input
    $start = @(Get-Log).Count
    Send-Ctrl 'D3'
    Wait-Quiet 400
    $frames = @(Get-Frames $start)
    if ($frames.Count -gt 0 -or (Get-Shown) -ne $order[3]) {
        Show-Lines $frames
        throw 'Ctrl+3, with two tabs in the bar, showed another tab or drew something.'
    }
    Send-Ctrl 'D1'
    Wait-Shown $first 'After Ctrl+1 with the group collapsed'
    Send-Ctrl 'D9'
    Wait-Shown $order[3] 'After Ctrl+9 with the group collapsed'
    Split-Input
    Wait-Still
    Write-Host 'OK: with a group collapsed, Ctrl+2 shows the second tab that the bar shows, Ctrl+3 does nothing with two tabs in the bar, Ctrl+1 shows the first one, and Ctrl+9 the last one that the bar shows.'

    # 6. A click on the label expands the group again, and Ctrl+3 shows its
    # second tab, the third one of the bar.
    Invoke-Toggle $collapsed[1] 'A click on the label of a collapsed group'
    $expanded = Read-Row 'tab', 'label', 'tab', 'tab', 'square', 'tab'
    Assert-Row $expanded 'The row with the group expanded again'
    Join-Input
    Send-Ctrl 'D3'
    Wait-Shown $order[2] 'After Ctrl+3 with the group expanded'
    Split-Input
    Wait-Still
    Write-Host 'OK: a click on the label of a collapsed group expands it, and only the bar is drawn again; Ctrl+3 shows its second tab.'

    # 7. A click on the label collapses the group with its active tab: the
    # row has its label, that tab, and the counter of the other one, which
    # draws only itself under the pointer. The tab stays shown.
    Invoke-Toggle $expanded[1] 'A click on the label of the group of the tab that is shown'
    Wait-Shown $order[2] 'After the group of the tab that is shown collapsed'
    $counted = Read-Row 'tab', 'label', 'tab', 'counter', 'square', 'tab'
    Assert-Row $counted 'The row with the group of the tab that is shown collapsed'
    Write-Host "OK: a group collapsed with the tab that is shown has its label, that tab and the counter of the other one, which the pointer draws alone ($(Show-Row $counted))."

    # 8. A click on the counter expands the group, and only the bar is drawn
    # again.
    Invoke-Toggle $counted[3] 'A click on the counter of a collapsed group'
    $row = Read-Row 'tab', 'label', 'tab', 'tab', 'square', 'tab'
    Assert-Row $row 'The row after a click on the counter'
    Wait-Shown $order[2] 'After a click on the counter'
    Write-Host 'OK: a click on the counter of a collapsed group expands it, and only the bar is drawn again.'

    # 9. A click on the label without a name collapses the red group, whose
    # tab is not the one that is shown: the row ends with its label. Ctrl+9
    # then shows the last tab that the bar shows, the second one of "build",
    # and not the tab of the red group, the last one of the window, hidden.
    Invoke-Toggle $row[4] 'A click on the label without a name'
    $folded = Read-Row 'tab', 'label', 'tab', 'tab', 'square'
    Assert-Row $folded 'The row with the red group collapsed'
    Join-Input
    Send-Ctrl 'D1'
    Wait-Shown $first 'After Ctrl+1 with the red group collapsed'
    Send-Ctrl 'D9'
    Wait-Shown $order[2] 'After Ctrl+9 with the red group collapsed'
    Split-Input
    Wait-Still
    Write-Host "OK: a click on the label without a name collapses its group too, and the row ends with it; then Ctrl+9 shows the last tab that the bar shows, and not the hidden one at the end of the window ($(Show-Row $folded))."

    # 10. In a narrower window, where the tabs do not fit, the wheel scrolls
    # the strip an item for each step, as its buttons do: a label is a step
    # of its own. Ctrl+1 shows the first tab, which brings the strip to its
    # start. A step backward scrolls that tab out, and the label of "build"
    # is then whole at the start of the strip; the next one scrolls the label
    # out, and the first tab of "build" is then whole there, at its
    # narrowest, with the separator on its right.
    Resize-Window (Get-Scaled 500) (Get-Client).Bottom
    Move-Pointer
    Join-Input
    Send-Ctrl 'D1'
    Wait-Shown $first 'After Ctrl+1 in a window where the tabs do not fit'
    Split-Input
    Wait-Still
    $sizes = Get-Sizes
    $strip = $sizes.Lead + (Get-Scaled 24)
    $label = $row[1].Right - $row[1].Left
    $starts = @(
        @{ Kind = 'label'; Inset = 2; Right = $strip + $label }
        @{ Kind = 'tab'; Inset = $sizes.Padding + 2; Right = $strip + $sizes.MinTab + 1 }
    )
    foreach ($item in $starts) {
        Clear-Highlight $sizes
        Send-Mouse (Get-Wheel (-120) ([pscustomobject]@{ X = $strip + 30; Y = $sizes.Middle }))
        Wait-Quiet 400
        Clear-Highlight $sizes
        $start = @(Get-Log).Count
        Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 ([pscustomobject]@{ X = $strip + $item.Inset; Y = $sizes.Middle }))
        Wait-Quiet 400
        $frames = @(Get-Frames $start)
        $areas = @(Get-Areas $frames | Sort-Object Left, Top, Right, Bottom -Unique)
        if ($areas.Count -ne 1 -or $areas[0].Left -ne $strip -or $areas[0].Right -ne $item.Right) {
            Show-Lines $frames
            throw "After a step of the wheel, the $($item.Kind) at the start of the strip is not all there, from $strip to $($item.Right)."
        }
    }
    Clear-Highlight $sizes
    Write-Host "OK: where the tabs do not fit, each step of the wheel scrolls the strip an item, also the label of a group: after the first tab, the label is whole at the start of the strip ($label pixels), and after the label, a tab."

    # 11. Nothing changes: nothing is drawn.
    Wait-Still
    $start = @(Get-Log).Count
    Start-Sleep -Seconds 1
    $lines = @(Get-Log | Select-Object -Skip $start)
    if ($lines.Count -gt 0) {
        Show-Lines $lines
        throw 'The window drew while nothing changed.'
    }
    Write-Host 'OK: while nothing changes, nothing is drawn (1 s).'

    # 12. The window closes, with the programs of its tabs.
    $null = $process.CloseMainWindow()
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after its window was asked to close."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0."
    }
    foreach ($program in $programs) { Wait-Ended $program "The program $program of a tab" }
    Write-Host 'OK: the window closes, the programs of its tabs end, and meiga.exe ends with exit code 0.'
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
    Remove-Item -LiteralPath $script -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $appdata -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $localappdata -Recurse -Force -ErrorAction SilentlyContinue
    if ($passed) {
        Remove-Item -LiteralPath $log, $reports -ErrorAction SilentlyContinue
    }
    else {
        foreach ($file in $log, $reports) {
            if (Test-Path -LiteralPath $file) { Write-Host "Kept $file" }
        }
    }
}
