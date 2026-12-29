<#
.SYNOPSIS
Checks that meiga draws nothing while the user cannot see its window,
although it is not minimized: on another virtual desktop, and with the
session locked or disconnected (subphase 8.6).

.DESCRIPTION
Starts meiga.exe with its frame log (--trace-frames), an APPDATA and a
LOCALAPPDATA of its own, and 10 tabs: the first one runs a PowerShell script
that writes the time every 100 ms, which meiga draws while the user can see
it, and the other 9, a group (--group), the default profile. A hidden window
of the check, on a thread of its own, writes down when Windows tells that the
session changes (WTS) and when DWM cloaks or uncloaks the window of meiga,
with how long the frame log was then, and again 100 ms later, a grace period
for meiga to learn it too.

For each case, it checks that:

- while the user cannot see the window, meiga keeps running, answers, and
  draws nothing: no frame and no composition, for 2 s; the paints that
  Windows asks for (WM_PAINT) copy the framebuffer, and are allowed;
- once the user can see it again, meiga composes the whole window once, and
  paints it whole, and then draws again what the script writes;
- the window shows then the background colour with which the script cleared
  the screen while the user could not see it.

The cases:

1. Another virtual desktop: Win+Ctrl+D opens one, and Win+Ctrl+F4 closes it,
   which goes back to the one of the window.
2. On GitHub Actions only, the session locked (LockWorkStation) and then
   disconnected (tsdiscon), which the runner connects again and unlocks.
3. On GitHub Actions only, the session disconnected (tsdiscon), which the
   runner connects again in about half a second.

Elsewhere, the check says that it did not check 2 and 3: it would lock or
disconnect the session of the user. It sends Win+Ctrl+D and Win+Ctrl+F4 as
keys of the keyboard (keybd_event), and makes the window active first, so the
session must be connected and unlocked. It reads the window with PrintWindow.

At the end, the check ends meiga.exe and the programs of its tabs, whose
window would ask before closing them. If a check fails, it keeps its folder,
with the frame log; on the other virtual desktop, it goes back to the one of
the window; and with the session locked, it disconnects it, so that the
runner connects it again, unlocked, for what runs after it.

.PARAMETER Path
The executable to check. Defaults to target\release\meiga.exe.

.PARAMETER TimeoutSeconds
How long to wait for the window, for the tabs, for each change, and for each
frame; three times as long for the session to come back.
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
if (-not $Path) { $Path = Join-Path $PSScriptRoot '..\target\release\meiga.exe' }
$Path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path)
if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
    throw "$Path does not exist. Build it first with: cargo build --release"
}
$exe = Split-Path -Leaf $Path

if (-not ('Meiga.Tools.AwayCheck.Watch' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;

namespace Meiga.Tools.AwayCheck
{
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }

    [StructLayout(LayoutKind.Sequential)]
    public struct POINT { public int X, Y; }

    [StructLayout(LayoutKind.Sequential)]
    public struct MSG
    {
        public IntPtr Window;
        public uint Message;
        public UIntPtr WParam;
        public IntPtr LParam;
        public uint Time;
        public POINT Point;
    }

    public static class Native
    {
        [DllImport("user32.dll")]
        public static extern IntPtr GetForegroundWindow();

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        public static extern bool SetForegroundWindow(IntPtr window);

        [DllImport("user32.dll")]
        public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);

        [DllImport("user32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        public static extern bool AttachThreadInput(uint thread, uint to, [MarshalAs(UnmanagedType.Bool)] bool attach);

        [DllImport("kernel32.dll")]
        public static extern uint GetCurrentThreadId();

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        public static extern bool PeekMessageW(out MSG message, IntPtr window, uint first, uint last, uint remove);

        [DllImport("user32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        public static extern bool LockWorkStation();

        [DllImport("user32.dll")]
        public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

        [DllImport("user32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        public static extern bool GetClientRect(IntPtr window, out RECT rect);

        [DllImport("user32.dll")]
        static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);

        [DllImport("user32.dll", SetLastError = true)]
        static extern IntPtr SendMessageTimeoutW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam, uint flags, uint timeout, out IntPtr result);

        [DllImport("dwmapi.dll")]
        static extern int DwmGetWindowAttribute(IntPtr window, uint attribute, out int value, int size);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        static extern bool PrintWindow(IntPtr window, IntPtr dc, uint flags);

        [DllImport("user32.dll")]
        static extern IntPtr GetDC(IntPtr window);

        [DllImport("user32.dll")]
        static extern int ReleaseDC(IntPtr window, IntPtr dc);

        [DllImport("gdi32.dll")]
        static extern IntPtr CreateCompatibleDC(IntPtr dc);

        [DllImport("gdi32.dll")]
        static extern IntPtr CreateCompatibleBitmap(IntPtr dc, int width, int height);

        [DllImport("gdi32.dll")]
        static extern IntPtr SelectObject(IntPtr dc, IntPtr bitmap);

        [DllImport("gdi32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        static extern bool DeleteObject(IntPtr bitmap);

        [DllImport("gdi32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        static extern bool DeleteDC(IntPtr dc);

        [DllImport("gdi32.dll")]
        static extern uint GetPixel(IntPtr dc, int x, int y);

        // Presses the keys in their order, and releases them in the other
        // one, as the keyboard does: Win+Ctrl+D, for example. The Windows key
        // and the arrows are extended keys.
        public static void Chord(byte[] keys)
        {
            foreach (byte key in keys)
            {
                keybd_event(key, 0, Extended(key), UIntPtr.Zero);
                Thread.Sleep(30);
            }
            for (int i = keys.Length - 1; i >= 0; i--)
            {
                // KEYEVENTF_KEYUP.
                keybd_event(keys[i], 0, Extended(keys[i]) | 2, UIntPtr.Zero);
                Thread.Sleep(30);
            }
        }

        // KEYEVENTF_EXTENDEDKEY, for the Windows key and the arrows.
        static uint Extended(byte key)
        {
            return key == 0x5B || key == 0x25 || key == 0x27 ? 1u : 0u;
        }

        // Whether DWM cloaks the window, as on another virtual desktop
        // (DWMWA_CLOAKED).
        public static bool IsCloaked(IntPtr window)
        {
            int value;
            return DwmGetWindowAttribute(window, 14, out value, 4) == 0 && value != 0;
        }

        // Whether the thread of the window answers within the timeout
        // (WM_NULL, with SMTO_ABORTIFHUNG).
        public static bool Answers(IntPtr window, uint timeout)
        {
            IntPtr result;
            return SendMessageTimeoutW(window, 0, UIntPtr.Zero, IntPtr.Zero, 0x0002, timeout, out result) != IntPtr.Zero;
        }

        // The colour of a point of the client area, as the window paints it
        // (PrintWindow, with PW_CLIENTONLY and PW_RENDERFULLCONTENT), as
        // 0xRRGGBB; or -1.
        public static int ClientPixel(IntPtr window, int x, int y)
        {
            RECT client;
            if (!GetClientRect(window, out client) || x >= client.Right || y >= client.Bottom) return -1;
            IntPtr screen = GetDC(IntPtr.Zero);
            IntPtr dc = CreateCompatibleDC(screen);
            IntPtr bitmap = CreateCompatibleBitmap(screen, client.Right, client.Bottom);
            IntPtr previous = SelectObject(dc, bitmap);
            try
            {
                if (!PrintWindow(window, dc, 3)) return -1;
                uint colour = GetPixel(dc, x, y);
                // CLR_INVALID.
                if (colour == 0xFFFFFFFF) return -1;
                return (int)(((colour & 0xFF) << 16) | (colour & 0xFF00) | ((colour >> 16) & 0xFF));
            }
            finally
            {
                SelectObject(dc, previous);
                DeleteObject(bitmap);
                DeleteDC(dc);
                ReleaseDC(IntPtr.Zero, screen);
            }
        }
    }

    // A change that the watch saw: what it was (connect, disconnect, lock,
    // unlock, cloak or uncloak), when, in milliseconds since the watch
    // started, and how long the frame log was then; once when it came, and
    // again, graced, once the grace period was over.
    public sealed class Change
    {
        public string Name;
        public bool Graced;
        public double Milliseconds;
        public long Length;
    }

    // A hidden window of the check, on a thread of its own, to which Windows
    // tells when the session changes (WTS), and DWM when it cloaks or
    // uncloaks the window of meiga (a WinEvent hook).
    public sealed class Watch : IDisposable
    {
        delegate IntPtr WindowProcedure(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);
        delegate void EventProcedure(IntPtr hook, uint e, IntPtr window, int objectId, int childId, uint thread, uint time);

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        struct WNDCLASSEXW
        {
            public int Size;
            public uint Style;
            public IntPtr Procedure;
            public int ClassExtra;
            public int WindowExtra;
            public IntPtr Instance;
            public IntPtr Icon;
            public IntPtr Cursor;
            public IntPtr Background;
            public string MenuName;
            public string ClassName;
            public IntPtr SmallIcon;
        }

        [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern ushort RegisterClassExW(ref WNDCLASSEXW windowClass);

        [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern IntPtr CreateWindowExW(uint extendedStyle, string className, string title, uint style, int x, int y, int width, int height, IntPtr parent, IntPtr menu, IntPtr instance, IntPtr parameter);

        [DllImport("user32.dll")]
        static extern IntPtr DefWindowProcW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);

        [DllImport("user32.dll")]
        static extern int GetMessageW(out MSG message, IntPtr window, uint first, uint last);

        [DllImport("user32.dll")]
        static extern IntPtr DispatchMessageW(ref MSG message);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        static extern bool DestroyWindow(IntPtr window);

        [DllImport("user32.dll")]
        static extern void PostQuitMessage(int code);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        static extern bool PostMessageW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);

        [DllImport("user32.dll")]
        static extern UIntPtr SetTimer(IntPtr window, UIntPtr id, uint milliseconds, IntPtr procedure);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        static extern bool KillTimer(IntPtr window, UIntPtr id);

        [DllImport("user32.dll")]
        static extern IntPtr SetWinEventHook(uint first, uint last, IntPtr module, EventProcedure procedure, uint process, uint thread, uint flags);

        [DllImport("user32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        static extern bool UnhookWinEvent(IntPtr hook);

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
        static extern IntPtr GetModuleHandleW(string name);

        [DllImport("wtsapi32.dll", SetLastError = true)]
        [return: MarshalAs(UnmanagedType.Bool)]
        static extern bool WTSRegisterSessionNotification(IntPtr window, uint flags);

        [DllImport("wtsapi32.dll")]
        [return: MarshalAs(UnmanagedType.Bool)]
        static extern bool WTSUnRegisterSessionNotification(IntPtr window);

        readonly string log;
        readonly IntPtr target;
        readonly uint grace;
        readonly Stopwatch clock = Stopwatch.StartNew();
        readonly List<Change> changes = new List<Change>();
        readonly ManualResetEventSlim ready = new ManualResetEventSlim();
        // The changes whose grace period is not over, by their timer: only
        // the thread of the window uses it.
        readonly Dictionary<ulong, Change> waiting = new Dictionary<ulong, Change>();
        WindowProcedure procedure;
        EventProcedure eventProcedure;
        Thread thread;
        IntPtr window;
        IntPtr hook;
        ulong nextTimer = 1;
        string failure;

        // Watches the session, and the window `target` of meiga, whose frame
        // log is `log`, with a grace period of `grace` milliseconds.
        public Watch(string log, IntPtr target, uint grace)
        {
            this.log = log;
            this.target = target;
            this.grace = grace;
        }

        public void Start()
        {
            thread = new Thread(Run);
            thread.IsBackground = true;
            thread.Start();
            if (!ready.Wait(10000)) throw new TimeoutException("The window of the watch did not start.");
            if (failure != null) throw new InvalidOperationException(failure);
        }

        public Change[] Changes()
        {
            lock (changes) return changes.ToArray();
        }

        long LogLength()
        {
            try
            {
                using (FileStream stream = new FileStream(log, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
                {
                    return stream.Length;
                }
            }
            catch (IOException)
            {
                return -1;
            }
        }

        void Add(string name, bool graced)
        {
            Change change = new Change();
            change.Name = name;
            change.Graced = graced;
            change.Milliseconds = clock.Elapsed.TotalMilliseconds;
            change.Length = LogLength();
            lock (changes) changes.Add(change);
            if (!graced)
            {
                ulong id = nextTimer++;
                waiting[id] = change;
                SetTimer(window, new UIntPtr(id), grace, IntPtr.Zero);
            }
        }

        void Run()
        {
            procedure = Procedure;
            eventProcedure = OnEvent;
            WNDCLASSEXW windowClass = new WNDCLASSEXW();
            windowClass.Size = Marshal.SizeOf(typeof(WNDCLASSEXW));
            windowClass.Procedure = Marshal.GetFunctionPointerForDelegate(procedure);
            windowClass.Instance = GetModuleHandleW(null);
            windowClass.ClassName = "meiga-check-away-" + Process.GetCurrentProcess().Id;
            if (RegisterClassExW(ref windowClass) == 0)
            {
                failure = "RegisterClassExW failed: error " + Marshal.GetLastWin32Error() + ".";
                ready.Set();
                return;
            }
            // WS_EX_TOOLWINDOW and WS_POPUP, never shown.
            window = CreateWindowExW(0x80, windowClass.ClassName, "meiga check-away", 0x80000000, 0, 0, 1, 1, IntPtr.Zero, IntPtr.Zero, windowClass.Instance, IntPtr.Zero);
            if (window == IntPtr.Zero)
            {
                failure = "CreateWindowExW failed: error " + Marshal.GetLastWin32Error() + ".";
                ready.Set();
                return;
            }
            // NOTIFY_FOR_THIS_SESSION.
            if (!WTSRegisterSessionNotification(window, 0))
            {
                failure = "WTSRegisterSessionNotification failed: error " + Marshal.GetLastWin32Error() + ".";
                DestroyWindow(window);
                ready.Set();
                return;
            }
            // EVENT_OBJECT_CLOAKED and EVENT_OBJECT_UNCLOAKED, out of context:
            // on this thread, with its messages. Of every process but this
            // one, as DWM raises them: OnEvent keeps the ones of the window
            // of meiga (WINEVENT_SKIPOWNPROCESS).
            hook = SetWinEventHook(0x8017, 0x8018, IntPtr.Zero, eventProcedure, 0, 0, 2);
            if (hook == IntPtr.Zero)
            {
                failure = "SetWinEventHook failed.";
                WTSUnRegisterSessionNotification(window);
                DestroyWindow(window);
                ready.Set();
                return;
            }
            ready.Set();
            MSG message;
            while (GetMessageW(out message, IntPtr.Zero, 0, 0) > 0)
            {
                DispatchMessageW(ref message);
            }
            UnhookWinEvent(hook);
        }

        IntPtr Procedure(IntPtr from, uint message, UIntPtr wParam, IntPtr lParam)
        {
            switch (message)
            {
                // WM_WTSSESSION_CHANGE.
                case 0x02B1:
                    string name = SessionChange(wParam.ToUInt64());
                    if (name != null) Add(name, false);
                    return IntPtr.Zero;
                // WM_TIMER: the grace period of a change is over.
                case 0x0113:
                    KillTimer(from, wParam);
                    Change change;
                    if (waiting.TryGetValue(wParam.ToUInt64(), out change))
                    {
                        waiting.Remove(wParam.ToUInt64());
                        Add(change.Name, true);
                    }
                    return IntPtr.Zero;
                // WM_CLOSE, from Dispose.
                case 0x0010:
                    WTSUnRegisterSessionNotification(from);
                    DestroyWindow(from);
                    return IntPtr.Zero;
                // WM_DESTROY.
                case 0x0002:
                    PostQuitMessage(0);
                    return IntPtr.Zero;
            }
            return DefWindowProcW(from, message, wParam, lParam);
        }

        static string SessionChange(ulong code)
        {
            switch (code)
            {
                // WTS_CONSOLE_CONNECT and WTS_REMOTE_CONNECT.
                case 1: case 3: return "connect";
                // WTS_CONSOLE_DISCONNECT and WTS_REMOTE_DISCONNECT.
                case 2: case 4: return "disconnect";
                // WTS_SESSION_LOCK and WTS_SESSION_UNLOCK.
                case 7: return "lock";
                case 8: return "unlock";
                default: return null;
            }
        }

        void OnEvent(IntPtr from, uint e, IntPtr hwnd, int objectId, int childId, uint thread, uint time)
        {
            // OBJID_WINDOW, of the window of meiga.
            if (objectId != 0 || hwnd != target) return;
            Add(e == 0x8017 ? "cloak" : "uncloak", false);
        }

        public void Dispose()
        {
            if (thread == null) return;
            PostMessageW(window, 0x0010, UIntPtr.Zero, IntPtr.Zero);
            thread.Join(5000);
            thread = null;
        }
    }
}
'@
}
$api = [Meiga.Tools.AwayCheck.Native]

# The keys of the chords: the Windows key, Ctrl, D, F4, and the arrows left
# and right.
$VK_LWIN = 0x5B
$VK_CONTROL = 0x11
$VK_D = 0x44
$VK_F4 = 0x73
$VK_LEFT = 0x25
$VK_RIGHT = 0x27

# The grace period after each change, in milliseconds: meiga learns it as the
# watch does, and draws nothing from then on.
$grace = 100

# How far two colours can be to be the same for the check: the largest
# difference of their channels.
$sameColour = 8

$consoles = 'OpenConsole.exe', 'conhost.exe'

$name = "meiga-check-away-$PID"
$work = Join-Path ([IO.Path]::GetTempPath()) $name
$appdata = Join-Path $work 'appdata'
$localappdata = Join-Path $work 'local'
$log = Join-Path $work 'frames.csv'
$script = Join-Path $work 'away.ps1'
Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
# An empty APPDATA gives meiga its default configuration, and its own
# LOCALAPPDATA, a session of its own (ADR 0049), which it does not restore.
$null = New-Item -ItemType Directory -Force -Path $appdata, $localappdata

# The script of the first tab: it hides the cursor, so that it never blinks,
# and writes the time every 100 ms. It sets the event <Name>-changed once it
# writes the first time, since PowerShell can take seconds to start; then,
# each time that the check sets the event <Name>-change, it clears the screen
# with another background colour, red or green, which the lines that come
# next keep, and sets <Name>-changed.
$program = @'
param([Parameter(Mandatory)][string]$Name)
$ErrorActionPreference = 'Stop'
$change = [Threading.EventWaitHandle]::OpenExisting("$Name-change")
$changed = [Threading.EventWaitHandle]::OpenExisting("$Name-changed")
$e = [char]27
$out = [Console]::Out
$out.Write("$e[?25l")
$out.WriteLine((Get-Date -Format 'HH:mm:ss.fff'))
$null = $changed.Set()
$colours = 41, 42
$next = 0
while ($true) {
    if ($change.WaitOne(100)) {
        $out.Write("$e[$($colours[$next])m$e[2J$e[H")
        $next = 1 - $next
        $null = $changed.Set()
    }
    $out.WriteLine((Get-Date -Format 'HH:mm:ss.fff'))
}
'@
Set-Content -LiteralPath $script -Value $program -Encoding utf8NoBOM
$change = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-change")
$changed = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-changed")

# As per monitor (v2), the same as meiga, the client area is in pixels.
$previousDpi = $api::SetThreadDpiAwarenessContext([IntPtr]::new(-4))

# Waits until $Condition is true, for $Seconds, or throws what $Failure says.
function Wait-For([scriptblock]$Condition, [scriptblock]$Failure, [int]$Seconds = $TimeoutSeconds) {
    $deadline = [DateTime]::UtcNow.AddSeconds($Seconds)
    while (-not (& $Condition)) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode): $(& $Failure)"
        }
        if ([DateTime]::UtcNow -gt $deadline) { throw (& $Failure) }
        Start-Sleep -Milliseconds 20
    }
}

# How long the frame log is now, in bytes.
function Get-LogLength {
    if (-not (Test-Path -LiteralPath $log)) { return 0 }
    $stream = [IO.File]::Open($log, 'Open', 'Read', 'ReadWrite, Delete')
    try { $stream.Length } finally { $stream.Dispose() }
}

# The lines of the frame log, without its header, with where each one starts
# and ends in the file. meiga writes each line at once, ended by a line feed.
function Get-Lines {
    if (-not (Test-Path -LiteralPath $log)) { return }
    $stream = [IO.File]::Open($log, 'Open', 'Read', 'ReadWrite, Delete')
    try { $text = [IO.StreamReader]::new($stream, [Text.Encoding]::ASCII).ReadToEnd() } finally { $stream.Dispose() }
    $offset = 0
    $header = $true
    foreach ($line in $text.Split("`n")) {
        $start = $offset
        $offset += $line.Length + 1
        # What comes after the last line feed: nothing, or half a line.
        if ($offset -gt $text.Length) { break }
        if ($header) {
            $header = $false
            continue
        }
        $fields = $line.Split(',')
        [pscustomobject]@{
            Start = $start
            End = $offset
            Number = [int]$fields[0]
            Kind = $fields[2]
            Width = [long]$fields[5]
            Height = [long]$fields[6]
            Pixels = [long]$fields[8]
            Full = [long]$fields[8] -gt 0 -and [long]$fields[8] -eq [long]$fields[5] * [long]$fields[6]
            Areas = $fields[11]
        }
    }
}

function Show-Lines($Lines) {
    $Lines | Format-Table Number, Kind, Width, Height, Pixels, Areas -AutoSize | Out-Host
}

# Throws if meiga has ended.
function Assert-Running([string]$What) {
    if ($process.HasExited) {
        throw "$What, $exe ended with exit code $($process.ExitCode)."
    }
}

# Checks that the window of meiga answers within 2 s.
function Assert-Answers([string]$What) {
    Assert-Running $What
    if (-not $api::Answers($window, 2000)) {
        throw "$What, the window of $exe did not answer within 2 s."
    }
}

# The consoles of the tabs.
function Get-Consoles {
    @(Get-CimInstance Win32_Process -Filter "ParentProcessId = $($process.Id)" | Where-Object Name -In $consoles)
}

# Tries to make the window of meiga the foreground window, so that the keys
# of the chords reach Windows even if the foreground window runs as
# administrator and the check does not. Windows lets only the process of the
# foreground window do it, or one whose thread shares the input of the thread
# of that window (AttachThreadInput), as this one does for a moment; and not
# even then while the user works at the computer, which does not stop the
# chords otherwise. AttachThreadInput needs a message queue, which
# PeekMessageW creates.
function Set-Foreground {
    $foreground = $api::GetForegroundWindow()
    if ($foreground -eq $window) { return }
    $message = [Meiga.Tools.AwayCheck.MSG]::new()
    $null = $api::PeekMessageW([ref]$message, [IntPtr]::Zero, 0, 0, 0)
    $owner = [uint32]0
    $other = if ($foreground -ne [IntPtr]::Zero) { $api::GetWindowThreadProcessId($foreground, [ref]$owner) } else { [uint32]0 }
    $own = $api::GetCurrentThreadId()
    $shared = $other -ne 0 -and $other -ne $own -and $api::AttachThreadInput($own, $other, $true)
    try {
        $null = $api::SetForegroundWindow($window)
    }
    finally {
        if ($shared) { $null = $api::AttachThreadInput($own, $other, $false) }
    }
}

# Presses the keys of a chord, such as Win+Ctrl+D.
function Send-Chord([byte[]]$Keys) {
    $api::Chord($Keys)
}

# Waits until the watch writes down the change $Name, after its first $After
# changes, and returns it; graced, once its grace period is over. Otherwise
# throws what $Failure says.
function Wait-Change([string]$Name, [int]$After, [string]$Failure, [switch]$Graced, [int]$Seconds = $TimeoutSeconds) {
    $script:found = $null
    Wait-For {
        $script:found = @($watch.Changes() | Select-Object -Skip $After |
                Where-Object { $_.Name -eq $Name -and $_.Graced -eq $Graced.IsPresent }) | Select-Object -First 1
        $null -ne $found
    } { $Failure } $Seconds
    $found
}

# How far two colours, as RRGGBB, are: the largest difference of their
# channels.
function Get-ColourDistance([string]$One, [string]$Other) {
    $a = [Convert]::ToInt32($One, 16)
    $b = [Convert]::ToInt32($Other, 16)
    $largest = 0
    foreach ($shift in 16, 8, 0) {
        $largest = [Math]::Max($largest, [Math]::Abs((($a -shr $shift) -band 0xFF) - (($b -shr $shift) -band 0xFF)))
    }
    $largest
}

# The colour of the terminal, as the window paints it, as RRGGBB: on the right
# of the lines of the script, below the middle, where only the background is.
function Get-TerminalColour {
    $client = [Meiga.Tools.AwayCheck.RECT]::new()
    if (-not $api::GetClientRect($window, [ref]$client)) {
        throw "Could not read the size of the window of $exe."
    }
    '{0:X6}' -f $api::ClientPixel($window, [int]($client.Right * 0.7), [int]($client.Bottom * 0.6))
}

# Tells the script of the first tab to clear the screen with its other
# background colour, and waits until it has written it.
function Set-Colour([string]$What) {
    $null = $change.Set()
    if (-not $changed.WaitOne($TimeoutSeconds * 1000)) {
        Assert-Running $What
        throw "$What, the script of the first tab did not clear the screen with another colour within $TimeoutSeconds s."
    }
}

# Waits until the window shows, in the terminal, another colour than $Before,
# the same twice in a row 100 ms apart, and returns it.
function Wait-NewColour([string]$Before, [string]$What) {
    $script:seen = ''
    Wait-For {
        $now = Get-TerminalColour
        $stable = $now -eq $seen -and (Get-ColourDistance $now $Before) -gt $sameColour
        $script:seen = $now
        if (-not $stable) { Start-Sleep -Milliseconds 100 }
        $stable
    } { "$What, the window did not show another colour than $Before in its terminal: it shows $seen." }
    $seen
}

# Waits until the window shows, in the terminal, the colour $Expected.
function Assert-Colour([string]$Expected, [string]$What) {
    $script:seen = ''
    Wait-For {
        $script:seen = Get-TerminalColour
        (Get-ColourDistance $seen $Expected) -le $sameColour
    } { "$What, the window shows $seen in its terminal, and not $Expected, the colour with which the script of the first tab cleared the screen while the user could not see it." }
}

# Checks that meiga draws what the script of the first tab writes: some
# frames within 1 s.
function Assert-Drawing([string]$What) {
    $from = Get-LogLength
    Start-Sleep -Seconds 1
    $frames = @(Get-Lines | Where-Object { $_.Start -ge $from -and $_.Kind -eq 'frame' })
    if ($frames.Count -lt 3) {
        throw "$What, meiga drew $($frames.Count) frames in 1 s, and the check needs it to draw what the script of the first tab writes."
    }
}

# While the user cannot see the window, from $Hidden, a length of the log a
# grace period after the change: the script of the first tab clears the
# screen with another colour, and keeps writing; meiga keeps running,
# answers, and draws nothing for 2 s. Returns the length of the log then.
function Assert-Hidden([long]$Hidden, [string]$What) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    Set-Colour $What
    while ($clock.ElapsedMilliseconds -lt 2000) {
        Assert-Running $What
        Start-Sleep -Milliseconds 100
    }
    Assert-Answers $What
    $end = Get-LogLength
    $drawn = @(Get-Lines | Where-Object { $_.Start -ge $Hidden -and $_.End -le $end -and $_.Kind -in 'frame', 'compose' })
    if ($drawn.Count -gt 0) {
        Show-Lines $drawn
        throw "$What, meiga drew $($drawn.Count) frames or compositions in 2 s, instead of none."
    }
    $end
}

# Once the user can see the window again, from $Back, a length of the log
# then: meiga composes the whole window once, and paints it whole, and then
# draws again what the script of the first tab writes. From $Hidden, a length
# of the log a grace period after the change, until then, it draws nothing
# but the paints that Windows asks for.
function Assert-Revealed([long]$Hidden, [long]$Back, [string]$What) {
    $script:after = @()
    Wait-For {
        $script:after = @(Get-Lines | Where-Object Start -GE $Hidden)
        $compose = [Array]::FindIndex([object[]]$after, [Predicate[object]] { param($line) $line.Kind -eq 'compose' })
        $compose -ge 0 -and
        @($after | Select-Object -Skip ($compose + 1) | Where-Object Kind -EQ 'frame').Count -gt 0 -and
        @($after | Select-Object -Skip ($compose + 1) | Where-Object { $_.Kind -eq 'paint' -and $_.Full }).Count -gt 0
    } {
        Show-Lines $after
        "$What, meiga did not compose the whole window, paint it whole and draw again within $TimeoutSeconds s."
    }
    $compose = [Array]::FindIndex([object[]]$after, [Predicate[object]] { param($line) $line.Kind -eq 'compose' })
    $before = @($after | Select-Object -First $compose | Where-Object Kind -EQ 'frame')
    $first = $after[$compose]
    $next = @($after | Select-Object -Skip ($compose + 1))
    $firstFrame = [Array]::FindIndex([object[]]$next, [Predicate[object]] { param($line) $line.Kind -eq 'frame' })
    $more = @($next | Select-Object -First $firstFrame | Where-Object Kind -EQ 'compose')
    if ($before.Count -gt 0 -or -not $first.Full -or $first.Start -lt $Back -or $more.Count -gt 0) {
        Show-Lines $after
        if ($before.Count -gt 0) { throw "$What, meiga drew $($before.Count) frames before it composed the whole window." }
        if (-not $first.Full) { throw "$What, meiga composed $($first.Pixels) pixels of the window, and not all of it." }
        if ($first.Start -lt $Back) { throw "$What, meiga composed the whole window before the user could see it again." }
        throw "$What, meiga composed the whole window $($more.Count + 1) times before it drew again, instead of once."
    }
    Assert-Answers $What
}

# Back to the virtual desktop of the window: Win+Ctrl+F4 closes the one that
# Win+Ctrl+D opened, and shows the one on its left, which is the one of the
# window, unless the user had more on its right; then Win+Ctrl+Left, and
# Win+Ctrl+Right, find it.
function Restore-Desktop {
    Send-Chord $VK_LWIN, $VK_CONTROL, $VK_F4
    $deadline = [DateTime]::UtcNow.AddSeconds(3)
    while ([DateTime]::UtcNow -lt $deadline) {
        if (-not $api::IsCloaked($window)) { return }
        Start-Sleep -Milliseconds 50
    }
    foreach ($arrow in $VK_LEFT, $VK_RIGHT) {
        for ($i = 0; $i -lt 10; $i++) {
            Send-Chord $VK_LWIN, $VK_CONTROL, $arrow
            Start-Sleep -Milliseconds 500
            if (-not $api::IsCloaked($window)) { return }
        }
    }
    throw 'Could not go back to the virtual desktop of the window.'
}

# Disconnects the session, as the Remote Desktop does when its client
# closes.
function Disconnect-Session([string]$What) {
    $output = & (Join-Path $env:SystemRoot 'System32\tsdiscon.exe') 2>&1
    if ($LASTEXITCODE -ne 0) {
        throw "$What, tsdiscon ended with exit code ${LASTEXITCODE}: $($output -join ' ')"
    }
}

# The command line of meiga: its frame log, a group of 9 tabs, and the script
# for the first tab.
$info = [Diagnostics.ProcessStartInfo]::new($Path)
$info.UseShellExecute = $false
$info.WorkingDirectory = $work
$info.Environment['APPDATA'] = $appdata
$info.Environment['LOCALAPPDATA'] = $localappdata
foreach ($argument in '--trace-frames', $log, '--group', 'away', 'blue', '9', '--', 'pwsh', '-NoLogo', '-NoProfile',
    '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', $script, '-Name', $name) {
    $info.ArgumentList.Add($argument)
}
$process = $null
$window = [IntPtr]::Zero
$watch = $null
# Whether the check took the user to another virtual desktop, and did not
# bring them back yet.
$desktop = $false
# Whether the check locked the session, and did not see it unlocked yet.
$locked = $false
$passed = $false
try {
    $process = [Diagnostics.Process]::Start($info)
    Wait-For {
        $process.Refresh()
        $process.MainWindowHandle -ne [IntPtr]::Zero
    } { "$exe did not open its window." }
    $window = $process.MainWindowHandle
    Wait-For { (Get-Consoles).Count -ge 10 } { "$exe did not open its 10 tabs: it has $((Get-Consoles).Count) consoles." }
    if (-not $changed.WaitOne($TimeoutSeconds * 1000)) {
        Assert-Running 'At the start'
        throw "The script of the first tab did not start writing within $TimeoutSeconds s."
    }
    $watch = [Meiga.Tools.AwayCheck.Watch]::new($log, $window, [uint32]$grace)
    $watch.Start()
    Set-Foreground
    Assert-Drawing 'With its 10 tabs'

    # The two background colours of the script of the first tab, as the
    # window paints them, while the user can see it: red, and then green.
    $start = Get-TerminalColour
    Set-Colour 'At the start'
    $red = Wait-NewColour $start 'Once the script cleared the screen with red'
    Set-Colour 'At the start'
    $green = Wait-NewColour $red 'Once the script cleared the screen with green'
    Write-Host "OK: meiga has 10 tabs, and draws what the script of the first one writes; it cleared the screen with red, $red, and then with green, $green."

    # 1. Another virtual desktop.
    Set-Foreground
    $from = $watch.Changes().Count
    $desktop = $true
    Send-Chord $VK_LWIN, $VK_CONTROL, $VK_D
    $cloak = Wait-Change 'cloak' $from 'Win+Ctrl+D did not take the user to another virtual desktop: DWM did not cloak the window.' -Graced
    $back = Assert-Hidden $cloak.Length 'On another virtual desktop'
    Restore-Desktop
    $desktop = $false
    Assert-Revealed $cloak.Length $back 'Back on the virtual desktop of the window'
    Assert-Colour $red 'Back on the virtual desktop of the window'
    Write-Host 'OK: while the window is on another virtual desktop, meiga keeps running, answers, and draws nothing for 2 s, while the script of the first tab clears the screen with red; back on its virtual desktop, meiga composes the whole window once, with red, paints it whole, and draws again.'

    if ($env:GITHUB_ACTIONS -eq 'true') {
        # 2. The session locked, and then disconnected, which the runner
        # connects again and unlocks.
        $from = $watch.Changes().Count
        if (-not $api::LockWorkStation()) {
            throw "LockWorkStation failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
        }
        $locked = $true
        $lock = Wait-Change 'lock' $from 'LockWorkStation did not lock the session.' -Graced
        $back = Assert-Hidden $lock.Length 'With the session locked'
        $from = $watch.Changes().Count
        Disconnect-Session 'With the session locked'
        $null = Wait-Change 'unlock' $from 'Once tsdiscon disconnected the locked session, the runner did not connect it again, unlocked.' -Seconds (3 * $TimeoutSeconds)
        $locked = $false
        Assert-Revealed $lock.Length $back 'Once the session was unlocked'
        Assert-Colour $green 'Once the session was unlocked'
        Write-Host 'OK: while the session is locked, meiga keeps running, answers, and draws nothing for 2 s, while the script of the first tab clears the screen with green; once the session is disconnected, and connected again unlocked, meiga composes the whole window once, with green, paints it whole, and draws again.'

        # 3. The session disconnected, which the runner connects again at
        # once: meiga draws nothing until it is.
        Assert-Drawing 'Before the session was disconnected'
        $from = $watch.Changes().Count
        Disconnect-Session 'With the session connected'
        $disconnect = Wait-Change 'disconnect' $from 'tsdiscon did not disconnect the session.'
        $graced = Wait-Change 'disconnect' $from 'tsdiscon did not disconnect the session.' -Graced
        $connect = Wait-Change 'connect' $from 'Once tsdiscon disconnected the session, the runner did not connect it again.' -Seconds (3 * $TimeoutSeconds)
        $null = Wait-Change 'unlock' $from 'Once the runner connected the session again, it did not unlock it.' -Seconds (3 * $TimeoutSeconds)
        $away = [int]($connect.Milliseconds - $disconnect.Milliseconds)
        if ($connect.Milliseconds -lt $graced.Milliseconds) {
            throw "The runner connected the session again $away ms after tsdiscon disconnected it, within the grace period of $grace ms: too soon to check what meiga drew meanwhile."
        }
        Assert-Revealed $graced.Length $connect.Length 'Once the session was connected again'
        Assert-Colour $green 'Once the session was connected again'
        Write-Host "OK: while the session is disconnected, $away ms, meiga draws nothing; once the runner connects it again, unlocked, meiga composes the whole window once, paints it whole, and draws again."
    }
    else {
        Write-Host 'Not checked here, only on GitHub Actions: the session locked, and disconnected. The check would lock or disconnect the session of the user.'
    }

    Assert-Running 'At the end'
    if ((Get-Consoles).Count -lt 10) {
        throw "At the end, $exe has $((Get-Consoles).Count) consoles instead of 10: the programs of some tabs ended."
    }
    $passed = $true
}
finally {
    # If a check failed on the other virtual desktop: back to the one of the
    # window, which is still cloaked; never otherwise, so as not to close a
    # desktop of the user.
    if ($desktop -and $process -and -not $process.HasExited -and $api::IsCloaked($window)) {
        try { Restore-Desktop }
        catch { Write-Host "Could not go back to the virtual desktop of the window: $($_.Exception.Message)" }
    }
    # If a check failed while the session was locked: tsdiscon disconnects
    # it, and the runner connects it again, unlocked, as in case 2, for what
    # runs after the check.
    if ($locked) {
        try {
            $from = $watch.Changes().Count
            Disconnect-Session 'Once a check failed with the session locked'
            $deadline = [DateTime]::UtcNow.AddSeconds(3 * $TimeoutSeconds)
            while (@($watch.Changes() | Select-Object -Skip $from | Where-Object Name -EQ 'unlock').Count -eq 0) {
                if ([DateTime]::UtcNow -gt $deadline) { throw 'the runner did not connect it again, unlocked.' }
                Start-Sleep -Milliseconds 100
            }
        }
        catch { Write-Host "Could not unlock the session: $($_.Exception.Message)" }
    }
    if ($watch) { $watch.Dispose() }
    if ($process) {
        if (-not $process.HasExited) {
            # With the programs of its tabs, and their consoles: with 10
            # tabs, its window would ask before closing.
            try { $process.Kill($true) }
            catch { Write-Host "Could not end $exe and the programs of its tabs: $($_.Exception.Message)" }
            $null = $process.WaitForExit($TimeoutSeconds * 1000)
        }
        $process.Dispose()
    }
    $change.Dispose()
    $changed.Dispose()
    $null = $api::SetThreadDpiAwarenessContext($previousDpi)
    if ($passed) {
        # The programs of the tabs, whose folder this is, end a moment after
        # meiga.
        $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
        while ((Test-Path -LiteralPath $work) -and [DateTime]::UtcNow -lt $deadline) {
            Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
            if (Test-Path -LiteralPath $work) { Start-Sleep -Milliseconds 100 }
        }
    }
    if (Test-Path -LiteralPath $work) {
        Write-Host "Kept $work"
    }
}
