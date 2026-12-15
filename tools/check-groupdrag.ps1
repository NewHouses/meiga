<#
.SYNOPSIS
Checks the drag of the groups of tabs along the tab bar of meiga.exe, by
their labels and by their only tabs, and the drag of tabs into a group and
out of it.

.DESCRIPTION
Starts meiga.exe with its frame log (--trace-frames), a blue group without a
name, with two tabs, from its command line (--group, subphase 6.2) and, in
its first tab, a PowerShell script that hides its cursor, tells its process,
and later tells the keys that reach it. The check gives the window a client
area 1000 pixels wide at a scale of 100 %, opens two more tabs with the
button +, and posts mouse messages to the bar and key messages to the
window, as check-tabdrag.ps1 does. It walks the row with the pointer to
learn where each tab, the label and the counter are, and learns the order
of the tabs from the programs that Ctrl+1 to Ctrl+5 show. It learns which
tabs the group has by collapsing it with a click on its label, which
leaves in the row only the tab that is shown, if the group has it, and its
counter, and walking the row again.

It checks, with what each step draws, as the frame log tells, that
(subphase 6.5):

- the left button that goes up on the label of the group, with the pointer
  up to the threshold of Windows away from where it went down (SM_CXDRAG
  and SM_CYDRAG for the scale of the window, 4 pixels by default), on
  either axis, collapses the group, as a click;
- a pixel past the threshold, the pointer drags the group: the row shows
  it collapsed, with only its label, in a frame that draws the whole bar,
  and the other tabs keep their width, so that the label stays under the
  pointer, at the point where the button went down, and a move of the
  pointer draws only where the label was and where it is; when the button
  goes up after the next tab, the tabs move the group there, and the bar
  shows it expanded again;
- Esc puts the group back, expanded, in a frame that draws the whole bar,
  and nothing gets it, neither the program of the tab that is shown nor
  the button that goes up on the label, which collapses nothing; and so
  does the loss of the mouse (WM_CANCELMODE);
- once the window moves, as with Win+Shift+Arrow, a press on the label
  that waits for the pointer to go past the threshold drags nothing, but
  the button that goes up on the label still collapses the group;
- the tab after the group goes into it once it leans a quarter of its
  width into it; and, as the last tab of the row, out of it once the
  pointer wants it past the end of the row, as in Chrome;
- the tab that is shown, in the collapsed group, with the counter of the
  other tab after it, goes out of the group, which stays collapsed, with
  only its label;
- the only tab of a group drags the group, with its label, to the start of
  the row;
- once the middle button closes a tab, the other tabs keep their width
  while the left button drags a group, also when Windows says that the
  pointer left the window, which it says at once with the pointer of the
  system out of it, also while meiga holds the mouse (ADR 0047, decision
  11, and ADR 0048, decision 6): the group goes where it would go with
  those widths, and the tabs get their width once the pointer leaves the
  bar, after the drop;
- while nothing changes, nothing is drawn;
- the window closes, and meiga.exe ends with exit code 0.

The tab that is shown is the one whose reader thread has the normal
priority, as in check-tabbar.ps1. After a tab with the default profile is
shown, the check waits until its cursor stops blinking, at the timeout of
the caret of Windows.

The check posts the mouse messages with the pointer of the system out of the
window, which then tells meiga at once that the pointer left it: the
highlight of a part of the bar under the pointer comes and goes, which
draws that part again. Where nothing must move, the check takes that as the
only thing that can be drawn. At the end, the pointer goes back to where it
was.

It needs PowerShell 7 (pwsh) in the PATH, for the script in the terminal,
and a threshold of a drag in Windows at least 3 pixels under a quarter of a
tab, as the default one, 4 pixels, that keeps the pointer on the label of
the group and in the row of tabs on either axis: otherwise step 3 stops and
says so.
The other tabs run the default profile of meiga, which is PowerShell 7 if
meiga finds it, and load the profile of PowerShell: the check waits until
their shells stop using the processor, but a profile that draws something
seconds after the prompt can make the check fail.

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

if (-not ('Meiga.Tools.GroupDragCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name GroupDragCheck -MemberDefinition @'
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
$api = [Meiga.Tools.GroupDragCheck]

$WM_CANCELMODE = 0x001F
$WM_MOUSEMOVE = 0x0200
$WM_LBUTTONDOWN = 0x0201
$WM_LBUTTONUP = 0x0202
$MK_LBUTTON = 0x0001
$WM_MBUTTONDOWN = 0x0207
$WM_MBUTTONUP = 0x0208
$MK_MBUTTON = 0x0010
$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$VK_ESCAPE = 0x1B
$VK_Z = 0x5A
$MAPVK_VK_TO_VSC = 0
$SM_CXDRAG = 68
$SM_CYDRAG = 69
$SWP_NOSIZE = 0x0001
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

# The script of the first tab: each time that the check sets the event
# <Name>-go, it does its next step, tells it in $Log, and sets <Name>-done.
# Then it waits until its tab closes.
$source = @'
param([Parameter(Mandatory)][string]$Name, [Parameter(Mandatory)][string]$Log)
$ErrorActionPreference = 'Stop'
$go = [Threading.EventWaitHandle]::OpenExisting("$Name-go")
$done = [Threading.EventWaitHandle]::OpenExisting("$Name-done")
$e = [char]27
Add-Type -Namespace MeigaCheck -Name Console -MemberDefinition @"
[DllImport("kernel32.dll")] public static extern System.IntPtr GetStdHandle(int handle);
[DllImport("kernel32.dll")] public static extern bool ReadConsoleInputW(System.IntPtr handle, [System.Runtime.InteropServices.Out] byte[] records, uint count, out uint read);
"@
$in = [MeigaCheck.Console]::GetStdHandle(-10)
# Up to 64 INPUT_RECORD of 20 bytes: the type of the event in the first two
# and, for a key, whether it goes down from byte 4, how many times from byte
# 8, and its virtual-key code from byte 10. The console adds a key that goes
# down again, as while it repeats, to the count of the last record if the
# program has not read it yet and that key is down in it.
$records = [byte[]]::new(20 * 64)
# The keys that reach the program until Z goes up: the virtual-key code of
# each one, with + when it goes down, as many times as it did, and - when it
# goes up.
function Read-Keys {
    $keys = [Collections.Generic.List[string]]::new()
    while ($true) {
        $read = 0
        $null = [MeigaCheck.Console]::ReadConsoleInputW($in, $records, 64, [ref]$read)
        for ($at = 0; $at -lt 20 * $read; $at += 20) {
            if ([BitConverter]::ToUInt16($records, $at) -ne 1) { continue }
            $down = [BitConverter]::ToInt32($records, $at + 4) -ne 0
            $times = if ($down) { [Math]::Max(1, [BitConverter]::ToUInt16($records, $at + 8)) } else { 1 }
            $key = [BitConverter]::ToUInt16($records, $at + 10)
            foreach ($time in 1..$times) {
                $keys.Add("$key$(if ($down) { '+' } else { '-' })")
            }
            if ($key -eq 0x5A -and -not $down) { return $keys -join ' ' }
        }
    }
}
$steps = @(
    # Hide the cursor, so that it never blinks, give the tab a title, and
    # tell the process.
    { [Console]::Out.Write("$e[?25l$e]0;meiga-groupdrag$e\$e[2J$e[H"); "ready $PID" },
    { "keys $(Read-Keys)" },
    { "keys $(Read-Keys)" }
)
foreach ($step in $steps) {
    # Before the first keys, the check opens two tabs, waits for their
    # shells and walks the row several times, which in CI takes more than a
    # minute: it waits up to 10 min for each step, and then ends with exit
    # code 1, if the check stopped without closing the window.
    if (-not $go.WaitOne(600000)) { exit 1 }
    [IO.File]::AppendAllText($Log, "$(& $step)`n")
    $null = $done.Set()
}
# Until the tab closes, which ends this script.
$null = $go.WaitOne()
'@

$name = "meiga-check-groupdrag-$PID"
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

# How many lines the frame log has now: what a step draws comes after them.
function Get-Mark {
    @(Get-Log).Count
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

# Waits until meiga stops drawing, and checks that the frames after the first
# $From lines of the log drew only $Expected: some areas, all of them inside
# it, and together from its left to its right and from its top to its bottom.
# Otherwise throws $What.
function Assert-Drawn([int]$From, $Expected, [string]$What) {
    Wait-Quiet 400
    $frames = @(Get-Frames $From)
    $areas = @(Get-Areas $frames)
    if ($areas.Count -eq 0) {
        throw "$What drew nothing, instead of $(Show-Rect $Expected)."
    }
    $drawn = New-Rect ($areas.Left | Measure-Object -Minimum).Minimum ($areas.Top | Measure-Object -Minimum).Minimum `
    ($areas.Right | Measure-Object -Maximum).Maximum ($areas.Bottom | Measure-Object -Maximum).Maximum
    if ($drawn.Left -ne $Expected.Left -or $drawn.Top -ne $Expected.Top -or
        $drawn.Right -ne $Expected.Right -or $drawn.Bottom -ne $Expected.Bottom) {
        Show-Lines $frames
        throw "$What drew $(Show-Rect $drawn) instead of $(Show-Rect $Expected)."
    }
}

# Waits until meiga stops drawing, and checks that the frames after the first
# $From lines of the log, if any, drew only inside $Rect; otherwise throws
# $What.
function Assert-Within([int]$From, $Rect, [string]$What) {
    Wait-Quiet 400
    $frames = @(Get-Frames $From)
    $outside = @(Get-Areas $frames | Where-Object {
            $_.Left -lt $Rect.Left -or $_.Top -lt $Rect.Top -or $_.Right -gt $Rect.Right -or $_.Bottom -gt $Rect.Bottom
        })
    if ($outside.Count -gt 0) {
        Show-Lines $frames
        throw "$What drew outside $(Show-Rect $Rect)."
    }
}

# Waits until meiga stops drawing, and checks that it drew nothing after the
# first $From lines of the log; otherwise throws $What.
function Assert-Nothing([int]$From, [string]$What) {
    Wait-Quiet 400
    $frames = @(Get-Frames $From)
    if ($frames.Count -gt 0) {
        Show-Lines $frames
        throw "$What drew $($frames.Count) frames, instead of none."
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
    $point = [Meiga.Tools.GroupDragCheck+POINT]::new()
    if (-not $api::GetCursorPos([ref]$point)) { return }
    $inside = [Meiga.Tools.GroupDragCheck+POINT]::new()
    $inside.X = $point.X
    $inside.Y = $point.Y
    $rect = [Meiga.Tools.GroupDragCheck+RECT]::new()
    if (-not $api::ScreenToClient($window, [ref]$inside) -or -not $api::GetClientRect($window, [ref]$rect) -or
        $inside.X -lt 0 -or $inside.Y -lt 0 -or $inside.X -ge $rect.Right -or $inside.Y -ge $rect.Bottom) {
        return
    }
    if ($null -eq $script:pointer) { $script:pointer = $point }
    $title = [Meiga.Tools.GroupDragCheck+POINT]::new()
    $title.X = [Math]::Floor($rect.Right / 2)
    $title.Y = -8
    $null = $api::ClientToScreen($window, [ref]$title)
    if (-not $api::SetCursorPos($title.X, $title.Y)) {
        throw "Could not move the pointer out of the window: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# The client area of the window.
function Get-Client {
    $client = [Meiga.Tools.GroupDragCheck+RECT]::new()
    if (-not $api::GetClientRect($window, [ref]$client)) {
        throw "Could not read the size of the window of $exe."
    }
    $client
}

# Gives the window a client area of $Width x $Height pixels.
function Resize-Window([int]$Width, [int]$Height) {
    $client = Get-Client
    $outer = [Meiga.Tools.GroupDragCheck+RECT]::new()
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

# Moves the window $Dx pixels to the right, or to the left if negative,
# with its size, as Win+Shift+Arrow moves it to another monitor.
function Move-Window([int]$Dx) {
    $outer = [Meiga.Tools.GroupDragCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$outer)) {
        throw "Could not read where the window of $exe is."
    }
    if (-not $api::SetWindowPos($window, [IntPtr]::Zero, $outer.Left + $Dx, $outer.Top, 0, 0, $SWP_NOSIZE -bor $SWP_NOZORDER -bor $SWP_NOACTIVATE)) {
        throw "SetWindowPos failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# `$Pixels` at a scale of 100 %, at the scale of the window, as meiga does:
# rounded, and at least one.
function Get-Scaled([int]$Pixels) {
    $dpi = $api::GetDpiForWindow($window)
    [int][Math]::Max(1, [Math]::Floor(($Pixels * $dpi + 48) / 96))
}

# The threshold of a drag, as meiga reads it (see
# crates/meiga-win/src/window.rs): SM_CXDRAG and SM_CYDRAG for the scale of
# the window, which Windows does not scale, 4 pixels by default; for 0, the
# one by default, and for a negative one, its absolute value. Returns the
# pixels on each axis, horizontal and vertical.
function Get-Threshold {
    $dpi = $api::GetDpiForWindow($window)
    foreach ($index in $SM_CXDRAG, $SM_CYDRAG) {
        $pixels = [Math]::Abs([long]$api::GetSystemMetricsForDpi($index, $dpi))
        if ($pixels -eq 0) { 4 } else { $pixels }
    }
}

# The band above the row of tabs, where the pointer resizes the window, as
# meiga computes it (see crates/meiga-win/src/window.rs): as high as the
# frame that Windows gives a window to resize it, while the window has the
# title bar of meiga and is not maximized, and none otherwise. With the
# title bar of meiga, the client area goes up to the top of the window.
function Get-Band {
    if ($api::IsZoomed($window)) { return 0 }
    $rect = [Meiga.Tools.GroupDragCheck+RECT]::new()
    $corner = [Meiga.Tools.GroupDragCheck+POINT]::new()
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
# explorer and a gap on each side of it; and the narrowest tab.
function Get-Sizes {
    $band = Get-Band
    $row = Get-Scaled 32
    $gap = Get-Scaled 4
    $client = Get-Client
    [pscustomobject]@{
        Band = $band
        Height = $band + $row
        # The middle of the height of the tabs, below the gap above them.
        Middle = $band + $gap + [Math]::Floor(($row - $gap) / 2)
        Gap = $gap
        Lead = 2 * $gap + (Get-Scaled 28)
        Padding = Get-Scaled 8
        MinTab = Get-Scaled 100
        Bar = New-Rect 0 0 $client.Right ($band + $row)
    }
}

# A mouse message at a point: the message, its wParam and its lParam.
function Get-Mouse([int]$Message, [int]$Keys, $Point) {
    $Message, $Keys, (([int]$Point.X -band 0xFFFF) -bor (([int]$Point.Y -band 0xFFFF) -shl 16))
}

# A move of the pointer to ($X, $Y), anywhere, with the left button down.
function Get-Drag([int]$X, [int]$Y) {
    Get-Mouse $WM_MOUSEMOVE $MK_LBUTTON ([pscustomobject]@{ X = $X; Y = $Y })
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

# The pointer goes to $Point, on a tab or a label, and the left button goes
# down there, where it may drag the tab or the group: the check waits until
# meiga stops drawing after each one.
function Send-Press($Point) {
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 $Point)
    Wait-Quiet 400
    Send-Mouse (Get-Mouse $WM_LBUTTONDOWN $MK_LBUTTON $Point)
    Wait-Quiet 400
}

# The left button goes up at ($X, $Y), and the check waits until meiga stops
# drawing.
function Send-Release([int]$X, [int]$Y) {
    Send-Mouse (Get-Mouse $WM_LBUTTONUP 0 ([pscustomobject]@{ X = $X; Y = $Y }))
    Wait-Quiet 400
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
    $message = [Meiga.Tools.GroupDragCheck+MSG]::new()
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

# The message of the key $Code going down, or down again while it repeats,
# with $Repeat, or up, as Windows gives it.
function Get-Key([int]$Code, [bool]$Down, [bool]$Repeat) {
    $scan = $api::MapVirtualKeyExW($Code, $MAPVK_VK_TO_VSC, $api::GetKeyboardLayout($thread))
    [long]$bits = 1 -bor ($scan -shl 16)
    if ($Down) {
        # The key was down (bit 30).
        if ($Repeat) { $bits = $bits -bor 0x40000000L }
        $WM_KEYDOWN, $Code, $bits
    }
    else {
        # The key was down (bit 30), and goes up (bit 31).
        $WM_KEYUP, $Code, ($bits -bor 0xC0000000L)
    }
}

# The messages of the key $Code going down and up, as Windows gives them.
function Get-Tap([int]$Code) {
    @(Get-Key $Code $true $false) + @(Get-Key $Code $false $false)
}

# Posts the key messages $Messages at once, with the keys of $Down down and
# no other (see PostAll). The input has to be shared as for Send-Ctrl.
function Send-Keys([long[]]$Messages, [int[]]$Down = @()) {
    $state = [byte[]]::new(256)
    foreach ($key in $Down) { $state[$key] = 0x80 }
    $api::PostAll($window, $thread, $Messages, $state)
}

# Types Ctrl+$Key, such as Ctrl+D2, Ctrl+2: posts the messages of $Key
# going down and up, with Ctrl down and no other key (see PostAll). The
# input has to be shared with the thread of the window until meiga has taken
# them: see Join-Input.
function Send-Ctrl([string]$Key) {
    $state = [byte[]]::new(256)
    foreach ($down in $ctrlKeys) { $state[$down] = 0x80 }
    $api::PostAll($window, $thread, [long[]]@(Get-Tap ([int][ConsoleKey]$Key)), $state)
}

# Types the key $Code alone: it goes down and up, with no other key down.
# The input has to be shared as for Send-Ctrl.
function Send-Tap([int]$Code) {
    $api::PostAll($window, $thread, [long[]]@(Get-Tap $Code), [byte[]]::new(256))
}

# Shows the tab at $Place of the bar, from 1, with Ctrl+$Place, which has to
# be the one of $Program, and waits until meiga stops drawing.
function Show-Place([int]$Place, [int]$Program, [string]$What) {
    Join-Input
    try {
        Send-Ctrl "D$Place"
        Wait-Shown $Program "$What, after Ctrl+$Place"
    }
    finally { Split-Input }
    Wait-Still
}

# Checks the order of the tabs: Ctrl+1, Ctrl+2... show the tabs of the
# programs of $Expected, in order.
function Assert-Order([int[]]$Expected, [string]$What) {
    Join-Input
    try {
        for ($place = 1; $place -le $Expected.Count; $place++) {
            Send-Ctrl "D$place"
            Wait-Shown $Expected[$place - 1] "$What, after Ctrl+$place"
        }
    }
    finally { Split-Input }
    Wait-Still
}

# Walks the row of tabs with the pointer, from its start, as $Kinds says
# that it is, in order: 'tab', 'square' (a label without a name) or
# 'counter' (the counter of the hidden tabs of a collapsed group). For each
# one, it moves the pointer below the bar, and then onto the item, near its
# left side, which draws only the column of the item in the row: the frame
# log tells it, from the band to the bottom of the bar. The column of a tab
# has the separator on its right too, which belongs to the next one. Returns
# each item, with its kind, its left and its right.
function Read-Row([string[]]$Kinds) {
    $sizes = Get-Sizes
    $x = $sizes.Lead
    $items = foreach ($kind in $Kinds) {
        Clear-Highlight $sizes
        $inset = if ($kind -eq 'tab') { $sizes.Padding + 2 } else { 2 }
        $point = [pscustomobject]@{ X = $x + $inset; Y = $sizes.Middle }
        $start = Get-Mark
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

# Shows the items of $Row: their kinds, and where they start.
function Show-Row($Row) {
    ($Row | ForEach-Object { "$($_.Kind) $($_.Left)-$($_.Right)" }) -join ', '
}

# A point of a tab of a row, on its title, away from its close button.
function Get-TabPoint($Item, $Sizes) {
    [pscustomobject]@{ X = $Item.Left + $Sizes.Padding + 4; Y = $Sizes.Middle }
}

# The column of an item of a row, from the band to the bottom of the bar,
# and the pixel after it: the separator on the right of a tab, which
# belongs to the next one.
function Get-Column($Item, $Sizes) {
    New-Rect $Item.Left $Sizes.Band ($Item.Right + 1) $Sizes.Height
}

# The middle of an item of a row, halfway down the tabs: on a label, its
# chip.
function Get-Middle($Item, $Sizes) {
    [pscustomobject]@{ X = [Math]::Floor(($Item.Left + $Item.Right) / 2); Y = $Sizes.Middle }
}

# A click on the label $Label of a row, which collapses or expands its
# group: the check waits until meiga stops drawing, and checks that it drew
# the whole bar.
function Send-Toggle($Label, $Sizes) {
    $start = Get-Mark
    Send-Click (Get-Middle $Label $Sizes)
    Assert-Drawn $start $Sizes.Bar 'A click on the label'
}

$info = [Diagnostics.ProcessStartInfo]::new($Path)
$info.UseShellExecute = $false
$info.Environment['APPDATA'] = $appdata
$info.Environment['LOCALAPPDATA'] = $localappdata
foreach ($argument in '--trace-frames', $log, '--group', '', 'blue', '2',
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

    # 1. The first tab tells its process, and the two tabs of the group start
    # their programs. The window gets a client area of 1000 pixels at 100 %,
    # and the button + opens two more tabs, outside the group, at the end.
    $first = [int]((Invoke-Step 'start') -split ' ')[1]
    Wait-For { @(Get-Shells).Count -eq 3 } { "$exe has $(@(Get-Shells).Count) programs instead of the 3 of its tabs." }
    Resize-Window (Get-Scaled 1000) (Get-Client).Bottom
    Move-Pointer
    Wait-Quiet 400
    $kinds = [Collections.Generic.List[string]]@('tab', 'square', 'tab', 'tab')
    foreach ($count in 4, 5) {
        $row = Read-Row $kinds
        $sizes = Get-Sizes
        Send-Click ([pscustomobject]@{ X = $row[-1].Right + $sizes.Gap + 2; Y = $sizes.Middle })
        Wait-For { @(Get-Shells).Count -eq $count } { "A click on the button + did not open a tab: $exe has $(@(Get-Shells).Count) programs." }
        $kinds.Add('tab')
        # The new tab, which is shown, runs the default profile: its cursor
        # blinks until the timeout of the caret of Windows, and the next walk
        # of the row would see it.
        Wait-Still
    }
    $programs = @(Get-Shells | ForEach-Object { [int]$_.ProcessId })
    foreach ($program in $programs) { Wait-Settled $program "The program $program of a tab" }
    Wait-Still

    # 2. The row: the first tab, the label of the group, its two tabs, and the
    # two new tabs; and the programs of the tabs in that order.
    $row = Read-Row $kinds
    $sizes = Get-Sizes
    $width = $row[0].Right - $row[0].Left
    $tabs = @($row | Where-Object Kind -EQ 'tab')
    $narrow = @($tabs | Where-Object { $_.Right - $_.Left -ne $width })
    if ($narrow.Count -gt 0 -or $width -lt $sizes.MinTab) {
        throw "The tabs are not all $width pixels wide, at least $($sizes.MinTab): $(Show-Row $row)."
    }
    $order = @()
    Join-Input
    try {
        foreach ($place in 1..5) {
            Send-Ctrl "D$place"
            Wait-For {
                $shown = Get-Shown
                $null -ne $shown -and $shown -notin $order
            } { "Ctrl+$place did not show another tab." }
            $order += Get-Shown
        }
    }
    finally { Split-Input }
    if ($order[0] -ne $first) {
        throw "Ctrl+1 showed the tab of $($order[0]) instead of the first one, of $first."
    }
    Wait-Still
    Write-Host "OK: the row has the first tab, the label of the group, its two tabs, and the two tabs that the button + opened, $width pixels wide ($(Show-Row $row)); their programs, in order: $($order -join ', ')."

    # 3. The last tab, outside the group, is shown. The left button down on
    # the label of the group, and the pointer up to the threshold of Windows
    # away on either axis: only the label can be drawn. Back where it went
    # down, the button goes up, and the group collapses, as with a click,
    # which draws the whole bar: the row has the first tab, the label and the
    # two tabs outside the group. A click on the label expands it again.
    Show-Place 5 $order[4] 'Before the click on the label'
    $dx, $dy = @(Get-Threshold)
    $quarter = [Math]::Floor($width / 4)
    if ($dx + 3 -gt $quarter) {
        throw "The threshold of a drag of Windows, $dx pixels, is not at least 3 pixels under a quarter of a tab of $width pixels: the check needs a smaller one."
    }
    if ($sizes.Middle - $dy -lt $sizes.Band -or $sizes.Middle + $dy -ge $sizes.Height) {
        throw "The vertical threshold of a drag of Windows, $dy pixels, takes the pointer out of the row of tabs: the check needs a smaller one."
    }
    $label = $row[1]
    $at = Get-Middle $label $sizes
    if ($at.X + $dx -ge $label.Right -or $at.X - $dx -lt $label.Left) {
        throw "The threshold of a drag of Windows, $dx pixels, takes the pointer out of the label of the group, of $($label.Right - $label.Left) pixels: the check needs a smaller one."
    }
    Send-Press $at
    $start = Get-Mark
    Send-Mouse @(
        Get-Drag ($at.X + $dx) $at.Y
        Get-Drag ($at.X - $dx) ($at.Y + $dy)
        Get-Drag $at.X ($at.Y - $dy)
    )
    Assert-Within $start (Get-Column $label $sizes) "The pointer up to the threshold of Windows ($dx x $dy pixels) away from where the left button went down on the label"
    $start = Get-Mark
    Send-Mouse (Get-Drag $at.X $at.Y)
    Send-Release $at.X $at.Y
    Assert-Drawn $start $sizes.Bar 'The left button up on the label, within the threshold'
    $collapsed = Read-Row 'tab', 'square', 'tab', 'tab'
    Send-Toggle $collapsed[1] $sizes
    $row = Read-Row $kinds
    Write-Host "OK: the left button that goes up on the label with the pointer up to the threshold of Windows ($dx x $dy pixels) away from where it went down, on either axis, collapses the group, as a click, which draws the whole bar ($(Show-Row $collapsed)), and a click expands it again."

    # 4. The left button down on the label, and the pointer a pixel past the
    # threshold: it drags the group, which the row shows collapsed, with only
    # its label, in a frame that draws the whole bar. The other tabs keep
    # their width, and the label stays under the pointer: 10 pixels more
    # draw only where it was and where it is. After the tab of the fourth
    # program, the first one after the group, the button up makes the tabs
    # move the group there, and the bar shows it expanded again, in a frame
    # that draws the whole bar.
    $label = $row[1]
    $at = Get-Middle $label $sizes
    Send-Press $at
    $start = Get-Mark
    Send-Mouse (Get-Drag ($at.X + $dx + 1) $at.Y)
    Assert-Drawn $start $sizes.Bar 'The pointer a pixel past the threshold, from the label'
    $start = Get-Mark
    Send-Mouse (Get-Drag ($at.X + $dx + 11) $at.Y)
    Assert-Drawn $start (New-Rect ($label.Left + $dx + 1) $sizes.Band ($label.Right + $dx + 12) $sizes.Height) 'The dragged label 10 pixels further'
    Send-Mouse (Get-Drag ($at.X + $width) $at.Y)
    Wait-Quiet 400
    $start = Get-Mark
    Send-Release ($at.X + $width) $at.Y
    Assert-Drawn $start $sizes.Bar 'The left button up with the label after the tab after the group'
    $expected = @($order[0], $order[3], $order[1], $order[2], $order[4])
    Assert-Order $expected 'After the drop of the group'
    $kinds = 'tab', 'tab', 'square', 'tab', 'tab', 'tab'
    $row = Read-Row $kinds
    Write-Host "OK: a pixel past the threshold, the pointer drags the group by its label, which the row shows collapsed, in a frame that draws the whole bar, while the other tabs keep their width, so that the label stays under the pointer and moves alone; the button up after the next tab moves the group there, which the bar shows expanded again ($(Show-Row $row))."

    # 5. The first tab, whose program tells the keys that reach it, is shown.
    # The group dragged $shift pixels: Esc puts it back, expanded where it
    # was, in a frame that draws the whole bar, and nothing gets it, neither
    # while it repeats nor when it goes up; the button that goes up on the
    # label then collapses nothing. The program gets only Z. The loss of the
    # mouse (WM_CANCELMODE) puts the group back too.
    Show-Place 1 $order[0] 'Before the drag of the group that Esc puts back'
    # 20 pixels, or a pixel past the threshold of Windows, if that is more.
    $shift = [Math]::Max(20, $dx + 1)
    $label = $row[2]
    $at = Get-Middle $label $sizes
    # The label and the tab after it, where the pointer goes meanwhile.
    $around = New-Rect $label.Left $sizes.Band ($row[3].Right + 1) $sizes.Height
    Join-Input
    try {
        # The keys that reached the program before, if any, up to a Z.
        Send-Tap $VK_Z
        $null = Invoke-Step 'read the keys typed before the drag'
    }
    finally { Split-Input }
    Send-Press $at
    Send-Mouse (Get-Drag ($at.X + $shift) $at.Y)
    Wait-Quiet 400
    Join-Input
    try {
        $start = Get-Mark
        Send-Keys (Get-Key $VK_ESCAPE $true $false) $VK_ESCAPE
        Assert-Drawn $start $sizes.Bar 'Esc while the group is dragged'
        $start = Get-Mark
        Send-Keys (Get-Key $VK_ESCAPE $true $true) $VK_ESCAPE
        Assert-Nothing $start 'The Esc that put back the group, repeating'
        Send-Keys (Get-Key $VK_ESCAPE $false $false)
        Wait-Quiet 400
    }
    finally { Split-Input }
    $start = Get-Mark
    Send-Mouse (Get-Drag $at.X $at.Y)
    Send-Release $at.X $at.Y
    Assert-Within $start $around 'The left button up on the label, after Esc'
    Join-Input
    try {
        Send-Tap $VK_Z
        $keys = (Invoke-Step 'read the keys') -replace '^keys ', ''
    }
    finally { Split-Input }
    if ($keys -ne '90+ 90-') {
        throw "The program of the first tab got the keys '$keys' instead of '90+ 90-': only Z, and not the Esc that put back the group."
    }
    $row = Read-Row $kinds
    Send-Press $at
    Send-Mouse (Get-Drag ($at.X + $shift) $at.Y)
    Wait-Quiet 400
    $start = Get-Mark
    Send-Mouse @($WM_CANCELMODE, 0, 0)
    Assert-Drawn $start $sizes.Bar 'The loss of the mouse while the group is dragged'
    Send-Release ($at.X + $shift) $at.Y
    Assert-Order $expected 'After Esc and the loss of the mouse'
    $row = Read-Row $kinds
    Write-Host 'OK: Esc puts the dragged group back, expanded, which draws the whole bar, and nothing gets it, neither while it repeats nor when it goes up: the program of the tab that is shown gets only Z, and the button up on the label collapses nothing; the loss of the mouse puts the group back too.'

    # 6. The left button down on the label, and the window moves 40 pixels
    # before the pointer goes past the threshold, as with Win+Shift+Arrow:
    # the point where the button went down is no longer under the pointer,
    # which drags nothing past the threshold. Back on the label, the button
    # up still collapses the group, as a click: the tab that is shown, the
    # last one, is outside it. Then the window goes back, and a click on the
    # label expands the group again.
    $label = $row[2]
    $at = Get-Middle $label $sizes
    Send-Press $at
    $start = Get-Mark
    Move-Window 40
    Send-Mouse (Get-Drag ($at.X + $shift) $at.Y)
    Assert-Within $start $around "The pointer $shift pixels to the right of where the left button went down on the label, after the window moved"
    Send-Mouse (Get-Drag $at.X $at.Y)
    Wait-Quiet 400
    $start = Get-Mark
    Send-Release $at.X $at.Y
    Assert-Drawn $start $sizes.Bar 'The left button up on the label, after the window moved'
    Move-Window -40
    $collapsed = Read-Row 'tab', 'tab', 'square', 'tab'
    Send-Toggle $collapsed[2] $sizes
    $row = Read-Row $kinds
    Assert-Order $expected 'After the click on the label while the window moved'
    Write-Host "OK: once the window moves, a press on the label that waits for the pointer to go past the threshold drags nothing, but the button that goes up on the label still collapses the group ($(Show-Row $collapsed))."

    # 7. The last tab, which is shown, right after the group, dragged to the
    # left: a quarter of its width into the group but a pixel, it is still
    # out of it, and only the tab is drawn; a pixel more, and it is in it,
    # which draws its place too. The button up leaves it in its place, in
    # the group: collapsed, the group shows it, the tab that is shown, with
    # the counter of the other two after it.
    $tab = $row[5]
    $at = Get-TabPoint $tab $sizes
    Send-Press $at
    Send-Mouse (Get-Drag ($at.X - $dx - 1) $at.Y)
    Wait-Quiet 400
    $start = Get-Mark
    Send-Mouse (Get-Drag ($at.X - $quarter + 1) $at.Y)
    Assert-Drawn $start (New-Rect ($tab.Left - $quarter + 1) $sizes.Band ($tab.Right - $dx) $sizes.Height) "The tab after the group $($quarter - 1) pixels into it"
    $start = Get-Mark
    Send-Mouse (Get-Drag ($at.X - $quarter) $at.Y)
    Assert-Drawn $start (New-Rect ($tab.Left - $quarter) $sizes.Band ($tab.Right + 1) $sizes.Height) "The tab after the group $quarter pixels into it, a quarter of its width"
    Send-Release ($at.X - $quarter) $at.Y
    Assert-Order $expected 'After the drop of the tab into the group'
    Send-Toggle $row[2] $sizes
    $collapsed = Read-Row 'tab', 'tab', 'square', 'tab', 'counter'
    Send-Toggle $collapsed[2] $sizes
    $row = Read-Row $kinds
    Write-Host "OK: the tab after a group goes into it once it leans a quarter of its width into it ($quarter of $width pixels), which draws its place too, and the button up leaves it there, in the group: collapsed, the group shows it with the counter of the other two ($(Show-Row $collapsed))."

    # 8. The same tab, the last one of the group and of the row, which fills
    # its room, dragged a pixel past the threshold to the right: it cannot go
    # further, and only its place is drawn, but the pointer wants it past
    # the end of the row, and it goes out of the group, as in Chrome. The
    # button up leaves it in its place, out of the group: collapsed, the
    # group shows only its label.
    $tab = $row[5]
    $at = Get-TabPoint $tab $sizes
    Send-Press $at
    $start = Get-Mark
    Send-Mouse (Get-Drag ($at.X + $dx + 1) $at.Y)
    Assert-Drawn $start (Get-Column $tab $sizes) 'The last tab of the group and of the row a pixel past the threshold, to the right'
    Send-Release ($at.X + $dx + 1) $at.Y
    Assert-Order $expected 'After the drop of the tab out of the group'
    Send-Toggle $row[2] $sizes
    $collapsed = Read-Row 'tab', 'tab', 'square', 'tab'
    Send-Toggle $collapsed[2] $sizes
    $row = Read-Row $kinds
    Write-Host "OK: the last tab of a group, at the end of the row, goes out of the group once the pointer wants it past the end of the row, and the button up leaves it there: collapsed, the group shows only its label ($(Show-Row $collapsed))."

    # 9. The first tab of the group, of the second program, is shown, and the
    # group collapses with a click on its label: the row has the first tab,
    # the tab of the fourth program, the label, the tab that is shown, the
    # counter of the other tab of the group, and the last tab. The tab that
    # is shown, dragged after the last tab, goes out of the group, which
    # then shows only its label. Expanded again, the group has only the tab
    # of the third program.
    Show-Place 3 $order[1] 'Before the collapse of the group with the tab that is shown'
    Send-Toggle $row[2] $sizes
    $collapsed = Read-Row 'tab', 'tab', 'square', 'tab', 'counter', 'tab'
    $tab = $collapsed[3]
    $at = Get-TabPoint $tab $sizes
    $far = ($collapsed[4].Right - $collapsed[4].Left) + ($collapsed[5].Right - $collapsed[5].Left)
    Send-Press $at
    Send-Mouse (Get-Drag ($at.X + $far) $at.Y)
    Wait-Quiet 400
    Send-Release ($at.X + $far) $at.Y
    $left = Read-Row 'tab', 'tab', 'square', 'tab', 'tab'
    Send-Toggle $left[2] $sizes
    $row = Read-Row $kinds
    $expected = @($order[0], $order[3], $order[2], $order[4], $order[1])
    Assert-Order $expected 'After the drop of the tab out of the collapsed group'
    Write-Host "OK: the tab that is shown, in a collapsed group, with the counter of the other tab after it ($(Show-Row $collapsed)), goes out of the group, which stays collapsed, with only its label ($(Show-Row $left))."

    # 10. The tab of the third program, the only one of the group now, is
    # shown, and dragged a pixel past the threshold to the left: its label
    # goes along, which draws where both were and where they are. At the
    # start of the row, the button up makes the tabs move the group first.
    Show-Place 3 $expected[2] 'Before the drag of the only tab of the group'
    $label = $row[2]
    $tab = $row[3]
    $at = Get-TabPoint $tab $sizes
    Send-Press $at
    $start = Get-Mark
    Send-Mouse (Get-Drag ($at.X - $dx - 1) $at.Y)
    Assert-Drawn $start (New-Rect ($label.Left - $dx - 1) $sizes.Band ($tab.Right + 1) $sizes.Height) 'The only tab of the group a pixel past the threshold, to the left'
    $to = $at.X - ($label.Left - $sizes.Lead)
    Send-Mouse (Get-Drag $to $at.Y)
    Wait-Quiet 400
    Send-Release $to $at.Y
    $expected = @($order[2], $order[0], $order[3], $order[4], $order[1])
    Assert-Order $expected 'After the drop of the only tab of the group at the start'
    $row = Read-Row 'square', 'tab', 'tab', 'tab', 'tab', 'tab'
    Write-Host "OK: the only tab of a group drags its group, with its label, and the button up at the start of the row moves the group first ($(Show-Row $row))."

    # 11. The tab before the last one closes with the middle button, and the
    # others keep their width while the pointer stays on the bar, with the
    # last one in its place (ADR 0025: closing the last tab would give them
    # their width at once). In the same messages, so that nothing comes
    # between them, the left button goes down on the label of the group, and
    # drags it a pixel past the threshold: then Windows says that the pointer
    # left the window, as it does with the pointer of the system out of it,
    # also while meiga holds the mouse. The tabs keep their width meanwhile
    # (ADR 0047, decision 11, and ADR 0048, decision 6): three quarters of a
    # tab to the right, the label is nearer the place after the first tab
    # than its own one, as it would not be with the tabs widened, and the
    # button up moves the group there. Then the pointer leaves the bar, and
    # the tabs get their width.
    $label = $row[0]
    $closed = $row[4]
    $tab = $row[2].Right - $row[2].Left
    $at = Get-Middle $label $sizes
    $far = [Math]::Floor(3 * $tab / 4)
    $close = Get-TabPoint $closed $sizes
    Send-Mouse @(
        Get-Mouse $WM_MOUSEMOVE 0 $close
        Get-Mouse $WM_MBUTTONDOWN $MK_MBUTTON $close
        Get-Mouse $WM_MBUTTONUP 0 $close
        Get-Mouse $WM_MOUSEMOVE 0 $at
        Get-Mouse $WM_LBUTTONDOWN $MK_LBUTTON $at
        Get-Drag ($at.X + $dx + 1) $at.Y
    )
    Wait-Ended $order[4] 'The program of the tab before the last one, which the middle button closed'
    $programs = @($programs | Where-Object { $_ -ne $order[4] })
    Wait-Quiet 400
    Send-Mouse (Get-Drag ($at.X + $far) $at.Y)
    Wait-Quiet 400
    Send-Release ($at.X + $far) $at.Y
    $expected = @($order[0], $order[2], $order[3], $order[1])
    Assert-Order $expected 'After the drop of the group after the first tab, with the tabs that kept their width'
    $row = Read-Row 'tab', 'square', 'tab', 'tab', 'tab'
    if ($row[0].Right - $row[0].Left -le $tab) {
        throw "Once the pointer left the bar, the tabs did not get their width, wider than $tab pixels: $(Show-Row $row)."
    }
    Write-Host "OK: once the middle button closes the tab before the last one, the other tabs keep their width, $tab pixels, while the left button drags the group, also when Windows says that the pointer left the window: $far pixels to the right, the label goes after the first tab, and the tabs get their width once the pointer leaves the bar ($(Show-Row $row))."

    # 12. Nothing changes: nothing is drawn.
    Wait-Still
    $start = Get-Mark
    Start-Sleep -Seconds 1
    $lines = @(Get-Log | Select-Object -Skip $start)
    if ($lines.Count -gt 0) {
        Show-Lines $lines
        throw 'The window drew while nothing changed.'
    }
    Write-Host 'OK: while nothing changes, nothing is drawn (1 s).'

    # 13. The window closes, with the programs of its tabs.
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
