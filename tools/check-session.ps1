<#
.SYNOPSIS
Checks that meiga.exe saves its session in %LOCALAPPDATA%\meiga\session.toml
(ADR 0049): what the file keeps, when meiga writes it, and what stays in it
when the window closes, when its last tab closes it, and when the session of
Windows ends.

.DESCRIPTION
Starts meiga.exe three times, with folders of its own for its configuration
and for its local data, where session.toml is not there at first. The
configuration makes its default profile, "Proba ñ", run cmd, and turns off
the shell integration of meiga: the tabs of that profile never tell a
folder. The first tab runs a PowerShell script that writes in its terminal
what the check tells it, as the folder of its shell (OSC 9;9) or the marks
of a command (OSC 133), or ends with the exit code that the check says.

The check types keys in the window as check-groupmenu.ps1 does, and then
waits until meiga stops drawing, as its frame log tells (--trace-frames);
it moves, maximizes, minimizes and restores the window; and it reads
session.toml sharing it also to be replaced, as meiga needs. Each time, it
compares the whole file, byte by byte, with the text that meiga has to
write, as crates/meiga-core/src/saved.rs makes it, with the window where
GetWindowPlacement says that it is, and the dots per inch of its monitor,
as GetDpiForWindow says them.

First, with a blue group named "build", with two tabs, and a red group
without a name, with one tab, from its command line (--group), it checks
that:

- meiga makes its folder and writes the session 2 s after it starts, not
  before: the window, the active tab, the groups, and the tabs, the first
  one with its command line, and the others with their profile and their
  group;
- the name of the first tab, with a quote and an accent, typed after
  Ctrl+Shift+R, goes in the file between single quotes; the folder that its
  program gives, with a single quote, between double quotes, with its
  escapes; Collapse group, in the menu that Ctrl+Shift+G opens, collapses
  "build"; and Ctrl+2, which shows the tab of the red group, makes that tab
  the active one, and, as the first event since the last save, which arms
  the clock of the next one, draws its frame at once, and not when the
  frame timer is due;
- the maximized window keeps its rectangle in the file; minimized, it is
  still maximized there, and the folder that the program of the first tab,
  hidden, gives meanwhile goes in it; restored, it is not maximized any
  more;
- while the window moves a pixel every 400 ms, meiga writes the session 2 s
  after the first move, before the window stops, and then at most once
  every 2 s; and, once it stops, where it is;
- events that change nothing that the file keeps write nothing;
- while the check keeps session.toml open without sharing it to be
  replaced, meiga tries to write it and cannot: nothing shows, the old file
  stays, and the file of its own next to it goes; the next change writes
  the session;
- the window that closes right after it moves leaves in the file, at once,
  where it is, and all the tabs; and meiga.exe ends with exit code 0.

Then, without the file of the first meiga, whose window meiga would restore
(ADR 0050), with only the tab of the script, it checks that the program of
the tab, which ends with exit code 0, closes the tab and the window: the
file keeps only the window, as Windows Terminal and Chrome do; and meiga.exe
ends with exit code 0. A file that is not a session goes to a copy since
subphase 7.3 (ADR 0051): check-recovery.ps1 checks it.

Last, without the file, whose window meiga would restore, with a green group
with a tab, it checks that:

- while a message box asks whether to close the first tab, whose program
  says that it runs a command, the window answers WM_QUERYENDSESSION with 1,
  so that Windows can end the session, and meiga goes on saving;
- WM_QUERYENDSESSION saves the session as it is, at once, and then meiga
  saves nothing: a move of the window is not written; WM_ENDSESSION with
  the end cancelled saves again; with the window minimized and the first
  tab hidden, WM_QUERYENDSESSION saves the folder that its program gives,
  which no frame takes, before the 2 s; and, with the end going on, the
  window answers WM_ENDSESSION only once the thread that writes the session,
  "meiga session", has ended, which the check holds back for a second
  (SuspendThread); and nothing more is written, not even when the window
  closes; and meiga.exe ends with exit code 0.

meiga never leaves its file session.toml.<process>.tmp next to the session.

If the pointer of the system is over the window of a meiga, the check moves
it out, above the window, and puts it back where it first was at the end:
the moves that Windows makes at its place would take the highlight of the
menu.

It needs PowerShell 7 (pwsh) in the PATH, for the script in the terminal,
and nobody using the mouse or the keyboard on the window meanwhile: an event
before a step would make meiga save before its 2 s.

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

if (-not ('Meiga.Tools.SessionCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name SessionCheck -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct RECT { public int Left, Top, Right, Bottom; }

[StructLayout(LayoutKind.Sequential)]
public struct POINT { public int X, Y; }

[StructLayout(LayoutKind.Sequential)]
public struct MSG { public IntPtr hwnd; public uint message; public UIntPtr wParam; public IntPtr lParam; public uint time; public int x, y; }

[StructLayout(LayoutKind.Sequential)]
public struct WINDOWPLACEMENT { public uint length, flags, showCmd; public POINT ptMinPosition, ptMaxPosition; public RECT rcNormalPosition; }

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
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetWindowRect(IntPtr window, out RECT rect);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetWindowPlacement(IntPtr window, ref WINDOWPLACEMENT placement);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool ShowWindow(IntPtr window, int command);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsZoomed(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsIconic(IntPtr window);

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

[DllImport("user32.dll", SetLastError = true)]
public static extern IntPtr SendMessageTimeoutW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam, uint flags, uint timeout, out UIntPtr result);

[DllImport("user32.dll")]
public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

[DllImport("user32.dll")]
public static extern uint GetDpiForWindow(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsWindow(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool IsWindowVisible(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool EnumThreadWindows(uint thread, EnumProc callback, IntPtr parameter);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern int GetClassNameW(IntPtr window, System.Text.StringBuilder name, int count);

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

[DllImport("kernel32.dll")]
static extern int GetThreadDescription(IntPtr thread, out IntPtr description);

[DllImport("kernel32.dll")]
static extern IntPtr LocalFree(IntPtr memory);

// The identifier of the thread of the process `process` whose name is
// `name`, and that has not ended, or 0, also once the process has ended.
static uint ThreadNamed(int process, string name)
{
    System.Diagnostics.Process target;
    try { target = System.Diagnostics.Process.GetProcessById(process); }
    catch (ArgumentException) { return 0; }
    using (target)
    {
        System.Diagnostics.ProcessThreadCollection threads;
        try { threads = target.Threads; }
        catch (InvalidOperationException) { return 0; }
        foreach (System.Diagnostics.ProcessThread thread in threads)
        {
            // An ended thread stays in the list while a handle keeps it.
            if (thread.ThreadState == System.Diagnostics.ThreadState.Terminated) continue;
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
                if (description == name) return (uint)thread.Id;
            }
            finally { CloseHandle(handle); }
        }
    }
    return 0;
}

// Whether the process `process` has a thread whose name is `name`, and that
// has not ended; false once the process has ended.
public static bool HasThread(int process, string name)
{
    return ThreadNamed(process, name) != 0;
}

// Suspends the thread of the process `process` whose name is `name`, and
// returns a handle to it, for ResumeAndClose.
public static IntPtr SuspendNamed(int process, string name)
{
    uint thread = ThreadNamed(process, name);
    if (thread == 0) throw new InvalidOperationException("The process has no thread named " + name + ".");
    // THREAD_SUSPEND_RESUME
    IntPtr handle = OpenThread(0x0002, false, thread);
    if (handle == IntPtr.Zero) throw new System.ComponentModel.Win32Exception();
    if (SuspendThread(handle) == uint.MaxValue)
    {
        var error = new System.ComponentModel.Win32Exception();
        CloseHandle(handle);
        throw error;
    }
    return handle;
}

// Resumes the thread that SuspendNamed suspended, and closes its handle.
public static void ResumeAndClose(IntPtr handle)
{
    ResumeThread(handle);
    CloseHandle(handle);
}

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
'@
}
$api = [Meiga.Tools.SessionCheck]

$WM_QUERYENDSESSION = 0x0011
$WM_ENDSESSION = 0x0016
$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_CHAR = 0x0102
$WM_COMMAND = 0x0111
$WM_MOUSEMOVE = 0x0200
$SMTO_ABORTIFHUNG = 0x0002
$MAPVK_VK_TO_VSC = 0
$IDCANCEL = 2
$SWP_NOSIZE = 0x0001
$SWP_NOZORDER = 0x0004
$SWP_NOACTIVATE = 0x0010
$SW_SHOWMINIMIZED = 2
$SW_MAXIMIZE = 3
$SW_SHOWMAXIMIZED = 3
$SW_MINIMIZE = 6
$SW_RESTORE = 9
$WPF_RESTORETOMAXIMIZED = 0x0002
$VK_RETURN = 0x0D
$VK_SHIFT = 0x10
$VK_CONTROL = 0x11
$VK_DOWN = 0x28
$VK_2 = 0x32
$VK_G = 0x47
$VK_R = 0x52
$VK_W = 0x57
$VK_LSHIFT = 0xA0
$VK_LCONTROL = 0xA2
# The keys that Ctrl sets down, and Ctrl+Shift: Ctrl and Shift, and the left
# ones.
$ctrlKeys = $VK_CONTROL, $VK_LCONTROL
$ctrlShiftKeys = $VK_CONTROL, $VK_LCONTROL, $VK_SHIFT, $VK_LSHIFT
# The 2 s that meiga waits after a change before it saves it, and 1 s more:
# then a change that meiga had to write is written.
$quietSeconds = 3
# The file times come from a clock that may lag a tick, some 16 ms, behind
# the one of the check: a write 2 s after a change can look some
# milliseconds earlier.
$twoSeconds = 1.98
$esc = [char]27

# The script of the first tab: once it starts, it hides its cursor, so that
# it never blinks, and sets the event <Name>-done. Each time that the check
# sets <Name>-go, it does what the file $Orders says: it writes its text in
# the terminal, or, if it says "exit <code>", it ends with that exit code;
# and it sets <Name>-done.
$source = @'
param([Parameter(Mandatory)][string]$Name, [Parameter(Mandatory)][string]$Orders)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$go = [Threading.EventWaitHandle]::OpenExisting("$Name-go")
$done = [Threading.EventWaitHandle]::OpenExisting("$Name-done")
[Console]::Out.Write("$([char]27)[?25l")
$null = $done.Set()
while ($go.WaitOne(600000)) {
    $order = [IO.File]::ReadAllText($Orders)
    if ($order -match '^exit (\d+)$') {
        $null = $done.Set()
        exit ([int]$Matches[1])
    }
    [Console]::Out.Write($order)
    $null = $done.Set()
}
exit 1
'@

$name = "meiga-check-session-$PID"
$temp = [IO.Path]::GetTempPath()
$log = Join-Path $temp "$name.csv"
$script = Join-Path $temp "$name.ps1"
$orders = Join-Path $temp "$name.txt"
Set-Content -LiteralPath $script -Value $source -Encoding utf8NoBOM
# meiga reads its configuration from %APPDATA%\meiga\config.toml, and saves
# its session in %LOCALAPPDATA%\meiga\session.toml (ADR 0049), and restores
# it (ADR 0050): folders of its own keep the ones of the user as they are,
# and meiga does not restore the session of the user. The folder of meiga in
# the local data is not there: meiga makes it when it first saves.
$appdata = Join-Path $temp "$name-appdata"
$localappdata = Join-Path $temp "$name-local"
$meiga = Join-Path $localappdata 'meiga'
$session = Join-Path $meiga 'session.toml'
# The folders that the program of the first tab gives as its own: one with a
# single quote and a letter outside ASCII, which the file writes between
# double quotes, with its escapes, and another one, between single quotes.
$folders = (Join-Path $temp "$name o 'cartafol' $([char]0x00F1)"), (Join-Path $temp "$name-dous")
foreach ($folder in @((Join-Path $appdata 'meiga'), $localappdata) + $folders) {
    $null = New-Item -ItemType Directory -Force -Path $folder
}
$utf8 = [Text.UTF8Encoding]::new($false)
# Throws on bytes that are not UTF-8.
$strictUtf8 = [Text.UTF8Encoding]::new($false, $true)
# The default profile runs cmd, without the shell integration of meiga: cmd
# gets no PROMPT of meiga, and meiga gets one without the folder, so that
# the tabs of the profile never tell their folder.
$profileName = "Proba $([char]0x00F1)"
$config = @"
default_profile = "$profileName"
shell_integration = false

[[profiles]]
name = "$profileName"
command = "cmd.exe /d"
"@
[IO.File]::WriteAllText((Join-Path $appdata 'meiga\config.toml'), $config, $utf8)
Remove-Item -LiteralPath $log, $orders -ErrorAction SilentlyContinue
$go = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-go")
$done = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-done")
# The program of the first tab, and its arguments.
$program = 'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', $script,
'-Name', $name, '-Orders', $orders

# As per monitor (v2), the same as meiga, the places of the window are in
# pixels.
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

# Seconds, as the check shows them: one that rounds to zero shows as 0.0,
# also a little below it (see $twoSeconds).
function Format-Seconds([double]$Seconds) {
    ([Math]::Round($Seconds, 1) + 0.0).ToString('0.0', [cultureinfo]::InvariantCulture)
}

# The lines of the frame log, as objects. meiga writes each line at once.
function Get-Log {
    if (-not (Test-Path -LiteralPath $log)) { return }
    Get-Content -LiteralPath $log | ConvertFrom-Csv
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

# Waits until meiga draws after the first $From lines of its log, and stops
# drawing: then it took the keys that the check posted, which $What says.
function Wait-Drawn([int]$From, [string]$What) {
    Wait-For { @(Get-Log).Count -gt $From } { "$What drew nothing." }
    Wait-Quiet 400
}

# Gives the script of the first tab the order $Order, and waits until it has
# done it, which $What says: a text to write in its terminal, or "exit
# <code>".
function Invoke-Order([string]$Order, [string]$What) {
    [IO.File]::WriteAllText($orders, $Order, $utf8)
    $null = $go.Set()
    if (-not $done.WaitOne($TimeoutSeconds * 1000)) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) before the script of the first tab could $What."
        }
        throw "The script of the first tab did not $What within $TimeoutSeconds s."
    }
}

# Shares the input of this thread with the one of the window, whose key
# state Send-Keys sets: SetKeyboardState sets the key state of the thread
# that calls it. This thread needs a message queue, which PeekMessageW
# creates.
function Join-Input {
    $message = [Meiga.Tools.SessionCheck+MSG]::new()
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

# Ctrl and $Code: Ctrl goes down for the program, if the keys go to it, and
# up after $Code. All of them go at once, with Ctrl down: if the key state of
# other messages could change before the window took $Code, it would take it
# without Ctrl.
function Send-Ctrl([int]$Code) {
    Send-Keys @(
        Get-Key $VK_CONTROL $true
        Get-Key $Code $true
        Get-Key $Code $false
        Get-Key $VK_CONTROL $false
    ) $ctrlKeys
}

# Ctrl+Shift and $Code, as Send-Ctrl.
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

# Types $Text as characters without keys, as an IME writes them: a WM_CHAR
# for each UTF-16 unit, with no key down. meiga takes each one as a key that
# goes down and up (see crates/meiga-win/src/keyboard.rs).
function Send-Characters([string]$Text) {
    Send-Keys @(foreach ($unit in $Text.ToCharArray()) { $WM_CHAR, [int]$unit, 1 })
}

# Posts moves of the pointer over the middle of the client area, on the
# terminal, where they change nothing that the session keeps.
function Send-Moves {
    $client = [Meiga.Tools.SessionCheck+RECT]::new()
    if (-not $api::GetClientRect($window, [ref]$client)) {
        throw "Could not read the size of the window of $exe."
    }
    $y = [int][Math]::Floor($client.Bottom / 2)
    $messages = foreach ($step in 0..4) {
        $x = [int][Math]::Floor($client.Right / 2) + 4 * $step
        $WM_MOUSEMOVE, 0, (($x -band 0xFFFF) -bor (($y -band 0xFFFF) -shl 16))
    }
    $api::PostAll($window, $thread, [long[]]@($messages), $null)
}

# If the pointer of the system is over the window, moves it out, above the
# window, and keeps where it first was, to put it back at the end: the
# moves that Windows makes at its place would reach the bar or a menu,
# whose highlight they would take, and would make meiga save sooner.
function Move-Pointer {
    $point = [Meiga.Tools.SessionCheck+POINT]::new()
    if (-not $api::GetCursorPos([ref]$point)) { return }
    $inside = [Meiga.Tools.SessionCheck+POINT]::new()
    $inside.X = $point.X
    $inside.Y = $point.Y
    $rect = [Meiga.Tools.SessionCheck+RECT]::new()
    if (-not $api::ScreenToClient($window, [ref]$inside) -or -not $api::GetClientRect($window, [ref]$rect) -or
        $inside.X -lt 0 -or $inside.Y -lt 0 -or $inside.X -ge $rect.Right -or $inside.Y -ge $rect.Bottom) {
        return
    }
    if ($null -eq $script:pointer) { $script:pointer = $point }
    $above = [Meiga.Tools.SessionCheck+POINT]::new()
    $above.X = [int][Math]::Floor($rect.Right / 2)
    $above.Y = -8
    if (-not $api::ClientToScreen($window, [ref]$above) -or -not $api::SetCursorPos($above.X, $above.Y)) {
        throw "Could not move the pointer out of the window: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# Where Windows says that the window is, as meiga writes it (see
# `placement_of` in crates/meiga-win/src/window.rs): the rectangle of the
# window while it is neither maximized nor minimized, and whether it is
# maximized, also while it is minimized after being maximized; and the dots
# per inch of its monitor, since subphase 7.3.
function Get-Placement {
    $placement = [Meiga.Tools.SessionCheck+WINDOWPLACEMENT]::new()
    $placement.length = [uint32][Runtime.InteropServices.Marshal]::SizeOf($placement)
    if (-not $api::GetWindowPlacement($window, [ref]$placement)) {
        throw "Could not read where the window of $exe is: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    $rect = $placement.rcNormalPosition
    [pscustomobject]@{
        X = $rect.Left
        Y = $rect.Top
        Width = [Math]::Max(1, [long]$rect.Right - $rect.Left)
        Height = [Math]::Max(1, [long]$rect.Bottom - $rect.Top)
        Dpi = $api::GetDpiForWindow($window)
        Maximized = $placement.showCmd -eq $SW_SHOWMAXIMIZED -or
        ($placement.showCmd -eq $SW_SHOWMINIMIZED -and ($placement.flags -band $WPF_RESTORETOMAXIMIZED) -ne 0)
    }
}

# Moves the window $DX and $DY pixels, without changing its size nor
# activating it, and returns when, just before it moved.
function Move-Window([int]$DX, [int]$DY) {
    $rect = [Meiga.Tools.SessionCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect)) {
        throw "Could not read where the window of $exe is."
    }
    $moved = [DateTime]::UtcNow
    if (-not $api::SetWindowPos($window, [IntPtr]::Zero, $rect.Left + $DX, $rect.Top + $DY, 0, 0,
            $SWP_NOSIZE -bor $SWP_NOZORDER -bor $SWP_NOACTIVATE)) {
        throw "SetWindowPos failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    $moved
}

# Whether the window is minimized, maximized, or neither.
function Get-Shown {
    if ($api::IsIconic($window)) { 'minimized' }
    elseif ($api::IsZoomed($window)) { 'maximized' }
    else { 'normal' }
}

# Shows the window as $Command says (ShowWindow), and waits until it is
# $Shown.
function Show-Window([int]$Command, [string]$Shown) {
    $null = $api::ShowWindow($window, $Command)
    Wait-For { (Get-Shown) -eq $Shown } { "The window is $(Get-Shown), instead of $Shown." }
}

# $Text as a string of TOML, as meiga writes it (see `Quoted` in
# crates/meiga-core/src/saved.rs): between double quotes if it needs no
# escape; between single quotes if it has no single quote nor control
# character; and otherwise between double quotes, with its escapes.
function ConvertTo-TomlString([string]$Text) {
    $control = @($Text.ToCharArray() | Where-Object { [char]::IsControl($_) }).Count -gt 0
    if (-not $control -and $Text.IndexOfAny([char[]]'"\') -lt 0) { return "`"$Text`"" }
    if (-not $control -and -not $Text.Contains("'")) { return "'$Text'" }
    $escaped = [Text.StringBuilder]::new('"')
    foreach ($character in $Text.ToCharArray()) {
        $null = switch ([int]$character) {
            0x22 { $escaped.Append('\"') }
            0x5C { $escaped.Append('\\') }
            0x08 { $escaped.Append('\b') }
            0x09 { $escaped.Append('\t') }
            0x0A { $escaped.Append('\n') }
            0x0C { $escaped.Append('\f') }
            0x0D { $escaped.Append('\r') }
            default {
                if ([char]::IsControl($character)) { $escaped.Append(('\u{0:X4}' -f [int]$character)) }
                else { $escaped.Append($character) }
            }
        }
    }
    $escaped.Append('"').ToString()
}

# true or false, as TOML writes them.
function Format-Boolean([bool]$Value) {
    if ($Value) { 'true' } else { 'false' }
}

# The command line of $Arguments, a program and its arguments, as meiga makes
# it (see `command_line` in crates/meiga-core/src/shell.rs): each one with a
# space or a tab between double quotes. The check gives meiga none with a
# quote, nor one with a space that ends with a backslash, which meiga
# escapes.
function Join-CommandLine([string[]]$Arguments) {
    @(foreach ($argument in $Arguments) {
            if ($argument.Contains('"') -or $argument.Length -eq 0) {
                throw "The check cannot give meiga the argument '$argument'."
            }
            if ($argument.IndexOfAny([char[]]" `t") -lt 0) {
                $argument
            }
            elseif ($argument.EndsWith('\')) {
                throw "The check cannot give meiga the argument '$argument'."
            }
            else {
                "`"$argument`""
            }
        }) -join ' '
}

# A group of the session, with its name, which can be empty, and its colour.
function New-Group([string]$Name, [string]$Color) {
    [pscustomobject]@{ Name = $Name; Color = $Color; Collapsed = $false }
}

# A tab of the session: the first one, with the program of the command line,
# or one with the default profile in the group $Group, from 1.
function New-Tab([int]$Group = 0) {
    if ($Group -eq 0) {
        [pscustomobject]@{ Profile = ''; Command = Join-CommandLine $program; Name = ''; Folder = ''; Group = 0 }
    }
    else {
        [pscustomobject]@{ Profile = $profileName; Command = ''; Name = ''; Folder = ''; Group = $Group }
    }
}

# The text of session.toml for the session $State, its groups, its tabs and
# its active tab, from 1, or only for the window, as
# crates/meiga-core/src/saved.rs writes it, with the window where it is now.
function Format-Session($State, [switch]$WindowOnly) {
    $window = Get-Placement
    $lines = [Collections.Generic.List[string]]::new()
    $lines.AddRange([string[]]@(
            'version = 2'
            ''
            '[window]'
            "x = $($window.X)"
            "y = $($window.Y)"
            "width = $($window.Width)"
            "height = $($window.Height)"
            "dpi = $($window.Dpi)"
            "maximized = $(Format-Boolean $window.Maximized)"
        ))
    if (-not $WindowOnly) {
        $lines.Add("active = $($State.Active)")
        foreach ($group in $State.Groups) {
            $lines.AddRange([string[]]@('', '[[group]]'))
            if ($group.Name) { $lines.Add("name = $(ConvertTo-TomlString $group.Name)") }
            $lines.Add("color = $(ConvertTo-TomlString $group.Color)")
            $lines.Add("collapsed = $(Format-Boolean $group.Collapsed)")
        }
        foreach ($tab in $State.Tabs) {
            $lines.AddRange([string[]]@('', '[[tab]]'))
            if ($tab.Profile) { $lines.Add("profile = $(ConvertTo-TomlString $tab.Profile)") }
            else { $lines.Add("command = $(ConvertTo-TomlString $tab.Command)") }
            if ($tab.Name) { $lines.Add("name = $(ConvertTo-TomlString $tab.Name)") }
            if ($tab.Folder) { $lines.Add("folder = $(ConvertTo-TomlString $tab.Folder)") }
            if ($tab.Group) { $lines.Add("group = $($tab.Group)") }
        }
    }
    ($lines -join "`n") + "`n"
}

# session.toml, if it is there: its text, and when it was written. It reads
# it sharing it also to be deleted, so that meiga can always replace it.
function Read-Session {
    foreach ($try in 1..20) {
        if (-not [IO.File]::Exists($session)) { return $null }
        $written = [IO.File]::GetLastWriteTimeUtc($session)
        try {
            $stream = [IO.FileStream]::new($session, [IO.FileMode]::Open, [IO.FileAccess]::Read,
                [IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete)
        }
        catch {
            Start-Sleep -Milliseconds 10
            continue
        }
        try {
            $buffer = [IO.MemoryStream]::new()
            $stream.CopyTo($buffer)
            $bytes = $buffer.ToArray()
        }
        finally {
            $stream.Dispose()
        }
        # meiga replaced it meanwhile.
        if ([IO.File]::GetLastWriteTimeUtc($session) -ne $written) { continue }
        $text = try { $strictUtf8.GetString($bytes) } catch { "(not UTF-8) $($utf8.GetString($bytes))" }
        return [pscustomobject]@{ Text = $text; Written = $written }
    }
    throw "Could not read $session."
}

# What session.toml says, for the messages of the check.
function Show-Session($Saved) {
    if ($Saved) { $Saved.Text } else { '(no file)' }
}

# Waits until session.toml says $Expected, the session after $What, and
# returns it, with when it was written.
function Wait-Session([string]$Expected, [string]$What) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while ($true) {
        # A meiga that ended writes nothing more: then a file read after it is
        # the last one.
        $ended = $process.HasExited
        $saved = Read-Session
        if ($saved -and $saved.Text -ceq $Expected) { return $saved }
        if ($ended -or [DateTime]::UtcNow -gt $deadline) {
            $why = if ($ended) { "$exe ended with exit code $($process.ExitCode), and" } else { "after $TimeoutSeconds s," }
            throw "$What, $why session.toml says:`n$(Show-Session $saved)`ninstead of:`n$Expected"
        }
        Start-Sleep -Milliseconds 20
    }
}

# Checks that session.toml is still $Saved, as it was written then: after
# $What, meiga wrote nothing.
function Assert-Same($Saved, [string]$What) {
    $now = Read-Session
    if (-not $now -or $now.Written -ne $Saved.Written -or $now.Text -cne $Saved.Text) {
        throw "$What, meiga wrote session.toml again, which says:`n$(Show-Session $now)`ninstead of:`n$($Saved.Text)"
    }
}

# Checks that meiga left no file of its own next to session.toml.
function Assert-NoTemporary([string]$What) {
    $left = @(Get-ChildItem -LiteralPath $meiga -Filter 'session.toml.*.tmp' -Force -ErrorAction SilentlyContinue)
    if ($left.Count -gt 0) {
        throw "$What, meiga left $(($left | ForEach-Object Name) -join ', ') next to session.toml."
    }
}

# Sends the window the message $Message, which Windows sends when the session
# of the user ends, with $WParam, and returns its answer.
function Send-EndSession([int]$Message, [int]$WParam, [string]$What) {
    $answer = [UIntPtr]::Zero
    $sent = $api::SendMessageTimeoutW($window, [uint32]$Message, [UIntPtr]::new([uint32]$WParam), [IntPtr]::Zero,
        $SMTO_ABORTIFHUNG, [uint32]($TimeoutSeconds * 1000), [ref]$answer)
    if ($sent -eq [IntPtr]::Zero) {
        throw "The window of $exe did not answer $What within $TimeoutSeconds s: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    $answer.ToUInt64()
}

# Sends the window the message $Message with $WParam, and returns whether it
# answered within $Milliseconds.
function Test-Answer([int]$Message, [int]$WParam, [int]$Milliseconds) {
    $answer = [UIntPtr]::Zero
    $sent = $api::SendMessageTimeoutW($window, [uint32]$Message, [UIntPtr]::new([uint32]$WParam), [IntPtr]::Zero,
        $SMTO_ABORTIFHUNG, [uint32]$Milliseconds, [ref]$answer)
    $sent -ne [IntPtr]::Zero
}

# Waits for the message box of meiga that $What opened, and returns it.
function Wait-Dialog([string]$What) {
    Wait-For { @($api::DialogsOf($thread)).Count -gt 0 } { "$What did not open a message box." }
    $dialogs = @($api::DialogsOf($thread))
    if ($dialogs.Count -ne 1) {
        throw "$What opened $($dialogs.Count) message boxes instead of one."
    }
    $dialogs[0]
}

# Chooses the button $Button of the message box $Dialog, and waits until it
# closes.
function Close-Dialog([IntPtr]$Dialog, [int]$Button) {
    if (-not $api::PostMessageW($Dialog, $WM_COMMAND, [UIntPtr]::new([uint32]$Button), [IntPtr]::Zero)) {
        throw "PostMessageW failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    Wait-For { -not $api::IsWindow($Dialog) } { "The message box did not close within $TimeoutSeconds s." }
}

# Starts meiga.exe with its frame log, $Options, and the program of the first
# tab, and waits until it shows its window, and the script of the first tab
# starts.
function Start-Meiga([string[]]$Options) {
    if ($script:process) { $script:process.Dispose() }
    Remove-Item -LiteralPath $log -ErrorAction SilentlyContinue
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.Environment['APPDATA'] = $appdata
    $info.Environment['LOCALAPPDATA'] = $localappdata
    $info.Environment['PROMPT'] = '$P$G'
    foreach ($argument in @('--trace-frames', $log) + $Options + $program) {
        $info.ArgumentList.Add($argument)
    }
    $script:process = [Diagnostics.Process]::Start($info)
    # WaitForInputIdle returns when meiga has painted its window and waits for
    # messages. It fails if the process has already ended.
    $idle = try { $process.WaitForInputIdle($TimeoutSeconds * 1000) } catch { $false }
    if (-not $idle) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) before it opened its window."
        }
        throw "$exe did not open its window within $TimeoutSeconds s."
    }
    $process.Refresh()
    $script:window = $process.MainWindowHandle
    $processId = [uint32]0
    $script:thread = $api::GetWindowThreadProcessId($window, [ref]$processId)
    if (-not $done.WaitOne($TimeoutSeconds * 1000)) {
        throw "The script of the first tab did not start within $TimeoutSeconds s."
    }
}

# Waits until meiga.exe ends, after $What, with exit code 0.
function Wait-Exit([string]$What) {
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after $What."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0, after $What."
    }
}

$process = $null
$window = [IntPtr]::Zero
$thread = [uint32]0
$attached = $false
$pointer = $null
$passed = $false
try {
    # The first meiga: a blue group named "build", with two tabs, and a red
    # group without a name, with one tab, after the first tab.
    Start-Meiga '--group', 'build', 'blue', '2', '--group', '', 'red', '1'
    Move-Pointer
    $state = [pscustomobject]@{
        Active = 1
        Groups = @((New-Group 'build' 'blue'), (New-Group '' 'red'))
        Tabs = @((New-Tab), (New-Tab 1), (New-Tab 1), (New-Tab 2))
    }

    # 1. meiga makes its folder, and writes the session, 2 s after it starts,
    # not before.
    $saved = Wait-Session (Format-Session $state) 'At the start'
    $made = ((Get-Item -LiteralPath $meiga).CreationTimeUtc - $process.StartTime.ToUniversalTime()).TotalSeconds
    if ($made -lt $twoSeconds) {
        throw "meiga made its folder in the local data, to save the session, $(Format-Seconds $made) s after it started, before its 2 s."
    }
    Write-Host "OK: meiga writes the session $(Format-Seconds $made) s after it starts, not before: the window, the active tab, the two groups, and the four tabs, the first one with its command line, and the others with their profile and their group."

    # 2. The name of the first tab, with a quote and an accent, typed after
    # Ctrl+Shift+R, which selects its title: between single quotes.
    $tabName = "sesi$([char]0x00F3)n `"proba`""
    $acted = [DateTime]::UtcNow
    Join-Input
    try {
        $from = @(Get-Log).Count
        Send-CtrlShift $VK_R
        Wait-Drawn $from 'Ctrl+Shift+R'
        $from = @(Get-Log).Count
        Send-Characters $tabName
        Send-Press $VK_RETURN
        Wait-Drawn $from 'The name of the first tab, and Enter,'
    }
    finally {
        Split-Input
    }
    $state.Tabs[0].Name = $tabName
    $saved = Wait-Session (Format-Session $state) 'After the first tab got a name'
    Write-Host "OK: the name of the first tab, with a quote and an accent, goes in the file between single quotes ($(Format-Seconds ($saved.Written - $acted).TotalSeconds) s after Ctrl+Shift+R)."

    # 3. The folder that the program of the first tab gives, with a single
    # quote: between double quotes, with its escapes.
    $acted = [DateTime]::UtcNow
    Invoke-Order "$esc]9;9;$($folders[0])$esc\" 'give a folder'
    $state.Tabs[0].Folder = $folders[0]
    $saved = Wait-Session (Format-Session $state) 'After the program of the first tab gave a folder'
    Write-Host "OK: the folder that the program of the first tab gives, with a single quote, goes in the file between double quotes, with its escapes ($(Format-Seconds ($saved.Written - $acted).TotalSeconds) s later)."

    # 4. Collapse group, the fourth item of the menu of the group, which
    # Ctrl+Shift+G opens with its first item highlighted: Rename group,
    # Colour, a separator, New tab in group, and Collapse group.
    $acted = [DateTime]::UtcNow
    Join-Input
    try {
        $from = @(Get-Log).Count
        Send-CtrlShift $VK_G
        Wait-Drawn $from 'Ctrl+Shift+G'
        $from = @(Get-Log).Count
        Send-Press $VK_DOWN 3
        Send-Press $VK_RETURN
        Wait-Drawn $from 'Down three times and Enter, in the menu of the group,'
    }
    finally {
        Split-Input
    }
    $state.Groups[0].Collapsed = $true
    $saved = Wait-Session (Format-Session $state) 'After Collapse group, in the menu of "build"'
    Write-Host "OK: Collapse group, in the menu that Ctrl+Shift+G opens, collapses `"build`" in the file ($(Format-Seconds ($saved.Written - $acted).TotalSeconds) s later)."

    # 5. Ctrl+2 shows the second tab of the bar, which the collapsed group
    # does not hide: the tab of the red group, the fourth one. It is the
    # first event since the last save, which arms the clock of the next one:
    # its frame comes at once, as after any pause, and does not wait for the
    # frame interval. More than an interval after the last save, which
    # brought the tabs up to date as a frame does.
    Start-Sleep -Milliseconds 100
    $acted = [DateTime]::UtcNow
    Join-Input
    try {
        $from = @(Get-Log).Count
        Send-Ctrl $VK_2
        Wait-Drawn $from 'Ctrl+2'
    }
    finally {
        Split-Input
    }
    $frames = @(Get-Log | Select-Object -Skip $from | Where-Object kind -eq 'frame')
    if ($frames.Count -eq 0) {
        throw 'Ctrl+2 drew no frame.'
    }
    if ($frames[0].cause -ne 'now') {
        throw "The first frame after Ctrl+2, the first event since meiga saved, came with the cause $($frames[0].cause) instead of now: it waited for the frame interval."
    }
    $state.Active = 4
    $saved = Wait-Session (Format-Session $state) 'After Ctrl+2'
    Write-Host "OK: Ctrl+2, which shows the tab of the red group, makes the fourth tab the active one ($(Format-Seconds ($saved.Written - $acted).TotalSeconds) s later); and its frame, the first one after the save before, comes at once."

    # 6. The window, maximized, keeps its rectangle in the file. Minimized,
    # it is still maximized there, and the folder that the program of the
    # first tab, hidden, gives meanwhile goes in it. Restored, it is not
    # maximized any more.
    $acted = [DateTime]::UtcNow
    Show-Window $SW_MAXIMIZE 'maximized'
    $saved = Wait-Session (Format-Session $state) 'After the window was maximized'
    $maximized = $saved.Written - $acted
    Show-Window $SW_MINIMIZE 'minimized'
    if (-not (Get-Placement).Maximized) {
        throw 'Windows does not say that the window, minimized, goes back maximized.'
    }
    $acted = [DateTime]::UtcNow
    Invoke-Order "$esc]9;9;$($folders[1])$esc\" 'give another folder'
    $state.Tabs[0].Folder = $folders[1]
    $saved = Wait-Session (Format-Session $state) 'While the window was minimized, after the program of the first tab gave another folder'
    $minimized = $saved.Written - $acted
    # Windows restores a window that was maximized before it was minimized
    # maximized.
    $null = $api::ShowWindow($window, $SW_RESTORE)
    Wait-For { (Get-Shown) -ne 'minimized' } { 'The window did not come back from the taskbar.' }
    $acted = [DateTime]::UtcNow
    if ((Get-Shown) -eq 'maximized') { Show-Window $SW_RESTORE 'normal' }
    $saved = Wait-Session (Format-Session $state) 'After the window was restored'
    Write-Host "OK: the window, maximized, keeps its rectangle in the file ($(Format-Seconds $maximized.TotalSeconds) s later); minimized, it is still maximized there, and the folder that the program of the first tab, hidden, gives meanwhile goes in it ($(Format-Seconds $minimized.TotalSeconds) s later); restored, it is not maximized any more ($(Format-Seconds ($saved.Written - $acted).TotalSeconds) s later)."

    # 7. While the window moves a pixel every 400 ms, meiga writes the session
    # 2 s after the first move, before the window stops, and then at most
    # once every 2 s; and, once it stops, where it is.
    $writes = [Collections.Generic.List[object]]::new()
    $seen = $saved.Text
    $moves = 12
    $first = $null
    $last = $null
    foreach ($move in 1..$moves) {
        $last = Move-Window 1 0
        if ($null -eq $first) { $first = $last }
        $next = $first.AddMilliseconds(400 * $move)
        do {
            $now = Read-Session
            if ($now.Text -cne $seen) {
                $writes.Add($now)
                $seen = $now.Text
            }
            Start-Sleep -Milliseconds 20
        } while ([DateTime]::UtcNow -lt $next)
    }
    $saved = Wait-Session (Format-Session $state) 'Once the window stopped'
    if ($writes.Count -eq 0 -or $writes[-1].Written -ne $saved.Written) { $writes.Add($saved) }
    $during = @($writes | Where-Object { $_.Written -lt $last })
    if ($during.Count -eq 0) {
        throw "While the window moved for $(Format-Seconds (0.4 * $moves)) s, meiga did not write the session: it waited until the window stopped."
    }
    $times = @($writes | ForEach-Object { ($_.Written - $first).TotalSeconds })
    if ($times[0] -lt $twoSeconds) {
        throw "meiga wrote the session $(Format-Seconds $times[0]) s after the window started to move, before its 2 s."
    }
    for ($index = 1; $index -lt $times.Count; $index++) {
        if ($times[$index] - $times[$index - 1] -lt $twoSeconds) {
            throw "While the window moved, meiga wrote the session twice in less than 2 s: at $(($times | ForEach-Object { Format-Seconds $_ }) -join ', ') s."
        }
    }
    Write-Host "OK: while the window moves a pixel every 400 ms for $(Format-Seconds (0.4 * $moves)) s, meiga writes the session 2 s after the first move, before the window stops, and then at most once every 2 s; and, once it stops, where it is (at $(($times | ForEach-Object { Format-Seconds $_ }) -join ', ') s)."

    # 8. Events that change nothing that the file keeps: the pointer that
    # moves over the terminal writes nothing.
    Send-Moves
    Start-Sleep -Seconds $quietSeconds
    Assert-Same $saved 'After the pointer moved over the terminal'
    Write-Host "OK: events that change nothing that the file keeps, as the pointer that moves over the terminal, write nothing ($quietSeconds s)."

    # 9. While session.toml is open without being shared to be replaced,
    # meiga tries to write it and cannot: nothing shows, the old file stays,
    # and the file of its own next to it goes. The next change writes the
    # session.
    $watcher = [IO.FileSystemWatcher]::new($meiga, 'session.toml.*.tmp')
    $kept = [IO.File]::Open($session, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    try {
        $null = Move-Window 0 8
        $change = $watcher.WaitForChanged([IO.WatcherChangeTypes]::Deleted -bor [IO.WatcherChangeTypes]::Renamed,
            ($quietSeconds + $TimeoutSeconds) * 1000)
        if ($change.TimedOut) {
            $left = @(Get-ChildItem -LiteralPath $meiga -Filter 'session.toml.*.tmp' -Force -ErrorAction SilentlyContinue)
            if ($left.Count -gt 0) {
                throw "meiga could not replace session.toml, which the check kept open without sharing it to be replaced, and left $(($left | ForEach-Object Name) -join ', ') next to it."
            }
            throw "meiga did not try to write session.toml within $($quietSeconds + $TimeoutSeconds) s after the window moved."
        }
        if ($change.ChangeType -ne [IO.WatcherChangeTypes]::Deleted) {
            throw "meiga replaced session.toml, which the check kept open without sharing it to be replaced."
        }
        Assert-Same $saved 'While session.toml could not be replaced'
        Assert-NoTemporary 'Once it could not replace session.toml'
        if (@($api::DialogsOf($thread)).Count -gt 0) {
            throw 'meiga showed a message box when it could not write session.toml.'
        }
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) when it could not write session.toml."
        }
    }
    finally {
        $kept.Dispose()
        $watcher.Dispose()
    }
    $acted = Move-Window 0 8
    $saved = Wait-Session (Format-Session $state) 'After session.toml could be replaced again, and the window moved'
    Write-Host "OK: while the check keeps session.toml open without sharing it to be replaced, meiga tries to write it and cannot: nothing shows, the old file stays, and the file of its own next to it goes; the next move of the window writes the session ($(Format-Seconds ($saved.Written - $acted).TotalSeconds) s later)."

    # 10. The window closes right after it moves: the file has, at once, where
    # it is, and all the tabs; and meiga.exe ends with exit code 0.
    $acted = Move-Window 0 8
    $expected = Format-Session $state
    if (-not $process.CloseMainWindow()) {
        throw "Could not ask the window of $exe to close."
    }
    Wait-Exit 'its window was asked to close'
    $saved = Wait-Session $expected 'After the window closed right after it moved'
    $after = ($saved.Written - $acted).TotalSeconds
    if ($after -ge $twoSeconds) {
        throw "meiga wrote the session $(Format-Seconds $after) s after the window moved, and not when it closed."
    }
    Assert-NoTemporary 'Once the window closed'
    Write-Host "OK: the window that closes right after it moves leaves in the file, at once, where it is, and all the tabs ($(Format-Seconds $after) s after the move); and $exe ends with exit code 0."

    # 11. The second meiga, without the file of the first one, whose window
    # it would restore (ADR 0050), with only the tab of the script: it writes
    # the file. The program of the tab ends with exit code 0, and closes the
    # tab and the window: the file keeps only the window. A file that is not
    # a session, which meiga keeps as a copy since subphase 7.3, is for
    # check-recovery.ps1.
    Remove-Item -LiteralPath $session
    Start-Meiga @()
    Move-Pointer
    $state = [pscustomobject]@{ Active = 1; Groups = @(); Tabs = @(New-Tab) }
    $null = Wait-Session (Format-Session $state) 'At the start of the second meiga'
    $expected = Format-Session $state -WindowOnly
    Invoke-Order 'exit 0' 'end with exit code 0'
    Wait-Exit 'the program of its only tab ended with exit code 0'
    $null = Wait-Session $expected 'After the program of the last tab ended with exit code 0'
    Assert-NoTemporary 'Once the last tab closed the window'
    Write-Host "OK: when the program of its only tab ends with exit code 0, which closes the tab and the window, the file keeps only the window, and $exe ends with exit code 0."

    # 12. The third meiga, with a green group with a tab. While a message box
    # asks whether to close the first tab, whose program says that it runs a
    # command, the window answers WM_QUERYENDSESSION with 1, and meiga goes
    # on saving.
    # Without the file of the second one, whose window meiga would restore
    # (ADR 0050).
    Remove-Item -LiteralPath $session
    Start-Meiga '--group', '', 'green', '1'
    Move-Pointer
    $state = [pscustomobject]@{
        Active = 1
        Groups = @(New-Group '' 'green')
        Tabs = @((New-Tab), (New-Tab 1))
    }
    $null = Wait-Session (Format-Session $state) 'At the start of the third meiga'
    $from = @(Get-Log).Count
    Invoke-Order "$esc]133;C$esc\x" 'say that a command runs'
    Wait-Drawn $from 'The mark of a command that runs, and the x after it,'
    Join-Input
    try {
        Send-CtrlShift $VK_W
        $dialog = Wait-Dialog 'Ctrl+Shift+W, with a command that runs in the tab,'
    }
    finally {
        Split-Input
    }
    $answer = Send-EndSession $WM_QUERYENDSESSION 0 'WM_QUERYENDSESSION, while the message box asked'
    if ($answer -ne 1) {
        throw "While the message box asked, the window answered WM_QUERYENDSESSION with $answer instead of 1: Windows could not end the session."
    }
    Close-Dialog $dialog $IDCANCEL
    Invoke-Order "$esc]133;D;0$esc\" 'say that the command ended'
    $acted = Move-Window 0 8
    $saved = Wait-Session (Format-Session $state) 'After WM_QUERYENDSESSION while the message box asked, and a move of the window'
    Write-Host "OK: while a message box asks whether to close the first tab, whose program runs a command, the window answers WM_QUERYENDSESSION with 1, and meiga goes on saving: a move of the window goes in the file ($(Format-Seconds ($saved.Written - $acted).TotalSeconds) s later)."

    # 13. WM_QUERYENDSESSION saves the session as it is, at once, and then
    # meiga saves nothing: a move of the window is not written.
    $acted = Move-Window 0 8
    $expected = Format-Session $state
    $answer = Send-EndSession $WM_QUERYENDSESSION 0 'WM_QUERYENDSESSION'
    if ($answer -ne 1) {
        throw "The window answered WM_QUERYENDSESSION with $answer instead of 1: Windows could not end the session."
    }
    $saved = Wait-Session $expected 'After a move of the window and WM_QUERYENDSESSION'
    $after = ($saved.Written - $acted).TotalSeconds
    if ($after -ge $twoSeconds) {
        throw "meiga wrote the session $(Format-Seconds $after) s after the window moved, and not when the window got WM_QUERYENDSESSION."
    }
    $null = Move-Window 0 8
    Start-Sleep -Seconds $quietSeconds
    Assert-Same $saved 'After WM_QUERYENDSESSION and a move of the window'
    Write-Host "OK: WM_QUERYENDSESSION saves the session as it is, at once ($(Format-Seconds $after) s after the last move), and then meiga saves nothing: a move of the window is not written ($quietSeconds s)."

    # 14. WM_ENDSESSION, with the end cancelled: meiga saves again, also what
    # changed meanwhile.
    $acted = [DateTime]::UtcNow
    $null = Send-EndSession $WM_ENDSESSION 0 'WM_ENDSESSION, with the end cancelled'
    $saved = Wait-Session (Format-Session $state) 'After WM_ENDSESSION, with the end cancelled'
    Write-Host "OK: WM_ENDSESSION with the end cancelled saves again, also the move of the window that came after WM_QUERYENDSESSION ($(Format-Seconds ($saved.Written - $acted).TotalSeconds) s later)."

    # 15. With the window minimized, and the first tab hidden, whose program
    # gives a folder that no frame takes, WM_QUERYENDSESSION saves it before
    # the 2 s. With the end going on, the window answers WM_ENDSESSION only
    # once the thread that writes the session has ended; and then nothing
    # more is written, not even when the window, restored, moves, nor when
    # it closes.
    Join-Input
    try {
        $from = @(Get-Log).Count
        Send-Ctrl $VK_2
        Wait-Drawn $from 'Ctrl+2'
    }
    finally {
        Split-Input
    }
    $state.Active = 2
    Show-Window $SW_MINIMIZE 'minimized'
    $null = Wait-Session (Format-Session $state) 'After Ctrl+2, which shows the tab of the group, and the window minimized'
    # Nothing is due any more: whatever came after the save is saved, or
    # was nothing new.
    Start-Sleep -Seconds $quietSeconds
    $acted = [DateTime]::UtcNow
    Invoke-Order "$esc]9;9;$($folders[0])$esc\" 'give a folder'
    $state.Tabs[0].Folder = $folders[0]
    $expected = Format-Session $state
    # Time for meiga to read the folder, which its clock would save 2 s after.
    Start-Sleep -Seconds 1
    # The thread that writes the session waits for the next text since the
    # first save: only the end of the session ends it, before the window
    # answers.
    if ($process.HasExited) {
        throw "$exe ended with exit code $($process.ExitCode) before WM_QUERYENDSESSION."
    }
    if (-not $api::HasThread($process.Id, 'meiga session')) {
        throw 'Before WM_QUERYENDSESSION, meiga had no thread named "meiga session", which writes the session.'
    }
    $answer = Send-EndSession $WM_QUERYENDSESSION 0 'WM_QUERYENDSESSION'
    if ($answer -ne 1) {
        throw "The window answered WM_QUERYENDSESSION with $answer instead of 1: Windows could not end the session."
    }
    $saved = Wait-Session $expected 'After WM_QUERYENDSESSION, with the window minimized and the first tab hidden'
    $after = ($saved.Written - $acted).TotalSeconds
    if ($after -ge $twoSeconds) {
        throw "meiga wrote the session $(Format-Seconds $after) s after the program of the hidden tab gave its folder, and not when the window got WM_QUERYENDSESSION."
    }
    # With the end going on, the window waits until the thread ends before it
    # answers: held back, the thread cannot end, and the window cannot answer.
    $held = $api::SuspendNamed($process.Id, 'meiga session')
    try {
        if (Test-Answer $WM_ENDSESSION 1 1000) {
            throw 'The window answered WM_ENDSESSION while the thread that writes the session, "meiga session", could not end: meiga did not wait for it.'
        }
    }
    finally {
        $api::ResumeAndClose($held)
    }
    # WM_NULL, which the window answers once it is done with WM_ENDSESSION.
    Wait-For { -not $api::HasThread($process.Id, 'meiga session') -and (Test-Answer 0 0 1000) } {
        'Once the thread that writes the session went on, it did not end, or the window did not answer WM_ENDSESSION.'
    }
    Assert-Same $saved 'After WM_ENDSESSION'
    Show-Window $SW_RESTORE 'normal'
    $null = Move-Window 0 8
    Start-Sleep -Seconds $quietSeconds
    Assert-Same $saved 'After WM_ENDSESSION, once the window was restored and moved'
    if (-not $process.CloseMainWindow()) {
        throw "Could not ask the window of $exe to close."
    }
    Wait-Exit 'its window was asked to close, after WM_ENDSESSION'
    Assert-Same $saved 'After WM_ENDSESSION, once the window closed'
    Assert-NoTemporary 'Once the window closed, after WM_ENDSESSION'
    Write-Host "OK: with the window minimized and the first tab hidden, WM_QUERYENDSESSION saves the folder that its program gave, which no frame took, before the 2 s ($(Format-Seconds $after) s later); with the end of the session going on, the window answers WM_ENDSESSION only once the thread that writes the session has ended, which the check holds back for 1 s; nothing more is written, neither a move of the window, restored ($quietSeconds s), nor when it closes; and $exe ends with exit code 0."
    $passed = $true
}
finally {
    Split-Input
    if ($process) {
        if (-not $process.HasExited) {
            # With the programs of its tabs, and their consoles.
            try { $process.Kill($true) }
            catch { Write-Host "Could not end $exe and the programs of its tabs: $($_.Exception.Message)" }
        }
        $process.Dispose()
    }
    if ($null -ne $pointer) {
        $null = $api::SetCursorPos($pointer.X, $pointer.Y)
    }
    $null = $api::SetThreadDpiAwarenessContext($previousDpi)
    $go.Dispose()
    $done.Dispose()
    Remove-Item -LiteralPath $script, $orders -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath (@($appdata, $localappdata) + $folders) -Recurse -Force -ErrorAction SilentlyContinue
    if ($passed) {
        Remove-Item -LiteralPath $log -ErrorAction SilentlyContinue
    }
    elseif (Test-Path -LiteralPath $log) {
        Write-Host "Kept $log"
    }
}
