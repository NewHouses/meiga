<#
.SYNOPSIS
Checks the management of the groups of tabs in meiga.exe: the menu of a
group, from the keyboard and with the right button, with its submenu of
colours; the items of the groups in the menu of a tab; the name of a group,
which is edited in its label; and the question before closing a group.

.DESCRIPTION
Starts meiga.exe with its frame log (--trace-frames), a group of tabs from
its command line (--group, subphase 6.2) and, in its first tab, a PowerShell
script that hides its cursor, tells its process, and says with the mark C of
the shell integration (OSC 133) that a command runs. Its configuration, of its
own, turns off the ring of the tabs where something works (ADR 0068), which
would turn in that tab all the time. After the first tab goes a blue group
named "build", with two tabs, which run the default profile of meiga. The
check gives the window a client area of 900 x 600 pixels at a scale of 100 %,
types keys in it and posts mouse messages to it, as check-menu.ps1 does, and
walks the row of tabs with the pointer, as check-groups.ps1 does, to learn
where each tab, label and counter is.

It checks, with what each step draws, as the frame log tells, that:

- Ctrl+Shift+G, with the tab that is shown outside the groups, opens the
  menu of the nearest group, below its label, with its first item
  highlighted, and draws only the menu, whose width tells the width of the
  cells of its text; Down draws only the two highlights; → on Colour opens
  its submenu beside it, and ← and Esc close only the submenu; the pointer
  that rests on Colour, which the keyboard highlights, opens the submenu
  after the pause of Windows, and draws only it, if the check can put the
  pointer of the system there; → on an item without a submenu does nothing
  without other groups; and Esc closes the menu;
- a colour chosen with Enter closes both menus, and draws the bar again;
- Rename group opens the field of the name in the label of the group, which
  has its widest room meanwhile; the letters typed and Enter give the group
  its name, and the label its width;
- Add tab to new group, in the menu of a tab, puts the tab in a new group,
  whose name is edited at once, and Esc leaves the group without a name;
  and a click on the title of a tab that ends the editing of the name
  shows that tab, which was under the pointer, and closes nothing: the
  label keeps the room of the field until the pointer leaves the bar, and
  the click does not land on the close button that its width would bring
  there;
- with two groups, → and ← open the menu of the next and of the previous
  group below its label, as a menu bar, round from the last group to the
  first one and back, also → in the submenu of the colours;
- in a window too narrow for the tabs, Ctrl+Shift+G brings the label of the
  group, which the wheel took out of view, back into it, and opens the menu
  below it;
- the right button on the label of a group opens its menu at the pointer;
  the pointer on Colour opens its submenu after the pause of Windows
  (SPI_GETMENUSHOWDELAY), and draws only its highlight before half of it,
  if the check can put the pointer of the system there, and a click on it
  otherwise, at once; and a click on a colour closes both menus and draws
  the bar again;
- Collapse group collapses the group of the tab that is shown, and the
  right button on its counter opens the menu of the group too, where Expand
  group expands it;
- New tab in group opens a tab with the default profile at the end of the
  group, which expands if it is collapsed, and shows it;
- Remove from group takes the first tab of a group of three out of it,
  before the group; and Ungroup, in the menu of the previous group, takes
  the tabs of that group out of it;
- Add tab to group, in the menu of a tab, opens the submenu of the other
  groups with a click and with →, and puts the tab at the start of the
  group that is chosen, which is on its right;
- Close group asks first, in a message box of meiga with Cancel chosen,
  which says how many tabs the group has, its name if it has one, and that
  a command runs in one of them, if one runs; OK closes the tabs of the
  group and their programs, and shows the tab before it; Cancel closes
  nothing, and draws what the menu covered and, if the program of a tab
  ended while the box asked, that tab, which tells it; and with all the
  tabs in the group, OK opens first a tab with the default profile, outside
  the group, and shows it; then, without groups, Ctrl+Shift+G does nothing;
- while nothing changes, nothing is drawn;
- the window closes, and meiga.exe ends with exit code 0.

The tab that is shown is the one whose reader thread has the normal
priority, as in check-tabbar.ps1. After a tab with the default profile is
shown, and while a name is edited, the check waits until its cursor, or the
caret of the field, stops blinking, at the timeout of the caret of Windows.

The check posts the mouse messages with the pointer of the system out of the
window, which then tells meiga at once that the pointer left it: a pause of
the pointer on an item ends there, and the label that keeps the room of its
field after a click on the bar gets its width. For the pauses on Colour,
it puts the pointer of the system on the item, if Windows lets it, and the
window is in front there; and then it moves it out of the window again. At
the end, the pointer goes back to where it was.

It needs PowerShell 7 (pwsh) in the PATH, for the script in the terminal.
The tabs with the default profile run PowerShell 7 if meiga finds it, and
load the profile of PowerShell: the check waits until their shells stop
using the processor, but a profile that draws something seconds after the
prompt can make the check fail.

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

if (-not ('Meiga.Tools.GroupMenuCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name GroupMenuCheck -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct RECT { public int Left, Top, Right, Bottom; }

[StructLayout(LayoutKind.Sequential)]
public struct POINT { public int X, Y; }

[StructLayout(LayoutKind.Sequential)]
public struct MSG { public IntPtr hwnd; public uint message; public UIntPtr wParam; public IntPtr lParam; public uint time; public int x, y; }

public delegate bool EnumProc(IntPtr window, IntPtr parameter);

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
public static extern IntPtr WindowFromPoint(POINT point);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool ScreenToClient(IntPtr window, ref POINT point);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool ClientToScreen(IntPtr window, ref POINT point);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool PostMessageW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);

[DllImport("user32.dll", SetLastError = true)]
public static extern IntPtr SendMessageTimeoutW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam, uint flags, uint timeout, out UIntPtr result);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SystemParametersInfoW(uint action, uint parameter, out uint value, uint change);

[DllImport("user32.dll")]
public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsWindow(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool IsWindowVisible(IntPtr window);

[DllImport("user32.dll")]
public static extern IntPtr GetWindow(IntPtr window, uint command);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool EnumThreadWindows(uint thread, EnumProc callback, IntPtr parameter);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern int GetClassNameW(IntPtr window, System.Text.StringBuilder name, int count);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern uint GetDlgItemTextW(IntPtr dialog, int id, System.Text.StringBuilder text, int count);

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

static string ClassOf(IntPtr window)
{
    var name = new System.Text.StringBuilder(256);
    GetClassNameW(window, name, name.Capacity);
    return name.ToString();
}

// The visible dialog boxes of the thread `thread`, as a message box.
public static IntPtr[] DialogsOf(uint thread)
{
    var dialogs = new System.Collections.Generic.List<IntPtr>();
    EnumThreadWindows(thread, (window, parameter) =>
    {
        if (ClassOf(window) == "#32770" && IsWindowVisible(window)) dialogs.Add(window);
        return true;
    }, IntPtr.Zero);
    return dialogs.ToArray();
}

// The text of a message box: the one of its control 0xFFFF.
public static string MessageOf(IntPtr dialog)
{
    var text = new System.Text.StringBuilder(4096);
    GetDlgItemTextW(dialog, 0xFFFF, text, text.Capacity);
    return text.ToString();
}
'@
}
$api = [Meiga.Tools.GroupMenuCheck]

$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_COMMAND = 0x0111
$WM_MOUSEMOVE = 0x0200
$WM_LBUTTONDOWN = 0x0201
$WM_LBUTTONUP = 0x0202
$WM_RBUTTONDOWN = 0x0204
$WM_RBUTTONUP = 0x0205
$WM_MOUSEWHEEL = 0x020A
$MK_LBUTTON = 0x0001
$MK_RBUTTON = 0x0002
# The default button of a dialog box, and what it answers with it.
$DM_GETDEFID = 0x0400
$DC_HASDEFID = 0x534B
$SMTO_ABORTIFHUNG = 0x0002
$SPI_GETMENUSHOWDELAY = 0x006A
$MAPVK_VK_TO_VSC = 0
$GW_OWNER = 4
$IDOK = 1
$IDCANCEL = 2
$SWP_NOMOVE = 0x0002
$SWP_NOZORDER = 0x0004
$SWP_NOACTIVATE = 0x0010
$VK_RETURN = 0x0D
$VK_SHIFT = 0x10
$VK_CONTROL = 0x11
$VK_ESCAPE = 0x1B
$VK_END = 0x23
$VK_LEFT = 0x25
$VK_UP = 0x26
$VK_RIGHT = 0x27
$VK_DOWN = 0x28
$VK_G = 0x47
$VK_APPS = 0x5D
$VK_LSHIFT = 0xA0
$VK_LCONTROL = 0xA2
# The keys that Ctrl+Shift sets down: Ctrl and Shift, and the left ones.
$ctrlShiftKeys = $VK_CONTROL, $VK_LCONTROL, $VK_SHIFT, $VK_LSHIFT
$THREAD_PRIORITY_NORMAL = 0
$THREAD_PRIORITY_BELOW_NORMAL = -1
# The console of each tab: the one of the ConPTY of meiga, or the one of
# Windows if the ConPTY is not next to meiga.exe.
$consoles = 'OpenConsole.exe', 'conhost.exe'

# The menus of this check, as meiga makes them (see crates/meiga/src/tabs.rs):
# their entries, an item or a separator ('-'); how many cells the longest
# item has, and the longest chord of a shortcut, on the right of the items
# (since subphase 8.3, ADR 0054); and whether they leave room for squares of
# colour and for chevrons. The menu of a group: Rename group, Colour, which
# opens the submenu of the colours, New tab in group, Collapse group or
# Expand group, Ungroup and Close group; the longest, New tab in group.
$groupMenu = @{
    Entries = 'item', 'item', '-', 'item', 'item', '-', 'item', 'item'
    Columns = 16
    Shortcuts = 0
    Swatches = $false
    Arrows = $true
}
# The submenu of the colours: the eight colours of the groups, each one with
# its square; the longest, Purple, Orange and Yellow.
$colourMenu = @{
    Entries = @('item') * 8
    Columns = 6
    Shortcuts = 0
    Swatches = $true
    Arrows = $false
}
# The menu of a tab: Rename tab, Duplicate tab, Restart tab, a separator, Add
# tab to new group, Add tab to group, which opens the submenu of the other
# groups, Remove from group, another separator, Close tab, Close other tabs
# and Close tabs to the right; the longest, the last one; and the chords of
# Rename tab, Duplicate tab and Close tab, Ctrl+Shift+R, D and W.
$tabMenu = @{
    Entries = 'item', 'item', 'item', '-', 'item', 'item', 'item', '-', 'item', 'item', 'item'
    Columns = 23
    Shortcuts = 12
    Swatches = $false
    Arrows = $true
}
# The submenu of the other groups, with the group "web" alone.
$groupList = @{
    Entries = @('item')
    Columns = 3
    Shortcuts = 0
    Swatches = $true
    Arrows = $false
}

# The script of the first tab: when the check sets the event <Name>-go, it
# hides its cursor, so that it never blinks, gives the tab a title, says
# with the mark C of the shell integration that a command runs, tells its
# process in $Log, and sets <Name>-done. Then it waits until its tab closes.
$source = @'
param([Parameter(Mandatory)][string]$Name, [Parameter(Mandatory)][string]$Log)
$ErrorActionPreference = 'Stop'
$go = [Threading.EventWaitHandle]::OpenExisting("$Name-go")
$done = [Threading.EventWaitHandle]::OpenExisting("$Name-done")
$e = [char]27
if (-not $go.WaitOne(60000)) { exit 1 }
[Console]::Out.Write("$e[?25l$e]0;meiga-groupmenu$e\$e]133;C$e\$e[2J$e[H")
[IO.File]::AppendAllText($Log, "ready $PID`n")
$null = $done.Set()
$null = $go.WaitOne()
'@

$name = "meiga-check-groupmenu-$PID"
$temp = [IO.Path]::GetTempPath()
$log = Join-Path $temp "$name.csv"
$reports = Join-Path $temp "$name.txt"
$script = Join-Path $temp "$name.ps1"
Set-Content -LiteralPath $script -Value $source -Encoding utf8NoBOM
# meiga reads its configuration from %APPDATA%\meiga\config.toml: one of the
# check instead gives it its default values, whatever the user has there,
# except for the ring of the tabs where something works (ADR 0068), which
# would draw all the time in the first one, where a command runs.
# And it saves its session in %LOCALAPPDATA%\meiga\session.toml (ADR
# 0049), and restores it (ADR 0050): a folder of its own keeps the one of
# the user as it is, and does not restore it.
$appdata = Join-Path $temp "$name-appdata"
$null = New-Item -ItemType Directory -Force -Path (Join-Path $appdata 'meiga')
[IO.File]::WriteAllText((Join-Path $appdata 'meiga\config.toml'), "spinner = false`n", [Text.UTF8Encoding]::new($false))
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

# Waits until meiga stops drawing, also a cursor or a caret that blinks
# until the timeout of the caret of Windows, 5 s by default.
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

# Whether $Inner is inside $Outer.
function Test-Inside($Inner, $Outer) {
    $Inner.Left -ge $Outer.Left -and $Inner.Top -ge $Outer.Top -and
    $Inner.Right -le $Outer.Right -and $Inner.Bottom -le $Outer.Bottom
}

# Whether $A and $B have some pixel in common.
function Test-Overlap($A, $B) {
    $A.Left -lt $B.Right -and $B.Left -lt $A.Right -and $A.Top -lt $B.Bottom -and $B.Top -lt $A.Bottom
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
# $From lines of the log presented $Rect, and nothing else; otherwise throws
# $What.
function Assert-Only([int]$From, $Rect, [string]$What) {
    Wait-Quiet 400
    $frames = @(Get-Frames $From)
    $areas = @(Get-Areas $frames)
    if ($areas.Count -ne 1 -or (Show-Rect $areas[0]) -ne (Show-Rect $Rect)) {
        Show-Lines $frames
        throw "$What`: the window did not draw only $(Show-Rect $Rect)."
    }
}

# Waits until meiga stops drawing, and checks that the frames after the first
# $From lines of the log drew all of each rectangle of $Rects, and part of
# each one of $Parts, and nothing else: each area that they presented is
# inside the rectangles that it touches, as meiga merges the areas of a frame
# that are near each other (see crates/meiga-core/src/damage.rs), and never
# cuts one. Otherwise throws $What.
function Assert-Drawn([int]$From, $Rects, [string]$What, $Parts = @()) {
    Wait-Quiet 400
    $frames = @(Get-Frames $From)
    $areas = @(Get-Areas $frames)
    $missing = @($Rects | Where-Object {
            $rect = $_
            @($areas | Where-Object { Test-Inside $rect $_ }).Count -eq 0
        })
    $missing += @($Parts | Where-Object {
            $part = $_
            @($areas | Where-Object { Test-Overlap $part $_ }).Count -eq 0
        })
    $all = @($Rects) + @($Parts)
    $stray = @($areas | Where-Object {
            $area = $_
            $touched = @($all | Where-Object { Test-Overlap $_ $area })
            $touched.Count -eq 0 -or -not (Test-Inside $area (Get-Union $touched))
        })
    if ($missing.Count -gt 0 -or $stray.Count -gt 0) {
        Show-Lines $frames
        $part = if (@($Parts).Count -gt 0) { ", part of $((@($Parts) | ForEach-Object { Show-Rect $_ }) -join ', ')" } else { '' }
        throw "$What`: the window did not draw all of $(($Rects | ForEach-Object { Show-Rect $_ }) -join ', ')$part, and only that."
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

# Waits until a tab opens with a program that is not one of $Known, and
# returns its process.
function Wait-Program([int[]]$Known, [string]$What) {
    $new = { @(Get-Shells | Where-Object { [int]$_.ProcessId -notin $Known }) }
    Wait-For { @(& $new).Count -gt 0 } { "$What did not open a tab with a program." }
    $found = @(& $new)
    if ($found.Count -ne 1) {
        throw "$What opened $($found.Count) tabs with programs instead of one."
    }
    [int]$found[0].ProcessId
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

# A point of the client area, on the screen.
function Get-OnScreen($Point) {
    $screen = [Meiga.Tools.GroupMenuCheck+POINT]::new()
    $screen.X = $Point.X
    $screen.Y = $Point.Y
    if (-not $api::ClientToScreen($window, [ref]$screen)) {
        throw "Could not find a point of the window of $exe on the screen."
    }
    $screen
}

# If the pointer is over the window, moves it out, above the window: the
# moves that Windows makes at its place would reach the bar or a menu.
function Move-Pointer {
    $point = [Meiga.Tools.GroupMenuCheck+POINT]::new()
    if (-not $api::GetCursorPos([ref]$point)) { return }
    $inside = [Meiga.Tools.GroupMenuCheck+POINT]::new()
    $inside.X = $point.X
    $inside.Y = $point.Y
    $rect = [Meiga.Tools.GroupMenuCheck+RECT]::new()
    if (-not $api::ScreenToClient($window, [ref]$inside) -or -not $api::GetClientRect($window, [ref]$rect) -or
        $inside.X -lt 0 -or $inside.Y -lt 0 -or $inside.X -ge $rect.Right -or $inside.Y -ge $rect.Bottom) {
        return
    }
    if ($null -eq $script:pointer) { $script:pointer = $point }
    $title = Get-OnScreen ([pscustomobject]@{ X = [Math]::Floor($rect.Right / 2); Y = -8 })
    if (-not $api::SetCursorPos($title.X, $title.Y)) {
        throw "Could not move the pointer out of the window: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# Moves the pointer of the system onto $Point of the client area, and
# returns whether it is there, on the window, as in check-manytabs.ps1. With
# the client of the Remote Desktop minimized, Windows does not let a program
# read nor move it.
function Set-RealPointer($Point) {
    $now = [Meiga.Tools.GroupMenuCheck+POINT]::new()
    if (-not $api::GetCursorPos([ref]$now)) { return $false }
    if ($null -eq $script:pointer) { $script:pointer = $now }
    $screen = Get-OnScreen $Point
    if (-not $api::SetCursorPos($screen.X, $screen.Y)) { return $false }
    $at = [Meiga.Tools.GroupMenuCheck+POINT]::new()
    $api::GetCursorPos([ref]$at) -and $at.X -eq $screen.X -and $at.Y -eq $screen.Y -and
    $api::WindowFromPoint($screen) -eq $window
}

# The client area of the window.
function Get-Client {
    $client = [Meiga.Tools.GroupMenuCheck+RECT]::new()
    if (-not $api::GetClientRect($window, [ref]$client)) {
        throw "Could not read the size of the window of $exe."
    }
    $client
}

# Gives the window a client area of $Width x $Height pixels.
function Resize-Window([int]$Width, [int]$Height) {
    $client = Get-Client
    $outer = [Meiga.Tools.GroupMenuCheck+RECT]::new()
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
    $rect = [Meiga.Tools.GroupMenuCheck+RECT]::new()
    $corner = [Meiga.Tools.GroupMenuCheck+POINT]::new()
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

# How wide the slot of a label in the row is, as meiga makes it (see
# crates/meiga-core/src/ui/tabbar.rs): its chip, with its text, up to the
# widest, between its paddings, and its margins. The text of $Columns
# characters, or, without them, the widest, as while its name is edited.
function Get-LabelWidth([int]$Columns = -1) {
    $widest = Get-Scaled 120
    $text = if ($Columns -lt 0) { $widest } else { [Math]::Min($Columns * $cell, $widest) }
    [Math]::Max($text + 2 * (Get-Scaled 6), (Get-Scaled 20)) + 2 * (Get-Scaled 8)
}

# The label or the counter $Item of a row, as Read-Row gives it, from the
# band to the bottom of the bar: what the pointer on it draws.
function Get-Column($Item, $Sizes) {
    New-Rect $Item.Left $Sizes.Band $Item.Right $Sizes.Height
}

# The chip of the label $Item of a row, from the band to the bottom of the
# bar, without the margins of the chip: the menu of its group opens below
# it, from the keyboard (see crates/meiga/src/tabbar.rs).
function Get-LabelColumn($Item, $Sizes) {
    $margin = Get-Scaled 8
    New-Rect ($Item.Left + $margin) $Sizes.Band ($Item.Right - $margin) $Sizes.Height
}

# The tab $Item of a row, below the gap above the tabs: its menu opens below
# it, from the keyboard.
function Get-TabRect($Item, $Sizes) {
    New-Rect $Item.Left ($Sizes.Band + $Sizes.Gap) $Item.Right $Sizes.Height
}

# The sizes of the menus, as meiga computes them (see
# crates/meiga-core/src/ui/menu.rs), at the scale of the window: the border,
# and the space inside it above the first entry; the space between the
# border and the highlight of an item, and between the highlight and its
# text, on each side; the height of an item and of a separator; and the
# room of the squares of colour and of the chevrons, and the gap before the
# chords of the shortcuts.
function Get-MenuSizes {
    $border = Get-Scaled 1
    $gap = Get-Scaled 2
    [pscustomobject]@{
        Border = $border
        Lead = $border + (Get-Scaled 2)
        Side = Get-Scaled 4
        Gap = $gap
        Text = Get-Scaled 11
        Item = (Get-Scaled 28) + 2 * $gap
        Separator = (Get-Scaled 1) + 2 * (Get-Scaled 1)
        Swatches = (Get-Scaled 12) + (Get-Scaled 8)
        Arrows = Get-Scaled 16
        ShortcutGap = Get-Scaled 24
    }
}

# Where meiga opens a menu: with its top-left corner at a point.
function New-At($Point) {
    [pscustomobject]@{ Kind = 'At'; X = [int]$Point.X; Y = [int]$Point.Y }
}

# Below a part of the window, from its left side.
function New-Below($Part) {
    [pscustomobject]@{ Kind = 'Below'; Part = $Part }
}

# Beside the item at $Index of the menu $Menu, on its right, with its first
# item level with that one: a submenu.
function New-Beside($Menu, [int]$Index) {
    [pscustomobject]@{ Kind = 'Beside'; Item = $Menu.Entries[$Index].Room; Menu = $Menu }
}

# The menu $Kind, as meiga places it where $Anchor says, inside the client
# area, with the width of its text from the cells of the font: on the other
# side where it does not fit, and never out of the client area (see `place`
# in crates/meiga-core/src/ui/menu.rs). It has its entries too, each one
# with its room, its highlight, and a point in the middle of it, X and Y.
function Get-MenuRect($Kind, $Anchor) {
    $client = Get-Client
    $m = Get-MenuSizes
    $width = $Kind.Columns * $cell + 2 * ($m.Border + $m.Side + $m.Text)
    if ($Kind.Swatches) { $width += $m.Swatches }
    if ($Kind.Arrows) { $width += $m.Arrows }
    if ($Kind.Shortcuts) { $width += $Kind.Shortcuts * $cell + $m.ShortcutGap }
    $width = [int][Math]::Min($width, $client.Right)
    $height = 2 * $m.Lead
    foreach ($entry in $Kind.Entries) {
        $height += if ($entry -eq '-') { $m.Separator } else { $m.Item }
    }
    switch ($Anchor.Kind) {
        'At' {
            $x, $y = $Anchor.X, $Anchor.Y
            $otherX, $otherY = ($Anchor.X - $width), ($Anchor.Y - $height)
        }
        'Below' {
            $x, $y = $Anchor.Part.Left, $Anchor.Part.Bottom
            $otherX, $otherY = ($Anchor.Part.Right - $width), ($Anchor.Part.Top - $height)
        }
        'Beside' {
            $x, $y = $Anchor.Menu.Right, ($Anchor.Item.Top - $m.Lead)
            $otherX, $otherY = ($Anchor.Menu.Left - $width), ($Anchor.Item.Bottom + $m.Lead - $height)
        }
    }
    if ($x + $width -gt $client.Right) { $x = $otherX }
    if ($y + $height -gt $client.Bottom) { $y = $otherY }
    $x = [int][Math]::Max(0, [Math]::Min($x, $client.Right - $width))
    $y = [int][Math]::Max(0, [Math]::Min($y, $client.Bottom - $height))
    $top = $y + $m.Lead
    $entries = foreach ($entry in $Kind.Entries) {
        $room = if ($entry -eq '-') { $m.Separator } else { $m.Item }
        [pscustomobject]@{
            X = [int][Math]::Floor($x + $width / 2)
            Y = [int]($top + [Math]::Floor($room / 2))
            Room = New-Rect ($x + $m.Border) $top ($x + $width - $m.Border) ($top + $room)
            Highlight = New-Rect ($x + $m.Border + $m.Side) ($top + $m.Gap) ($x + $width - $m.Border - $m.Side) ($top + $room - $m.Gap)
        }
        $top += $room
    }
    [pscustomobject]@{
        Left = $x
        Top = $y
        Right = $x + $width
        Bottom = $y + $height
        Entries = @($entries)
    }
}

# What Windows waits, with the pointer on an item of a menu that opens a
# submenu, before it opens it: SPI_GETMENUSHOWDELAY, which meiga reads too,
# 400 ms if Windows does not say.
function Get-MenuDelay {
    $delay = [uint32]0
    if ($api::SystemParametersInfoW($SPI_GETMENUSHOWDELAY, 0, [ref]$delay, 0)) { [int]$delay } else { 400 }
}

# A mouse message at a point: the message, its wParam and its lParam.
function Get-Mouse([int]$Message, [int]$Keys, $Point) {
    $Message, $Keys, (([int]$Point.X -band 0xFFFF) -bor (([int]$Point.Y -band 0xFFFF) -shl 16))
}

# A turn of the wheel of $Delta, in 120ths of a step, at $Point of the
# client area, as check-groups.ps1 posts it: Windows gives where the pointer
# is on the screen.
function Get-Wheel([int]$Delta, $Point) {
    $screen = Get-OnScreen $Point
    $WM_MOUSEWHEEL, (([long]$Delta -band 0xFFFF) -shl 16), (([int]$screen.X -band 0xFFFF) -bor (([int]$screen.Y -band 0xFFFF) -shl 16))
}

# Posts mouse messages at once: see PostAll.
function Send-Mouse([long[]]$Messages) {
    $api::PostAll($window, $thread, $Messages, $null)
}

# A click of $Button at $Point: the pointer moves there, and the button goes
# down and up.
function Send-Click($Point, [string]$Button = 'Left') {
    $down, $up, $keys = if ($Button -eq 'Right') {
        $WM_RBUTTONDOWN, $WM_RBUTTONUP, $MK_RBUTTON
    }
    else {
        $WM_LBUTTONDOWN, $WM_LBUTTONUP, $MK_LBUTTON
    }
    Send-Mouse @(
        Get-Mouse $WM_MOUSEMOVE 0 $Point
        Get-Mouse $down $keys $Point
        Get-Mouse $up 0 $Point
    )
}

# Moves the pointer below the bar, which takes any highlight off the bar,
# and waits until meiga stops drawing.
function Clear-Highlight($Sizes) {
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 ([pscustomobject]@{ X = 10; Y = $Sizes.Height + 100 }))
    Wait-Quiet 400
}

# Shares the input of this thread with the one of the window, whose key
# state Send-Keys sets: SetKeyboardState sets the key state of the thread
# that calls it. This thread needs a message queue, which PeekMessageW
# creates.
function Join-Input {
    $message = [Meiga.Tools.GroupMenuCheck+MSG]::new()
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
# lParam.
function Get-Key([int]$Code, [bool]$Down) {
    $scan = $api::MapVirtualKeyExW($Code, $MAPVK_VK_TO_VSC, $api::GetKeyboardLayout($thread))
    [long]$bits = 1 -bor ($scan -shl 16)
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

# Posts key messages at once, with the keys of $Down down and no other one
# (see PostAll). The input has to be shared with the thread of the window:
# see Join-Input.
function Send-Keys([long[]]$Messages, [int[]]$Down = @()) {
    $state = [byte[]]::new(256)
    foreach ($key in $Down) { $state[$key] = 0x80 }
    $api::PostAll($window, $thread, $Messages, $state)
}

# Types $Code: it goes down and up, $Times times, one after another.
function Send-Press([int]$Code, [int]$Times = 1) {
    foreach ($time in 1..$Times) {
        Send-Keys @((Get-Key $Code $true) + (Get-Key $Code $false))
    }
}

# Types $Text, of lowercase letters, a key for each character.
function Send-Text([string]$Text) {
    foreach ($character in $Text.ToCharArray()) {
        Send-Press ([int][char]::ToUpperInvariant($character))
    }
}

# Ctrl+Shift and $Code: Ctrl and Shift go down for the program, if the keys
# go to it, and up after $Code. All of them go at once, with Ctrl and Shift
# down: if the key state of other messages could change before the window
# took $Code, it would take it without them.
function Send-CtrlShift([int]$Code) {
    Send-Keys @(
        Get-Key $VK_CONTROL $true
        Get-Key $VK_SHIFT $true
        Get-Key $Code $true
        Get-Key $Code $false
        Get-Key $VK_SHIFT $false
        Get-Key $VK_CONTROL $false
    ) $ctrlShiftKeys
}

# Waits for the message box of meiga that says $Text, owned by its window,
# which $What opened, and returns it.
function Wait-Dialog([string]$Text, [string]$What) {
    Wait-For { @($api::DialogsOf($thread)).Count -gt 0 } { "$What did not open a message box." }
    $dialogs = @($api::DialogsOf($thread))
    if ($dialogs.Count -ne 1) {
        throw "$What opened $($dialogs.Count) message boxes instead of one."
    }
    $dialog = $dialogs[0]
    $owner = $api::GetWindow($dialog, $GW_OWNER)
    if ($owner -ne $window) {
        throw "The owner of the message box is the window $owner, instead of the one of $exe, $window."
    }
    $said = $api::MessageOf($dialog)
    if ($said -cne $Text) {
        throw "$What opened a message box that says '$said', instead of '$Text'."
    }
    $dialog
}

# The button of the message box $Dialog that Enter chooses, its default one,
# or 0 if it has none.
function Get-DefaultButton([IntPtr]$Dialog) {
    $answer = [UIntPtr]::Zero
    $sent = $api::SendMessageTimeoutW($Dialog, $DM_GETDEFID, [UIntPtr]::Zero, [IntPtr]::Zero,
        $SMTO_ABORTIFHUNG, $TimeoutSeconds * 1000, [ref]$answer)
    if ($sent -eq [IntPtr]::Zero) {
        throw "The message box did not tell its default button: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    $value = $answer.ToUInt64()
    if ((($value -shr 16) -band 0xFFFF) -ne $DC_HASDEFID) { return 0 }
    [int]($value -band 0xFFFF)
}

# Chooses the button $Button of the message box $Dialog, and waits until it
# closes.
function Close-Dialog([IntPtr]$Dialog, [int]$Button) {
    if (-not $api::PostMessageW($Dialog, $WM_COMMAND, [UIntPtr]::new([uint32]$Button), [IntPtr]::Zero)) {
        throw "PostMessageW failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    Wait-For { -not $api::IsWindow($Dialog) } { "The message box did not close within $TimeoutSeconds s." }
}

# Walks the row of tabs with the pointer, from its start, as $Kinds says
# that it is, in order: 'tab', 'label' (with a name, or whose name is
# edited), 'square' (a label without a name) or 'counter'. For each one, it
# moves the pointer below the bar, and then onto the item, near its left
# side, which draws only the column of the item in the row: the frame log
# tells it, from the band to the bottom of the bar. The column of a tab has
# the separator on its right too, which belongs to the next one. Returns
# each item, with its kind, its left and its right; the last one is where
# the row ends.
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

# Checks that the label $Item, which $What made, is $Width pixels wide.
function Assert-Width($Item, [int]$Width, [string]$What) {
    $wide = $Item.Right - $Item.Left
    if ($wide -ne $Width) {
        throw "$What`: the label is $wide pixels wide instead of $Width."
    }
}

# The middle of an item of a row, where a click goes.
function Get-ItemPoint($Item, $Sizes) {
    [pscustomobject]@{ X = [int][Math]::Floor(($Item.Left + $Item.Right) / 2); Y = $Sizes.Middle }
}

# A point of a tab of a row, on its title, away from its close button.
function Get-TabPoint($Item, $Sizes) {
    [pscustomobject]@{ X = $Item.Left + $Sizes.Padding + 4; Y = $Sizes.Middle }
}

# The pointer on the item at $Index of $Menu, which opens the submenu
# $Submenu: with the pointer of the system there, if the check can put it
# there, the window draws only inside the menu until half of the pause of
# Windows, the highlight of the item, and then the submenu; the pointer goes
# out of the window then, and the submenu stays open. Otherwise, a click on
# the item opens the submenu at once. With -Highlighted, the keyboard has
# highlighted the item already: the window draws nothing until half of the
# pause, and then only the submenu; without the pointer of the system, the
# check does nothing then, as a click would not wait. Returns whether the
# check could check the pause.
function Open-Submenu($Menu, [int]$Index, $Submenu, [string]$What, [switch]$Highlighted) {
    $item = $Menu.Entries[$Index]
    $start = @(Get-Log).Count
    if (-not (Set-RealPointer $item)) {
        Move-Pointer
        Wait-Quiet 400
        if ($Highlighted) { return $false }
        $start = @(Get-Log).Count
        Send-Click $item
        Assert-Drawn $start @($item.Highlight, $Submenu) "A click on $What"
        return $false
    }
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 $item)
    if ($delay -ge 100) {
        Start-Sleep -Milliseconds ([Math]::Floor($delay / 2))
        $early = @(Get-Areas (Get-Frames $start) | Where-Object { $Highlighted -or -not (Test-Inside $_ $Menu) })
        if ($early.Count -gt 0) {
            Show-Lines (Get-Frames $start)
            $where = if ($Highlighted) { '' } else { ' outside the menu' }
            throw "The pointer on $What drew$where before half of the pause of Windows, $delay ms."
        }
    }
    $deadline = [DateTime]::UtcNow.AddMilliseconds($delay).AddSeconds($TimeoutSeconds)
    while (@(Get-Areas (Get-Frames $start) | Where-Object { Test-Inside $Submenu $_ }).Count -eq 0) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) while the pointer was on $What."
        }
        if ([DateTime]::UtcNow -gt $deadline) {
            Show-Lines (Get-Frames $start)
            throw "The pointer on $What did not open its submenu at $(Show-Rect $Submenu) after the pause of Windows, $delay ms."
        }
        Start-Sleep -Milliseconds 20
    }
    if ($Highlighted) {
        Assert-Only $start $Submenu "The pointer on $What"
    }
    else {
        Assert-Drawn $start @($item.Highlight, $Submenu) "The pointer on $What"
    }
    $start = @(Get-Log).Count
    Move-Pointer
    Assert-Nothing $start "The pointer of the system out of the window, with the submenu of $What open"
    $true
}

$info = [Diagnostics.ProcessStartInfo]::new($Path)
$info.UseShellExecute = $false
$info.Environment['APPDATA'] = $appdata
$info.Environment['LOCALAPPDATA'] = $localappdata
foreach ($argument in '--trace-frames', $log, '--group', 'build', 'blue', '2',
    'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', $script,
    '-Name', $name, '-Log', $reports) {
    $info.ArgumentList.Add($argument)
}
$process = $null
$pointer = $null
$attached = $false
$passed = $false
$programs = @()
$cell = 0
$delay = Get-MenuDelay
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
    Join-Input

    # 1. The first tab tells its process, and the two tabs of "build" start
    # their programs, which load their profiles. The first tab is shown. The
    # window gets a client area of 900 x 600 pixels at 100 %. The row has
    # the first tab, the label of "build" and its two tabs.
    $first = [int]((Invoke-Step 'start') -split ' ')[1]
    Wait-For { @(Get-Shells).Count -eq 3 } { "$exe has $(@(Get-Shells).Count) programs instead of the 3 of its tabs." }
    $programs = @(Get-Shells | ForEach-Object { [int]$_.ProcessId })
    foreach ($program in $programs) { Wait-Settled $program "The program $program of a tab" }
    Wait-Shown $first 'At the start'
    Resize-Window (Get-Scaled 900) (Get-Scaled 600)
    Move-Pointer
    Wait-Still
    $sizes = Get-Sizes
    $row = Read-Row 'tab', 'label', 'tab', 'tab'
    Assert-Row $row 'The row of tabs'
    Write-Host "OK: the row of tabs has the first tab, the label of the group 'build' and its two tabs ($(Show-Row $row))."

    # 2. Ctrl+Shift+G, with the first tab shown, which is in no group, opens
    # the menu of the nearest group, "build", below its label, and draws only
    # the menu. Its longest item, New tab in group, has 16 characters, and
    # Colour has a chevron: the width of the menu tells the width of the
    # cells, and so the one of the label of "build", of 5 characters. The
    # keyboard highlights its first item, Rename group: Down draws both
    # highlights. → on Colour opens its submenu beside it, with the first
    # colour highlighted, and draws only the submenu; ← closes it, and so
    # does Esc, which leaves the menu open. The pointer that rests on Colour,
    # which the keyboard highlights, opens the submenu after the pause, and
    # draws only it; Esc closes it again. Up highlights Rename group again,
    # where →, without other groups, does nothing; and Esc closes the menu.
    $start = @(Get-Log).Count
    Send-CtrlShift $VK_G
    Wait-Quiet 400
    $frames = @(Get-Frames $start)
    $areas = @(Get-Areas $frames)
    if ($areas.Count -ne 1) {
        Show-Lines $frames
        throw "Ctrl+Shift+G drew $($areas.Count) areas instead of the menu of the group."
    }
    $m = Get-MenuSizes
    $menuWidth = $areas[0].Right - $areas[0].Left
    $cell = ($menuWidth - 2 * ($m.Border + $m.Side + $m.Text) - $m.Arrows) / $groupMenu.Columns
    if ($cell -lt 1 -or $cell -ne [Math]::Floor($cell)) {
        throw "Ctrl+Shift+G drew a menu $menuWidth pixels wide, which is not as wide as 16 cells, the sides and the chevrons."
    }
    $cell = [int]$cell
    $menu = Get-MenuRect $groupMenu (New-Below (Get-LabelColumn $row[1] $sizes))
    if ((Show-Rect $areas[0]) -ne (Show-Rect $menu)) {
        throw "Ctrl+Shift+G drew $(Show-Rect $areas[0]), and the menu of 'build' has to be $(Show-Rect $menu): below its label, as high as six items and two separators."
    }
    Assert-Width $row[1] (Get-LabelWidth 5) "The label of 'build', with cells $cell pixels wide"
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Drawn $start @($menu.Entries[0].Highlight, $menu.Entries[1].Highlight) 'Down on the menu of a group'
    $colours = Get-MenuRect $colourMenu (New-Beside $menu 1)
    foreach ($key in @(
            @{ Code = $VK_RIGHT; What = 'Right on Colour' }
            @{ Code = $VK_LEFT; What = 'Left on the submenu of the colours' }
            @{ Code = $VK_RIGHT; What = 'Right on Colour again' }
            @{ Code = $VK_ESCAPE; What = 'Esc on the submenu of the colours' }
        )) {
        $start = @(Get-Log).Count
        Send-Press $key.Code
        Assert-Only $start $colours $key.What
    }
    $rested = Open-Submenu $menu 1 $colours 'Colour, which the keyboard highlights' -Highlighted
    if ($rested) {
        $start = @(Get-Log).Count
        Send-Press $VK_ESCAPE
        Assert-Only $start $colours 'Esc on the submenu that the pause opened'
    }
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Assert-Drawn $start @($menu.Entries[0].Highlight, $menu.Entries[1].Highlight) 'Up on the menu of a group'
    $start = @(Get-Log).Count
    Send-Press $VK_RIGHT
    Assert-Nothing $start 'Right on Rename group, without other groups'
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    Assert-Only $start $menu 'Esc on the menu of a group'
    $rest = if ($rested) {
        "the pointer that rests on Colour, which the keyboard highlights, opens its submenu after the pause of Windows, $delay ms, and draws only it;"
    }
    else {
        '(the check could not put the pointer of the system on the window, to rest it on Colour, which the keyboard highlights);'
    }
    Write-Host "OK: Ctrl+Shift+G, with the tab that is shown in no group, opens the menu of the nearest group below its label, and draws only the menu ($menuWidth x $($menu.Bottom - $menu.Top) pixels, with cells $cell pixels wide); Down draws only two highlights; Right on Colour opens its submenu beside it ($(Show-Rect $colours)), and draws only the submenu, and so do Left and Esc, which close only the submenu; $rest Right on an item without a submenu does nothing without other groups; and Esc closes the menu."

    # 3. A colour chosen from the keyboard: Down, → on Colour, Down three
    # times, from blue, the colour of "build", and Enter close both menus,
    # and the bar is drawn again. The tab that is shown does not change.
    Send-CtrlShift $VK_G
    Wait-Quiet 400
    Send-Press $VK_DOWN
    Send-Press $VK_RIGHT
    Send-Press $VK_DOWN 3
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Assert-Drawn $start @($sizes.Bar, $menu, $colours) 'Enter on a colour'
    Wait-Shown $first 'After Enter on a colour'
    Write-Host 'OK: Enter on a colour of the submenu closes both menus, and draws the bar again; the tab that is shown does not change.'

    # 4. Enter on Rename group, which the keyboard highlights first, closes
    # the menu and draws the bar again, with the field of the name in the
    # label, which has its widest room meanwhile. "web" replaces the name,
    # which is selected, and Enter gives it to the group: the label is as
    # wide as 3 characters then.
    Send-CtrlShift $VK_G
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Assert-Drawn $start @($sizes.Bar, $menu) 'Enter on Rename group'
    Wait-Still
    $editing = Read-Row 'tab', 'label', 'tab', 'tab'
    Assert-Width $editing[1] (Get-LabelWidth) 'While the name of a group is edited'
    Send-Text 'web'
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    $null = Assert-Inside $start $sizes.Bar 'web and Enter in the field of the name of a group'
    $row = Read-Row 'tab', 'label', 'tab', 'tab'
    Assert-Row $row 'The row after the group got its name'
    Assert-Width $row[1] (Get-LabelWidth 3) "After 'web' and Enter in the field of the name of a group"
    Write-Host "OK: Enter on Rename group, the first item that the keyboard highlights, closes the menu, and draws the bar again with the field of the name in the label, which is as wide as it gets meanwhile ($($editing[1].Right - $editing[1].Left) pixels); 'web' and Enter give the group its name, and the label is as wide as it ($($row[1].Right - $row[1].Left) pixels)."

    # 5. The Menu key opens the menu of the first tab, below it. Down, Down
    # skips Restart tab, disabled while its program runs, and Enter chooses
    # Add tab to new group: the tab goes in a new group, in its place, whose
    # name is edited at once, in its label at its widest. Esc leaves the
    # group without a name: its label is a square. Rename group, in the menu
    # of the new group, edits its name again, and a click on the title of
    # the first tab of "web", near its close button, ends the editing, with
    # no name, shows that tab, and closes nothing: the label keeps the room
    # of the field while the pointer is on the bar, so the click acts on what
    # was under the pointer, where the close button of that tab is once the
    # label is a square. The pointer leaves the bar at once, as the pointer of
    # the system is out of the window, and the label gets its width then. A
    # click on the first tab shows it again.
    $start = @(Get-Log).Count
    Send-Press $VK_APPS
    $menu = Get-MenuRect $tabMenu (New-Below (Get-TabRect $row[0] $sizes))
    Assert-Only $start $menu 'The Menu key'
    Send-Press $VK_DOWN 2
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Assert-Drawn $start @($sizes.Bar, $menu) 'Enter on Add tab to new group'
    Wait-Still
    $editing = Read-Row 'label', 'tab', 'label', 'tab', 'tab'
    Assert-Width $editing[0] (Get-LabelWidth) 'Add tab to new group'
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    $null = Assert-Inside $start $sizes.Bar 'Esc in the field of the name of a new group'
    $row = Read-Row 'square', 'tab', 'label', 'tab', 'tab'
    Assert-Row $row 'The row after Esc in the field of the name of a new group'
    Wait-Shown $first 'After Add tab to new group'
    $square = $row
    $unnamed = Get-MenuRect $groupMenu (New-Below (Get-LabelColumn $row[0] $sizes))
    $start = @(Get-Log).Count
    Send-CtrlShift $VK_G
    Assert-Only $start $unnamed 'Ctrl+Shift+G with the tab of a group without a name shown'
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Assert-Drawn $start @($sizes.Bar, $unnamed) 'Enter on Rename group, in the menu of a group without a name'
    Wait-Still
    $editing = Read-Row 'label', 'tab', 'label', 'tab', 'tab'
    Assert-Width $editing[0] (Get-LabelWidth) 'Rename group, in the menu of a group without a name'
    $close = Get-Scaled 24
    $point = [pscustomobject]@{ X = $editing[3].Right - $sizes.Gap - $close - (Get-Scaled 20); Y = $sizes.Middle }
    Send-Click $point
    Wait-For { $null -ne (Get-Shown) -and (Get-Shown) -ne $first } {
        "A click on the title of the first tab of a group, at $($point.X), which ended the editing of the name of another group, did not show that tab."
    }
    Wait-Still
    $ended = @($programs | Where-Object { -not (Get-Process -Id $_ -ErrorAction Ignore) })
    if ($ended.Count -gt 0) {
        throw "A click on the title of a tab, at $($point.X), which ended the editing of the name of a group, closed the tabs of $($ended -join ', ')."
    }
    $row = Read-Row 'square', 'tab', 'label', 'tab', 'tab'
    Assert-Row $row 'The row after a click on the bar ended the editing of the name of a group'
    if ((Show-Row $row) -ne (Show-Row $square)) {
        throw "After a click on the bar ended the editing of the name of a group, the row is $(Show-Row $row) instead of $(Show-Row $square)."
    }
    if ($point.X -lt $row[3].Right - $sizes.Gap - $close -or $point.X -ge $row[3].Right - $sizes.Gap) {
        throw "The click at $($point.X) is not on the close button of the tab from $($row[3].Left) to $($row[3].Right) once the label is a square: the check cannot tell whether the click acts on what was under the pointer."
    }
    Send-Click (Get-TabPoint $row[1] $sizes)
    Wait-Shown $first 'After a click on the first tab'
    Wait-Still
    Write-Host "OK: Add tab to new group, in the menu of a tab, puts the tab in a new group, whose name is edited at once in its label, as wide as it gets; Esc leaves it without a name, and its label is a square ($(Show-Row $row)); and a click on the title of a tab, at $($point.X), that ends the editing of the name of the group again, Rename group, shows that tab, and closes nothing, though the close button of the tab is there once the label is a square."

    # 6. With two groups, the menus of the groups are as a menu bar. Ctrl+Shift+G,
    # with the first tab shown, opens the menu of its group, without a name,
    # below its label. → on Rename group opens the menu of the next group,
    # "web", below its label; → there, the one of the first group, round;
    # and ← there, the one of the last group, round: each time, the menu that
    # was open and the one that opens are drawn. On the menu of "web", Down
    # and → open the submenu of the colours, and → in it, the menu of the
    # next group, the first one. Esc closes it.
    $unnamed = Get-MenuRect $groupMenu (New-Below (Get-LabelColumn $row[0] $sizes))
    $web = Get-MenuRect $groupMenu (New-Below (Get-LabelColumn $row[2] $sizes))
    $start = @(Get-Log).Count
    Send-CtrlShift $VK_G
    Assert-Only $start $unnamed 'Ctrl+Shift+G with the tab that is shown in a group'
    foreach ($step in @(
            @{ Code = $VK_RIGHT; From = $unnamed; To = $web; What = 'Right on the menu of the first group' }
            @{ Code = $VK_RIGHT; From = $web; To = $unnamed; What = 'Right on the menu of the last group' }
            @{ Code = $VK_LEFT; From = $unnamed; To = $web; What = 'Left on the menu of the first group' }
        )) {
        $start = @(Get-Log).Count
        Send-Press $step.Code
        Assert-Drawn $start @($step.From, $step.To) $step.What
    }
    Send-Press $VK_DOWN
    Wait-Quiet 400
    $colours = Get-MenuRect $colourMenu (New-Beside $web 1)
    $start = @(Get-Log).Count
    Send-Press $VK_RIGHT
    Assert-Only $start $colours 'Right on Colour of the last group'
    $start = @(Get-Log).Count
    Send-Press $VK_RIGHT
    Assert-Drawn $start @($web, $colours, $unnamed) 'Right on the submenu of the colours of the last group'
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    Assert-Only $start $unnamed 'Esc on the menu of the first group'
    Write-Host 'OK: with two groups, Ctrl+Shift+G opens the menu of the group of the tab that is shown; Right and Left open the menu of the next and of the previous group below its label, round from the last one to the first one and back, as a menu bar, and draw only both menus; Right on Colour opens its colours, and Right in them, the menu of the next group.'

    # 7. A window 500 pixels wide has no room for the tabs: the strip, between
    # the buttons that scroll it, starts with the label of the first group,
    # without a name, and then the tab that is shown. A step of the wheel
    # backward scrolls the label out of view, and draws the whole bar.
    # Ctrl+Shift+G brings it back into view, at the start of the strip, draws
    # the whole bar again, and opens the menu of the group below the label.
    # Esc closes it, and the window gets its width again.
    Resize-Window (Get-Scaled 500) (Get-Scaled 600)
    Move-Pointer
    Wait-Still
    $narrow = Get-Sizes
    $strip = $narrow.Lead + (Get-Scaled 24)
    $slot = [pscustomobject]@{ Kind = 'square'; Left = $strip; Right = $strip + $narrow.Square }
    $start = @(Get-Log).Count
    Send-Mouse (Get-Wheel (-120) ([pscustomobject]@{ X = $slot.Right + $narrow.Padding + 4; Y = $narrow.Middle }))
    Assert-Drawn $start @($narrow.Bar) 'A step of the wheel on the bar of a window too narrow for the tabs'
    $menu = Get-MenuRect $groupMenu (New-Below (Get-LabelColumn $slot $narrow))
    $start = @(Get-Log).Count
    Send-CtrlShift $VK_G
    Assert-Drawn $start @($narrow.Bar, $menu) 'Ctrl+Shift+G with the label of the group out of view'
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    Assert-Only $start $menu 'Esc on the menu of a group in a window too narrow for the tabs'
    Resize-Window (Get-Scaled 900) (Get-Scaled 600)
    Move-Pointer
    Wait-Still
    $row = Read-Row 'square', 'tab', 'label', 'tab', 'tab'
    Assert-Row $row 'The row after the window got its width again'
    $web = Get-MenuRect $groupMenu (New-Below (Get-LabelColumn $row[2] $sizes))
    Write-Host "OK: in a window too narrow for the tabs, Ctrl+Shift+G brings the label of the group of the tab that is shown, which the wheel took out of view, back to the start of the strip, draws the whole bar again, and opens the menu of the group below the label ($(Show-Rect $menu))."

    # 8. The right button on the label of "web" opens its menu at the pointer,
    # and draws the label, which loses its highlight. The pointer on Colour
    # opens its submenu after the pause of Windows, and not before. A click on
    # a colour closes both menus, and draws the bar again.
    $point = Get-ItemPoint $row[2] $sizes
    $menu = Get-MenuRect $groupMenu (New-At $point)
    $start = @(Get-Log).Count
    Send-Click $point 'Right'
    Assert-Drawn $start @((Get-Column $row[2] $sizes), $menu) 'The right button on the label of a group'
    $colours = Get-MenuRect $colourMenu (New-Beside $menu 1)
    $paused = Open-Submenu $menu 1 $colours 'Colour'
    $start = @(Get-Log).Count
    Send-Click $colours.Entries[7]
    Assert-Drawn $start @($sizes.Bar, $menu, $colours) 'A click on a colour'
    $how = if ($paused) {
        "the pointer on Colour opens its submenu after the pause of Windows, $delay ms, and draws only its highlight before half of it"
    }
    else {
        'a click on Colour opens its submenu at once (the check could not put the pointer of the system on the window, to check the pause of Windows)'
    }
    Write-Host "OK: the right button on the label of a group opens its menu at the pointer; $how; and a click on a colour closes both menus, and draws the bar again."

    # 9. A click on the first tab of "web" shows it. Ctrl+Shift+G opens the
    # menu of its group, where Down three times highlights Collapse group,
    # which Enter chooses: the group collapses, with the label, the tab that
    # is shown, and the counter of the other tab. The right button on the
    # counter opens the menu of the group at the pointer, and a click on its
    # fifth entry, after the separator, now Expand group, expands the group.
    Send-Click (Get-TabPoint $row[3] $sizes)
    Wait-For { $null -ne (Get-Shown) -and (Get-Shown) -ne $first } { 'A click on the first tab of a group did not show it.' }
    $a = Get-Shown
    Wait-Still
    Send-CtrlShift $VK_G
    Wait-Quiet 400
    Send-Press $VK_DOWN 3
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Assert-Drawn $start @($sizes.Bar, $web) 'Enter on Collapse group'
    Wait-Shown $a 'After Collapse group'
    $collapsed = Read-Row 'square', 'tab', 'label', 'tab', 'counter'
    Assert-Row $collapsed 'The row after Collapse group'
    $point = Get-ItemPoint $collapsed[4] $sizes
    $menu = Get-MenuRect $groupMenu (New-At $point)
    $start = @(Get-Log).Count
    Send-Click $point 'Right'
    Assert-Drawn $start @((Get-Column $collapsed[4] $sizes), $menu) 'The right button on the counter of a group'
    $start = @(Get-Log).Count
    Send-Click $menu.Entries[4]
    Assert-Drawn $start @($sizes.Bar, $menu) 'A click on Expand group'
    $row = Read-Row 'square', 'tab', 'label', 'tab', 'tab'
    Assert-Row $row 'The row after Expand group'
    Wait-Shown $a 'After Expand group'
    Write-Host "OK: Collapse group, in the menu of the group of the tab that is shown, collapses it ($(Show-Row $collapsed)); the right button on its counter opens the menu of the group at the pointer, where Expand group expands it."

    # 10. Collapse group collapses "web" again, from the keyboard. Then, in
    # the menu of the group, Down twice highlights New tab in group, and
    # Enter opens a tab with the default profile at the end of the group,
    # which expands, and shows it.
    Send-CtrlShift $VK_G
    Wait-Quiet 400
    Send-Press $VK_DOWN 3
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Assert-Drawn $start @($sizes.Bar, $web) 'Enter on Collapse group, again'
    $collapsed = Read-Row 'square', 'tab', 'label', 'tab', 'counter'
    Assert-Row $collapsed 'The row after Collapse group, again'
    Send-CtrlShift $VK_G
    Wait-Quiet 400
    Send-Press $VK_DOWN 2
    Wait-Quiet 400
    $known = $programs
    Send-Press $VK_RETURN
    $n = Wait-Program $known 'Enter on New tab in group'
    $programs += $n
    Wait-Settled $n "The program $n of the new tab"
    Wait-Shown $n 'After New tab in group'
    Wait-Still
    $row = Read-Row 'square', 'tab', 'label', 'tab', 'tab', 'tab'
    Assert-Row $row 'The row after New tab in group'
    Write-Host "OK: New tab in group, with the group collapsed ($(Show-Row $collapsed)), opens a tab with the default profile at the end of the group, which expands, and shows it ($(Show-Row $row))."

    # 11. The right button on the first tab of "web", which is hidden, opens
    # its menu, and a click on Remove from group takes it out of the group:
    # before it, as it was in its first half. The tab that is shown does not
    # change.
    $point = Get-TabPoint $row[3] $sizes
    $menu = Get-MenuRect $tabMenu (New-At $point)
    Send-Click $point 'Right'
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Click $menu.Entries[6]
    Assert-Drawn $start @($sizes.Bar, $menu) 'A click on Remove from group'
    $row = Read-Row 'square', 'tab', 'tab', 'label', 'tab', 'tab'
    Assert-Row $row 'The row after Remove from group'
    Wait-Shown $n 'After Remove from group'
    Write-Host "OK: Remove from group, in the menu of the first tab of a group of three, takes it out of the group, before it ($(Show-Row $row))."

    # 12. Ctrl+Shift+G opens the menu of "web", the group of the tab that is
    # shown, and ← the one of the previous group, without a name, where Down
    # four times highlights Ungroup, which Enter chooses: the tab of the
    # group stays where it is, out of it, and the label goes.
    $unnamed = Get-MenuRect $groupMenu (New-Below (Get-LabelColumn $row[0] $sizes))
    $web = Get-MenuRect $groupMenu (New-Below (Get-LabelColumn $row[3] $sizes))
    $start = @(Get-Log).Count
    Send-CtrlShift $VK_G
    Assert-Only $start $web 'Ctrl+Shift+G with the new tab of the group shown'
    $start = @(Get-Log).Count
    Send-Press $VK_LEFT
    Assert-Drawn $start @($web, $unnamed) 'Left on the menu of the last group'
    Send-Press $VK_DOWN 4
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Assert-Drawn $start @($sizes.Bar, $unnamed) 'Enter on Ungroup'
    $row = Read-Row 'tab', 'tab', 'label', 'tab', 'tab'
    Assert-Row $row 'The row after Ungroup'
    Write-Host "OK: Left opens the menu of the previous group, and Ungroup there takes its tab out of it, where it is ($(Show-Row $row))."

    # 13. The right button on the first tab opens its menu, and a click on
    # Add tab to group opens at once the submenu of the other groups, "web"
    # alone, beside it; a click on "web" puts the tab at the start of the
    # group, which is on its right. Then a click on the tab of the first
    # place shows it; the Menu key opens its menu below it, where Down three
    # times highlights Add tab to group, skipping Restart tab, and → opens
    # the submenu, with "web" highlighted, which Enter chooses: all the tabs
    # are in the group then.
    $point = Get-TabPoint $row[0] $sizes
    $menu = Get-MenuRect $tabMenu (New-At $point)
    Send-Click $point 'Right'
    Wait-Quiet 400
    $groups = Get-MenuRect $groupList (New-Beside $menu 5)
    $start = @(Get-Log).Count
    Send-Click $menu.Entries[5]
    Assert-Drawn $start @($menu.Entries[5].Highlight, $groups) 'A click on Add tab to group'
    $start = @(Get-Log).Count
    Send-Click $groups.Entries[0]
    Assert-Drawn $start @($sizes.Bar, $menu, $groups) 'A click on a group in Add tab to group'
    $row = Read-Row 'tab', 'label', 'tab', 'tab', 'tab'
    Assert-Row $row 'The row after Add tab to group'
    Wait-Shown $n 'After Add tab to group'
    Send-Click (Get-TabPoint $row[0] $sizes)
    Wait-Shown $a 'After a click on the tab of the first place'
    Wait-Still
    $menu = Get-MenuRect $tabMenu (New-Below (Get-TabRect $row[0] $sizes))
    $start = @(Get-Log).Count
    Send-Press $VK_APPS
    Assert-Only $start $menu 'The Menu key on the tab of the first place'
    Send-Press $VK_DOWN 3
    Wait-Quiet 400
    $groups = Get-MenuRect $groupList (New-Beside $menu 5)
    $start = @(Get-Log).Count
    Send-Press $VK_RIGHT
    Assert-Only $start $groups 'Right on Add tab to group'
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Assert-Drawn $start @($sizes.Bar, $menu, $groups) 'Enter on a group in Add tab to group'
    $row = Read-Row 'label', 'tab', 'tab', 'tab', 'tab'
    Assert-Row $row 'The row with all the tabs in the group'
    Wait-Shown $a 'After Enter on a group in Add tab to group'
    Write-Host "OK: Add tab to group, in the menu of a tab, opens the submenu of the other groups beside it, with a click at once, and with Right; a group chosen there, with a click or with Enter, gets the tab at its start, as it was on its left ($(Show-Row $row))."

    # 14. A click on the last tab, the one that New tab in group opened,
    # shows it. The Menu key opens its menu below it, where Down twice
    # highlights Add tab to new group, which Enter chooses: the tab leaves
    # "web" for a new group, after it, whose name is edited at once; Esc
    # leaves it without a name. Ctrl+Shift+G opens the menu of the new
    # group, where End highlights Close group, which Enter chooses: a message
    # box asks first, with Cancel chosen, without a name, nor a command that
    # runs. Cancel closes nothing, and draws what the menu covered. From the
    # menu again, OK closes the tab and its program, opens no other tab, as
    # the group does not have all the tabs, and shows the tab on its left.
    $b = @($programs | Where-Object { $_ -notin $first, $a, $n })
    if ($b.Count -ne 1) {
        throw "The check does not know the program of the second tab of 'build': $($b.Count) programs are not the ones of the other tabs."
    }
    $b = $b[0]
    Send-Click (Get-TabPoint $row[4] $sizes)
    Wait-Shown $n 'After a click on the last tab'
    Wait-Still
    $menu = Get-MenuRect $tabMenu (New-Below (Get-TabRect $row[4] $sizes))
    $start = @(Get-Log).Count
    Send-Press $VK_APPS
    Assert-Only $start $menu 'The Menu key on the last tab'
    Send-Press $VK_DOWN 2
    Wait-Quiet 400
    # The cursor of the terminal of this tab, unlike the one of the first
    # tab, which its script hides, changes too while the keys go to the
    # field: step 5 checks what is drawn then.
    Send-Press $VK_RETURN
    Wait-Still
    Send-Press $VK_ESCAPE
    Wait-Still
    $row = Read-Row 'label', 'tab', 'tab', 'tab', 'square', 'tab'
    Assert-Row $row 'The row after Add tab to new group, on the last tab of a group'
    $alone = Get-MenuRect $groupMenu (New-Below (Get-LabelColumn $row[4] $sizes))
    $question = 'Close the group and its tab?'
    foreach ($answer in $IDCANCEL, $IDOK) {
        $start = @(Get-Log).Count
        Send-CtrlShift $VK_G
        Assert-Only $start $alone 'Ctrl+Shift+G with the tab of a group of one shown'
        Send-Press $VK_END
        Wait-Quiet 400
        Send-Press $VK_RETURN
        $dialog = Wait-Dialog $question 'Enter on Close group, in the menu of a group of one tab'
        $default = Get-DefaultButton $dialog
        if ($default -ne $IDCANCEL) {
            throw "The message box before closing a group of one tab has the button $default chosen, instead of Cancel ($IDCANCEL)."
        }
        if ($answer -eq $IDCANCEL) {
            # The box only paints the window again as it was: a frame draws
            # what the menu covered, which the menu asked for as it closed.
            # Nothing closes, and the tab that is shown stays so.
            $start = @(Get-Log).Count
            Close-Dialog $dialog $IDCANCEL
            Assert-Drawn $start @($alone) 'Cancel in the message box before closing a group of one tab'
            if (-not (Get-Process -Id $n -ErrorAction Ignore)) {
                throw "Cancel in the message box before closing a group of one tab closed its tab, and its program $n."
            }
            Wait-Shown $n 'After Cancel in the message box before closing a group of one tab'
        }
    }
    $known = $programs
    Close-Dialog $dialog $IDOK
    Wait-Ended $n "The program $n of the tab of the group that closed"
    $programs = @($programs | Where-Object { $_ -ne $n })
    Wait-Shown $b 'After the group of one tab closed'
    Wait-Still
    $opened = @(Get-Shells | Where-Object { [int]$_.ProcessId -notin $known })
    if ($opened.Count -gt 0) {
        throw "OK in the message box before closing a group without all the tabs opened a tab, with the program $($opened[0].ProcessId)."
    }
    $row = Read-Row 'label', 'tab', 'tab', 'tab'
    Assert-Row $row 'The row after the group of one tab closed'
    Write-Host "OK: Add tab to new group, on the last tab of a group, puts it in a new group after it; Close group, in the menu of that group, asks first, with Cancel chosen: '$question'; Cancel closes nothing, and draws what the menu covered; OK closes its tab and its program, opens no other tab, and shows the tab on its left ($(Show-Row $row))."

    # 15. Ctrl+Shift+G opens the menu of "web", where End highlights Close
    # group, which Enter chooses: a message box of meiga asks first, with
    # Cancel chosen, and says that a command runs in one of its tabs, the one
    # of the script, which said so. While it asks, the program of the first
    # tab of the group, which is hidden, ends: the window cannot take it
    # then. Cancel closes nothing, and draws what the menu covered and the
    # tab of that program, which tells that it ended. OK, then, with all the
    # tabs in the group, opens first a tab with the default profile, outside
    # the group, and shows it; and then the tabs of the group close, and
    # their programs end. Without groups, Ctrl+Shift+G does nothing.
    $web = Get-MenuRect $groupMenu (New-Below (Get-LabelColumn $row[0] $sizes))
    $question = 'Close the group "web" and its 3 tabs? A command is running in one of them.'
    foreach ($answer in $IDCANCEL, $IDOK) {
        Send-CtrlShift $VK_G
        Wait-Quiet 400
        Send-Press $VK_END
        Wait-Quiet 400
        Send-Press $VK_RETURN
        $dialog = Wait-Dialog $question 'Enter on Close group'
        $default = Get-DefaultButton $dialog
        if ($default -ne $IDCANCEL) {
            throw "The message box before closing a group has the button $default chosen, instead of Cancel ($IDCANCEL)."
        }
        if ($answer -eq $IDCANCEL) {
            Stop-Process -Id $a -Force
            Wait-Ended $a "The program $a of the first tab of the group, which the check stops,"
            $programs = @($programs | Where-Object { $_ -ne $a })
            # Its session tells the window at once, which loses it while the
            # box is open.
            Start-Sleep -Milliseconds 500
            $start = @(Get-Log).Count
            Close-Dialog $dialog $IDCANCEL
            Assert-Drawn $start @($web) 'Cancel in the message box before closing a group, after the program of its first tab ended' @(Get-TabRect $row[1] $sizes)
            $ended = @($programs | Where-Object { -not (Get-Process -Id $_ -ErrorAction Ignore) })
            if ($ended.Count -gt 0) {
                throw "Cancel in the message box before closing a group closed the tabs of $($ended -join ', ')."
            }
            $same = Read-Row 'label', 'tab', 'tab', 'tab'
            Assert-Row $same 'The row after Cancel in the message box before closing a group'
            Wait-Shown $b 'After Cancel in the message box before closing a group'
        }
    }
    $known = $programs
    Close-Dialog $dialog $IDOK
    $d = Wait-Program $known 'OK in the message box before closing a group with all the tabs'
    foreach ($program in $known) { Wait-Ended $program "The program $program of a tab of the group that closed" }
    $programs = @($d)
    Wait-Settled $d "The program $d of the new tab"
    Wait-Shown $d 'After the group with all the tabs closed'
    Wait-Still
    $row = Read-Row 'tab'
    Assert-Row $row 'The row after the group with all the tabs closed'
    $start = @(Get-Log).Count
    Send-CtrlShift $VK_G
    Assert-Nothing $start 'Ctrl+Shift+G without groups'
    Write-Host "OK: Close group asks first, with Cancel chosen: '$question'; while it asks, the program of a hidden tab of the group ends, and Cancel closes nothing, and draws what the menu covered and that tab, which tells it; OK, with all the tabs in the group, opens a tab with the default profile, shows it, and closes the tabs of the group and their programs; without groups, Ctrl+Shift+G does nothing."

    # 16. Nothing changes: nothing is drawn.
    Wait-Still
    $start = @(Get-Log).Count
    Start-Sleep -Seconds 1
    $lines = @(Get-Log | Select-Object -Skip $start)
    if ($lines.Count -gt 0) {
        Show-Lines $lines
        throw 'The window drew while nothing changed.'
    }
    Write-Host 'OK: while nothing changes, nothing is drawn (1 s).'

    # 17. The window closes, with the program of its tab.
    $null = $process.CloseMainWindow()
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after its window was asked to close."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0."
    }
    foreach ($program in $programs) { Wait-Ended $program "The program $program of a tab" }
    Write-Host 'OK: the window closes, the program of its tab ends, and meiga.exe ends with exit code 0.'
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
