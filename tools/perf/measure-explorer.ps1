<#
.SYNOPSIS
Measures the panel of the explorer of meiga.exe from a key to its frame, and
what meiga uses while it waits with the panel open and after closing it: the
measurement kit of subphase 5.7, the performance gate of the explorer.

.DESCRIPTION
Starts the release meiga.exe with its frame log (--trace-frames), drawing
also while nobody can see its window (--draw-unseen), and posts its keys to
the window as messages, never with SendInput, so that it works with the
session of Remote Desktop disconnected too. Each time goes from the
moment that a key is posted to the moment that this script reads the line
of the frame that shows its result: an upper bound, which includes reading
the log, as in the gate of subphase 2.10. Each unit starts meiga anew and,
but for idle, does a round that it does not count before its -Rounds
rounds; the results are their median, their 95th percentile and the highest
one, against the budget of its subphase:

- open: in a folder of 5 000 entries made up in the temporary folder (500
  folders and 4 500 files, with the names of the benchmark of the listing),
  Ctrl+Shift+E while the explorer shows another folder, which opens the
  panel without entries, up to the frame that draws them; F5, which reads
  the folder again, up to the frame of its entries; and, after Esc closed
  the panel, Ctrl+Shift+E again, up to its first frame, with the entries
  that the panel kept. Budgets: 50 ms (subphase 5.1), and 16 ms to open it
  again (subphase 5.7).
- filter: in that folder, the keys of a few typings of the benchmark of the
  filter, each up to its frame, with a pause after each one: a word letter
  by letter, without its accent, which the keys of any layout write
  (cancion), Backspace back to nothing, a letter that most names have (e),
  letters that no name has (zqzq), and a paste (Ctrl+V). Of each typing,
  its slowest key in each round. Budget: 16 ms per key (subphase 5.3).
- search: below -Repos, each of -Names pasted, after F5 starts a new walk,
  and typed, a key every 100 ms, up to the first frame that shows entries
  found below the folder. Of a typed name, its slowest key, up to its first
  entries or, if the next key came before them, up to the first ones of a
  later key. A name that no entry has gives the end of its search instead,
  without a budget. Budget: 100 ms (subphase 5.4). Left out, with a message,
  if -Repos does not exist.
- wsl-open, wsl-filter and wsl-search: the same three through 9P, in the
  first distribution of WSL that meiga finds, the default one first: a
  folder of 5 000 entries made in its /var/tmp through \\wsl.localhost, and
  removed at the end, and the search below /usr. The same budgets, with the
  distribution started, but in the search, where only the first of -Names,
  near the folder, has one: the names deep below take seconds through 9P,
  and the limit of 5 s of the walk bounds them (subphase 5.7, ADR 0043).
- idle: -Rounds rounds, each in a new meiga: its private memory before the
  panel opens, with it open on the 5 000 entries, after a search below
  -Repos, and some seconds after closing it, also over the one before; and,
  over -IdleSeconds, with the panel open after that search, once the caret
  of the filter stopped blinking (the caret timeout of Windows), and after
  closing it: its wake-ups per second (the context switches of its threads,
  of the thread of its window, and of the threads of the explorer, named
  folder reader and folder search), its processor, the frames that it drew,
  its threads, and the ones of the explorer. Nothing of meiga should wake,
  and no thread should read or search once the panel is closed. Budgets
  (subphase 5.7, ADR 0043): no wake-up of the window nor of the explorer,
  no frame and 0.0 % of a core (below 0.05), no thread of the explorer
  after closing the panel; and over the memory before: below 1 MB with the
  panel open, 20 MB after a search, which stops at 100 000 names, and 3 MB
  after closing it. The other threads of meiga are of Windows, as its
  thread pool, which ends its workers some seconds after a search: their
  wake-ups count only in the ones of meiga, without a budget.

meiga draws at most one frame per interval, 33 ms in a session of Remote
Desktop and 17 ms in a local one (ADR 0017), and a change that draws
nothing, as F5 until the entries come, counts as a frame too: what comes
less than an interval after a frame waits for the next one.

How it knows the frame of each step from the log, which says which areas
each frame presented, and from the places of the parts of the panel, which
it computes as meiga lays them out (ADR 0038), as tools/check-explorer.ps1
does:

- the entries of a folder come in a frame that draws all of the panel. The
  key that opens the panel draws it at once, so its entries are in the last
  frame over all of it; F5 draws nothing until they come. A folder that
  takes more than 0.3 s to read says "Reading..." first, over all of the
  panel too, and then the script waits for the frame of its entries;
- the frame of a key is the first one that meiga started after the key, in
  its clock, which the script relates to its own with the lines that it
  read as soon as meiga wrote them;
- each change of the filter drops what the search had found, and its frame
  draws the filter and the list; afterwards, the search draws the list only
  when it brings entries found below the folder: when it only counts them,
  it draws the row of the filter, as the caret does. So the first frame
  after the one of the key that draws in the list shows entries found
  below, or, for a name that no entry has, the end of the search ("No
  matching entries."): the script tells them apart by moving the pointer
  over the first row then, which only an entry highlights. While the search
  draws, meiga draws at most one frame per interval, so the frame of a key
  can come with the timer of meiga, an interval later, with the first
  entries already in it: the script types each key once an interval went by
  since the last frame that it saw, when it can, and for a key whose frame
  came with the timer anyway, it counts the next frame that draws in the
  list, an upper bound, and notes what the slowest keys would be if that
  frame of the key had them.

How to run it: start it, and disconnect Remote Desktop, or lock the
session. It builds target\release\meiga.exe with cargo build --release -p
meiga if it is not there.

  pwsh -File .\tools\perf\measure-explorer.ps1 -Away

With -Away, each unit waits until the session has been disconnected or
locked for 60 s, and if it connects or unlocks again meanwhile, the unit
stops at once and runs again later: measure.log says where it is. Without
-Away, the units run at once, which is for testing: then the numbers are
only as good as the machine is quiet.

meiga gets an APPDATA and a LOCALAPPDATA of its own in the temporary
folder, whose config.toml makes its default profile a PowerShell that reads
nothing and only tells meiga its folder (OSC 9;9), with -NoProfile and
-NonInteractive, so that PSReadLine does not load, and with its history in
a file of the measurement if it ever did: the settings, the histories and
the installed meiga of the user are never touched. Before each start, the
measurement deletes the session that the last meiga saved there, which meiga
would restore (ADR 0050). The units that paste
use the clipboard: each one keeps its text when it starts, once nobody is
at the session, and puts it back when it ends, also when it is disturbed
or fails, unless somebody copied something else meanwhile, which stays. If
the clipboard has something else than a plain text, as an image, files or
the formats of a rich text, which it could not put back, or a text that
its program keeps out of the clipboard history, as a password, which it
clears later, or if another program keeps it open, the unit leaves out its
pastes. Its texts, and the one that it puts back, go with the format that
keeps them out of the clipboard history of Windows and of the cloud
clipboard, and with a mark of its own, which tells them apart from the
ones of other programs. At the end, also after an error, it closes meiga
and removes the folders that it made.

The results go to .perf\explorer\<yyyyMMdd-HHmmss>\ in the repository:
summary.csv and summary.json, with the table that the script shows and its
notes; the samples of each unit as CSV (open, filter, search and its keys,
the same of wsl, and the points and the windows of idle); the frame logs of
meiga; and measure.log. Numbers use a dot as the decimal separator. The
exit code is 0 also when a number is over its budget, which is for the
owner to judge, and 1 only if something could not be measured.

.PARAMETER Path
The meiga.exe to measure. Defaults to target\release\meiga.exe.

.PARAMETER Rounds
How many rounds each unit counts, after one that it does not count.

.PARAMETER Repos
The folder to search below. Defaults to source\repos in the home folder.

.PARAMETER Names
The names that the search looks for, pasted and typed: by default one that
a few entries have near the folder (readme), one that many entries have
deep below it (mod.rs), and one that no entry has (zqzq).

.PARAMETER Unit
The units to run: All, or some of Open, Filter, Search, Wsl and Idle.

.PARAMETER Away
Run each unit only while the session is disconnected or locked.

.PARAMETER IdleSeconds
How long each window of the idle unit lasts.

.EXAMPLE
pwsh -File .\tools\perf\measure-explorer.ps1 -Away

.EXAMPLE
pwsh -File .\tools\perf\measure-explorer.ps1 -Rounds 1 -Unit Open, Filter
#>
[CmdletBinding()]
param(
    [string]$Path,

    [ValidateRange(1, 1000)]
    [int]$Rounds = 11,

    [string]$Repos,

    [ValidateNotNullOrEmpty()]
    [string[]]$Names = @('readme', 'mod.rs', 'zqzq'),

    [ValidateSet('All', 'Open', 'Filter', 'Search', 'Wsl', 'Idle')]
    [string[]]$Unit = 'All',

    [switch]$Away,

    [ValidateRange(5, 600)]
    [int]$IdleSeconds = 20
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

if (-not [Environment]::Is64BitProcess) {
    throw 'This script reads structures of 64-bit Windows: run it in a 64-bit PowerShell.'
}
foreach ($name in $Names) {
    if ($name -notmatch '^[^\x00-\x1f\x7f]+$') {
        throw "The name '$name' is empty or has a control character."
    }
}

# Not in param(): there, Windows PowerShell 5.1 leaves $PSScriptRoot empty and
# fails before the check above.
$repository = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..\..'))
$build = -not $Path
if (-not $Path) {
    $Path = Join-Path $repository 'target\release\meiga.exe'
}
$Path = [IO.Path]::GetFullPath($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path))
if (-not $Repos) {
    $Repos = Join-Path $HOME 'source\repos'
}
$Repos = [IO.Path]::GetFullPath($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Repos))
if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
    if (-not $build) {
        throw "$Path does not exist."
    }
    Write-Host "$Path does not exist: building it with cargo build --release -p meiga."
    Push-Location -LiteralPath $repository
    try {
        & cargo build --release -p meiga
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build --release -p meiga failed with exit code $LASTEXITCODE."
        }
    }
    finally {
        Pop-Location
    }
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
        throw "cargo build --release -p meiga did not make $Path."
    }
}

# The Win32 calls, the clock, the reader of the frame log and the snapshots
# of the processes, in C#: they run while meiga draws, so they spin or wait
# without the overhead of PowerShell.
if (-not ('MeigaExplorerKit.Native' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace MeigaExplorerKit
{
    // A rectangle of the client area of the window, from its left and top,
    // included, to its right and bottom, excluded.
    public struct Box
    {
        public static readonly Box Empty = new Box(0, 0, 0, 0);
        public int Left, Top, Right, Bottom;

        public Box(int left, int top, int right, int bottom)
        {
            Left = left; Top = top; Right = right; Bottom = bottom;
        }

        public bool IsEmpty { get { return Right <= Left || Bottom <= Top; } }

        public bool Contains(Box other)
        {
            return other.Left >= Left && other.Top >= Top && other.Right <= Right && other.Bottom <= Bottom;
        }

        public bool Intersects(Box other)
        {
            return other.Left < Right && other.Right > Left && other.Top < Bottom && other.Bottom > Top;
        }

        // As the frame log writes an area: left, top, width and height.
        public override string ToString()
        {
            return string.Format(CultureInfo.InvariantCulture, "{0} {1} {2} {3}", Left, Top, Right - Left, Bottom - Top);
        }
    }

    // The clock of the script, in milliseconds: the times of the posts and
    // of the lines read from the frame log.
    public static class Clock
    {
        static readonly long origin = Stopwatch.GetTimestamp();
        public static double Ms { get { return (Stopwatch.GetTimestamp() - origin) * 1000.0 / Stopwatch.Frequency; } }
    }

    // Somebody came back to the session while a unit ran with -Away.
    public sealed class DisturbedException : Exception
    {
        public DisturbedException(string message) : base(message) { }
    }

    // With -Away: the state of the session when a unit started, which has to
    // stay until it ends. Check throws a DisturbedException once it changed,
    // looking at most every 250 ms.
    public static class Guard
    {
        static bool armed;
        static int connect, locked;
        static double last;

        public static void Arm(int connectState, int lockState)
        {
            connect = connectState; locked = lockState; last = Clock.Ms; armed = true;
        }

        public static void Disarm() { armed = false; }

        public static void Check()
        {
            if (!armed) return;
            double now = Clock.Ms;
            if (now - last < 250) return;
            last = now;
            int connectNow = Native.ConnectState(), lockNow = Native.LockState();
            if (connectNow == connect && lockNow == locked) return;
            armed = false;
            throw new DisturbedException(string.Format(CultureInfo.InvariantCulture,
                "the session changed: connect state {0} -> {1}, lock state {2} -> {3}", connect, connectNow, locked, lockNow));
        }
    }

    public static class Native
    {
        delegate bool EnumWindowsProc(IntPtr window, IntPtr parameter);

        [StructLayout(LayoutKind.Sequential)] struct RECT { public int Left, Top, Right, Bottom; }
        [StructLayout(LayoutKind.Sequential)] struct POINT { public int X, Y; }
        [StructLayout(LayoutKind.Sequential)]
        struct MSG { public IntPtr Window; public uint Message; public IntPtr WParam, LParam; public uint Time; public POINT Point; public uint Private; }
        [StructLayout(LayoutKind.Sequential)]
        struct FILETIME { public uint Low, High; public ulong Value { get { return ((ulong)High << 32) | Low; } } }

        [DllImport("user32.dll")] static extern bool EnumWindows(EnumWindowsProc callback, IntPtr parameter);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassNameW(IntPtr window, StringBuilder name, int max);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr window, StringBuilder text, int max);
        [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
        [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
        [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
        [DllImport("user32.dll")] static extern bool PeekMessageW(out MSG message, IntPtr window, uint first, uint last, uint remove);
        [DllImport("user32.dll", SetLastError = true)] static extern bool AttachThreadInput(uint thread, uint to, bool attach);
        [DllImport("user32.dll", SetLastError = true)] static extern bool SetKeyboardState(byte[] state);
        [DllImport("user32.dll", SetLastError = true)] static extern bool PostMessageW(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);
        [DllImport("user32.dll")] public static extern IntPtr GetKeyboardLayout(uint thread);
        [DllImport("user32.dll")] public static extern uint MapVirtualKeyExW(uint code, uint type, IntPtr layout);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern short VkKeyScanExW(char character, IntPtr layout);
        [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
        [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr window, out RECT rect);
        [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out RECT rect);
        [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr window, ref POINT point);
        [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr window);
        [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr window);
        [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr window);
        [DllImport("user32.dll")] public static extern int GetSystemMetricsForDpi(int index, uint dpi);
        [DllImport("user32.dll")] public static extern int GetSystemMetrics(int index);
        [DllImport("user32.dll", SetLastError = true)] public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);
        [DllImport("user32.dll")] public static extern uint GetCaretBlinkTime();
        [DllImport("user32.dll")] static extern bool SystemParametersInfoW(uint action, uint parameter, ref uint value, uint flags);
        [DllImport("user32.dll")] static extern int CountClipboardFormats();
        [DllImport("user32.dll")] static extern bool OpenClipboard(IntPtr owner);
        [DllImport("user32.dll")] static extern bool EmptyClipboard();
        [DllImport("user32.dll")] static extern bool CloseClipboard();
        [DllImport("user32.dll")] static extern IntPtr GetClipboardData(uint format);
        [DllImport("user32.dll")] static extern uint EnumClipboardFormats(uint format);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClipboardFormatNameW(uint format, StringBuilder name, int max);
        [DllImport("user32.dll")] static extern IntPtr SetClipboardData(uint format, IntPtr memory);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern uint RegisterClipboardFormatW(string name);
        [DllImport("kernel32.dll")] static extern IntPtr GlobalAlloc(uint flags, UIntPtr bytes);
        [DllImport("kernel32.dll")] static extern IntPtr GlobalLock(IntPtr memory);
        [DllImport("kernel32.dll")] static extern bool GlobalUnlock(IntPtr memory);
        [DllImport("kernel32.dll")] static extern UIntPtr GlobalSize(IntPtr memory);
        [DllImport("kernel32.dll")] static extern IntPtr GlobalFree(IntPtr memory);
        [DllImport("kernel32.dll")] static extern bool GetSystemTimes(out FILETIME idle, out FILETIME kernel, out FILETIME user);
        [DllImport("wtsapi32.dll")] static extern bool WTSQuerySessionInformationW(IntPtr server, int session, int infoClass, out IntPtr buffer, out int bytes);
        [DllImport("wtsapi32.dll")] static extern void WTSFreeMemory(IntPtr memory);
        [DllImport("kernel32.dll", SetLastError = true)] static extern IntPtr OpenThread(uint access, bool inherit, uint thread);
        [DllImport("kernel32.dll", SetLastError = true)] static extern uint SuspendThread(IntPtr thread);
        [DllImport("kernel32.dll")] static extern uint ResumeThread(IntPtr thread);
        [DllImport("kernel32.dll", SetLastError = true)] static extern bool GetThreadContext(IntPtr thread, IntPtr context);
        [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
        [DllImport("kernel32.dll")] static extern int GetThreadDescription(IntPtr thread, out IntPtr description);
        [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr memory);

        static string ClassOf(IntPtr window)
        {
            var name = new StringBuilder(256);
            GetClassNameW(window, name, name.Capacity);
            return name.ToString();
        }

        public static string TitleOf(IntPtr window)
        {
            var text = new StringBuilder(1024);
            GetWindowTextW(window, text, text.Capacity);
            return text.ToString();
        }

        // The visible top-level windows of a process, of a class.
        public static IntPtr[] WindowsOf(int process, string className)
        {
            var found = new List<IntPtr>();
            EnumWindows((window, unused) =>
            {
                uint owner;
                GetWindowThreadProcessId(window, out owner);
                if (owner == (uint)process && IsWindowVisible(window) && ClassOf(window) == className) found.Add(window);
                return true;
            }, IntPtr.Zero);
            return found.ToArray();
        }

        // The title of a message box of a process, or null.
        public static string DialogOf(int process)
        {
            IntPtr[] boxes = WindowsOf(process, "#32770");
            return boxes.Length > 0 ? TitleOf(boxes[0]) : null;
        }

        // Gives this thread a message queue and shares its input with the
        // thread of the window, whose key state Post sets. Returns that
        // thread, or 0.
        public static uint AttachTo(IntPtr window)
        {
            MSG message;
            PeekMessageW(out message, IntPtr.Zero, 0, 0, 0);
            uint process;
            uint thread = GetWindowThreadProcessId(window, out process);
            return AttachThreadInput(GetCurrentThreadId(), thread, true) ? thread : 0;
        }

        public static void Detach(uint thread)
        {
            SetKeyboardState(new byte[256]);
            AttachThreadInput(GetCurrentThreadId(), thread, false);
        }

        // Posts messages to a window, each one three numbers: the message,
        // its wParam and its lParam. The thread of the window is suspended
        // meanwhile, so that it reads them all with the key state `state`,
        // if it is not null, which this thread shares with it: Windows keeps
        // no key state for posted keys, and TranslateMessage writes their
        // characters with that one. Returns when it posted them, in
        // Clock.Ms: the thread could not take them before.
        public static double Post(IntPtr window, uint thread, long[] messages, byte[] state)
        {
            // THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT
            IntPtr handle = OpenThread(0x0002 | 0x0008, false, thread);
            if (handle == IntPtr.Zero) throw new InvalidOperationException("OpenThread failed: error " + Marshal.GetLastWin32Error());
            // A CONTEXT of x64: 1232 bytes, aligned to 16.
            IntPtr memory = Marshal.AllocHGlobal(1232 + 16);
            try
            {
                if (SuspendThread(handle) == uint.MaxValue) throw new InvalidOperationException("SuspendThread failed: error " + Marshal.GetLastWin32Error());
                try
                {
                    // SuspendThread does not wait until the thread stops;
                    // reading its context does. CONTEXT_CONTROL of x64.
                    IntPtr context = new IntPtr((memory.ToInt64() + 15) & ~15L);
                    Marshal.WriteInt32(context, 0x30, 0x00100001);
                    if (!GetThreadContext(handle, context)) throw new InvalidOperationException("GetThreadContext failed: error " + Marshal.GetLastWin32Error());
                    if (state != null && !SetKeyboardState(state)) throw new InvalidOperationException("SetKeyboardState failed: error " + Marshal.GetLastWin32Error());
                    double at = Clock.Ms;
                    for (int i = 0; i + 2 < messages.Length; i += 3)
                    {
                        if (!PostMessageW(window, (uint)messages[i], new IntPtr(messages[i + 1]), new IntPtr(messages[i + 2])))
                            throw new InvalidOperationException("PostMessageW failed: error " + Marshal.GetLastWin32Error());
                    }
                    return at;
                }
                finally { ResumeThread(handle); }
            }
            finally
            {
                Marshal.FreeHGlobal(memory);
                CloseHandle(handle);
            }
        }

        // WM_CLOSE, as the button of the window.
        public static void Close(IntPtr window) { PostMessageW(window, 0x0010, IntPtr.Zero, IntPtr.Zero); }

        public static Box Client(IntPtr window)
        {
            RECT rect;
            GetClientRect(window, out rect);
            return new Box(0, 0, rect.Right - rect.Left, rect.Bottom - rect.Top);
        }

        // The band above the row of tabs where the pointer resizes the
        // window, as meiga computes it: while the window has the title bar
        // of meiga, whose client area goes up to its top, and is not
        // maximized.
        public static int Band(IntPtr window, uint dpi)
        {
            if (IsZoomed(window)) return 0;
            RECT bounds;
            var corner = new POINT();
            if (!GetWindowRect(window, out bounds) || !ClientToScreen(window, ref corner) || corner.Y != bounds.Top) return 0;
            // SM_CXPADDEDBORDER and SM_CYSIZEFRAME.
            return GetSystemMetricsForDpi(92, dpi) + GetSystemMetricsForDpi(33, dpi);
        }

        // How long the caret blinks after the last key: SPI_GETCARETTIMEOUT,
        // 5 s by default.
        public static uint CaretTimeout()
        {
            uint value = 0;
            return SystemParametersInfoW(0x2022, 0, ref value, 0) && value > 0 ? value : 5000;
        }

        public static bool ClearClipboard()
        {
            if (!OpenClipboard(IntPtr.Zero)) return false;
            try { return EmptyClipboard(); }
            finally { CloseClipboard(); }
        }

        // The formats that come with a text without being part of it, which
        // SetText can leave out: the ones of OLE and of .NET, and the one of
        // Remote Desktop.
        static readonly string[] Plumbing = { "DataObject", "Ole Private Data", "System.String", "Terminal Services Private Data" };

        // The formats with which a program keeps a text out of the clipboard
        // history and of the cloud clipboard, as password managers do with
        // the passwords that they copy, which they clear later: the first two
        // by being there, and the other two with a DWORD of 0, as 1 asks for
        // it to go there; and the mark of the texts that the tools of meiga
        // put in the clipboard with the first one, to tell them apart.
        static readonly string[] Exclude = { "ExcludeClipboardContentFromMonitorProcessing", "Clipboard Viewer Ignore" };
        static readonly string[] Allow = { "CanIncludeInClipboardHistory", "CanUploadToCloudClipboard" };
        const string Mark = "MeigaToolsText";

        // What the clipboard has, opened once: "empty"; "text", a plain text,
        // which SetText can put back, in `text`: the formats of a text, and
        // the ones that only come with it, also the ones of the history with
        // the mark of the tools of meiga; "secret", a text that another
        // program keeps out of the history, as a password, whatever else it
        // has, which this script does not take; "other", anything else, as an
        // image, files or the formats of a rich text, as HTML, which come
        // with their text; or "busy", while another program keeps the
        // clipboard open.
        public static string Peek(out string text)
        {
            text = null;
            if (CountClipboardFormats() == 0) return "empty";
            if (!OpenClipboard(IntPtr.Zero)) return "busy";
            try
            {
                bool plain = false, unknown = false, history = false, marked = false;
                uint format = 0;
                while ((format = EnumClipboardFormats(format)) != 0)
                {
                    // CF_TEXT, CF_OEMTEXT and CF_UNICODETEXT; and CF_LOCALE
                    if (format == 1 || format == 7 || format == 13) { plain = true; continue; }
                    if (format == 16) continue;
                    var name = new StringBuilder(256);
                    string named = GetClipboardFormatNameW(format, name, name.Capacity) > 0 ? name.ToString() : null;
                    if (named == Mark) marked = true;
                    else if (Array.IndexOf(Exclude, named) >= 0) history = true;
                    else if (Array.IndexOf(Allow, named) >= 0) { if (!Allows(format)) history = true; }
                    else if (Array.IndexOf(Plumbing, named) < 0) unknown = true;
                }
                if (plain && history && !marked) return "secret";
                if (unknown || !plain) return "other";
                // CF_UNICODETEXT
                IntPtr data = GetClipboardData(13);
                if (data == IntPtr.Zero) return "other";
                IntPtr locked = GlobalLock(data);
                if (locked == IntPtr.Zero) return "other";
                try { text = Marshal.PtrToStringUni(locked); }
                finally { GlobalUnlock(data); }
                return "text";
            }
            finally { CloseClipboard(); }
        }

        // Whether a format that says with a DWORD if a text may go to the
        // clipboard history, or to the cloud clipboard, lets it: not with 0,
        // nor without its DWORD. The clipboard is open.
        static bool Allows(uint format)
        {
            IntPtr data = GetClipboardData(format);
            if (data == IntPtr.Zero || GlobalSize(data).ToUInt64() < 4) return false;
            IntPtr locked = GlobalLock(data);
            if (locked == IntPtr.Zero) return false;
            try { return Marshal.ReadInt32(locked) != 0; }
            finally { GlobalUnlock(data); }
        }

        // The text of the clipboard, or null while another program keeps it
        // open, or if it has no text. Get-Clipboard of PowerShell 7 gives an
        // empty text then, as if the clipboard had it.
        public static string GetText()
        {
            if (!OpenClipboard(IntPtr.Zero)) return null;
            try
            {
                // CF_UNICODETEXT
                IntPtr data = GetClipboardData(13);
                if (data == IntPtr.Zero) return null;
                IntPtr text = GlobalLock(data);
                if (text == IntPtr.Zero) return null;
                try { return Marshal.PtrToStringUni(text); }
                finally { GlobalUnlock(data); }
            }
            finally { CloseClipboard(); }
        }

        // Puts a text in the clipboard, with the format that keeps it out of
        // the clipboard history of Windows and of the cloud clipboard,
        // ExcludeClipboardContentFromMonitorProcessing, and the mark of the
        // tools of meiga. Returns whether it could: another program can keep
        // the clipboard open.
        public static bool SetText(string text)
        {
            if (!OpenClipboard(IntPtr.Zero)) return false;
            try
            {
                return EmptyClipboard() && Put(13, Encoding.Unicode.GetBytes(text + "\0"))
                    && Put(RegisterClipboardFormatW("ExcludeClipboardContentFromMonitorProcessing"), new byte[4])
                    && Put(RegisterClipboardFormatW(Mark), new byte[4]);
            }
            finally { CloseClipboard(); }
        }

        // Gives the clipboard, open, a copy of bytes in a format; the
        // clipboard owns the memory once it takes it.
        static bool Put(uint format, byte[] bytes)
        {
            if (format == 0) return false;
            // GMEM_MOVEABLE
            IntPtr memory = GlobalAlloc(0x0002, new UIntPtr((uint)bytes.Length));
            if (memory == IntPtr.Zero) return false;
            IntPtr target = GlobalLock(memory);
            if (target == IntPtr.Zero)
            {
                GlobalFree(memory);
                return false;
            }
            Marshal.Copy(bytes, 0, target, bytes.Length);
            GlobalUnlock(memory);
            if (SetClipboardData(format, memory) != IntPtr.Zero) return true;
            GlobalFree(memory);
            return false;
        }

        // The busy logical processors of the machine, over ms milliseconds.
        public static double BusyCores(int ms)
        {
            FILETIME idle0, kernel0, user0, idle1, kernel1, user1;
            GetSystemTimes(out idle0, out kernel0, out user0);
            var clock = Stopwatch.StartNew();
            Thread.Sleep(ms);
            GetSystemTimes(out idle1, out kernel1, out user1);
            double elapsed = clock.Elapsed.TotalMilliseconds * 10000.0;
            double busy = (double)(kernel1.Value - kernel0.Value) - (idle1.Value - idle0.Value) + (user1.Value - user0.Value);
            return busy / elapsed;
        }

        // WTSConnectState of this session: 0 active, 1 connected, 4
        // disconnected...
        public static int ConnectState()
        {
            IntPtr buffer; int bytes;
            if (!WTSQuerySessionInformationW(IntPtr.Zero, -1, 8, out buffer, out bytes)) return -1;
            try { return Marshal.ReadInt32(buffer); } finally { WTSFreeMemory(buffer); }
        }

        // The lock state of this session (WTSSessionInfoEx): 0 locked, 1
        // unlocked, -1 unknown.
        public static int LockState()
        {
            IntPtr buffer; int bytes;
            if (!WTSQuerySessionInformationW(IntPtr.Zero, -1, 25, out buffer, out bytes)) return -1;
            try { return Marshal.ReadInt32(buffer) == 1 ? Marshal.ReadInt32(buffer, 16) : -1; }
            finally { WTSFreeMemory(buffer); }
        }

        // The description of a thread (SetThreadDescription), or null.
        public static string ThreadName(long thread)
        {
            // THREAD_QUERY_LIMITED_INFORMATION
            IntPtr handle = OpenThread(0x0800, false, (uint)thread);
            if (handle == IntPtr.Zero) return null;
            try
            {
                IntPtr text;
                if (GetThreadDescription(handle, out text) < 0) return null;
                try { return Marshal.PtrToStringUni(text); }
                finally { LocalFree(text); }
            }
            finally { CloseHandle(handle); }
        }
    }

    public sealed class ThreadInfo
    {
        public long Id;
        public uint Switches;
        // KTHREAD_STATE: 5 is waiting.
        public int State;
        public int WaitReason;
    }

    public sealed class ProcessInfo
    {
        public int Id, ParentId, ThreadCount, Handles;
        // Creation time (FILETIME, UTC), and processor time in 100 ns.
        public long CreateTime, Cpu, PrivateBytes, PrivateWs;
        public ulong Cycles;
        // When it was taken, in Clock.Ms.
        public double At;
        public readonly List<ThreadInfo> Threads = new List<ThreadInfo>();

        public ThreadInfo Thread(long id)
        {
            foreach (ThreadInfo thread in Threads) if (thread.Id == id) return thread;
            return null;
        }
    }

    // Snapshots of the processes and their threads, with
    // NtQuerySystemInformation(SystemProcessInformation), as
    // tools/perf/ProcessSnapshot.cs reads them: x64 offsets.
    public static class Procs
    {
        [DllImport("ntdll.dll")] static extern int NtQuerySystemInformation(int infoClass, IntPtr info, int length, out int returned);
        [DllImport("kernel32.dll", SetLastError = true)] static extern IntPtr OpenProcess(uint access, bool inherit, int id);
        [DllImport("kernel32.dll")] static extern bool GetProcessTimes(IntPtr process, out long creation, out long exit, out long kernel, out long user);
        [DllImport("kernel32.dll")] static extern bool TerminateProcess(IntPtr process, uint code);
        [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);

        public static Dictionary<int, ProcessInfo> All()
        {
            int length = 4 << 20;
            while (true)
            {
                IntPtr buffer = Marshal.AllocHGlobal(length);
                try
                {
                    int needed;
                    int status = NtQuerySystemInformation(5, buffer, length, out needed);
                    double at = Clock.Ms;
                    // STATUS_INFO_LENGTH_MISMATCH: more processes than room.
                    if (status == unchecked((int)0xC0000004))
                    {
                        length = Math.Max(length * 2, needed + (1 << 20));
                        continue;
                    }
                    if (status != 0) throw new InvalidOperationException("NtQuerySystemInformation failed with NTSTATUS 0x" + status.ToString("X8"));
                    return Parse(buffer, at);
                }
                finally { Marshal.FreeHGlobal(buffer); }
            }
        }

        static Dictionary<int, ProcessInfo> Parse(IntPtr buffer, double at)
        {
            var all = new Dictionary<int, ProcessInfo>();
            IntPtr entry = buffer;
            while (true)
            {
                int threads = Marshal.ReadInt32(entry, 0x04);
                var process = new ProcessInfo
                {
                    Id = (int)Marshal.ReadInt64(entry, 0x50),
                    ParentId = (int)Marshal.ReadInt64(entry, 0x58),
                    Handles = Marshal.ReadInt32(entry, 0x60),
                    ThreadCount = threads,
                    PrivateWs = Marshal.ReadInt64(entry, 0x08),
                    Cycles = (ulong)Marshal.ReadInt64(entry, 0x18),
                    CreateTime = Marshal.ReadInt64(entry, 0x20),
                    Cpu = Marshal.ReadInt64(entry, 0x28) + Marshal.ReadInt64(entry, 0x30),
                    PrivateBytes = Marshal.ReadInt64(entry, 0xC8),
                    At = at,
                };
                for (int i = 0; i < threads; i++)
                {
                    IntPtr thread = IntPtr.Add(entry, 0x100 + i * 0x50);
                    process.Threads.Add(new ThreadInfo
                    {
                        Id = Marshal.ReadInt64(thread, 0x30),
                        Switches = unchecked((uint)Marshal.ReadInt32(thread, 0x40)),
                        State = Marshal.ReadInt32(thread, 0x44),
                        WaitReason = Marshal.ReadInt32(thread, 0x48),
                    });
                }
                all[process.Id] = process;
                int next = Marshal.ReadInt32(entry, 0x00);
                if (next == 0) break;
                entry = IntPtr.Add(entry, next);
            }
            return all;
        }

        public static ProcessInfo Of(int id)
        {
            ProcessInfo process;
            return All().TryGetValue(id, out process) ? process : null;
        }

        // The processes that the process `id`, created at `createTime`,
        // started, and theirs: a child is created after its parent, which a
        // reused id is not. The process itself may have ended.
        public static List<ProcessInfo> Descendants(int id, long createTime)
        {
            Dictionary<int, ProcessInfo> all = All();
            var found = new List<ProcessInfo>();
            var queue = new Queue<KeyValuePair<int, long>>();
            var seen = new HashSet<int> { id };
            queue.Enqueue(new KeyValuePair<int, long>(id, createTime));
            while (queue.Count > 0)
            {
                KeyValuePair<int, long> parent = queue.Dequeue();
                foreach (ProcessInfo child in all.Values)
                {
                    if (child.ParentId != parent.Key || child.CreateTime < parent.Value || !seen.Add(child.Id)) continue;
                    found.Add(child);
                    queue.Enqueue(new KeyValuePair<int, long>(child.Id, child.CreateTime));
                }
            }
            return found;
        }

        // Ends the process `id` if it is still the one created at
        // `createTime`. Returns whether it ended it.
        public static bool Kill(int id, long createTime)
        {
            // PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION
            IntPtr handle = OpenProcess(0x0001 | 0x1000, false, id);
            if (handle == IntPtr.Zero) return false;
            try
            {
                long creation, exit, kernel, user;
                if (!GetProcessTimes(handle, out creation, out exit, out kernel, out user) || creation != createTime) return false;
                return TerminateProcess(handle, 1);
            }
            finally { CloseHandle(handle); }
        }

        // The threads of a process named `name`.
        public static List<ThreadInfo> Named(ProcessInfo process, string name)
        {
            var found = new List<ThreadInfo>();
            if (process == null) return found;
            foreach (ThreadInfo thread in process.Threads)
                if (Native.ThreadName(thread.Id) == name) found.Add(thread);
            return found;
        }

        // The context switches of the threads of `after` since `before`, or
        // since they started, of all of them or of the thread `thread`. The
        // ones of a thread that ended in between are lost.
        public static long Switches(ProcessInfo before, ProcessInfo after, long thread)
        {
            long total = 0;
            if (after == null) return 0;
            foreach (ThreadInfo now in after.Threads)
            {
                if (thread != 0 && now.Id != thread) continue;
                ThreadInfo then = before == null ? null : before.Thread(now.Id);
                total += then != null && now.Switches >= then.Switches ? now.Switches - then.Switches : now.Switches;
            }
            return total;
        }
    }

    // A line of the frame log of meiga (crates/meiga/src/trace.rs).
    public sealed class Frame
    {
        public long Number;
        // When it started, in the clock of meiga.
        public double Time;
        public string Kind = "";
        public string Cause = "";
        public double Interval;
        public int Width, Height, Rects;
        public long Pixels, ComposeUs, PresentUs;
        public string Areas = "";
        public Box[] Boxes = new Box[0];
        // When the reader read the line, in Clock.Ms.
        public double Seen;

        public bool IsFrame { get { return Kind == "frame"; } }

        // When meiga wrote the line, in its clock: once it presented it.
        public double End { get { return Time + (ComposeUs + PresentUs) / 1000.0; } }

        public bool Covers(Box box)
        {
            foreach (Box area in Boxes) if (area.Contains(box)) return true;
            return false;
        }

        public bool Hits(Box box)
        {
            foreach (Box area in Boxes) if (area.Intersects(box)) return true;
            return false;
        }
    }

    // Reads the frame log while meiga writes it. Offset relates the clock of
    // meiga to Clock: meiga writes each line once it presented its frame, so
    // Seen - End is at least the difference of the two clocks, and the
    // smallest one, of a line read as soon as it was written, while the
    // reader spins, is that difference.
    public sealed class TraceReader : IDisposable
    {
        readonly FileStream stream;
        readonly byte[] buffer = new byte[1 << 16];
        readonly StringBuilder partial = new StringBuilder();
        public readonly List<Frame> All = new List<Frame>();
        public double Offset = double.PositiveInfinity;
        public Frame LastFrame;

        public TraceReader(string path)
        {
            stream = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete, 1);
        }

        // When a line started, in Clock.Ms.
        public double StartOf(Frame frame) { return frame.Time + Offset; }

        // Reads the lines written since the last time. Returns how many bytes
        // came.
        public int Poll()
        {
            if (stream.Length <= stream.Position) return 0;
            int total = 0, read;
            while ((read = stream.Read(buffer, 0, buffer.Length)) > 0)
            {
                partial.Append(Encoding.UTF8.GetString(buffer, 0, read));
                total += read;
            }
            double seen = Clock.Ms;
            string text = partial.ToString();
            int last = text.LastIndexOf('\n');
            if (last < 0) return total;
            partial.Clear();
            partial.Append(text, last + 1, text.Length - last - 1);
            foreach (string raw in text.Substring(0, last).Split('\n'))
            {
                string line = raw.TrimEnd('\r');
                if (line.Length == 0 || line.StartsWith("frame,", StringComparison.Ordinal)) continue;
                Frame frame = Parse(line);
                if (frame == null) continue;
                frame.Seen = seen;
                All.Add(frame);
                if (seen - frame.End < Offset) Offset = seen - frame.End;
                if (frame.IsFrame) LastFrame = frame;
            }
            return total;
        }

        bool Matches(Frame frame, double posted, long after, Box cover, Box hit)
        {
            if (!frame.IsFrame || frame.Number <= after) return false;
            if (!double.IsNaN(posted) && StartOf(frame) < posted) return false;
            if (!cover.IsEmpty && !frame.Covers(cover)) return false;
            return hit.IsEmpty || frame.Hits(hit);
        }

        // Spins until a frame comes, from the line `from` on, that started
        // after `posted`, unless it is NaN, whose number is greater than
        // `after`, and that draws all of `cover` and in `hit`, unless they
        // are empty; returns it, or null after timeoutMs.
        public Frame SpinUntil(int from, double posted, long after, Box cover, Box hit, double timeoutMs)
        {
            double end = Clock.Ms + timeoutMs;
            int index = from;
            while (true)
            {
                Poll();
                for (; index < All.Count; index++)
                    if (Matches(All[index], posted, after, cover, hit)) return All[index];
                Guard.Check();
                if (Clock.Ms >= end) return null;
                Thread.Yield();
            }
        }

        // Spins until no line comes for quietMs, up to timeoutMs. Returns
        // whether it became quiet.
        public bool SpinQuiet(double quietMs, double timeoutMs)
        {
            double end = Clock.Ms + timeoutMs, since = Clock.Ms;
            while (true)
            {
                if (Poll() > 0) since = Clock.Ms;
                double now = Clock.Ms;
                if (now - since >= quietMs) return true;
                if (now >= end) return false;
                Guard.Check();
                Thread.Yield();
            }
        }

        // The same, sleeping between two looks: for the pauses, which the
        // script does not time.
        public bool WaitQuiet(double quietMs, double timeoutMs)
        {
            double end = Clock.Ms + timeoutMs, since = Clock.Ms;
            while (true)
            {
                if (Poll() > 0) since = Clock.Ms;
                double now = Clock.Ms;
                if (now - since >= quietMs) return true;
                if (now >= end) return false;
                Guard.Check();
                Thread.Sleep(5);
            }
        }

        static Frame Parse(string line)
        {
            string[] parts = line.Split(',');
            if (parts.Length < 12) return null;
            CultureInfo c = CultureInfo.InvariantCulture;
            var frame = new Frame();
            long.TryParse(parts[0], NumberStyles.Integer, c, out frame.Number);
            double.TryParse(parts[1], NumberStyles.Float, c, out frame.Time);
            frame.Kind = parts[2];
            frame.Cause = parts[3];
            double.TryParse(parts[4], NumberStyles.Float, c, out frame.Interval);
            int.TryParse(parts[5], NumberStyles.Integer, c, out frame.Width);
            int.TryParse(parts[6], NumberStyles.Integer, c, out frame.Height);
            int.TryParse(parts[7], NumberStyles.Integer, c, out frame.Rects);
            long.TryParse(parts[8], NumberStyles.Integer, c, out frame.Pixels);
            // From the end: before the subphase 9.2, a line has neither what
            // was composed nor what scrolled.
            int last = parts.Length - 1;
            long.TryParse(parts[last - 2], NumberStyles.Integer, c, out frame.ComposeUs);
            long.TryParse(parts[last - 1], NumberStyles.Integer, c, out frame.PresentUs);
            frame.Areas = parts[last];
            var boxes = new List<Box>();
            foreach (string area in frame.Areas.Split(new[] { ';' }, StringSplitOptions.RemoveEmptyEntries))
            {
                string[] n = area.Split(' ');
                int x, y, w, h;
                if (n.Length == 4 && int.TryParse(n[0], NumberStyles.Integer, c, out x) && int.TryParse(n[1], NumberStyles.Integer, c, out y) &&
                    int.TryParse(n[2], NumberStyles.Integer, c, out w) && int.TryParse(n[3], NumberStyles.Integer, c, out h))
                    boxes.Add(new Box(x, y, x + w, y + h));
            }
            frame.Boxes = boxes.ToArray();
            return frame;
        }

        public void Dispose() { stream.Dispose(); }
    }

    // What a key of a typed name brought: its own frame, the first one that
    // meiga started after it, and the first frame after that one, which is
    // not the frame of a later key, that drew in the list: the first entries
    // found below the folder for it, or for a later key, which are also its.
    public sealed class KeyResult
    {
        public int Key;
        public double Posted;
        public long Own = -1;
        public string OwnCause = "";
        public double OwnMs = double.NaN;
        public long Target = -1;
        public double WaitMs = double.NaN;
        public double MeigaWaitMs = double.NaN;
    }

    public static class Typing
    {
        // Types the keys, each one `cadenceMs` after the first, reading the
        // frame log meanwhile, and then spins until a frame after the one of
        // the last key draws in `list`, or tailMs. A key waits, if it has
        // to, until an interval went by since meiga started its last frame:
        // otherwise the pacer of meiga would put its frame off to its timer,
        // and the entries that the search finds meanwhile could go in the
        // same frame. Returns when it posted each key, in Clock.Ms.
        public static double[] Run(TraceReader reader, IntPtr window, uint thread, long[][] keys, byte[][] states,
            double cadenceMs, Box list, double tailMs)
        {
            int count = keys.Length;
            var posted = new double[count];
            int from = reader.All.Count;
            double start = Clock.Ms;
            for (int i = 0; i < count; i++)
            {
                double due = start + i * cadenceMs;
                while (Clock.Ms < due)
                {
                    reader.Poll();
                    Guard.Check();
                    Thread.Yield();
                }
                double limit = Clock.Ms + (reader.LastFrame == null ? 0 : reader.LastFrame.Interval + 5);
                while (Clock.Ms < limit)
                {
                    reader.Poll();
                    Frame last = reader.LastFrame;
                    if (last == null || double.IsInfinity(reader.Offset) || Clock.Ms - reader.StartOf(last) >= last.Interval + 1.0) break;
                    Thread.Yield();
                }
                posted[i] = Native.Post(window, thread, keys[i], states[i]);
            }
            Frame own = reader.SpinUntil(from, posted[count - 1], 0, Box.Empty, Box.Empty, tailMs);
            if (own != null) reader.SpinUntil(from, double.NaN, own.Number, Box.Empty, list, tailMs);
            return posted;
        }

        public static KeyResult[] Waits(TraceReader reader, int from, double[] posted, Box list)
        {
            List<Frame> frames = reader.All;
            var results = new KeyResult[posted.Length];
            var owns = new HashSet<long>();
            long after = 0;
            for (int i = 0; i < posted.Length; i++)
            {
                var result = new KeyResult { Key = i, Posted = posted[i] };
                for (int j = from; j < frames.Count; j++)
                {
                    Frame frame = frames[j];
                    if (!frame.IsFrame || frame.Number <= after || reader.StartOf(frame) < posted[i]) continue;
                    result.Own = frame.Number;
                    result.OwnCause = frame.Cause;
                    result.OwnMs = frame.Seen - posted[i];
                    owns.Add(frame.Number);
                    after = frame.Number;
                    break;
                }
                results[i] = result;
            }
            foreach (KeyResult result in results)
            {
                if (result.Own < 0) continue;
                for (int j = from; j < frames.Count; j++)
                {
                    Frame frame = frames[j];
                    if (!frame.IsFrame || frame.Number <= result.Own || owns.Contains(frame.Number) || !frame.Hits(list)) continue;
                    result.Target = frame.Number;
                    result.WaitMs = frame.Seen - result.Posted;
                    result.MeigaWaitMs = reader.StartOf(frame) + (frame.ComposeUs + frame.PresentUs) / 1000.0 - result.Posted;
                    break;
                }
            }
            return results;
        }
    }
}
'@
}
$native = [MeigaExplorerKit.Native]
$procs = [MeigaExplorerKit.Procs]
$kitClock = [MeigaExplorerKit.Clock]
$guard = [MeigaExplorerKit.Guard]
$typer = [MeigaExplorerKit.Typing]
$noBox = [MeigaExplorerKit.Box]::Empty
$invariant = [Globalization.CultureInfo]::InvariantCulture
$utf8 = [Text.UTF8Encoding]::new($false)

# As per monitor (v2), the same as meiga: the sizes of the window are in
# pixels.
$null = $native::SetThreadDpiAwarenessContext([IntPtr]::new(-4))

$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_CHAR = 0x0102
$WM_MOUSEMOVE = 0x0200
$VK_BACK = 0x08
$VK_SHIFT = 0x10
$VK_CONTROL = 0x11
$VK_ESCAPE = 0x1B
$VK_E = 0x45
$VK_V = 0x56
$VK_F5 = 0x74
$VK_LSHIFT = 0xA0
$VK_LCONTROL = 0xA2

# A key of a typed name every 100 ms, faster than most people type, as the
# benchmark of the search; how long the search may take to find its first
# entries, or to end: it walks 5 s at most (crates/meiga-win/src/walk.rs);
# how long the session has to be disconnected or locked before a unit, with
# -Away; and how long meiga waits before the idle unit measures it.
$typingCadenceMs = 100
$searchTimeoutMs = 8000
$awaySettleSeconds = 60
$settleSeconds = 5

function Write-Log([string]$Message) {
    $line = '{0} {1}' -f (Get-Date).ToString('HH:mm:ss', $invariant), $Message
    Write-Host $line
    [IO.File]::AppendAllText($logFile, "$line`n", $utf8)
}

function Format-Number($Value, [int]$Digits = 2) {
    if ($null -eq $Value) { return '-' }
    ([double]$Value).ToString('F' + $Digits, $invariant)
}

# The median, the 95th percentile (nearest rank) and the highest of numbers.
function Get-Stats([double[]]$Values) {
    $sorted = @($Values | Sort-Object)
    $n = $sorted.Count
    if ($n -eq 0) { return [pscustomobject]@{ n = 0; median = $null; p95 = $null; max = $null } }
    $median = if ($n % 2) { $sorted[($n - 1) / 2] } else { ($sorted[$n / 2 - 1] + $sorted[$n / 2]) / 2 }
    $rank = [Math]::Min($n - 1, [int][Math]::Ceiling(0.95 * $n) - 1)
    [pscustomobject]@{ n = $n; median = $median; p95 = $sorted[$rank]; max = $sorted[$n - 1] }
}

# Export-Csv writes the numbers with the culture of the thread: with the
# Galician or Spanish one, 1,5 instead of 1.5.
function Save-Csv([string]$Name, $Rows) {
    $list = @($Rows)
    if ($list.Count -eq 0) { return }
    $culture = [Globalization.CultureInfo]::CurrentCulture
    [Globalization.CultureInfo]::CurrentCulture = $invariant
    try { $list | Export-Csv -LiteralPath (Join-Path $OutDir "$Name.csv") -NoTypeInformation -Encoding utf8NoBOM }
    finally { [Globalization.CultureInfo]::CurrentCulture = $culture }
}

# A basic string of TOML.
function ConvertTo-TomlString([string]$Text) {
    '"' + $Text.Replace('\', '\\').Replace('"', '\"') + '"'
}

# Sleeps, and with -Away stops the unit if somebody came back meanwhile.
function Wait-Ms([int]$Milliseconds) {
    $end = $kitClock::Ms + $Milliseconds
    while ($true) {
        $guard::Check()
        $left = $end - $kitClock::Ms
        if ($left -le 0) { return }
        Start-Sleep -Milliseconds ([int][Math]::Ceiling([Math]::Min(250, $left)))
    }
}

function Get-Session {
    [pscustomobject]@{ Connect = $native::ConnectState(); Lock = $native::LockState() }
}

# Whether nobody is at the session: it is disconnected, or locked.
function Test-Gone($Session) {
    $Session.Connect -eq 4 -or $Session.Lock -eq 0
}

function Format-Session($Session) {
    $connect = switch ($Session.Connect) {
        0 { 'active' }
        1 { 'connected' }
        4 { 'disconnected' }
        default { "in connect state $($Session.Connect)" }
    }
    $lock = switch ($Session.Lock) {
        0 { 'locked' }
        1 { 'unlocked' }
        default { 'of an unknown lock state' }
    }
    "$connect and $lock"
}

# With -Away: waits until the session has been disconnected or locked, in
# the same state, for $awaySettleSeconds, which a disturbed unit starts
# again; returns its state, which has to stay while the unit runs.
function Wait-Away {
    $said = $null
    while ($true) {
        $session = Get-Session
        $state = Format-Session $session
        if ($state -ne $script:AwayState -or $null -eq $script:AwaySince) {
            $script:AwayState = $state
            $script:AwaySince = [Diagnostics.Stopwatch]::StartNew()
        }
        if (Test-Gone $session) {
            if ($script:AwaySince.Elapsed.TotalSeconds -ge $awaySettleSeconds) { return $session }
            $reason = "the session is $state, for less than $awaySettleSeconds s"
        }
        else {
            $reason = "somebody is at the session, which is $state; with -Away, the units run only while it is disconnected or locked"
        }
        if ($reason -ne $said) {
            Write-Log "Waiting: $reason."
            $said = $reason
        }
        Start-Sleep -Seconds 1
    }
}

# The message of a key going down, or up, as a keyboard sends it: the
# message, its wParam and its lParam, with the scan code of the key in the
# layout of meiga, and the bit of the extended keys for the ones that a
# keyboard sends so.
function Get-KeyMessage($Meiga, [int]$Code, [bool]$Down) {
    $scan = [long]$native::MapVirtualKeyExW([uint32]$Code, 0, $Meiga.Layout)
    $bits = 1L -bor ($scan -shl 16)
    if (($Code -ge 0x21 -and $Code -le 0x28) -or $Code -eq 0x2D -or $Code -eq 0x2E) {
        $bits = $bits -bor 0x01000000L
    }
    if ($Down) {
        return [long]$WM_KEYDOWN, [long]$Code, $bits
    }
    # The key was down (bit 30), and goes up (bit 31).
    [long]$WM_KEYUP, [long]$Code, ($bits -bor 0xC0000000L)
}

# A key with modifiers, typed in one go: they go down, the key goes down and
# up, and they go up, all with the modifiers down in the key state.
function New-Key($Meiga, [int]$Code, [int[]]$Modifiers, [string]$Text) {
    if ($null -eq $Modifiers) { $Modifiers = @() }
    $messages = [Collections.Generic.List[long]]::new()
    $state = [byte[]]::new(256)
    foreach ($modifier in $Modifiers) {
        $messages.AddRange([long[]]@(Get-KeyMessage $Meiga $modifier $true))
        $state[$modifier] = 0x80
        if ($modifier -eq $VK_CONTROL) { $state[$VK_LCONTROL] = 0x80 }
        if ($modifier -eq $VK_SHIFT) { $state[$VK_LSHIFT] = 0x80 }
    }
    $messages.AddRange([long[]]@(Get-KeyMessage $Meiga $Code $true))
    $messages.AddRange([long[]]@(Get-KeyMessage $Meiga $Code $false))
    for ($index = $Modifiers.Count - 1; $index -ge 0; $index--) {
        $messages.AddRange([long[]]@(Get-KeyMessage $Meiga $Modifiers[$index] $false))
    }
    [pscustomobject]@{ Text = $Text; Messages = $messages.ToArray(); State = $state }
}

# A character as a keyboard types it in the layout of meiga: its key, with
# Shift if it needs it, whose character TranslateMessage writes in the loop
# of meiga (crates/meiga-win/src/keyboard.rs). One that no key writes alone
# or with Shift goes as an IME gives it: the character without a key.
function New-CharacterKey($Meiga, [char]$Character) {
    $scan = [int]$native::VkKeyScanExW($Character, $Meiga.Layout)
    $shifts = ($scan -shr 8) -band 0xFF
    if ($scan -ne -1 -and ($shifts -band 0xFE) -eq 0) {
        $modifiers = [int[]]@()
        if ($shifts -band 1) { $modifiers = [int[]]@($VK_SHIFT) }
        return New-Key $Meiga ($scan -band 0xFF) $modifiers "$Character"
    }
    [pscustomobject]@{ Text = "$Character"; Messages = [long[]]@($WM_CHAR, [long][int]$Character, 1L); State = [byte[]]::new(256) }
}

function Get-Keys($Meiga) {
    [pscustomobject]@{
        Explorer = New-Key $Meiga $VK_E @($VK_CONTROL, $VK_SHIFT) 'Ctrl+Shift+E'
        Paste = New-Key $Meiga $VK_V @($VK_CONTROL) 'Ctrl+V'
        Escape = New-Key $Meiga $VK_ESCAPE @() 'Esc'
        Back = New-Key $Meiga $VK_BACK @() 'Backspace'
        F5 = New-Key $Meiga $VK_F5 @() 'F5'
    }
}

function Send-Key($Meiga, $Key) {
    $native::Post($Meiga.Window, $Meiga.Thread, $Key.Messages, $Key.State)
}

# Moves the pointer to a point of the client area.
function Send-Pointer($Meiga, $Point) {
    [long]$at = ([long]$Point.X -band 0xFFFF) -bor (([long]$Point.Y -band 0xFFFF) -shl 16)
    $null = $native::Post($Meiga.Window, $Meiga.Thread, [long[]]@($WM_MOUSEMOVE, 0, $at), $null)
}

# Reads the clipboard with Peek, trying again while another program keeps
# it open; "busy" if it keeps it open all the time. Gives its text in
# $Text.
function Read-Clipboard([ref]$Text) {
    for ($try = 0; $try -lt 40; $try++) {
        $read = $null
        $kind = $native::Peek([ref]$read)
        if ($kind -ne 'busy') {
            $Text.Value = $read
            return $kind
        }
        Start-Sleep -Milliseconds 50
    }
    'busy'
}

# The text of the clipboard, to put it back after a unit that pastes.
# Another program can keep the clipboard open for a moment: then it tries
# again. If it cannot read it, or if it has something else than a plain
# text, as an image, files or the formats of a rich text, which it could
# not put back, or a text that its program keeps out of the clipboard
# history, as a password, which it clears later, the unit does not paste,
# and the clipboard stays as it is.
function Save-Clipboard {
    $text = $null
    $kind = Read-Clipboard ([ref]$text)
    if ($kind -eq 'empty') { return [pscustomobject]@{ CanPaste = $true; Empty = $true; Text = $null } }
    if ($kind -eq 'text') { return [pscustomobject]@{ CanPaste = $true; Empty = $false; Text = $text } }
    $why = switch ($kind) {
        'secret' { 'has a text that its program keeps out of the clipboard history, as a password, which this script does not take' }
        'other' { 'has something else than a plain text, as an image, files or the formats of a rich text, which this script could not put back' }
        default { 'is busy: another program keeps it open' }
    }
    Write-Log "  the clipboard $why`: the unit does not paste."
    [pscustomobject]@{ CanPaste = $false; Empty = $false; Text = $null }
}

# Puts $Text in the clipboard, out of the clipboard history of Windows and of
# the cloud clipboard. Another program can keep it open for a moment, such
# as the clipboard history: then it tries again. If it cannot, the unit does
# not paste any more. Returns whether it could.
function Set-ClipboardText([string]$Text) {
    # From here on, the clipboard is the one of the unit, which puts back
    # what it had when it ends, if it has a text that it put there.
    $null = $script:Pasted.Add($Text)
    for ($try = 0; $try -lt 100; $try++) {
        if ($native::SetText($Text) -and $native::GetText() -ceq $Text) { return $true }
        Wait-Ms 50
    }
    if ($script:CanPaste) { Write-Log "  could not put '$Text' in the clipboard: the unit does not paste any more." }
    $script:CanPaste = $false
    $false
}

# Puts back the text that the clipboard had before the unit, or empties it,
# if it had nothing; but only if it still has a text that the unit put
# there, or nothing: what somebody copied meanwhile, while the unit was
# disturbed or after its last paste, stays.
function Restore-Clipboard {
    $script:CanPaste = $false
    $saved = $script:Clipboard
    $pasted = $script:Pasted
    $script:Clipboard = $null
    $script:Pasted = $null
    if ($null -eq $saved -or $null -eq $pasted -or $pasted.Count -eq 0) { return }
    try {
        $now = $null
        $kind = Read-Clipboard ([ref]$now)
        if ($kind -eq 'busy') {
            Write-Log '  another program keeps the clipboard open: it stays as it is.'
            return
        }
        if ($kind -ne 'empty' -and -not ($kind -eq 'text' -and $pasted.Contains($now))) {
            Write-Log '  the clipboard does not have a text of the unit, as somebody copied something else: it stays as it is.'
            return
        }
        if ($null -ne $saved.Text) {
            $restored = $false
            for ($try = 0; $try -lt 100 -and -not $restored; $try++) {
                $restored = $native::SetText($saved.Text) -and $native::GetText() -ceq $saved.Text
                if (-not $restored) { Start-Sleep -Milliseconds 50 }
            }
            if (-not $restored) { Write-Log '  could not put the text of the clipboard back.' }
        }
        elseif ($saved.Empty -and -not $native::ClearClipboard()) {
            Write-Log '  could not empty the clipboard, as it was before.'
        }
    }
    catch {
        Write-Log "  could not put the text of the clipboard back: $($_.Exception.Message)"
    }
}

function Assert-Running($Meiga) {
    if ($Meiga.Process.HasExited) {
        throw "meiga ended with exit code $($Meiga.Process.ExitCode)."
    }
}

# Waits until meiga has written nothing in its frame log for $Milliseconds.
function Wait-Quiet($Meiga, [int]$Milliseconds) {
    $quiet = $Meiga.Reader.WaitQuiet($Milliseconds, 30000)
    Assert-Running $Meiga
    if (-not $quiet) {
        throw 'meiga kept drawing for 30 s.'
    }
}

# Waits until the window shows the title that the program of the tab gave
# after the folder, which meiga has read too then.
function Wait-Title($Meiga, [string]$Title) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while (($now = $native::TitleOf($Meiga.Window)) -cne $Title) {
        Assert-Running $Meiga
        if ($clock.Elapsed.TotalSeconds -ge 30) {
            throw "The program of the tab did not tell meiga its folder in 30 s: the window says '$now'."
        }
        $null = $Meiga.Reader.Poll()
        Wait-Ms 20
    }
}

# `$Pixels` at a scale of 100 %, at the scale of the window, as meiga scales
# them: rounded, and at least one.
function Get-Scaled([int]$Pixels, [int]$Dpi) {
    [int][Math]::Max(1, [Math]::Floor(($Pixels * $Dpi + 48) / 96))
}

# Where the parts of the panel go, as meiga lays them out (see
# crates/meiga-core/src/ui/explorer.rs, and Get-Panel in
# tools/check-explorer.ps1): below the bar, a third of the window wide, from
# 240 to 480 pixels at 100 %, down to its bottom; the header, 28 high, and a
# line of 1; while the filter has letters, its row, 28 high, and another
# line; and then the list, without the strip of the scroll bar, 12 wide, in
# rows of 24.
function Get-Geometry($Meiga) {
    $window = $Meiga.Window
    $dpi = [int]$native::GetDpiForWindow($window)
    $client = $native::Client($window)
    $top = $native::Band($window, [uint32]$dpi) + (Get-Scaled 32 $dpi)
    $width = [int][Math]::Min([Math]::Min([Math]::Max([Math]::Floor($client.Right / 3), (Get-Scaled 240 $dpi)), (Get-Scaled 480 $dpi)), $client.Right)
    $inside = [Math]::Max(0, $width - (Get-Scaled 1 $dpi))
    $listTop = $top + (Get-Scaled 28 $dpi) + (Get-Scaled 1 $dpi)
    $filterBottom = $listTop + (Get-Scaled 28 $dpi)
    $filteredTop = $filterBottom + (Get-Scaled 1 $dpi)
    $stripLeft = [Math]::Max(0, $inside - (Get-Scaled 12 $dpi))
    $row = Get-Scaled 24 $dpi
    [pscustomobject]@{
        Dpi = $dpi
        Client = $client
        Panel = [MeigaExplorerKit.Box]::new(0, $top, $width, $client.Bottom)
        List = [MeigaExplorerKit.Box]::new(0, $filteredTop, $stripLeft, $client.Bottom)
        Row = [MeigaExplorerKit.Box]::new(0, $filteredTop, $stripLeft, [Math]::Min($filteredTop + $row, $client.Bottom))
        Rows = [int][Math]::Floor(($client.Bottom - $listTop) / $row)
        # In the middle of the first row of the list, with the filter; and
        # over the terminal, out of the panel.
        Probe = [pscustomobject]@{ X = [int][Math]::Floor($stripLeft / 2); Y = $filteredTop + [int][Math]::Floor($row / 2) }
        Away = [pscustomobject]@{ X = [int][Math]::Min($client.Right - 1, $width + (Get-Scaled 40 $dpi)); Y = [int][Math]::Floor(($top + $client.Bottom) / 2) }
    }
}

# Starts meiga with the APPDATA and the LOCALAPPDATA of the measurement and
# its frame log, with the program of its tab telling it $Folder, where the
# explorer opens; and waits for its window, whose input this thread shares
# from then on, and until it stops drawing.
function Start-Meiga([string]$Unit, [string]$Folder) {
    $script:Sequence++
    $label = '{0:00}-{1}' -f $script:Sequence, $Unit
    $instance = "meiga-measure-explorer-$PID-$($script:Sequence)"
    $request = Join-Path $root "$instance.txt"
    $title = "$instance.1"
    [IO.File]::WriteAllLines($request, [string[]]@($Folder, $title), $utf8)
    $meiga = [pscustomobject]@{
        Label = $label; Instance = $instance; Request = $request; Tells = 1
        Go = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$instance-go")
        Process = $null; Id = 0; CreateTime = 0L; Window = [IntPtr]::Zero; Thread = [uint32]0; Attached = $false
        Layout = [IntPtr]::Zero; Reader = $null; Trace = (Join-Path $OutDir "frames-$label.csv"); Geometry = $null
    }
    $script:Meigas.Add($meiga)
    # Without the session that the last start saved, which meiga would
    # restore (ADR 0050).
    Remove-Item -LiteralPath (Join-Path $localAppData 'meiga\session.toml') -ErrorAction SilentlyContinue
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.WorkingDirectory = $root
    $info.Environment['APPDATA'] = $appData
    $info.Environment['LOCALAPPDATA'] = $localAppData
    $info.Environment['MEIGA_MEASURE_EXPLORER'] = $instance
    $info.Environment['MEIGA_MEASURE_EXPLORER_FOLDER'] = $request
    $info.Environment['POWERSHELL_TELEMETRY_OPTOUT'] = '1'
    $info.Environment['POWERSHELL_UPDATECHECK'] = 'Off'
    $null = $info.Environment.Remove('PROMPT')
    $info.ArgumentList.Add('--trace-frames')
    $info.ArgumentList.Add($meiga.Trace)
    # Since subphase 8.6, meiga draws nothing while the session is locked or
    # disconnected, which is when -Away measures.
    $info.ArgumentList.Add('--draw-unseen')
    $meiga.Process = [Diagnostics.Process]::Start($info)
    $meiga.Id = $meiga.Process.Id
    $sample = $procs::Of($meiga.Id)
    if ($sample) { $meiga.CreateTime = $sample.CreateTime }
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($meiga.Window -eq [IntPtr]::Zero) {
        Assert-Running $meiga
        $box = $native::DialogOf($meiga.Id)
        if ($box) { throw "meiga shows a message box: $box." }
        $windows = @($native::WindowsOf($meiga.Id, 'meiga'))
        if ($windows.Count -gt 0) { $meiga.Window = $windows[0] }
        elseif ($clock.Elapsed.TotalSeconds -ge 30) { throw 'The window of meiga did not appear in 30 s.' }
        else { Wait-Ms 50 }
    }
    while (-not (Test-Path -LiteralPath $meiga.Trace)) {
        Assert-Running $meiga
        if ($clock.Elapsed.TotalSeconds -ge 30) { throw 'meiga wrote no frame log in 30 s.' }
        Wait-Ms 50
    }
    $meiga.Reader = [MeigaExplorerKit.TraceReader]::new($meiga.Trace)
    if ($native::IsIconic($meiga.Window)) {
        throw 'The window of meiga is minimized: it would draw nothing.'
    }
    # Behind the other windows, without the focus, which nothing here needs:
    # out of the way of somebody who uses the computer meanwhile.
    $null = $native::SetWindowPos($meiga.Window, [IntPtr]::new(1), 0, 0, 0, 0, 0x13)
    Wait-Title $meiga $title
    Wait-Quiet $meiga 500
    $box = $native::DialogOf($meiga.Id)
    if ($box) { throw "meiga shows a message box: $box." }
    $meiga.Thread = $native::AttachTo($meiga.Window)
    if ($meiga.Thread -eq 0) { throw 'AttachThreadInput failed: the keys could not go with their key state.' }
    $meiga.Attached = $true
    $meiga.Layout = $native::GetKeyboardLayout($meiga.Thread)
    $meiga.Geometry = Get-Geometry $meiga
    $g = $meiga.Geometry
    $lines = $meiga.Reader.All
    $interval = if ($lines.Count) { $lines[$lines.Count - 1].Interval } else { $null }
    $layout = 'client {0}x{1} at {2} DPI, panel {3}x{4} with {5} rows, a frame every {6} ms at most' -f $g.Client.Right, $g.Client.Bottom,
        $g.Dpi, $g.Panel.Right, ($g.Panel.Bottom - $g.Panel.Top), $g.Rows, (Format-Number $interval 1)
    if ($script:Current) { $script:Current['layout'] = $layout }
    Write-Log "  meiga $label ($($meiga.Id)): $layout"
    $meiga
}

# Asks the program of the tab to tell meiga another folder, where the
# explorer opens from then on.
function Set-TabFolder($Meiga, [string]$Folder) {
    $Meiga.Tells++
    $title = "$($Meiga.Instance).$($Meiga.Tells)"
    [IO.File]::WriteAllLines($Meiga.Request, [string[]]@($Folder, $title), $utf8)
    $null = $Meiga.Go.Set()
    Wait-Title $Meiga $title
    Wait-Quiet $Meiga 300
}

# Closes meiga as the button of its window does, and ends it, with what it
# started, if it does not end.
function Stop-Meiga($Meiga) {
    if ($Meiga.Attached) {
        $native::Detach($Meiga.Thread)
        $Meiga.Attached = $false
    }
    $process = $Meiga.Process
    if ($process) {
        $tree = @(if ($Meiga.CreateTime) { $procs::Descendants($Meiga.Id, $Meiga.CreateTime) })
        if (-not $process.HasExited) {
            if ($Meiga.Window -ne [IntPtr]::Zero) { $native::Close($Meiga.Window) }
            # meiga waits for the session of its tab, which can take 10 s
            # on a busy machine (ADR 0011).
            if (-not $process.WaitForExit(20000)) {
                Write-Log "  meiga $($Meiga.Label) did not end 20 s after WM_CLOSE: ending it"
                try { $process.Kill($true) } catch { }
                $null = $process.WaitForExit(5000)
            }
        }
        if ($process.HasExited -and $process.ExitCode -ne 0) {
            Write-Log "  meiga $($Meiga.Label) ended with exit code $($process.ExitCode)"
        }
        foreach ($child in $tree) { $null = $procs::Kill($child.Id, $child.CreateTime) }
        $process.Dispose()
        $Meiga.Process = $null
    }
    if ($Meiga.Reader) {
        $Meiga.Reader.Dispose()
        $Meiga.Reader = $null
    }
    if ($Meiga.Go) {
        $Meiga.Go.Dispose()
        $Meiga.Go = $null
    }
    $null = $script:Meigas.Remove($Meiga)
}

function Stop-AllMeigas {
    foreach ($meiga in @($script:Meigas)) {
        try { Stop-Meiga $meiga }
        catch { Write-Log "  could not close meiga $($meiga.Label): $($_.Exception.Message)" }
    }
}

# The frames that meiga started after $Posted, from the line $From of its
# log on.
function Get-Frames($Meiga, [int]$From, [double]$Posted) {
    $reader = $Meiga.Reader
    for ($index = $From; $index -lt $reader.All.Count; $index++) {
        $frame = $reader.All[$index]
        if ($frame.IsFrame -and $reader.StartOf($frame) -ge $Posted) { $frame }
    }
}

# From a key to the frame that shows its result: to the moment that the
# script read its line, and to the moment that meiga presented it, in the
# clock of meiga.
function Get-Timing($Meiga, $Frame, [double]$Posted) {
    if ($null -eq $Frame) { return @{ latency = $null; meiga = $null } }
    @{
        latency = [Math]::Round($Frame.Seen - $Posted, 3)
        meiga = [Math]::Round($Meiga.Reader.StartOf($Frame) + ($Frame.ComposeUs + $Frame.PresentUs) / 1000.0 - $Posted, 3)
    }
}

# Types a key that draws all of the panel, as Esc, which deletes the filter
# or closes the panel, and waits until meiga has drawn it and stops drawing.
function Send-PanelKey($Meiga, $Key) {
    Wait-Quiet $Meiga 300
    $from = $Meiga.Reader.All.Count
    $posted = Send-Key $Meiga $Key
    if (-not $Meiga.Reader.SpinUntil($from, $posted, 0, $Meiga.Geometry.Panel, $noBox, 5000)) {
        Assert-Running $Meiga
        throw "$($Key.Text): the window did not draw the panel, $($Meiga.Geometry.Panel), in 5 s."
    }
    Wait-Quiet $Meiga 300
}

# Types a key that shows the entries of a folder in the panel, as
# Ctrl+Shift+E, F5 or Backspace, and returns its frames over all of the
# panel: the first one, and the last one, with the entries. With -Draws, the
# key draws the panel at once, with no entries if the folder is another
# one. A folder that takes more than 0.3 s to read says "Reading..." first,
# once, over all of the panel too: when the last of those frames came that
# late, and could be that one, it waits for another one.
function Measure-Panel($Meiga, $Key, [switch]$Draws) {
    Wait-Quiet $Meiga 300
    $reader = $Meiga.Reader
    $panel = $Meiga.Geometry.Panel
    $from = $reader.All.Count
    $posted = Send-Key $Meiga $Key
    if (-not $reader.SpinUntil($from, $posted, 0, $panel, $noBox, 20000)) {
        Assert-Running $Meiga
        throw "$($Key.Text): the window did not draw the panel, $panel, in 20 s."
    }
    $null = $reader.SpinQuiet(400, 20000)
    $covers = @(Get-Frames $Meiga $from $posted | Where-Object { $_.Covers($panel) })
    if ($covers.Count -eq 0) {
        throw "$($Key.Text): the frame that drew the panel started before the key."
    }
    $own = if ($Draws) { 1 } else { 0 }
    if ($reader.StartOf($covers[-1]) - $posted -ge 295 -and $covers.Count - $own -le 1) {
        if ($reader.SpinUntil($from, $posted, $covers[-1].Number, $panel, $noBox, 20000)) {
            $null = $reader.SpinQuiet(400, 20000)
            $covers = @(Get-Frames $Meiga $from $posted | Where-Object { $_.Covers($panel) })
        }
    }
    [pscustomobject]@{
        Posted = $posted
        First = $covers[0]
        Last = $covers[-1]
        Covers = $covers.Count
        Frames = @(Get-Frames $Meiga $from $posted).Count
        # Two frames over all of the panel after the one of the key: the
        # first one said "Reading...".
        Reading = $covers.Count - $own -ge 2
    }
}

# Whether the panel shows an entry in the first row of its list: the pointer
# over it highlights it, which draws the row, and without one draws nothing.
# Entries that the search draws there meanwhile also say yes. Then the
# pointer goes out of the panel, over the terminal.
function Test-Entries($Meiga) {
    $reader = $Meiga.Reader
    $row = $Meiga.Geometry.Row
    $from = $reader.All.Count
    Send-Pointer $Meiga $Meiga.Geometry.Probe
    Wait-Ms 300
    $null = $reader.Poll()
    $hit = $false
    for ($index = $from; $index -lt $reader.All.Count; $index++) {
        $frame = $reader.All[$index]
        if ($frame.IsFrame -and $frame.Hits($row)) {
            $hit = $true
            break
        }
    }
    Send-Pointer $Meiga $Meiga.Geometry.Away
    $hit
}

function New-PanelSample($Meiga, [string]$Unit, [int]$Round, [string]$What, $Measured, $Target) {
    $timing = Get-Timing $Meiga $Target $Measured.Posted
    [pscustomobject][ordered]@{
        unit = $Unit
        round = $Round
        counted = $Round -gt 0
        what = $What
        latency_ms = $timing.latency
        meiga_ms = $timing.meiga
        first_ms = [Math]::Round($Measured.First.Seen - $Measured.Posted, 3)
        last_ms = [Math]::Round($Measured.Last.Seen - $Measured.Posted, 3)
        panel_frames = $Measured.Covers
        frames = $Measured.Frames
        reading = $Measured.Reading
        cause = $Target.Cause
        compose_us = $Target.ComposeUs
        present_us = $Target.PresentUs
        pixels = $Target.Pixels
    }
}

# Opens the panel in $Folder from another folder, F5, and opens it again
# after Esc, each round; then goes up, so that the explorer shows another
# folder at the start of the next round.
function Invoke-OpenUnit([string]$Name, [string]$Folder) {
    $meiga = Start-Meiga $Name $Folder
    $keys = Get-Keys $meiga
    $samples = $script:Samples[$Name]
    for ($round = 0; $round -le $Rounds; $round++) {
        $open = Measure-Panel $meiga $keys.Explorer -Draws
        $samples.Add((New-PanelSample $meiga $Name $round 'open' $open $open.Last))
        $read = Measure-Panel $meiga $keys.F5
        $samples.Add((New-PanelSample $meiga $Name $round 'F5' $read $read.Last))
        Send-PanelKey $meiga $keys.Escape
        $again = Measure-Panel $meiga $keys.Explorer -Draws
        $samples.Add((New-PanelSample $meiga $Name $round 'reopen' $again $again.First))
        $null = Measure-Panel $meiga $keys.Back
        Send-PanelKey $meiga $keys.Escape
        Write-Log ('[{0}] round {1}: open {2} ms, F5 {3} ms, open again {4} ms' -f $Name, $round,
            (Format-Number $samples[$samples.Count - 3].latency_ms), (Format-Number $samples[$samples.Count - 2].latency_ms),
            (Format-Number $samples[$samples.Count - 1].latency_ms))
    }
}

# A few typings of the benchmark of the filter
# (crates/meiga-core/benches/filter.rs), each one from an empty filter, but
# Backspace, from the word that the first one leaves: its word without the
# accent, which the keys of any layout write, a letter that most names
# have, letters that no name has, and a paste.
function Get-Typings($Meiga, $Keys) {
    $word = 'cancion'
    $typings = [Collections.Generic.List[object]]::new()
    $typings.Add([pscustomobject]@{ Name = $word; Keys = @(foreach ($c in $word.ToCharArray()) { New-CharacterKey $Meiga $c }); Paste = $null; Clear = $false })
    $typings.Add([pscustomobject]@{ Name = 'Backspace'; Keys = @(foreach ($c in $word.ToCharArray()) { $Keys.Back }); Paste = $null; Clear = $false })
    foreach ($text in 'e', 'zqzq') {
        $typings.Add([pscustomobject]@{ Name = $text; Keys = @(foreach ($c in $text.ToCharArray()) { New-CharacterKey $Meiga $c }); Paste = $null; Clear = $true })
    }
    if ($script:CanPaste) {
        $typings.Add([pscustomobject]@{ Name = 'paste'; Keys = @($Keys.Paste); Paste = 'foto 12 (copia)'; Clear = $true })
    }
    $typings
}

# Types the typings in the panel open in $Folder, each key once meiga
# stopped drawing, up to its frame.
function Invoke-FilterUnit([string]$Name, [string]$Folder) {
    $meiga = Start-Meiga $Name $Folder
    $keys = Get-Keys $meiga
    $reader = $meiga.Reader
    $samples = $script:Samples[$Name]
    $null = Measure-Panel $meiga $keys.Explorer -Draws
    $typings = @(Get-Typings $meiga $keys)
    for ($round = 0; $round -le $Rounds; $round++) {
        $slowest = $null
        foreach ($typing in $typings) {
            if ($typing.Paste -and -not ($script:CanPaste -and (Set-ClipboardText $typing.Paste))) { continue }
            for ($index = 0; $index -lt $typing.Keys.Count; $index++) {
                $key = $typing.Keys[$index]
                Wait-Quiet $meiga 150
                $from = $reader.All.Count
                $posted = Send-Key $meiga $key
                $frame = $reader.SpinUntil($from, $posted, 0, $noBox, $noBox, 5000)
                if (-not $frame) {
                    Assert-Running $meiga
                    throw "$($typing.Name), key $($index + 1) ($($key.Text)): the window drew nothing in 5 s."
                }
                $timing = Get-Timing $meiga $frame $posted
                $sample = [pscustomobject][ordered]@{
                    unit = $Name
                    round = $round
                    counted = $round -gt 0
                    typing = $typing.Name
                    key = $index + 1
                    text = $key.Text
                    latency_ms = $timing.latency
                    meiga_ms = $timing.meiga
                    cause = $frame.Cause
                    compose_us = $frame.ComposeUs
                    present_us = $frame.PresentUs
                    pixels = $frame.Pixels
                    rects = $frame.Rects
                }
                $samples.Add($sample)
                if ($null -eq $slowest -or $sample.latency_ms -gt $slowest.latency_ms) { $slowest = $sample }
            }
            if ($typing.Clear) { Send-PanelKey $meiga $keys.Escape }
        }
        Write-Log ('[{0}] round {1}: slowest key {2} ms ({3}, key {4})' -f $Name, $round, (Format-Number $slowest.latency_ms), $slowest.typing, $slowest.key)
    }
}

# Pastes $Text in the filter after F5, whose new reading of the folder ends
# the walk of the last search: the paste starts another one.
function Measure-Pasted($Meiga, $Keys, [string]$Unit, [int]$Round, [string]$Text) {
    $reader = $Meiga.Reader
    $null = Measure-Panel $Meiga $Keys.F5
    if (-not (Set-ClipboardText $Text)) { return $null }
    Wait-Quiet $Meiga 300
    $from = $reader.All.Count
    $posted = Send-Key $Meiga $Keys.Paste
    $own = $reader.SpinUntil($from, $posted, 0, $noBox, $noBox, 5000)
    if (-not $own) {
        Assert-Running $Meiga
        throw "Ctrl+V, with $Text in the clipboard: the window drew nothing in 5 s."
    }
    $found = $reader.SpinUntil($from, [double]::NaN, $own.Number, $noBox, $Meiga.Geometry.List, $searchTimeoutMs)
    $entries = Test-Entries $Meiga
    Send-PanelKey $Meiga $Keys.Escape
    $timing = Get-Timing $Meiga $found $posted
    $cause = if ($found) { $found.Cause } else { $null }
    $sample = [pscustomobject][ordered]@{
        unit = $Unit
        round = $Round
        counted = $Round -gt 0
        name = $Text
        mode = 'pasted'
        entries = $entries
        latency_ms = $timing.latency
        low_ms = $timing.latency
        meiga_ms = $timing.meiga
        last_ms = $null
        keys = 1
        deferred = 0
        own_ms = [Math]::Round($own.Seen - $posted, 3)
        cause = $cause
    }
    $script:Samples[$Unit].Add($sample)
    $sample
}

# Types $Text in the filter after F5, a key every $typingCadenceMs.
function Measure-Typed($Meiga, $Keys, [string]$Unit, [int]$Round, [string]$Text, $Typed) {
    $reader = $Meiga.Reader
    $null = Measure-Panel $Meiga $Keys.F5
    Wait-Quiet $Meiga 300
    $count = $Typed.Count
    $messages = [long[][]]::new($count)
    $states = [byte[][]]::new($count)
    for ($index = 0; $index -lt $count; $index++) {
        $messages[$index] = $Typed[$index].Messages
        $states[$index] = $Typed[$index].State
    }
    $from = $reader.All.Count
    $posted = $typer::Run($reader, $Meiga.Window, $Meiga.Thread, $messages, $states, $typingCadenceMs, $Meiga.Geometry.List, $searchTimeoutMs)
    $results = @($typer::Waits($reader, $from, $posted, $Meiga.Geometry.List))
    $entries = Test-Entries $Meiga
    Send-PanelKey $Meiga $Keys.Escape
    $lows = [Collections.Generic.List[object]]::new()
    foreach ($result in $results) {
        $wait = if ([double]::IsNaN($result.WaitMs)) { $null } else { [Math]::Round($result.WaitMs, 3) }
        $meigaWait = if ([double]::IsNaN($result.MeigaWaitMs)) { $null } else { [Math]::Round($result.MeigaWaitMs, 3) }
        $ownMs = if ([double]::IsNaN($result.OwnMs)) { $null } else { [Math]::Round($result.OwnMs, 3) }
        $gap = if ($result.Key -gt 0) { [Math]::Round($posted[$result.Key] - $posted[$result.Key - 1], 3) } else { $null }
        # The frame of a key that the timer of meiga drew, an interval later,
        # may already have the first entries that the search found for it.
        $low = if ($result.OwnCause -eq 'timer' -and $null -ne $wait) { $ownMs } else { $wait }
        $lows.Add($low)
        $script:Samples["$Unit-keys"].Add([pscustomobject][ordered]@{
                unit = $Unit
                round = $Round
                name = $Text
                key = $result.Key + 1
                text = $Typed[$result.Key].Text
                gap_ms = $gap
                own_ms = $ownMs
                own_cause = $result.OwnCause
                wait_ms = $wait
                low_ms = $low
                meiga_wait_ms = $meigaWait
                entries = $entries
            })
    }
    $waits = @($results | Where-Object { -not [double]::IsNaN($_.WaitMs) })
    $slowest = $null
    $meigaSlowest = $null
    $slowestLow = $null
    if ($entries -and $waits.Count) {
        $worst = $waits | Sort-Object WaitMs -Descending | Select-Object -First 1
        $slowest = [Math]::Round($worst.WaitMs, 3)
        $meigaSlowest = [Math]::Round($worst.MeigaWaitMs, 3)
        $slowestLow = ($lows | Where-Object { $null -ne $_ } | Measure-Object -Maximum).Maximum
    }
    $last = $results[$results.Count - 1]
    $lastMs = if ($entries -and -not [double]::IsNaN($last.WaitMs)) { [Math]::Round($last.WaitMs, 3) } else { $null }
    $firstOwn = if ([double]::IsNaN($results[0].OwnMs)) { $null } else { [Math]::Round($results[0].OwnMs, 3) }
    $deferred = @($results | Where-Object { $_.OwnCause -eq 'timer' }).Count
    $sample = [pscustomobject][ordered]@{
        unit = $Unit
        round = $Round
        counted = $Round -gt 0
        name = $Text
        mode = 'typed'
        entries = $entries
        latency_ms = $slowest
        low_ms = $slowestLow
        meiga_ms = $meigaSlowest
        last_ms = $lastMs
        keys = $count
        deferred = $deferred
        own_ms = $firstOwn
        cause = $null
    }
    $script:Samples[$Unit].Add($sample)
    $sample
}

function Format-Search($Sample) {
    if (-not $Sample.entries) { return "no entries (end at $(Format-Number $Sample.latency_ms) ms)" }
    "$(Format-Number $Sample.latency_ms) ms"
}

# Searches each of -Names below $Folder, pasted and typed, each round.
function Invoke-SearchUnit([string]$Name, [string]$Folder) {
    $meiga = Start-Meiga $Name $Folder
    $keys = Get-Keys $meiga
    $null = Measure-Panel $meiga $keys.Explorer -Draws
    $typed = @{}
    foreach ($text in $Names) {
        $typed[$text] = @(foreach ($c in $text.ToCharArray()) { New-CharacterKey $meiga $c })
    }
    for ($round = 0; $round -le $Rounds; $round++) {
        $parts = [Collections.Generic.List[string]]::new()
        foreach ($text in $Names) {
            if ($script:CanPaste) {
                $pasted = Measure-Pasted $meiga $keys $Name $round $text
                if ($pasted) { $parts.Add("$text pasted $(Format-Search $pasted)") }
            }
            $sample = Measure-Typed $meiga $keys $Name $round $text $typed[$text]
            $parts.Add("$text typed $(Format-Search $sample)")
        }
        Write-Log "[$Name] round $round`: $($parts -join ', ')"
    }
}

# The memory and the threads of meiga at a point of the idle unit.
function Get-Point($Meiga, [int]$Round, [string]$Point) {
    $sample = $procs::Of($Meiga.Id)
    if (-not $sample) { throw 'meiga ended.' }
    [pscustomobject][ordered]@{
        round = $Round
        point = $Point
        private_mb = [Math]::Round($sample.PrivateBytes / 1MB, 2)
        private_ws_mb = [Math]::Round($sample.PrivateWs / 1MB, 2)
        threads = $sample.ThreadCount
        folder_reader = $procs::Named($sample, 'folder reader').Count
        folder_search = $procs::Named($sample, 'folder search').Count
        handles = $sample.Handles
    }
}

# What meiga uses over -IdleSeconds, doing nothing: its context switches,
# which are its wake-ups, of all its threads, of the one of its window and
# of the ones of the explorer; its processor; the lines of its frame log;
# and its threads at the end.
function Measure-Idle($Meiga, [int]$Round, [string]$State) {
    $reader = $Meiga.Reader
    $null = $reader.Poll()
    $from = $reader.All.Count
    $before = $procs::Of($Meiga.Id)
    Wait-Ms ($IdleSeconds * 1000)
    $after = $procs::Of($Meiga.Id)
    if (-not $before -or -not $after) { throw 'meiga ended.' }
    $null = $reader.Poll()
    $seconds = ($after.At - $before.At) / 1000
    $frames = 0
    for ($index = $from; $index -lt $reader.All.Count; $index++) {
        if ($reader.All[$index].IsFrame) { $frames++ }
    }
    $readers = @($procs::Named($after, 'folder reader'))
    $searches = @($procs::Named($after, 'folder search'))
    $explorer = 0L
    foreach ($thread in $readers + $searches) { $explorer += $procs::Switches($before, $after, [long]$thread.Id) }
    [pscustomobject][ordered]@{
        round = $Round
        state = $State
        seconds = [Math]::Round($seconds, 2)
        wakeups_per_s = [Math]::Round($procs::Switches($before, $after, 0) / $seconds, 2)
        window_wakeups_per_s = [Math]::Round($procs::Switches($before, $after, [long]$Meiga.Thread) / $seconds, 2)
        explorer_wakeups_per_s = [Math]::Round($explorer / $seconds, 2)
        cpu_pct = [Math]::Round(($after.Cpu - $before.Cpu) / 10000.0 / ($seconds * 1000) * 100, 3)
        mcycles_per_s = [Math]::Round(($after.Cycles - $before.Cycles) / 1e6 / $seconds, 3)
        frames = $frames
        lines = $reader.All.Count - $from
        threads = $after.ThreadCount
        folder_reader = $readers.Count
        folder_search = $searches.Count
        private_mb = [Math]::Round($after.PrivateBytes / 1MB, 2)
    }
}

# Waits until the search below the folder walked and filtered all: its
# thread, folder search, then waits for another filter, on its condition
# variable, with the wait reason WrAlertByThreadId (37), for 200 ms in a
# row. While it walks, it also waits for the disk, with others, as
# Executive (0), at times for longer than that; and so, if a version of
# Windows waited otherwise, a wait of 2 s without a context switch says it
# too.
function Wait-SearchEnd($Meiga, [int]$TimeoutMs) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $since = $null
    $switches = -1L
    while ($true) {
        $threads = $procs::Named($procs::Of($Meiga.Id), 'folder search')
        if ($threads.Count -eq 0) { return }
        $thread = $threads[0]
        if ($thread.State -eq 5 -and [long]$thread.Switches -eq $switches) {
            $condition = $thread.WaitReason -eq 37
            if (($condition -and $since.ElapsedMilliseconds -ge 200) -or $since.ElapsedMilliseconds -ge 2000) { return }
        }
        else {
            $since = [Diagnostics.Stopwatch]::StartNew()
            $switches = if ($thread.State -eq 5) { [long]$thread.Switches } else { -1L }
        }
        if ($clock.ElapsedMilliseconds -ge $TimeoutMs) {
            throw "The search below the folder did not end its walk in $($TimeoutMs / 1000) s."
        }
        $null = $Meiga.Reader.Poll()
        Wait-Ms 20
    }
}

# Each round, in a new meiga: the memory before the panel opens, and with it
# open on the made-up folder; a search below -Repos, or without it, a filter
# in the made-up folder; then the panel open once the caret stopped, and
# closed, for -IdleSeconds each.
function Invoke-IdleUnit([string]$Name) {
    $caret = [int]$native::CaretTimeout()
    $points = $script:Samples['idle-points']
    $windows = $script:Samples['idle-windows']
    for ($round = 1; $round -le $Rounds; $round++) {
        $meiga = Start-Meiga $Name $madeUp
        $keys = Get-Keys $meiga
        Wait-Ms ($settleSeconds * 1000)
        Wait-Quiet $meiga 500
        $points.Add((Get-Point $meiga $round 'before'))
        $null = Measure-Panel $meiga $keys.Explorer -Draws
        Wait-Ms 2000
        Wait-Quiet $meiga 500
        $points.Add((Get-Point $meiga $round 'open'))
        $text = 'cancion'
        if ($hasRepos) {
            Send-PanelKey $meiga $keys.Escape
            Set-TabFolder $meiga $Repos
            $null = Measure-Panel $meiga $keys.Explorer -Draws
            $text = $Names[0]
        }
        foreach ($character in $text.ToCharArray()) {
            Wait-Ms $typingCadenceMs
            $null = Send-Key $meiga (New-CharacterKey $meiga $character)
        }
        $typed = $kitClock::Ms
        Wait-SearchEnd $meiga 30000
        Wait-Quiet $meiga 300
        if ($hasRepos) { $points.Add((Get-Point $meiga $round 'search')) }
        # The caret of the filter blinks until the caret timeout after the
        # last key, if Windows lets it blink.
        $left = $caret + 1000 - ($kitClock::Ms - $typed)
        if ($left -gt 0) { Wait-Ms ([int]$left) }
        Wait-Quiet $meiga 1000
        $open = Measure-Idle $meiga $round 'open'
        $windows.Add($open)
        Send-PanelKey $meiga $keys.Explorer
        Wait-Ms ($settleSeconds * 1000)
        Wait-Quiet $meiga 500
        $points.Add((Get-Point $meiga $round 'closed'))
        $closed = Measure-Idle $meiga $round 'closed'
        $windows.Add($closed)
        Stop-Meiga $meiga
        $memory = @($points | Where-Object { $_.round -eq $round } | ForEach-Object { '{0} {1} MB' -f $_.point, (Format-Number $_.private_mb 1) })
        Write-Log ('[{0}] round {1}: open {2} wake-ups/s, {3} frames; closed {4} wake-ups/s, {5} frames, {6} threads searching; {7}' -f $Name, $round,
            (Format-Number $open.wakeups_per_s), $open.frames, (Format-Number $closed.wakeups_per_s), $closed.frames, $closed.folder_search, ($memory -join ', '))
    }
}

function Add-Row([string]$Unit, [string]$Metric, [string]$Of, $Values, $Budget, [string]$Note = '') {
    $numbers = [double[]]@(@($Values) | Where-Object { $null -ne $_ } | ForEach-Object { [double]$_ })
    $stats = Get-Stats $numbers
    $result = if ($stats.n -eq 0) { 'no samples' }
    elseif ($null -eq $Budget) { '' }
    elseif ($stats.median -gt $Budget) { 'over' }
    elseif ($stats.p95 -gt $Budget) { 'p95 over' }
    else { 'within' }
    $rounded = { param($Value) if ($null -eq $Value) { $null } else { [Math]::Round([double]$Value, 3) } }
    $script:Rows.Add([pscustomobject][ordered]@{
            unit = $Unit
            metric = $Metric
            of = $Of
            n = $stats.n
            median = & $rounded $stats.median
            p95 = & $rounded $stats.p95
            max = & $rounded $stats.max
            budget = $Budget
            result = $result
            note = $Note
        })
}

# The rows of a unit of the panel, open or wsl-open, with the same budgets:
# 50 ms up to the entries of a folder (subphase 5.1), and 16 ms to open the
# panel again with the ones that it kept (subphase 5.7).
function Add-OpenRows([string]$Name) {
    $samples = @($script:Samples[$Name] | Where-Object { $_.counted })
    $labels = [ordered]@{
        open = 'Ctrl+Shift+E from another folder: key to its entries'
        F5 = 'F5: key to the entries read again'
        reopen = 'Ctrl+Shift+E again: key to the entries that it kept'
    }
    $budgets = @{ open = 50; F5 = 50; reopen = 16 }
    foreach ($what in $labels.Keys) {
        $these = @($samples | Where-Object { $_.what -eq $what })
        $reading = @($these | Where-Object { $_.reading }).Count
        $note = if ($reading) { "$reading said Reading... first" } else { '' }
        Add-Row $Name $labels[$what] 'ms' @($these | ForEach-Object { $_.latency_ms }) $budgets[$what] $note
    }
}

function Add-FilterRows([string]$Name, $Budget) {
    $samples = @($script:Samples[$Name] | Where-Object { $_.counted })
    foreach ($typing in @($samples | ForEach-Object { $_.typing } | Select-Object -Unique)) {
        $slowest = @($samples | Where-Object { $_.typing -eq $typing } | Group-Object round |
                ForEach-Object { ($_.Group | Measure-Object latency_ms -Maximum).Maximum })
        Add-Row $Name "$typing`: slowest key of each round" 'ms' $slowest $Budget
    }
    $worst = $samples | Sort-Object latency_ms -Descending | Select-Object -First 1
    $note = if ($worst) { 'the slowest: {0}, key {1} ({2}), round {3}' -f $worst.typing, $worst.key, $worst.text, $worst.round } else { '' }
    Add-Row $Name 'every key' 'ms' @($samples | ForEach-Object { $_.latency_ms }) $Budget $note
}

# The rows of a unit of the search. With -Near, through 9P, only the first
# of -Names, near the folder, has the budget (ADR 0043).
function Add-SearchRows([string]$Name, $Budget, [switch]$Near) {
    $samples = @($script:Samples[$Name] | Where-Object { $_.counted })
    foreach ($text in $Names) {
        foreach ($mode in 'pasted', 'typed') {
            $these = @($samples | Where-Object { $_.name -eq $text -and $_.mode -eq $mode })
            if ($these.Count -eq 0) { continue }
            $found = @($these | Where-Object { $_.entries })
            if ($found.Count -eq 0) {
                if ($mode -eq 'pasted') {
                    Add-Row $Name "$text, pasted: key to the end of its search, with no entry" 'ms' @($these | ForEach-Object { $_.latency_ms }) $null
                }
                else {
                    Add-Row $Name "$text, typed: no entry has it" 'ms' @() $null
                }
                continue
            }
            $notes = [Collections.Generic.List[string]]::new()
            if ($found.Count -lt $these.Count) { $notes.Add("$($these.Count - $found.Count) rounds without entries") }
            $missing = @($found | Where-Object { $null -eq $_.latency_ms }).Count
            if ($missing) { $notes.Add("$missing without a frame of entries in $($searchTimeoutMs / 1000) s") }
            if ($mode -eq 'typed') {
                $deferred = ($found | Measure-Object deferred -Sum).Sum
                if ($deferred) {
                    $low = Get-Stats ([double[]]@($found | Where-Object { $null -ne $_.low_ms } | ForEach-Object { [double]$_.low_ms }))
                    $notes.Add(('{0} of {1} keys drew their own frame late, with the timer of meiga; if it had their first entries: median {2} ms, p95 {3} ms' -f
                            $deferred, ($found | Measure-Object keys -Sum).Sum, (Format-Number $low.median), (Format-Number $low.p95)))
                }
                $metric = "$text, typed: slowest key to entries found below"
            }
            else {
                $metric = "$text, pasted: key to the first entries found below"
            }
            $judged = if (-not $Near -or $text -ceq $Names[0]) { $Budget } else { $null }
            Add-Row $Name $metric 'ms' @($found | ForEach-Object { $_.latency_ms }) $judged ($notes -join '; ')
        }
    }
}

# The rows of the idle unit, with the budgets of subphase 5.7 (ADR 0043):
# nothing of meiga wakes, but the threads of Windows, which count only in
# the wake-ups of meiga; 0.0 % of a core, below 0.05; no thread of the
# explorer once the panel is closed; and the memory over the one before
# the panel opens.
function Add-IdleRows {
    $windows = @($script:Samples['idle-windows'])
    $states = [ordered]@{ open = 'panel open, caret stopped'; closed = 'panel closed' }
    foreach ($state in $states.Keys) {
        $these = @($windows | Where-Object { $_.state -eq $state })
        $label = $states[$state]
        Add-Row 'idle' "$label`: wake-ups of meiga" '/s' @($these | ForEach-Object { $_.wakeups_per_s }) $null
        Add-Row 'idle' "$label`: wake-ups of the thread of its window" '/s' @($these | ForEach-Object { $_.window_wakeups_per_s }) 0
        Add-Row 'idle' "$label`: wake-ups of the threads of the explorer" '/s' @($these | ForEach-Object { $_.explorer_wakeups_per_s }) 0
        Add-Row 'idle' "$label`: processor" '% of a core' @($these | ForEach-Object { $_.cpu_pct }) 0.05
        Add-Row 'idle' "$label`: frames in $IdleSeconds s" 'frames' @($these | ForEach-Object { $_.frames }) 0
        Add-Row 'idle' "$label`: threads named folder reader" 'threads' @($these | ForEach-Object { $_.folder_reader }) 0
        $searching = if ($state -eq 'closed') { 0 } else { $null }
        Add-Row 'idle' "$label`: threads named folder search" 'threads' @($these | ForEach-Object { $_.folder_search }) $searching
    }
    $points = @($script:Samples['idle-points'])
    $labels = [ordered]@{
        before = 'before the panel opens'
        open = 'the panel open on 5 000 entries'
        search = 'after a search below -Repos'
        closed = "$settleSeconds s after closing the panel"
    }
    $budgets = @{ open = 1; search = 20; closed = 3 }
    foreach ($point in $labels.Keys) {
        $these = @($points | Where-Object { $_.point -eq $point })
        if ($these.Count -eq 0) { continue }
        Add-Row 'idle' "private memory, $($labels[$point])" 'MB' @($these | ForEach-Object { $_.private_mb }) $null
        if ($point -ne 'before') {
            $over = foreach ($sample in $these) {
                $first = $points | Where-Object { $_.round -eq $sample.round -and $_.point -eq 'before' } | Select-Object -First 1
                if ($first) { $sample.private_mb - $first.private_mb }
            }
            Add-Row 'idle' "private memory over the one before, $($labels[$point])" 'MB' @($over) $budgets[$point]
        }
        Add-Row 'idle' "threads, $($labels[$point])" 'threads' @($these | ForEach-Object { $_.threads }) $null
        if ($point -eq 'closed') {
            Add-Row 'idle' "threads of the explorer, $($labels[$point])" 'threads' @($these | ForEach-Object { $_.folder_reader + $_.folder_search }) 0
        }
    }
}

function Save-Summary {
    Save-Csv 'summary' $script:Rows
    $summary = [ordered]@{
        started = $started.ToString('s', $invariant)
        saved = (Get-Date).ToString('s', $invariant)
        parameters = [ordered]@{
            path = $Path; rounds = $Rounds; repos = $Repos; names = @($Names); units = @($selected)
            away = [bool]$Away; idle_seconds = $IdleSeconds
        }
        environment = $script:Environment
        units = $script:Units
        rows = $script:Rows
    }
    $summary | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $OutDir 'summary.json') -Encoding utf8NoBOM
}

function Show-Summary {
    $table = foreach ($row in $script:Rows) {
        $budget = if ($null -eq $row.budget) { '' } else { "$($row.budget)" }
        [pscustomobject][ordered]@{
            Unit = $row.unit
            Metric = $row.metric
            N = $row.n
            Median = Format-Number $row.median
            P95 = Format-Number $row.p95
            Max = Format-Number $row.max
            Of = $row.of
            Budget = $budget
            Result = $row.result
        }
    }
    $text = ($table | Format-Table -AutoSize | Out-String -Width 400).Trim()
    $notes = @(foreach ($row in $script:Rows) { if ($row.note) { '  {0}, {1}: {2}' -f $row.unit, $row.metric, $row.note } })
    if ($notes.Count) { $text += "`n`nNotes:`n" + ($notes -join "`n") }
    Write-Host ''
    Write-Host $text
    [IO.File]::AppendAllText($logFile, "$text`n", $utf8)
    Write-Log 'Times from the key to the moment that the script read the line of its frame: an upper bound. Budgets: 50 ms (5.1), 16 ms (5.3) and 100 ms (5.4), also through 9P, and the ones of opening the panel again, of idle and of memory (5.7, ADR 0043).'
}

# The exception of a disturbance, inside the ones that PowerShell wraps
# around it, or $null.
function Get-Disturbance($Exception) {
    for ($inner = $Exception; $null -ne $inner; $inner = $inner.InnerException) {
        if ($inner -is [MeigaExplorerKit.DisturbedException]) { return $inner.Message }
    }
    $null
}

# Runs a unit: with -Away, once nobody has been at the session for
# $awaySettleSeconds, and again if somebody comes back meanwhile; and once
# more if it fails. A unit that pastes keeps the text of the clipboard when
# it starts, then, and puts it back when it ends, also when it is disturbed
# or fails. Saves its samples and adds its rows.
function Invoke-Unit($Item) {
    $name = $Item.Name
    $record = [ordered]@{ unit = $name; status = 'running'; tries = 0; failures = 0; disturbed = 0; seconds = $null; busy_cores = $null; session = $null; pastes = $null; layout = $null; error = $null }
    $script:Units[$name] = $record
    $script:Current = $record
    $clock = $null
    while ($true) {
        if ($Away) {
            $session = Wait-Away
            $guard::Arm($session.Connect, $session.Lock)
        }
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $record.tries++
        foreach ($list in $Item.Lists) { $script:Samples[$list] = [Collections.Generic.List[object]]::new() }
        $record.busy_cores = [Math]::Round($native::BusyCores(1000), 2)
        $record.session = Format-Session (Get-Session)
        Write-Log "[$name] try $($record.tries): the session is $($record.session), $(Format-Number $record.busy_cores) busy cores"
        $failure = $null
        $disturbance = $null
        if ($Item.Pastes) {
            $script:Clipboard = Save-Clipboard
            $script:Pasted = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
            $script:CanPaste = $script:Clipboard.CanPaste
            $record.pastes = $script:CanPaste
        }
        try {
            & $Item.Body
        }
        catch {
            $disturbance = Get-Disturbance $_.Exception
            if (-not $disturbance) {
                $failure = '{0} (line {1})' -f $_.Exception.Message, $_.InvocationInfo.ScriptLineNumber
            }
        }
        finally {
            $guard::Disarm()
            Stop-AllMeigas
            if ($Item.Pastes) { Restore-Clipboard }
        }
        if ($disturbance) {
            $record.disturbed++
            $script:AwaySince = $null
            Write-Log "[$name] DISTURBED: $disturbance. It runs again once nobody is at the session."
            if ($record.disturbed -lt 20) { continue }
            $record.status = 'gave up'
            $record.error = "disturbed $($record.disturbed) times"
            break
        }
        if (-not $failure) {
            $record.status = 'done'
            break
        }
        $record.failures++
        Write-Log "[$name] FAILED: $failure"
        if ($record.failures -lt 2) {
            Write-Log "[$name] it runs once more."
            continue
        }
        $record.status = 'failed'
        $record.error = $failure
        break
    }
    $record.seconds = [Math]::Round($clock.Elapsed.TotalSeconds, 1)
    $script:Current = $null
    if ($record.status -eq 'done') {
        foreach ($list in $Item.Lists) { Save-Csv $list $script:Samples[$list] }
        & $Item.Rows
        Write-Log "[$name] done in $(Format-Number $record.seconds 1) s"
    }
    else {
        $script:Errors++
        Write-Log "[$name] gave up: $($record.error)"
    }
    Save-Summary
}

# A folder of 5 000 entries, 500 folders and 4 500 files, with the names of
# the benchmark of the listing (crates/meiga-win/benches/listing.rs).
function New-MadeUp([string]$Folder) {
    $o = [char]0x00F3
    $capitalA = [char]0x00C1
    $eAcute = [char]0x00E9
    $files = 'IMG_{n:04}.jpg', 'informe {n}.docx', "canci${o}n {n}.mp3", "${capitalA}rbore_{n}.txt", 'README{n}.md',
    'data-{n}.json', 'Foto {n} (copia).png', 'z{n}.log', "${eAcute}poca {n}.ods", 'nota{n}.TXT'
    $null = [IO.Directory]::CreateDirectory($Folder)
    $empty = [byte[]]::new(0)
    for ($n = 0; $n -lt 5000; $n++) {
        if ($n % 10 -eq 0) {
            $name = switch ([int]($n / 10) % 4) {
                0 { "Cartafol $n" }
                1 { "src-$n" }
                2 { "${capitalA}nxeles $n" }
                default { 'build_{0:00000}' -f $n }
            }
            $null = [IO.Directory]::CreateDirectory([IO.Path]::Combine($Folder, $name))
        }
        else {
            # The files, counted apart from the folders, take each name in
            # turn.
            $file = $n - [int][Math]::Floor($n / 10) - 1
            $name = $files[$file % $files.Count].Replace('{n:04}', $n.ToString('0000', $invariant)).Replace('{n}', $n.ToString($invariant))
            [IO.File]::WriteAllBytes([IO.Path]::Combine($Folder, $name), $empty)
        }
    }
}

# The distribution of WSL that meiga lists first, as tools/check-explorer.ps1
# finds it: installed (State 1), and not an engine of Docker Desktop or
# Rancher Desktop, if the system has wsl.exe; the default one first, and then
# the others by name.
function Get-Distribution {
    if (-not (Test-Path -LiteralPath (Join-Path ([Environment]::SystemDirectory) 'wsl.exe'))) { return $null }
    $lxss = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Lxss'
    $key = Get-Item -LiteralPath $lxss -ErrorAction Ignore
    if (-not $key) { return $null }
    $default = $key.GetValue('DefaultDistribution')
    @(Get-ChildItem -LiteralPath $lxss -ErrorAction Ignore |
            ForEach-Object { Get-ItemProperty -LiteralPath $_.PSPath } |
            Where-Object {
                $_.PSObject.Properties['DistributionName'] -and $_.PSObject.Properties['State'] -and
                $_.State -eq 1 -and $_.DistributionName -notmatch '^(docker|rancher)-desktop'
            } |
            Sort-Object { $_.PSChildName -ne $default }, DistributionName |
            ForEach-Object DistributionName) | Select-Object -First 1
}

# Removes a folder, trying again for a moment while something that ended
# still holds a file. Returns whether it is gone.
function Remove-Folder([string]$Folder) {
    for ($try = 1; $try -le 10; $try++) {
        if (-not (Test-Path -LiteralPath $Folder)) { return $true }
        try { [IO.Directory]::Delete($Folder, $true) }
        catch { Start-Sleep -Milliseconds 500 }
    }
    -not (Test-Path -LiteralPath $Folder)
}

$started = Get-Date
$stamp = $started.ToString('yyyyMMdd-HHmmss', $invariant)
$OutDir = Join-Path $repository ".perf\explorer\$stamp"
$null = New-Item -ItemType Directory -Force -Path $OutDir
$logFile = Join-Path $OutDir 'measure.log'
$selected = @(if ($Unit -contains 'All') { 'Open', 'Filter', 'Search', 'Wsl', 'Idle' } else { $Unit })

# What the measurement makes in the temporary folder: the made-up folder, the
# APPDATA and the LOCALAPPDATA of meiga, the program of its tab and the files
# where it reads its folders.
$root = Join-Path ([IO.Path]::GetTempPath()) "meiga-measure-explorer-$PID"
$appData = Join-Path $root 'appdata'
$localAppData = Join-Path $root 'localappdata'
$madeUp = Join-Path $root 'entries'
$quietScript = Join-Path $root 'quiet.ps1'

# The program of the tab: the PowerShell that runs this script, or Windows
# PowerShell. It reads nothing, and runs with -NoProfile and -NonInteractive,
# with which PSReadLine does not load; if it ever did, its history would go
# to a file of the measurement: APPDATA does not move it, as PSReadLine finds
# the folder of the user with Windows.
$quietText = @'
# The program of the tab of meiga.exe in tools/perf/measure-explorer.ps1. It
# hides the cursor, which so never blinks, and tells meiga the folder of its
# shell (OSC 9;9), where the explorer opens, and a title (OSC 0), which the
# window shows once meiga has read both, from the two lines of a file; then
# it waits until the measurement sets its event, to tell it another folder.
$ErrorActionPreference = 'Stop'
if (Get-Module -Name PSReadLine) {
    Set-PSReadLineOption -HistorySaveStyle SaveNothing -HistorySavePath ([System.IO.Path]::ChangeExtension($env:MEIGA_MEASURE_EXPLORER_FOLDER, '.history.txt'))
}
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false
$go = [System.Threading.EventWaitHandle]::OpenExisting("$($env:MEIGA_MEASURE_EXPLORER)-go")
$e = [char]27
while ($true) {
    $lines = [System.IO.File]::ReadAllLines($env:MEIGA_MEASURE_EXPLORER_FOLDER)
    [Console]::Out.Write("$e[?25l$e]9;9;`"$($lines[0])`"$e\$e]0;$($lines[1])$e\")
    [Console]::Out.Flush()
    $null = $go.WaitOne()
}
'@
$quietProgram = Join-Path $PSHOME 'pwsh.exe'
if (-not (Test-Path -LiteralPath $quietProgram -PathType Leaf)) {
    $quietProgram = Join-Path ([Environment]::SystemDirectory) 'WindowsPowerShell\v1.0\powershell.exe'
}
$profileName = 'Measure explorer'
$quietCommand = '"{0}" -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "{1}"' -f $quietProgram, $quietScript
# Without the shell integration, which would tell meiga other folders.
$config = @(
    '# Written by tools/perf/measure-explorer.ps1.'
    "default_profile = $(ConvertTo-TomlString $profileName)"
    'shell_integration = false'
    ''
    '[[profiles]]'
    "name = $(ConvertTo-TomlString $profileName)"
    "command = $(ConvertTo-TomlString $quietCommand)"
    "directory = $(ConvertTo-TomlString $madeUp)"
)

$script:Sequence = 0
$script:Meigas = [Collections.Generic.List[object]]::new()
$script:Samples = @{}
$script:Rows = [Collections.Generic.List[object]]::new()
$script:Units = [ordered]@{}
$script:Current = $null
$script:Errors = 0
$script:CanPaste = $false
$script:Clipboard = $null
$script:Pasted = $null
$script:AwayState = $null
$script:AwaySince = $null
$script:Environment = [ordered]@{}
$distribution = $null
$wslMadeUp = $null
$hasRepos = $false
try {
    $sessionText = if ($Away) { "each unit runs once the session has been disconnected or locked for $awaySettleSeconds s (-Away)" } else { 'the units run at once' }
    Write-Log "measure-explorer: $($selected -join ', '); $Rounds counted rounds, after one that is not, but in idle; $sessionText."
    Write-Log "  meiga: $Path"
    Write-Log "  results: $OutDir"
    $null = New-Item -ItemType Directory -Force -Path $root, (Join-Path $appData 'meiga'), $localAppData
    [IO.File]::WriteAllText($quietScript, $quietText, $utf8)
    [IO.File]::WriteAllText((Join-Path $appData 'meiga\config.toml'), ($config -join "`n") + "`n", $utf8)
    $clock = [Diagnostics.Stopwatch]::StartNew()
    New-MadeUp $madeUp
    Write-Log "  made 5 000 entries in $madeUp in $(Format-Number $clock.Elapsed.TotalSeconds 1) s"
    $hasRepos = Test-Path -LiteralPath $Repos -PathType Container
    if (-not $hasRepos -and ('Search' -in $selected -or 'Idle' -in $selected)) {
        Write-Log "  $Repos does not exist: the search below it is left out."
    }
    if ('Wsl' -in $selected) {
        $distribution = Get-Distribution
        if (-not $distribution) {
            Write-Log '  WSL has no distribution: the units through 9P are left out.'
        }
        elseif (-not (Test-Path -LiteralPath "\\wsl.localhost\$distribution\var\tmp" -PathType Container)) {
            Write-Log "  \\wsl.localhost\$distribution\var\tmp cannot be reached: the units through 9P are left out."
            $distribution = $null
        }
        else {
            # Not in /tmp: systemd empties it when the distribution starts.
            $wslMadeUp = "\\wsl.localhost\$distribution\var\tmp\meiga-measure-explorer-$PID"
            $clock.Restart()
            New-MadeUp $wslMadeUp
            Write-Log "  made 5 000 entries in $wslMadeUp, through 9P, in $(Format-Number $clock.Elapsed.TotalSeconds 1) s"
        }
    }
    $item = Get-Item -LiteralPath $Path
    $commit = try { "$(& git -C $repository rev-parse --short HEAD 2>$null)".Trim() } catch { '' }
    $script:Environment = [ordered]@{
        meiga = $Path
        meiga_bytes = $item.Length
        meiga_written = $item.LastWriteTime.ToString('s', $invariant)
        commit = $commit
        windows = [Environment]::OSVersion.Version.ToString()
        processors = [Environment]::ProcessorCount
        remote_session = $native::GetSystemMetrics(0x1000) -ne 0
        session = Format-Session (Get-Session)
        screen = '{0}x{1}' -f $native::GetSystemMetrics(0), $native::GetSystemMetrics(1)
        caret_blink_ms = $native::GetCaretBlinkTime()
        caret_timeout_ms = $native::CaretTimeout()
        powershell = $PSVersionTable.PSVersion.ToString()
        tab_program = $quietProgram
        repos = $Repos
        repos_exists = $hasRepos
        distribution = $distribution
    }

    $plan = [Collections.Generic.List[object]]::new()
    if ('Open' -in $selected) {
        $plan.Add([pscustomobject]@{ Name = 'open'; Pastes = $false; Lists = @('open'); Body = { Invoke-OpenUnit 'open' $madeUp }; Rows = { Add-OpenRows 'open' } })
    }
    if ('Filter' -in $selected) {
        $plan.Add([pscustomobject]@{ Name = 'filter'; Pastes = $true; Lists = @('filter'); Body = { Invoke-FilterUnit 'filter' $madeUp }; Rows = { Add-FilterRows 'filter' 16 } })
    }
    if ('Search' -in $selected -and $hasRepos) {
        $plan.Add([pscustomobject]@{ Name = 'search'; Pastes = $true; Lists = @('search', 'search-keys'); Body = { Invoke-SearchUnit 'search' $Repos }; Rows = { Add-SearchRows 'search' 100 } })
    }
    if ($wslMadeUp) {
        $plan.Add([pscustomobject]@{ Name = 'wsl-open'; Pastes = $false; Lists = @('wsl-open'); Body = { Invoke-OpenUnit 'wsl-open' $wslMadeUp }; Rows = { Add-OpenRows 'wsl-open' } })
        $plan.Add([pscustomobject]@{ Name = 'wsl-filter'; Pastes = $true; Lists = @('wsl-filter'); Body = { Invoke-FilterUnit 'wsl-filter' $wslMadeUp }; Rows = { Add-FilterRows 'wsl-filter' 16 } })
        $plan.Add([pscustomobject]@{
                Name = 'wsl-search'; Pastes = $true; Lists = @('wsl-search', 'wsl-search-keys'); Body = { Invoke-SearchUnit 'wsl-search' "\\wsl.localhost\$distribution\usr" }
                Rows = { Add-SearchRows 'wsl-search' 100 -Near }
            })
    }
    if ('Idle' -in $selected) {
        $plan.Add([pscustomobject]@{ Name = 'idle'; Pastes = $false; Lists = @('idle-points', 'idle-windows'); Body = { Invoke-IdleUnit 'idle' }; Rows = { Add-IdleRows } })
    }
    foreach ($entry in $plan) {
        Invoke-Unit $entry
    }
    Show-Summary
}
finally {
    $guard::Disarm()
    Stop-AllMeigas
    if (-not (Remove-Folder $root)) {
        Write-Log "Could not remove $root."
    }
    if ($wslMadeUp -and -not (Remove-Folder $wslMadeUp)) {
        & (Join-Path ([Environment]::SystemDirectory) 'wsl.exe') -d $distribution -e rm -rf -- "/var/tmp/meiga-measure-explorer-$PID" 2>$null
        if (Test-Path -LiteralPath $wslMadeUp) { Write-Log "Could not remove $wslMadeUp." }
    }
    Save-Summary
    Write-Log "Results: $OutDir"
}
if ($script:Errors -gt 0) {
    Write-Log "$($script:Errors) units could not be measured."
    exit 1
}
exit 0
