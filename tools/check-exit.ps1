<#
.SYNOPSIS
Checks what meiga.exe does when the program of a tab ends: a clean end, with
exit code 0, closes the tab, and the last one the window; any other end, or
a program that cannot start, leaves the tab, which tells it, and then Enter
starts the program again, and Ctrl+D closes the tab.

.DESCRIPTION
Starts meiga.exe with its frame log (--trace-frames) and an APPDATA of its own,
whose config.toml has two profiles, Probe, the default one, and Later, which
run the same PowerShell script, Later in a folder that is not there at first;
and hides the shells that meiga finds. meiga gets a LOCALAPPDATA of its own
too, where it saves its session (ADR 0049). The script of each tab writes its
folder and the size of its console in a file of its own, and in another one the
keys that its program gets; it writes the text that the check gives it, and it
ends when the check tells it to, with an exit code, after some text or none. A
window narrower than 1015 pixels at a scale of 100 %, as the one that meiga
opens in CI, gets that width, as in check-manytabs.ps1, so that the five tabs
of the first step fit in the bar, beside the button of the explorer, without
scrolling it.

The check reads the lines of the terminal with a triple click, which copies
them to the clipboard, and types the keys as check-shortcuts.ps1 does. The
keys that nothing can show go with a move of the pointer onto a button of
the bar, after them: once the window draws the button, it has taken them.
It checks that:

- when the program of a hidden tab ends with exit code 0, its tab closes;
  if the menu of the profiles, opened after the menu of that tab, or the
  menu of another tab is open, it stays open, and only the bar is drawn,
  and then the menu of the profiles takes Esc; if the menu of that tab is
  open, it closes with it, and then the program of the tab that is shown
  gets Esc;
- when the program of the tab that is shown ends with exit code 0, its tab
  closes, and the one on its left is shown, with one full frame; if the
  menu of the profiles is open, it stays open, and then takes Esc; if the
  menu of that tab is open, it closes with it, and then the program of the
  tab that is shown gets Esc;
- when the program of the last tab ends with exit code 3, after writing
  "bye", the tab stays, with "bye", the line of the exit code in a row of its
  own below it, and below that what can be done then; meiga goes on;
- then the keys that are not shortcuts do nothing, and draw nothing: the
  selection stays; and Ctrl+Enter and AltGr+D neither start the program
  again nor close the tab;
- Enter, which repeats once, starts the program again in the same tab, with
  the same command line and folder, and shows it with one full frame; the new
  program gets neither the repeat of Enter nor Enter going up; and what the
  last program wrote goes to the history, where Ctrl+Shift+Home shows it;
- while the program of a tab runs, Restart tab is disabled in the menu of
  the tab: Shift+F10 opens it with Rename tab highlighted, and Down three
  times goes to Close tab, past Duplicate tab, Restart tab, the separator,
  Add tab to new group, the items of the groups that are disabled without
  groups, and the other separator, and Enter chooses it;
- when the program ends with exit code 1 at the start of a row, the line of
  the exit code goes in that row;
- when the program of a hidden tab ends with exit code 4, also after it
  wrote a line and gave a title, which draw only its tab in the bar, its tab
  stays, and only its tab is drawn again, which tells it (ADR 0025); on the
  menu that the right button opens on it, Down three times highlights
  Restart tab, which Enter chooses: the program starts again in the hidden
  tab, with the lower priority of a hidden tab from the start, and the tab
  is not shown;
- Ctrl+D closes the tab that is shown, whose program ended, and shows the
  next one, whose program gets neither D nor Ctrl going up;
- Ctrl+Shift+2 opens Later, whose folder is not there, and its tab tells why
  its program could not start, that its folder is not there, and what can be
  done then; Enter tries again, with one full frame, and once the folder is
  there, starts it there;
- while a message box is open, the programs of a hidden tab and of the tab
  that is shown end with exit code 0, and once the box closes, both tabs
  close, and the last one closes the window: meiga.exe ends with exit code
  0, and the consoles end too;
- when the program of the command line of meiga.exe ends with exit code 0,
  meiga.exe ends with exit code 0 too;
- when the window closes, right after a third tab opens, in the same batch
  of messages, and the program of the first tab, as its console closes,
  starts another one in it, which connects to the console while ConPTY
  closes it, the session of that tab does not end: meiga waits for it, also
  once the sessions of the second tab and of the third one, which was
  starting (ADR 0028), have ended, and 10 s after the program of the first
  tab ended, the session ends the programs left in it (ADR 0011); then
  meiga.exe ends with exit code 0, less than 17 s after its window closed,
  and leaves nothing of its tabs (ADR 0026).

The last run starts meiga.exe in a job of the check, with the script of
Probe, with -Closer, as the program of its first tab: when its console
closes, the script starts cmd in it, which runs ping. The job tells what
meiga leaves, and ends it.

Before each start but the first, the check deletes the session that the last
one saved in its LOCALAPPDATA, which meiga would restore (ADR 0050).

It needs PowerShell 7 (pwsh) in the PATH, for the script of the tabs. It
uses the clipboard, and puts back the plain text that it had; if it has
something else, such as an image, files or a rich text, which it could not
put back, or a text that its program keeps out of the clipboard history,
such as a password, which it clears later, it stops before it changes it.

If a check fails, the script ends meiga.exe, and what it left in the job of
the last run, and keeps its folder, with the frame logs and the files of the
tabs.

.PARAMETER Path
The executable to check. Defaults to target\release\meiga.exe.

.PARAMETER TimeoutSeconds
How long to wait for the window, for each program to start and to end, for
each line of the terminal, and for each frame. In the last run, meiga.exe has
to end less than 17 s after its window closes: the check waits that much
longer for it, to tell how long it took, and that long for its tabs once it
has ended.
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

if (-not ('Meiga.Tools.ExitCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name ExitCheck -MemberDefinition @'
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

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsWindowVisible(IntPtr window);

[DllImport("user32.dll")]
public static extern IntPtr GetWindow(IntPtr window, uint command);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool EnumWindows(EnumProc callback, IntPtr parameter);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool EnumThreadWindows(uint thread, EnumProc callback, IntPtr parameter);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern int GetClassNameW(IntPtr window, System.Text.StringBuilder name, int count);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern uint GetDlgItemTextW(IntPtr dialog, int id, System.Text.StringBuilder text, int count);

[DllImport("user32.dll")]
static extern int CountClipboardFormats();

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool OpenClipboard(IntPtr owner);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool EmptyClipboard();

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool CloseClipboard();

[DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
static extern uint GetLongPathNameW(string path, System.Text.StringBuilder longPath, uint length);

[DllImport("kernel32.dll", SetLastError = true)]
static extern IntPtr OpenThread(uint access, [MarshalAs(UnmanagedType.Bool)] bool inherit, uint id);

[DllImport("kernel32.dll", SetLastError = true)]
static extern IntPtr OpenProcess(uint access, [MarshalAs(UnmanagedType.Bool)] bool inherit, uint id);

// The next thread of a process, after `thread`, or the first one if it is
// null: a handle to it with `access`. It returns STATUS_NO_MORE_ENTRIES
// after the last one.
[DllImport("ntdll.dll")]
static extern int NtGetNextThread(IntPtr process, IntPtr thread, uint access, uint attributes, uint flags, out IntPtr next);

[DllImport("kernel32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool GetExitCodeThread(IntPtr thread, out uint code);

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
// reads the posted messages first. Unless `state` is null, the thread of
// the window gets it as its key state, which this thread shares: the key
// state changes as the thread reads its input, so it is set while the
// thread is suspended, for the keys of the messages. The messages of the
// mouse leave it as it is.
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

// The priorities of the threads of a process whose names start with
// `prefix`, by name, or null if the process cannot be opened. It walks the
// threads of that process only (NtGetNextThread), in a fraction of a
// millisecond, while a snapshot of all the processes (Process.Threads) takes
// tens of milliseconds on a busy machine. It leaves out the threads that
// have ended: they stay in their process while a handle to them is open, as
// the ones of the writers of closed sessions that meiga keeps (ADR 0026).
public static System.Collections.Generic.Dictionary<string, int> PrioritiesOf(int process, string prefix)
{
    // PROCESS_QUERY_INFORMATION: NtGetNextThread needs more than the
    // limited one.
    IntPtr target = OpenProcess(0x0400, false, (uint)process);
    if (target == IntPtr.Zero) return null;
    var found = new System.Collections.Generic.Dictionary<string, int>();
    try
    {
        IntPtr thread = IntPtr.Zero;
        while (true)
        {
            IntPtr next;
            // THREAD_QUERY_LIMITED_INFORMATION
            int status = NtGetNextThread(target, thread, 0x0800, 0, 0, out next);
            if (thread != IntPtr.Zero) CloseHandle(thread);
            // STATUS_NO_MORE_ENTRIES, also once the process has ended.
            if (status != 0) break;
            thread = next;
            uint code;
            // STILL_ACTIVE
            if (!GetExitCodeThread(thread, out code) || code != 259) continue;
            IntPtr text;
            if (GetThreadDescription(thread, out text) < 0) continue;
            string description;
            try { description = Marshal.PtrToStringUni(text); }
            finally { LocalFree(text); }
            if (description != null && description.StartsWith(prefix, StringComparison.Ordinal))
                found[description] = GetThreadPriority(thread);
        }
    }
    finally { CloseHandle(target); }
    return found;
}

// The priority of the thread of a process whose name is `name`, or null if
// the process has none, or has ended.
public static int? PriorityOf(int process, string name)
{
    var found = PrioritiesOf(process, name);
    int priority;
    if (found == null || !found.TryGetValue(name, out priority)) return null;
    return priority;
}

static string ClassOf(IntPtr window)
{
    var name = new System.Text.StringBuilder(256);
    GetClassNameW(window, name, name.Capacity);
    return name.ToString();
}

// The top-level window of the class `name` of the process `process`, also a
// hidden one, or zero.
public static IntPtr WindowOf(int process, string name)
{
    IntPtr found = IntPtr.Zero;
    EnumWindows((window, parameter) =>
    {
        uint owner;
        GetWindowThreadProcessId(window, out owner);
        if (owner != (uint)process || ClassOf(window) != name) return true;
        found = window;
        return false;
    }, IntPtr.Zero);
    return found;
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
    var text = new System.Text.StringBuilder(16384);
    GetDlgItemTextW(dialog, 0xFFFF, text, text.Capacity);
    return text.ToString();
}

// Empties the clipboard. Returns whether it could.
public static bool ClearClipboard()
{
    if (!OpenClipboard(IntPtr.Zero)) return false;
    try { return EmptyClipboard(); }
    finally { CloseClipboard(); }
}

[DllImport("user32.dll")]
static extern IntPtr GetClipboardData(uint format);

[DllImport("user32.dll")]
static extern uint EnumClipboardFormats(uint format);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern int GetClipboardFormatNameW(uint format, System.Text.StringBuilder name, int max);

[DllImport("user32.dll")]
static extern IntPtr SetClipboardData(uint format, IntPtr memory);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern uint RegisterClipboardFormatW(string name);

[DllImport("kernel32.dll")]
static extern IntPtr GlobalAlloc(uint flags, UIntPtr bytes);

[DllImport("kernel32.dll")]
static extern IntPtr GlobalLock(IntPtr memory);

[DllImport("kernel32.dll")]
static extern bool GlobalUnlock(IntPtr memory);

[DllImport("kernel32.dll")]
static extern UIntPtr GlobalSize(IntPtr memory);

[DllImport("kernel32.dll")]
static extern IntPtr GlobalFree(IntPtr memory);

// The formats that come with a text without being part of it, which SetText
// can leave out: the ones of OLE and of .NET, and the one of Remote Desktop.
static readonly string[] Plumbing = { "DataObject", "Ole Private Data", "System.String", "Terminal Services Private Data" };

// The formats with which a program keeps a text out of the clipboard history
// and of the cloud clipboard, as password managers do with the passwords that
// they copy, which they clear later: the first two by being there, and the
// other two with a DWORD of 0, as 1 asks for it to go there; and the mark of
// the texts that the tools of meiga put in the clipboard with the first one,
// to tell them apart.
static readonly string[] Exclude = { "ExcludeClipboardContentFromMonitorProcessing", "Clipboard Viewer Ignore" };
static readonly string[] Allow = { "CanIncludeInClipboardHistory", "CanUploadToCloudClipboard" };
const string Mark = "MeigaToolsText";

// What the clipboard has, opened once: "empty"; "text", a plain text, which
// SetText can put back, in `text`: the formats of a text, and the ones that
// only come with it, also the ones of the history with the mark of the tools
// of meiga; "secret", a text that another program keeps out of the history,
// as a password, whatever else it has, which the check does not take;
// "other", anything else, as an image, files or the formats of a rich text,
// as HTML, which come with their text; or "busy", while another program
// keeps the clipboard open.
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
            var name = new System.Text.StringBuilder(256);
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

// Whether a format that says with a DWORD if a text may go to the clipboard
// history, or to the cloud clipboard, lets it: not with 0, nor without its
// DWORD. The clipboard is open.
static bool Allows(uint format)
{
    IntPtr data = GetClipboardData(format);
    if (data == IntPtr.Zero || GlobalSize(data).ToUInt64() < 4) return false;
    IntPtr locked = GlobalLock(data);
    if (locked == IntPtr.Zero) return false;
    try { return Marshal.ReadInt32(locked) != 0; }
    finally { GlobalUnlock(data); }
}

// The text of the clipboard, or null while another program keeps it open,
// or if it has no text. Get-Clipboard of PowerShell 7 gives an empty text
// then, as if the clipboard had it.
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

// Puts a text in the clipboard, with the format that keeps it out of the
// clipboard history of Windows and of the cloud clipboard,
// ExcludeClipboardContentFromMonitorProcessing, and the mark of the tools of
// meiga. Returns whether it could: another program can keep the clipboard
// open.
public static bool SetText(string text)
{
    if (!OpenClipboard(IntPtr.Zero)) return false;
    try
    {
        return EmptyClipboard() && PutClipboard(13, System.Text.Encoding.Unicode.GetBytes(text + "\0"))
            && PutClipboard(RegisterClipboardFormatW("ExcludeClipboardContentFromMonitorProcessing"), new byte[4])
            && PutClipboard(RegisterClipboardFormatW(Mark), new byte[4]);
    }
    finally { CloseClipboard(); }
}

// Gives the clipboard, open, a copy of bytes in a format; the clipboard owns
// the memory once it takes it.
static bool PutClipboard(uint format, byte[] bytes)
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

// The long form of the path of a folder that exists: with the long names of
// the folders that have a short one too, as RUNNER~1.
public static string LongPathOf(string path)
{
    var longPath = new System.Text.StringBuilder(32768);
    uint length = GetLongPathNameW(path, longPath, (uint)longPath.Capacity);
    if (length == 0 || length >= longPath.Capacity) throw new System.ComponentModel.Win32Exception();
    return longPath.ToString();
}

[DllImport("kernel32.dll", SetLastError = true)]
static extern IntPtr CreateJobObjectW(IntPtr attributes, IntPtr name);

[DllImport("kernel32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool SetInformationJobObject(IntPtr job, int infoClass, byte[] info, uint length);

[DllImport("kernel32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool QueryInformationJobObject(IntPtr job, int infoClass, byte[] info, uint length, IntPtr returned);

[DllImport("kernel32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);

// A job that ends its processes when its last handle closes, as when this
// script ends: JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, in the LimitFlags of a
// JOBOBJECT_EXTENDED_LIMIT_INFORMATION, 144 bytes on x64, at 16.
public static IntPtr NewJob()
{
    IntPtr job = CreateJobObjectW(IntPtr.Zero, IntPtr.Zero);
    if (job == IntPtr.Zero) throw new System.ComponentModel.Win32Exception();
    var limits = new byte[144];
    BitConverter.GetBytes(0x2000).CopyTo(limits, 16);
    // JobObjectExtendedLimitInformation
    if (!SetInformationJobObject(job, 9, limits, (uint)limits.Length))
    {
        var error = new System.ComponentModel.Win32Exception();
        CloseHandle(job);
        throw error;
    }
    return job;
}

// Starts a process and puts it in `job` right away: the processes that it
// starts from then on are in the job too. Process.Start cannot start it
// suspended, so it runs outside the job for a moment, and a process that it
// started then would not be in it: the caller checks the ones it needs.
public static System.Diagnostics.Process StartInJob(System.Diagnostics.ProcessStartInfo info, IntPtr job)
{
    var started = System.Diagnostics.Process.Start(info);
    if (!AssignProcessToJobObject(job, started.Handle))
    {
        var error = new System.ComponentModel.Win32Exception();
        started.Kill();
        started.Dispose();
        throw error;
    }
    return started;
}

// The numbers of the processes in a job, also in the jobs inside it: a
// JOBOBJECT_BASIC_PROCESS_ID_LIST, with how many numbers it has at 4, and
// the numbers from 8, of 8 bytes on x64.
public static long[] ProcessesIn(IntPtr job)
{
    var list = new byte[8 + 8 * 1024];
    // JobObjectBasicProcessIdList
    if (!QueryInformationJobObject(job, 3, list, (uint)list.Length, IntPtr.Zero)) throw new System.ComponentModel.Win32Exception();
    var ids = new long[BitConverter.ToInt32(list, 4)];
    for (int i = 0; i < ids.Length; i++) ids[i] = BitConverter.ToInt64(list, 8 + 8 * i);
    return ids;
}

// Closes a job of NewJob, which ends the processes left in it.
public static void CloseJob(IntPtr job)
{
    CloseHandle(job);
}
'@
}
$api = [Meiga.Tools.ExitCheck]

$WM_CLOSE = 0x0010
$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_SYSKEYDOWN = 0x0104
$WM_SYSKEYUP = 0x0105
$WM_COMMAND = 0x0111
$WM_MOUSEMOVE = 0x0200
$WM_LBUTTONDOWN = 0x0201
$WM_LBUTTONUP = 0x0202
$WM_RBUTTONDOWN = 0x0204
$WM_RBUTTONUP = 0x0205
$MK_LBUTTON = 0x0001
$MK_RBUTTON = 0x0002
$SWP_NOMOVE = 0x0002
$SWP_NOZORDER = 0x0004
$SWP_NOACTIVATE = 0x0010
$MAPVK_VK_TO_VSC = 0
$GW_OWNER = 4
$IDCANCEL = 2
$VK_CONTROL = 0x11
$VK_MENU = 0x12
$VK_Z = 0x5A
$VK_F10 = 0x79
$THREAD_PRIORITY_NORMAL = 0
$THREAD_PRIORITY_BELOW_NORMAL = -1
# The console of each tab: the one of the ConPTY of meiga, or the one of
# Windows if the ConPTY is not next to meiga.exe.
$consoles = 'OpenConsole.exe', 'conhost.exe'
# The modifier keys of the chords: the keys whose messages go down and up,
# each one with whether it is an extended key, and the keys that they set
# down in the key state. AltGr is the left Ctrl and the right Alt, as Windows
# gives it.
$chordKeys = @{
    Ctrl = , @{ Code = 0x11; Extended = $false; Down = 0x11, 0xA2 }
    Shift = , @{ Code = 0x10; Extended = $false; Down = 0x10, 0xA0 }
    Alt = , @{ Code = 0x12; Extended = $false; Down = 0x12, 0xA4 }
    AltGr = @{ Code = 0x11; Extended = $false; Down = 0x11, 0xA2 }, @{ Code = 0x12; Extended = $true; Down = 0x12, 0xA5 }
}
# The keys that a keyboard sends as extended ones: Page Up, Page Down, End,
# Home, the arrows, Insert and Delete.
$extendedKeys = @(0x21..0x28) + @(0x2D, 0x2E)

# The script of the tabs of Probe and Later. It writes a line with its
# number, its folder, the size of its console and the size in pixels of the
# text area of the terminal, and then the keys that its program gets, until
# the check tells it how to end: with an exit code, after some text or none.
# With -Closer, in the first tab of the last run, it only waits until its
# console closes, and then starts another program in it.
$program = @'
param([Parameter(Mandatory)][string]$Work, [switch]$Closer)
$ErrorActionPreference = 'Stop'
# The cursor is hidden, so that it never blinks; then a line that tells the
# screen of this program from the ones of the programs before it in its tab.
[Console]::Out.Write("$([char]27)[?25lprobe-$PID`r`n")
Add-Type -Namespace MeigaCheck -Name Input -MemberDefinition @"
[DllImport("kernel32.dll")] public static extern System.IntPtr GetStdHandle(int handle);
[DllImport("kernel32.dll")] public static extern bool ReadConsoleInputW(System.IntPtr handle, [System.Runtime.InteropServices.Out] byte[] records, uint count, out uint read);
[DllImport("kernel32.dll")] public static extern bool FlushConsoleInputBuffer(System.IntPtr handle);
[DllImport("kernel32.dll")] public static extern uint WaitForMultipleObjects(uint count, System.IntPtr[] handles, bool all, uint milliseconds);
"@
if ($Closer) {
    # When its console closes, this program starts another one in it, as the
    # shell of a tab can, such as the git of its prompt: the new program
    # connects to the console while ConPTY closes it, and the session does
    # not end (ADR 0011). It writes the number of the new program, or why it
    # could not start it, in a file. Windows calls the handler on a thread of
    # its own, which has no runspace of PowerShell: it is in C#.
    Add-Type -TypeDefinition @"
using System;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading;

namespace MeigaCheck
{
    public static class Closer
    {
        delegate bool Handler(uint signal);

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool SetConsoleCtrlHandler(Handler handler, bool add);

        // Here, so that the collector does not free it while Windows can call it.
        static Handler handler;
        static string file;

        public static void Start(string path)
        {
            file = path;
            handler = OnSignal;
            if (!SetConsoleCtrlHandler(handler, true)) throw new System.ComponentModel.Win32Exception();
        }

        static bool OnSignal(uint signal)
        {
            // CTRL_CLOSE_EVENT
            if (signal != 2) return false;
            try
            {
                var info = new ProcessStartInfo("cmd.exe", "/d /c ping -n 30 127.0.0.1 >nul") { UseShellExecute = false };
                using (var started = Process.Start(info)) File.WriteAllText(file, started.Id.ToString());
            }
            catch (Exception error)
            {
                File.WriteAllText(file, error.Message);
            }
            // So that it starts before this program ends. And so that this
            // program ends a while after its console closes, as a shell that
            // saves its history does: a writer that counted its 10 s from the
            // close, and not from the last program that ended, would end the
            // session sooner than 10 s after this program (step 14).
            Thread.Sleep(500);
            return true;
        }
    }
}
"@
    [MeigaCheck.Closer]::Start((Join-Path $Work "closer-$PID.txt"))
}
$in = [MeigaCheck.Input]::GetStdHandle(-10)
# The check sets it once it has written how this script ends.
$stop = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::ManualReset, "meiga-check-exit-$PID")
# And this one once it has written some text for this script to write, which
# goes on then.
$write = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "meiga-check-exit-write-$PID")
# The size in pixels of the text area of the terminal, which tells the size
# of its cells: the script asks for it (CSI 14 t), and then for the
# attributes of the terminal (DA1), whose answer always comes, from meiga or
# from the console of Windows, which answers it itself, and swallows the
# first question. The answers come as keys, which the script reads until the
# one of DA1; then it drops the keys that go up, which would reach the file
# of the keys.
[Console]::Out.Write("$([char]27)[14t$([char]27)[c")
[Console]::Out.Flush()
$answer = [Text.StringBuilder]::new()
$deadline = [DateTime]::UtcNow.AddSeconds(10)
while ($answer.ToString() -notmatch '\x1b\[\?[0-9;]*c' -and [DateTime]::UtcNow -lt $deadline) {
    if ([Console]::KeyAvailable) { $null = $answer.Append([Console]::ReadKey($true).KeyChar) }
    else { [Threading.Thread]::Sleep(5) }
}
$null = [MeigaCheck.Input]::FlushConsoleInputBuffer($in)
$pixels = if ($answer.ToString() -match '\x1b\[4;(\d+);(\d+)t') { "$($Matches[1]) $($Matches[2])" } else { '' }
# The folder of the program, the size of its console, the grid of the
# terminal, and the height and the width of its text area, if the terminal
# told them.
[IO.File]::WriteAllText((Join-Path $Work "info-$PID.txt"), "$([Environment]::CurrentDirectory)`n$([Console]::WindowWidth) $([Console]::WindowHeight)`n$pixels`n")
# Up to 64 INPUT_RECORD of 20 bytes: the type of the event in the first two
# and, for a key, whether it goes down from byte 4, and its virtual-key code
# from byte 10.
$records = [byte[]]::new(20 * 64)
# The virtual-key code of each key, with + when it goes down and - when it
# goes up, in a file that the check reads while this script writes it. Once
# the file is there, the script reads the keys.
$file = [IO.FileStream]::new((Join-Path $Work "keys-$PID.txt"), [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::ReadWrite)
# With -Closer, the program only waits until its console closes.
if ($Closer) { [Threading.Thread]::Sleep([Threading.Timeout]::Infinite) }
$handles = [IntPtr[]]@($in, $stop.SafeWaitHandle.DangerousGetHandle(), $write.SafeWaitHandle.DangerousGetHandle())
while ($true) {
    $signaled = [MeigaCheck.Input]::WaitForMultipleObjects(3, $handles, $false, [uint32]::MaxValue)
    if ($signaled -eq 1) {
        # Its exit code, and the text to write before, if there is one.
        $end = [IO.File]::ReadAllLines((Join-Path $Work "exit-$PID.txt"))
        if ($end.Count -gt 1) { [Console]::Out.Write($end[1]) }
        exit [int]$end[0]
    }
    if ($signaled -eq 2) {
        [Console]::Out.Write([IO.File]::ReadAllText((Join-Path $Work "write-$PID.txt")))
        [Console]::Out.Flush()
        continue
    }
    if ($signaled -ne 0) { exit 99 }
    $read = 0
    if (-not [MeigaCheck.Input]::ReadConsoleInputW($in, $records, 64, [ref]$read)) { exit 98 }
    $text = [Text.StringBuilder]::new()
    for ($at = 0; $at -lt 20 * $read; $at += 20) {
        if ([BitConverter]::ToUInt16($records, $at) -ne 1) { continue }
        $down = [BitConverter]::ToInt32($records, $at + 4) -ne 0
        $key = [BitConverter]::ToUInt16($records, $at + 10)
        $null = $text.Append("$key$(if ($down) { '+' } else { '-' }) ")
    }
    if ($text.Length -gt 0) {
        $bytes = [Text.Encoding]::ASCII.GetBytes($text.ToString())
        $file.Write($bytes, 0, $bytes.Length)
        $file.Flush()
    }
}
'@

$name = "meiga-check-exit-$PID"
# All the files of the check, with the APPDATA and the LOCALAPPDATA of
# meiga. With the long names of the folders, which .NET gives as the
# current one.
$work = Join-Path ($api::LongPathOf([IO.Path]::GetTempPath())) $name
$appdata = Join-Path $work 'appdata'
$localappdata = Join-Path $work 'local'
$config = Join-Path $appdata 'meiga\config.toml'
$script = Join-Path $work 'probe.ps1'
$log = Join-Path $work 'frames.csv'
# The folder of Later, which the check makes once its tab tells that it is
# not there.
$later = Join-Path $work 'later'
Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
# The text that the clipboard has, which the check puts back at its end.
# Another program can keep the clipboard open for a moment: then, it tries
# again. If it cannot read it, or if the clipboard has something else than a
# plain text, as an image, files or the formats of a rich text, which the
# check could not put back, or a text that its program keeps out of the
# clipboard history, as a password, which it clears later, it stops before
# it changes it.
$saved = $null
$kind = 'busy'
for ($try = 0; $try -lt 40 -and $kind -eq 'busy'; $try++) {
    $kind = $api::Peek([ref]$saved)
    if ($kind -eq 'busy') { Start-Sleep -Milliseconds 50 }
}
switch ($kind) {
    'secret' {
        throw 'The clipboard has a text that its program keeps out of the clipboard history, as a password, which the check does not take: copy another text, or empty it, and run the check again.'
    }
    'other' {
        throw 'The clipboard has something else than a plain text, as an image, files or the formats of a rich text, which the check could not put back: copy a plain text, or empty it, and run the check again.'
    }
    'busy' {
        throw 'Could not read the clipboard, which another program keeps open: the check did not change it.'
    }
}

$null = New-Item -ItemType Directory -Force -Path (Split-Path $config), $localappdata
Set-Content -LiteralPath $script -Value $program -Encoding utf8NoBOM

# The names of the shells that meiga finds (see
# crates/meiga-win/src/profiles.rs): the ones of Windows and of Git, and the
# distributions of WSL of the user. A profile of config.toml that only hides
# a shell that meiga does not find does nothing.
function Get-ShellNames {
    'PowerShell'
    'Windows PowerShell'
    'Command Prompt'
    'Git Bash'
    $lxss = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Software\Microsoft\Windows\CurrentVersion\Lxss')
    if (-not $lxss) { return }
    try {
        foreach ($subkey in $lxss.GetSubKeyNames()) {
            $key = $lxss.OpenSubKey($subkey)
            if (-not $key) { continue }
            try {
                $distribution = $key.GetValue('DistributionName')
                if ($distribution -is [string] -and $distribution) { $distribution }
            }
            finally { $key.Dispose() }
        }
    }
    finally { $lxss.Dispose() }
}

# $Text as a basic string of TOML.
function ConvertTo-TomlString([string]$Text) {
    '"' + $Text.Replace('\', '\\').Replace('"', '\"') + '"'
}

$hidden = [Collections.Generic.List[string]]::new()
$names = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($shell in Get-ShellNames) {
    if ($names.Add($shell)) { $hidden.Add($shell) }
}

# The configuration: Probe, the default profile, and Later, which runs the
# same script in a folder that is not there yet; and the shells that meiga
# finds, hidden.
$probeCommand = 'pwsh -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "%MEIGA_CHECK_WORK%\probe.ps1" -Work "%MEIGA_CHECK_WORK%"'
$configLines = @(
    '# Written by tools/check-exit.ps1.'
    'default_profile = "Probe"'
    ''
    '[[profiles]]'
    'name = "Probe"'
    "command = '$probeCommand'"
    "directory = '%MEIGA_CHECK_WORK%'"
    ''
    '[[profiles]]'
    'name = "Later"'
    "command = '$probeCommand'"
    "directory = '%MEIGA_CHECK_WORK%\later'"
    foreach ($shell in $hidden) {
        ''
        '[[profiles]]'
        "name = $(ConvertTo-TomlString $shell)"
        'hidden = true'
    }
)
$utf8 = [Text.UTF8Encoding]::new($false)
[IO.File]::WriteAllText($config, ($configLines -join "`n") + "`n", $utf8)

# What the tabs of Probe and of Later run.
$probeLine = $probeCommand.Replace('%MEIGA_CHECK_WORK%', $work)
# The program of the first tab of the last run, on the command line of
# meiga: the script of Probe, with -Closer.
$closerArguments = 'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', $script, '-Work', $work, '-Closer'
# What its tab runs: its arguments, with quotes around the ones with blanks,
# as meiga writes them when they have no quotes (see
# crates/meiga-core/src/shell.rs).
$closerLine = ($closerArguments | ForEach-Object { if ($_ -match '[ \t]') { "`"$_`"" } else { $_ } }) -join ' '
# What a tab shows below the line that tells how its program ended, or why it
# could not start (see crates/meiga/src/session.rs).
$hint = 'You can now close this tab with Ctrl+D, or press Enter to restart.'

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

function Test-Full($Line) {
    [long]$Line.pixels -eq [long]$Line.width * [long]$Line.height -and [long]$Line.pixels -gt 0
}

function Show-Lines($Lines) {
    $Lines | Format-Table frame, time_ms, kind, cause, width, height, rects, pixels, areas -AutoSize | Out-Host
}

# Waits until meiga stops drawing, and checks that it drew one full frame
# after the first $From lines of the log; otherwise throws $What.
function Assert-OneFull([int]$From, [string]$What) {
    Wait-Quiet 400
    $full = @(Get-Frames $From | Where-Object { Test-Full $_ })
    if ($full.Count -ne 1) {
        Show-Lines (Get-Frames $From)
        throw "$What made $($full.Count) full frames instead of 1."
    }
}

# Waits until meiga draws a full frame after the first $From lines of the
# log, and checks that it drew only one once it stops drawing.
function Wait-OneFull([int]$From, [string]$What) {
    Wait-For { @(Get-Frames $From | Where-Object { Test-Full $_ }).Count -gt 0 } { "$What did not draw a full frame." }
    Assert-OneFull $From $What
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

# Whether $One and $Other have some pixel in common.
function Test-Overlap($One, $Other) {
    $One.Left -lt $Other.Right -and $Other.Left -lt $One.Right -and
    $One.Top -lt $Other.Bottom -and $Other.Top -lt $One.Bottom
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

# Waits until meiga draws after the first $From lines of the log, and stops
# drawing; then checks that all it drew is inside $Rect; otherwise throws
# $What.
function Assert-Inside([int]$From, $Rect, [string]$What) {
    Wait-For { @(Get-Frames $From).Count -gt 0 } { "$What`: the window drew nothing." }
    Wait-Quiet 400
    $frames = @(Get-Frames $From)
    $outside = @(Get-Areas $frames | Where-Object { -not (Test-Inside $_ $Rect) })
    if ($outside.Count -gt 0) {
        Show-Lines $frames
        throw "$What`: the window did not draw only inside $(Show-Rect $Rect)."
    }
}

# The programs of the tabs: the processes that meiga started, but for the
# consoles. A process that ended before meiga started may have had a
# process with the same number as its parent.
function Get-Shells {
    @(Get-CimInstance Win32_Process -Filter "ParentProcessId = $($process.Id)" |
            Where-Object { $_.Name -notin $consoles -and $_.CreationDate -ge $started })
}

# The consoles of the tabs.
function Get-Consoles {
    @(Get-CimInstance Win32_Process -Filter "ParentProcessId = $($process.Id)" |
            Where-Object { $_.Name -in $consoles -and $_.CreationDate -ge $started })
}

# Waits until a tab starts a program that is not one of $Known, which runs
# $Line, by default the command line of Probe, and returns its number once
# its script reads its keys.
function Wait-NewShell([int[]]$Known, [string]$What, [string]$Line = $probeLine) {
    $new = { @(Get-Shells | Where-Object { [int]$_.ProcessId -notin $Known }) }
    Wait-For { @(& $new).Count -gt 0 } { "$What did not start a program." }
    $shells = @(& $new)
    if ($shells.Count -ne 1) {
        throw "$What started $($shells.Count) programs, with the command lines: $(($shells | ForEach-Object CommandLine) -join '; ')."
    }
    if ($shells[0].CommandLine -cne $Line) {
        throw "$What started '$($shells[0].CommandLine)' instead of '$Line'."
    }
    $id = [int]$shells[0].ProcessId
    Wait-For { Test-Path -LiteralPath (Get-KeyFile $id) } { "$What started a program whose script did not start." }
    $id
}

# The priority of the reader thread of the tab whose program is $Program,
# or $null if it has none.
function Get-Priority([int]$Program) {
    $api::PriorityOf($process.Id, "conpty reader $Program")
}

# Waits for the reader thread of the program that $What starts again in a
# hidden tab, and checks that it has the lower priority of a hidden tab from
# the start. meiga lowers it right after it starts the session
# (Tabs::restart), while the writer creates the pseudoconsole and the
# program; and the reader gets the number of the program in its name only
# once the program starts (ADR 0028). A meiga that did not lower it would
# leave it with the normal priority until the first output of the session,
# which ConPTY writes some tens of milliseconds after the program starts,
# wakes the window up, which lowers it anyway (Tab::learn). The window
# raises it to the normal one again only while it holds the lock of its
# terminal, for much less. So the check reads the threads of meiga, in a
# fraction of a millisecond each time, from the moment that the reader
# appears, and fails if it still has the normal priority 3 ms after it got
# the number of its program. $What, what starts the program, is the
# subject of its messages, as in Wait-NewShell.
function Assert-LowerReader([string]$What) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    $named = $null
    $readings = 0
    while ($true) {
        if ($process.HasExited) {
            throw "$What started no program: $exe ended with exit code $($process.ExitCode)."
        }
        # The reader is called 'conpty reader' until its program starts.
        $readers = $api::PrioritiesOf($process.Id, 'conpty reader')
        $count = if ($null -eq $readers) { 0 } else { $readers.Count }
        if ($count -gt 1) {
            $all = ($readers.GetEnumerator() | ForEach-Object { "$($_.Key) $($_.Value)" }) -join ', '
            throw "$What left $exe with $count reader threads instead of one (name and priority: $all)."
        }
        if ($count -eq 1) {
            $name = @($readers.Keys)[0]
            $priority = @($readers.Values)[0]
            if ($priority -eq $THREAD_PRIORITY_BELOW_NORMAL) { return }
            $readings++
            if ($name -ne 'conpty reader') {
                if ($null -eq $named) { $named = [Diagnostics.Stopwatch]::StartNew() }
                elseif ($named.Elapsed.TotalMilliseconds -ge 3) { break }
            }
            elseif ([DateTime]::UtcNow -gt $deadline) {
                throw "$What did not start its program: the reader thread of its session still had no number after $TimeoutSeconds s."
            }
        }
        elseif ([DateTime]::UtcNow -gt $deadline) {
            throw "$What did not start a program: $exe has no reader thread after $TimeoutSeconds s."
        }
        # Without sleeping, which can take 15 ms: only what is ready to run.
        $null = [Threading.Thread]::Yield()
    }
    throw "$What started a program whose reader thread, '$name', still had the priority $priority 3 ms after the program started, in $readings readings, instead of the lower one of a hidden tab, ${THREAD_PRIORITY_BELOW_NORMAL}: meiga did not lower it as it started the session."
}

# Waits until the tab of $Shown is the one with the reader of normal
# priority, and the ones of $Hidden have the lower one. With $Shown 0, the
# tab that is shown has no program.
function Wait-Shown([int]$Shown, [int[]]$Hidden, [string]$What) {
    Wait-For {
        ($Shown -eq 0 -or (Get-Priority $Shown) -eq $THREAD_PRIORITY_NORMAL) -and
        @($Hidden | Where-Object { (Get-Priority $_) -ne $THREAD_PRIORITY_BELOW_NORMAL }).Count -eq 0
    } {
        $all = @($Shown | Where-Object { $_ -ne 0 }) + $Hidden | ForEach-Object { "$_ $(Get-Priority $_)" }
        "$What`: the priorities of the readers are not the expected ones (process and priority: $($all -join ', '))."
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

# Waits until the consoles of the tabs have ended, once meiga has.
function Wait-ConsolesEnded {
    foreach ($console in Get-Consoles) {
        Wait-Ended ([int]$console.ProcessId) "The console $($console.Name) of a tab"
    }
}

# $Seconds with a decimal, and a point, whatever the culture.
function Format-Seconds([double]$Seconds) {
    $Seconds.ToString('0.0', [cultureinfo]::InvariantCulture)
}

# Tells the script of the tab of $Id to end with exit code $Code, after
# writing $Text, if it is not empty, without a new line.
function Stop-Probe([int]$Id, [int]$Code, [string]$Text = '') {
    $end = if ($Text) { "$Code`n$Text`n" } else { "$Code`n" }
    [IO.File]::WriteAllText((Join-Path $work "exit-$Id.txt"), $end, $utf8)
    $stop = [Threading.EventWaitHandle]::OpenExisting("meiga-check-exit-$Id")
    try { $null = $stop.Set() }
    finally { $stop.Dispose() }
}

# Tells the script of the tab of $Id to write $Text, without a new line, and
# to go on.
function Write-Probe([int]$Id, [string]$Text) {
    [IO.File]::WriteAllText((Join-Path $work "write-$Id.txt"), $Text, $utf8)
    $write = [Threading.EventWaitHandle]::OpenExisting("meiga-check-exit-write-$Id")
    try { $null = $write.Set() }
    finally { $write.Dispose() }
}

# Waits until the program of the tab of $Id has ended, and the reader thread
# of its session too, whose last work is to give the terminal how the
# program ended, and to post the wake-up that tells it to the window: what
# the check posts to the window from then on comes after it. The files of
# the script go, so that a program that gets the same number later can
# create them.
function Wait-Gone([int]$Id, [string]$What) {
    Wait-Ended $Id $What
    Wait-For { $null -eq (Get-Priority $Id) } { "$What ended, and the reader thread of its session did not." }
    foreach ($file in "keys-$Id.txt", "info-$Id.txt", "exit-$Id.txt", "write-$Id.txt") {
        Remove-Item -LiteralPath (Join-Path $work $file) -ErrorAction SilentlyContinue
    }
}

# The folder where the script of the tab of $Id runs, the size of its
# console, and the height and the width of the text area of the terminal,
# 0 if it did not tell them, which it wrote when it started.
function Get-Info([int]$Id) {
    $lines = [IO.File]::ReadAllLines((Join-Path $work "info-$Id.txt"))
    $columns, $rows = [int[]]($lines[1] -split ' ')
    $height, $width = if ($lines.Count -gt 2 -and $lines[2]) { [int[]]($lines[2] -split ' ') } else { 0, 0 }
    [pscustomobject]@{ Folder = $lines[0]; Columns = $columns; Rows = $rows; Height = $height; Width = $width }
}

# Checks that the program of the tab of $Id runs in $Folder.
function Assert-Folder([int]$Id, [string]$Folder, [string]$What) {
    $actual = (Get-Info $Id).Folder
    # Folders do not distinguish upper and lower case.
    if ($actual.TrimEnd('\') -ne $Folder.TrimEnd('\')) {
        throw "$What`: the program runs in $actual instead of $Folder."
    }
}

# The client area of the window.
function Get-Client {
    $client = [Meiga.Tools.ExitCheck+RECT]::new()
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

# Makes the window 1015 pixels wide at a scale of 100 %, if it is narrower,
# with the same height, as the one of check-manytabs.ps1, where six tabs
# fit: the window that meiga opens on a small screen, as in CI, is too
# narrow for five, which would scroll the bar. The grid of the first tab
# changes, but not its cells.
function Resize-Wide {
    $width = Get-Scaled 1015
    $client = Get-Client
    if ($client.Right -ge $width) { return }
    $outer = [Meiga.Tools.ExitCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$outer)) {
        throw "Could not read the size of the window of $exe."
    }
    $outerWidth = $width + ($outer.Right - $outer.Left - $client.Right)
    if (-not $api::SetWindowPos($window, [IntPtr]::Zero, 0, 0, $outerWidth, $outer.Bottom - $outer.Top, $SWP_NOMOVE -bor $SWP_NOZORDER -bor $SWP_NOACTIVATE)) {
        throw "SetWindowPos failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    $client = Get-Client
    if ($client.Right -ne $width) {
        throw "The window of $exe has a client area $($client.Right) pixels wide instead of $width."
    }
    $script:grid = [pscustomobject]@{
        Columns = [int][Math]::Floor(($client.Right - (Get-Scaled 8) - (Get-Scaled 12)) / $cell.Width)
        Rows = [int][Math]::Floor(($client.Bottom - $barHeight - 2 * (Get-Scaled 8)) / $cell.Height)
    }
    Wait-Quiet 400
}

# The band above the row of tabs, where the pointer resizes the window, as
# meiga computes it (see crates/meiga-win/src/window.rs): as high as the
# frame that Windows gives a window to resize it, while the window has the
# title bar of meiga and is not maximized, and none otherwise. With the
# title bar of meiga, the client area goes up to the top of the window.
function Get-Band {
    if ($api::IsZoomed($window)) { return 0 }
    $rect = [Meiga.Tools.ExitCheck+RECT]::new()
    $corner = [Meiga.Tools.ExitCheck+POINT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect) -or -not $api::ClientToScreen($window, [ref]$corner)) {
        throw "Could not read where the window of $exe is."
    }
    if ($corner.Y -ne $rect.Top) { return 0 }
    # SM_CXPADDEDBORDER and SM_CYSIZEFRAME.
    $api::GetSystemMetricsForDpi(92, $dpi) + $api::GetSystemMetricsForDpi(33, $dpi)
}

# The size of the grid, which the script of the tab of $Id wrote, and of its
# cells, below the tab bar: the band where the window is resized, and a row
# 32 pixels high at a scale of 100 %. The grid starts after the margins of
# meiga, 8 pixels at a scale of 100 %, on its left and above it (ADR 0054).
# The script asked the terminal for the size in pixels of its text area,
# which meiga gives: the grid times the cells. The console of Windows
# swallows that question: then the cells come from the client area of the
# window, which the grid fills below the bar, but for the margins, on its
# left, above it and below it, the strip of the scroll bar on its right, 12
# pixels at a scale of 100 %, and less than a cell. With more pixels to
# spare than rows, a cell comes out higher than it is, so then the check
# clicks a pixel below the top of each row, which is still in it.
function Measure-Cells([int]$Id) {
    $info = Get-Info $Id
    $script:barHeight = (Get-Band) + (Get-Scaled 32)
    $script:grid = [pscustomobject]@{ Columns = $info.Columns; Rows = $info.Rows }
    $script:exact = $info.Height -gt 0
    if ($exact) {
        $script:cell = [pscustomobject]@{
            Width = [int]($info.Width / $info.Columns)
            Height = [int]($info.Height / $info.Rows)
        }
        return
    }
    Write-Warning 'The terminal did not tell the size of its text area in pixels: the console of the tabs is the one of Windows, which swallows the question. The check works out the size of the cells from the window, and clicks near the top of each row.'
    $client = Get-Client
    $script:cell = [pscustomobject]@{
        Width = [int][Math]::Floor(($client.Right - (Get-Scaled 8) - (Get-Scaled 12)) / $info.Columns)
        Height = [int][Math]::Floor(($client.Bottom - $barHeight - 2 * (Get-Scaled 8)) / $info.Rows)
    }
}

# A pixel of a cell of the terminal: in its middle, or near the top of its
# row if the size of the cells is not exact.
function Get-X([int]$Column) { (Get-Scaled 8) + $Column * $cell.Width + [Math]::Floor($cell.Width / 2) }
function Get-Y([int]$Row) {
    $barHeight + (Get-Scaled 8) + $Row * $cell.Height + $(if ($exact) { [Math]::Floor($cell.Height / 2) } else { 1 })
}

# The layout of the bar with $Count tabs, as meiga computes it (see
# crates/meiga-core/src/ui/tabbar.rs): the bar, with the band where the
# window is resized above the row of tabs, its tabs a gap below the band,
# after the button of the explorer, and its buttons + and of the profiles;
# on the right of the bar go the buttons of the window, the ones of the
# mode and of the settings before them, and the room to drag it.
function Get-Bar([int]$Count) {
    $client = Get-Client
    $band = Get-Band
    $height = $band + (Get-Scaled 32)
    $gap = Get-Scaled 4
    $top = $band + $gap
    $padding = Get-Scaled 8
    $newSide = Get-Scaled 28
    $profilesSide = Get-Scaled 24
    # The button of the explorer, with a gap on each side, before the tabs.
    $lead = 2 * $gap + (Get-Scaled 28)
    # The buttons of the mode and of the settings, each with a gap on its
    # right, before the buttons of the window.
    $settings = 2 * ((Get-Scaled 28) + $gap)
    $fixed = $lead + 2 * $gap + $newSide + $profilesSide + (Get-Scaled 45) + $settings + 3 * (Get-Scaled 46)
    $width = [int][Math]::Min((Get-Scaled 240), [Math]::Floor([Math]::Max(0, $client.Right - $fixed) / $Count))
    $tabs = @(foreach ($index in 0..($Count - 1)) {
            $left = $lead + $index * $width
            [pscustomobject]@{ Rect = New-Rect $left $top ($left + $width) $height; TitleLeft = $left + $padding }
        })
    $newLeft = $lead + $Count * $width + $gap
    [pscustomobject]@{
        Rect = New-Rect 0 0 $client.Right $height
        Tabs = $tabs
        New = New-Rect $newLeft $top ($newLeft + $newSide) ($top + $newSide)
        Profiles = New-Rect ($newLeft + $newSide) $top ($newLeft + $newSide + $profilesSide) ($top + $newSide)
    }
}

# The pixel in the middle of $Rect.
function Get-Middle($Rect) {
    [pscustomobject]@{ X = [int][Math]::Floor(($Rect.Left + $Rect.Right) / 2); Y = [int][Math]::Floor(($Rect.Top + $Rect.Bottom) / 2) }
}

# A point of a tab, on its title, away from its close button.
function Get-TabPoint($Tab) {
    [pscustomobject]@{ X = $Tab.TitleLeft + 4; Y = (Get-Middle $Tab.Rect).Y }
}

# A mouse message at a point: the message, its wParam and its lParam.
function Get-Mouse([int]$Message, [int]$Keys, $Point) {
    $Message, $Keys, (([int]$Point.X -band 0xFFFF) -bor (([int]$Point.Y -band 0xFFFF) -shl 16))
}

# Posts $Messages to the window at once, with the state of the keys of
# $State, if it is not null: see PostAll. If meiga has ended, it says so,
# instead of the error of its thread, which is not there any more.
function Send-Posted([long[]]$Messages, [byte[]]$State) {
    try {
        $api::PostAll($window, $thread, $Messages, $State)
    }
    catch {
        if ($process.WaitForExit(2000)) {
            throw "$exe ended with exit code $($process.ExitCode), and the check could not post its keys or its clicks to its window."
        }
        throw
    }
}

# Posts mouse messages at once.
function Send-Mouse([long[]]$Messages) {
    Send-Posted $Messages $null
}

# Opens the menu of the tab at $Index of the bar with $Count tabs, which $What
# names, with the right button on its title, and waits until the window draws
# it: the menu opens at the pointer, on the bar, and reaches below it, while
# the pointer on a tab draws only in the bar.
function Open-TabMenu([int]$Count, [int]$Index, [string]$What) {
    $from = @(Get-Log).Count
    $point = Get-TabPoint (Get-Bar $Count).Tabs[$Index]
    Send-Mouse @(
        Get-Mouse $WM_MOUSEMOVE 0 $point
        Get-Mouse $WM_RBUTTONDOWN $MK_RBUTTON $point
        Get-Mouse $WM_RBUTTONUP 0 $point
    )
    Wait-For { @(Get-Areas (Get-Frames $from) | Where-Object { $_.Bottom -gt $barHeight }).Count -gt 0 } {
        "The right button did not open the menu of $What."
    }
}

# The text of the clipboard: nothing if it has none, or if another program
# keeps it open.
function Get-Text {
    $api::GetText()
}

# Puts $Text in the clipboard, out of the clipboard history of Windows and
# of the cloud clipboard. Another program can keep it open for a moment, such
# as the clipboard history: then, it tries again.
function Set-Text([string]$Text) {
    Wait-For { $api::SetText($Text) -and (Get-Text) -ceq $Text } `
    { "Could not put '$(Show-Text $Text)' in the clipboard." }
}

# Text with its control characters in sight.
function Show-Text([string]$Text) {
    $Text -replace "`e", '\e' -replace "`r", '\r' -replace "`n", '\n'
}

# Reads the line at the row $Row of the view, with a triple click on its
# second column, which copies the whole line, with its rows joined if it
# wraps; and checks that it is $Start or, with $End, that it starts with
# $Start and ends with $End; with $Or, it can be $Or too. Returns it. The
# click happens again while the line is not there yet, as the output of a
# program that has just started.
function Assert-Line([int]$Row, [string]$Start, [string]$End, [string]$What, [string]$Or) {
    $ends = $PSBoundParameters.ContainsKey('End')
    $either = $PSBoundParameters.ContainsKey('Or')
    $point = [pscustomobject]@{ X = Get-X 1; Y = Get-Y $Row }
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while ($true) {
        $script:marks++
        Set-Text "meiga-check-exit-$PID-$($script:marks)"
        Send-Mouse @(for ($click = 0; $click -lt 3; $click++) {
                Get-Mouse $WM_LBUTTONDOWN $MK_LBUTTON $point
                Get-Mouse $WM_LBUTTONUP 0 $point
            })
        # The second click copies a word, and the third one the line; a click
        # one second later is a click again.
        $again = [DateTime]::UtcNow.AddSeconds(1)
        while ([DateTime]::UtcNow -lt $again) {
            $text = Get-Text
            $found = if ($null -eq $text) { $false }
            elseif ($either -and $text -ceq $Or) { $true }
            elseif ($ends) { $text.StartsWith($Start, 'Ordinal') -and $text.EndsWith($End, 'Ordinal') }
            else { $text -ceq $Start }
            if ($found) { return $text }
            Start-Sleep -Milliseconds 20
        }
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) while the check read the row $Row of the terminal."
        }
        if ([DateTime]::UtcNow -gt $deadline) {
            $expected = if ($ends) { "a line that starts with '$Start' and ends with '$End'" } else { "'$Start'" }
            if ($either) { $expected += " or '$Or'" }
            throw "$What, the row $Row of the terminal has '$(Show-Text $text)' instead of $expected."
        }
    }
}

# Waits for the message box of meiga that asks before pasting, owned by its
# window, and returns it.
function Wait-Dialog([string]$What) {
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
    $text = $api::MessageOf($dialog)
    if (-not $text.StartsWith('You are about to paste 2 lines,', 'Ordinal')) {
        throw "$What opened a message box that says: $text"
    }
    $dialog
}

# If the pointer is over the window, moves it out, above the window: the
# moves that Windows makes at its place would reach the bar, which would draw.
function Move-Pointer {
    $point = [Meiga.Tools.ExitCheck+POINT]::new()
    if (-not $api::GetCursorPos([ref]$point)) { return }
    $inside = [Meiga.Tools.ExitCheck+POINT]::new()
    $inside.X = $point.X
    $inside.Y = $point.Y
    $rect = [Meiga.Tools.ExitCheck+RECT]::new()
    if (-not $api::ScreenToClient($window, [ref]$inside) -or -not $api::GetClientRect($window, [ref]$rect) -or
        $inside.X -lt 0 -or $inside.Y -lt 0 -or $inside.X -ge $rect.Right -or $inside.Y -ge $rect.Bottom) {
        return
    }
    if ($null -eq $script:pointer) { $script:pointer = $point }
    $title = [Meiga.Tools.ExitCheck+POINT]::new()
    $title.X = [Math]::Floor($rect.Right / 2)
    $title.Y = -8
    $null = $api::ClientToScreen($window, [ref]$title)
    if (-not $api::SetCursorPos($title.X, $title.Y)) {
        throw "Could not move the pointer out of the window: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# Shares the input of this thread with the one of the window, whose key
# state Send-Keys sets: SetKeyboardState sets the key state of the thread
# that calls it. This thread needs a message queue, which PeekMessageW
# creates.
function Join-Input {
    $message = [Meiga.Tools.ExitCheck+MSG]::new()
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
# lParam, with the scan code of the key; as a system key if $System, with
# the context code, Alt down; and with the bit of the extended keys if
# $Extended. With $Repeat, the key goes down again, as Windows repeats a key
# that stays down. F10 is a system key also without Alt, as Windows sends it.
function Get-Key([int]$Code, [bool]$Down, [bool]$System = $false, [bool]$Extended = $false, [bool]$Repeat = $false) {
    $scan = $api::MapVirtualKeyExW($Code, $MAPVK_VK_TO_VSC, $layout)
    [long]$bits = 1 -bor ($scan -shl 16)
    if ($Extended) { $bits = $bits -bor 0x01000000L }
    if ($System) { $bits = $bits -bor 0x20000000L }
    $asSystem = $System -or $Code -eq $VK_F10
    if ($Down) {
        # The key was down (bit 30).
        if ($Repeat) { $bits = $bits -bor 0x40000000L }
        $message = if ($asSystem) { $WM_SYSKEYDOWN } else { $WM_KEYDOWN }
    }
    else {
        # The key was down (bit 30), and goes up (bit 31).
        $bits = $bits -bor 0xC0000000L
        $message = if ($asSystem) { $WM_SYSKEYUP } else { $WM_KEYUP }
    }
    $message, $Code, $bits
}

# The key messages of typing $Chord, such as "Ctrl+Shift+T", "AltGr+D",
# "Enter" or "Shift+F10", with the names of System.ConsoleKey for the keys
# that are not a letter nor a digit, and the keys that are down meanwhile:
# its modifier keys go down, its key goes down, again $Repeats times, and
# up, and its modifier keys go up, the other way round. With Alt and without
# Ctrl, they are system keys, as Windows sends them, but for Alt going up:
# after another key, Windows sends it as a key that is not a system one, and
# then it does not open the menu of the window.
function Get-Chord([string]$Chord, [int]$Repeats = 0) {
    $parts = $Chord -split '\+'
    $modifiers = @(foreach ($part in ($parts | Select-Object -SkipLast 1)) {
            if (-not $chordKeys.ContainsKey($part)) { throw "$part, in $Chord, is not a modifier key of the check." }
            $chordKeys[$part]
        })
    $down = @($modifiers | ForEach-Object { $_.Down })
    $system = $down -contains $VK_MENU -and $down -notcontains $VK_CONTROL
    $key = $parts[-1]
    $code = if ($key -cmatch '^[0-9A-Z]$') { [int][char]$key } else { [int][ConsoleKey]$key }
    $extended = $code -in $extendedKeys
    $reversed = @(for ($index = $modifiers.Count - 1; $index -ge 0; $index--) { $modifiers[$index] })
    $messages = @(
        foreach ($modifier in $modifiers) { Get-Key $modifier.Code $true $system $modifier.Extended }
        Get-Key $code $true $system $extended
        for ($repeat = 0; $repeat -lt $Repeats; $repeat++) { Get-Key $code $true $system $extended $true }
        Get-Key $code $false $system $extended
        foreach ($modifier in $reversed) { Get-Key $modifier.Code $false ($system -and $modifier.Code -ne $VK_MENU) $modifier.Extended }
    )
    [pscustomobject]@{ Messages = [long[]]$messages; Down = [int[]]$down }
}

# Posts key messages at once, with the keys of $Down down and no other one
# (see PostAll). The input has to be shared with the thread of the window:
# see Join-Input.
function Send-Keys([long[]]$Messages, [int[]]$Down = @()) {
    $state = [byte[]]::new(256)
    foreach ($key in $Down) { $state[$key] = 0x80 }
    Send-Posted $Messages $state
}

# Types $Chord, with $Repeats repeats of its key (see Get-Chord).
function Send-Chord([string]$Chord, [int]$Repeats = 0) {
    $typed = Get-Chord $Chord $Repeats
    Send-Keys $typed.Messages $typed.Down
}

# Types the keys of $Messages, with the keys of $Down down, which nothing
# shows, and moves the pointer onto a button of the bar with $Count tabs
# after them, in the same batch: the button + and the one of the profiles,
# in turn, so that what the pointer highlights always changes. Once the
# window draws that button, it has taken all the keys before it; then it
# has to stop drawing.
function Send-Synced([long[]]$Messages, [int[]]$Down, [int]$Count, [string]$What) {
    $bar = Get-Bar $Count
    $script:onNew = -not $script:onNew
    $button = if ($script:onNew) { $bar.New } else { $bar.Profiles }
    $from = @(Get-Log).Count
    Send-Keys ($Messages + (Get-Mouse $WM_MOUSEMOVE 0 (Get-Middle $button))) $Down
    Wait-For { @(Get-Areas (Get-Frames $from) | Where-Object { Test-Overlap $_ $button }).Count -gt 0 } {
        "After $What, the window did not draw the button of the bar under the pointer."
    }
    Wait-Quiet 400
}

# The file where the program of the tab of $Id writes the keys that it gets.
function Get-KeyFile([int]$Id) {
    Join-Path $work "keys-$Id.txt"
}

# The keys that the program of the tab of $Id has got: the text of its file,
# which it may be writing.
function Get-KeyText([int]$Id) {
    $file = Get-KeyFile $Id
    if (-not (Test-Path -LiteralPath $file)) { return '' }
    $stream = [IO.FileStream]::new($file, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::ReadWrite)
    try { [IO.StreamReader]::new($stream).ReadToEnd() }
    finally { $stream.Dispose() }
}

# Waits until the program of the tab of $Id gets Z after the first $From
# characters of its file, and returns the keys that it got before Z.
function Wait-Mark([int]$Id, [int]$From, [string]$What) {
    Wait-For { (Get-KeyText $Id).Substring($From).EndsWith('90+ 90- ', [StringComparison]::Ordinal) } {
        "$What`: the program of the tab did not get the Z after it: it got '$((Get-KeyText $Id).Substring($From).Trim())'."
    }
    $text = (Get-KeyText $Id).Substring($From)
    $text.Substring(0, $text.Length - '90+ 90- '.Length).Trim()
}

# Types Z for the program of the tab of $Id, which is shown, and returns the
# keys that it got before Z, after the first $From characters of its file.
function Get-KeysBefore([int]$Id, [int]$From) {
    Send-Keys (@(Get-Key $VK_Z $true) + @(Get-Key $VK_Z $false))
    Wait-Mark $Id $From 'Z'
}

# Types $Chord, which opens a tab whose program runs the command line of
# Probe, and shows it, while the tabs of $Known are hidden. Returns the
# number of its program once it has got Z after the chord: then the window
# has taken all its keys.
function Open-Tab([string]$Chord, [int[]]$Known) {
    Send-Chord $Chord
    $id = Wait-NewShell $Known $Chord
    Wait-Shown $id $Known "After $Chord"
    $null = Get-KeysBefore $id 0
    $id
}

# The command line of meiga: its frame log, and no program, so that its first
# tab runs the default profile, Probe.
$info = [Diagnostics.ProcessStartInfo]::new($Path)
$info.UseShellExecute = $false
$info.WorkingDirectory = $work
$info.Environment['APPDATA'] = $appdata
$info.Environment['LOCALAPPDATA'] = $localappdata
$info.Environment['MEIGA_CHECK_WORK'] = $work
$info.ArgumentList.Add('--trace-frames')
$info.ArgumentList.Add($log)
$process = $null
$window = [IntPtr]::Zero
$thread = [uint32]0
$layout = [IntPtr]::Zero
$dpi = 96
$grid = $null
$cell = $null
$exact = $false
$barHeight = 0
$pointer = $null
$attached = $false
$onNew = $false
$marks = 0
$job = [IntPtr]::Zero
$closerProgram = $null
$tabConsoles = @()
$passed = $false
try {
    $process = [Diagnostics.Process]::Start($info)
    $started = $process.StartTime

    # 1. The first tab runs Probe, the default profile, in its folder; and
    # Ctrl+Shift+T opens four more, so that the fifth one is shown.
    Wait-For { $api::WindowOf($process.Id, 'meiga') -ne [IntPtr]::Zero } { "$exe did not open its window." }
    $window = $api::WindowOf($process.Id, 'meiga')
    $processId = [uint32]0
    $thread = $api::GetWindowThreadProcessId($window, [ref]$processId)
    $layout = $api::GetKeyboardLayout($thread)
    $dpi = $api::GetDpiForWindow($window)
    $first = Wait-NewShell @() 'The first tab'
    Wait-Shown $first @() 'With one tab'
    Assert-Folder $first $work 'The first tab'
    Measure-Cells $first
    Resize-Wide
    Join-Input
    Move-Pointer
    $second = Open-Tab 'Ctrl+Shift+T' @($first)
    $third = Open-Tab 'Ctrl+Shift+T' @($first, $second)
    $fourth = Open-Tab 'Ctrl+Shift+T' @($first, $second, $third)
    $fifth = Open-Tab 'Ctrl+Shift+T' @($first, $second, $third, $fourth)
    Write-Host "The grid has $($grid.Columns) x $($grid.Rows) cells of $($cell.Width) x $($cell.Height) pixels."

    # 2. When the program of a hidden tab ends with exit code 0, its tab
    # closes, and so does the menu of that tab, but no other menu. The menu
    # of a tab opens at the pointer, on the bar, and the menu of the profiles
    # below the bar: while a menu stays open, only the bar is drawn, and once
    # it closes, what it covered, below the bar.
    # First, the right button opens the menu of the first tab, and Esc closes
    # it; then Ctrl+Shift+Space opens the menu of the profiles, which stays
    # open when the program of the first tab ends, and takes Esc: the program
    # of the tab that is shown gets only Ctrl and Shift, which went down for
    # it before the menu opened.
    Wait-Quiet 400
    $from = (Get-KeyText $fifth).Length
    Open-TabMenu 5 0 'the first tab'
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Chord 'Escape'
    Wait-For { @(Get-Frames $start).Count -gt 0 } { 'Esc did not close the menu of the first tab.' }
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Chord 'Ctrl+Shift+Spacebar'
    Wait-For { @(Get-Frames $start).Count -gt 0 } { 'Ctrl+Shift+Space did not open the menu of the profiles.' }
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Stop-Probe $first 0
    Wait-Gone $first 'The program of the first tab'
    Assert-Inside $start (Get-Bar 4).Rect 'When the program of a hidden tab ended with exit code 0, with the menu of the profiles open'
    Wait-Shown $fifth @($second, $third, $fourth) 'After the first tab closed'
    $start = @(Get-Log).Count
    Send-Chord 'Escape'
    Wait-For { @(Get-Frames $start).Count -gt 0 } { 'After the first tab closed, Esc did not close the menu of the profiles.' }
    $keys = Get-KeysBefore $fifth $from
    if ($keys -cne '17+ 16+ 16- 17-') {
        throw "After the first tab closed with the menu of the profiles open, the program of the tab that is shown got the keys '$keys' before Z, instead of Ctrl and Shift going down and up, which went down for it before Ctrl+Shift+Space opened the menu: the menu of the profiles takes Esc."
    }
    # Then the right button opens the menu of the fourth tab, which stays open
    # when the program of the third one ends. When the program of the fourth
    # one ends, its menu closes with its tab: the program of the tab that is
    # shown gets Esc then.
    $from = (Get-KeyText $fifth).Length
    Wait-Quiet 400
    Open-TabMenu 4 2 'the fourth tab'
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Stop-Probe $third 0
    Wait-Gone $third 'The program of the third tab'
    Assert-Inside $start (Get-Bar 3).Rect 'When the program of a hidden tab ended with exit code 0, with the menu of another tab open'
    Wait-Shown $fifth @($second, $fourth) 'After the third tab closed'
    $start = @(Get-Log).Count
    Stop-Probe $fourth 0
    Wait-Gone $fourth 'The program of the fourth tab'
    Wait-For { @(Get-Frames $start).Count -gt 0 } { 'When the program of a hidden tab ended with exit code 0, with the menu of its tab open, the window drew nothing.' }
    Wait-Quiet 400
    Wait-Shown $fifth @($second) 'After the fourth tab closed'
    Send-Chord 'Escape'
    $keys = Get-KeysBefore $fifth $from
    if ($keys -cne '27+ 27-') {
        $cause = if ($keys) { '' } else { ': the menu stayed open, and took it' }
        throw "When the fourth tab closed with its menu open, the program of the tab that is shown got the keys '$keys' before Z, instead of Esc going down and up$cause."
    }
    Write-Host 'OK: when the program of a hidden tab ends with exit code 0, its tab closes; if the menu of the profiles, opened after the menu of that tab, or the menu of another tab is open, it stays open, and only the bar is drawn, and then the menu of the profiles takes Esc; if the menu of that tab is open, it closes with it, and then the program of the tab that is shown gets Esc.'

    # 3. The program of the tab that is shown ends with exit code 0, and its
    # tab closes: the one on its left is shown, with one full frame. First,
    # a sixth tab is shown, and Ctrl+Shift+Space opens the menu of the
    # profiles, which stays open when the program of the sixth tab ends,
    # and takes Esc: the program of the fifth tab gets only Ctrl and Shift
    # going down, which went down for it before Ctrl+Shift+T showed the sixth
    # one. Then the program of the fifth tab, the last one, ends while
    # Shift+F10 has the menu of its tab open: its menu closes too, whose
    # items would be for a tab that is not there, and the program of the one
    # on its left gets Esc then, which an open menu would take to close.
    $from = (Get-KeyText $fifth).Length
    $sixth = Open-Tab 'Ctrl+Shift+T' @($second, $fifth)
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Chord 'Ctrl+Shift+Spacebar'
    Wait-For { @(Get-Frames $start).Count -gt 0 } { 'Ctrl+Shift+Space did not open the menu of the profiles.' }
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Stop-Probe $sixth 0
    Wait-Gone $sixth 'The program of the tab that was shown'
    Wait-OneFull $start 'The end of the program of the tab that was shown, with exit code 0 and the menu of the profiles open,'
    Wait-Shown $fifth @($second) 'After the sixth tab closed'
    $start = @(Get-Log).Count
    Send-Chord 'Escape'
    Wait-For { @(Get-Frames $start).Count -gt 0 } { 'After the sixth tab closed, Esc did not close the menu of the profiles.' }
    $keys = Get-KeysBefore $fifth $from
    if ($keys -cne '17+ 16+') {
        throw "After the tab that was shown closed with the menu of the profiles open, the program of the one on its left got the keys '$keys' before Z, instead of Ctrl and Shift going down, which went down for it before Ctrl+Shift+T showed the sixth tab: the menu of the profiles takes Esc."
    }
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Chord 'Shift+F10'
    Wait-For { @(Get-Frames $start).Count -gt 0 } { 'Shift+F10 did not open the menu of the tab.' }
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Stop-Probe $fifth 0
    Wait-Gone $fifth 'The program of the tab that was shown'
    Wait-OneFull $start 'The end of the program of the tab that was shown, with exit code 0 and the menu of its tab open,'
    Wait-Shown $second @() 'After the tab that was shown closed'
    $from = (Get-KeyText $second).Length
    Send-Chord 'Escape'
    $keys = Get-KeysBefore $second $from
    if ($keys -cne '27+ 27-') {
        $cause = if ($keys) { '' } else { ': the menu stayed open, and took it' }
        throw "When the tab that was shown closed with its menu open, and the one on its left was shown, its program got the keys '$keys' before Z, instead of Esc going down and up$cause."
    }
    Write-Host 'OK: when the program of the tab that is shown ends with exit code 0, its tab closes, and the one on its left is shown, with one full frame; if the menu of the profiles is open, it stays open, and then takes Esc; if the menu of that tab is open, it closes with it, and then the program of the tab that is shown gets Esc.'

    # 4. The program of the last tab writes bye, and ends with exit code 3:
    # the tab stays, and tells how it ended, in a row of its own, and below
    # it what can be done then.
    Stop-Probe $second 3 'bye'
    Wait-Gone $second 'The program of the last tab'
    $code3 = '[process exited with code 3 (0x00000003)]'
    $what = 'After the program of the last tab wrote bye and ended with exit code 3'
    $null = Assert-Line 0 "probe-$second" -What $what
    $null = Assert-Line 1 'bye' -What $what
    $null = Assert-Line 2 $code3 -What $what
    $null = Assert-Line 3 $hint -What $what
    if (@(Get-Shells).Count -ne 0) {
        throw "$what, $exe has $(@(Get-Shells).Count) programs instead of none."
    }
    Write-Host "OK: when the program of the last tab ends with exit code 3 after writing 'bye', the tab stays, with '$code3' in the row below 'bye', and '$hint' below it; meiga goes on."

    # 5. Without a program, the keys that are not shortcuts do nothing, and
    # draw nothing: the hint stays selected, after its triple click. Neither
    # Ctrl+Enter nor AltGr+D starts the program again, nor closes the tab.
    Wait-Quiet 400
    $start = @(Get-Log).Count
    $plain = @(foreach ($key in 'A', 'Spacebar', 'DownArrow', 'Tab', 'Backspace', 'F5', 'D') { (Get-Chord $key).Messages })
    Send-Synced $plain @() 1 'A, Space, Down, Tab, Backspace, F5 and D'
    foreach ($chord in 'Ctrl+Enter', 'AltGr+D') {
        $typed = Get-Chord $chord
        Send-Synced $typed.Messages $typed.Down 1 $chord
    }
    Assert-Inside $start (Get-Bar 1).Rect 'The keys that are not shortcuts, without a program,'
    if (@(Get-Shells).Count -ne 0) {
        throw "Without a program, the keys that are not shortcuts started $(@(Get-Shells).Count) programs."
    }
    Write-Host 'OK: then the keys that are not shortcuts do nothing: only the button of the bar under the pointer is drawn, and the selection stays; Ctrl+Enter and AltGr+D neither start the program again nor close the tab.'

    # 6. Enter, which repeats once, starts the program again in the same tab
    # and shows it, and the new program gets neither the repeat nor Enter
    # going up. What the last program wrote went to the history, where
    # Ctrl+Shift+Home shows it.
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Chord 'Enter' 1
    $again = Wait-NewShell @() 'Enter, without a program,'
    Wait-Shown $again @() 'After Enter'
    $keys = Get-KeysBefore $again 0
    if ($keys) {
        throw "Enter started the program again, which got the keys '$keys' before Z, instead of none: the repeat of Enter, or Enter going up."
    }
    Assert-Folder $again $work 'After Enter'
    Wait-OneFull $start 'Enter, which started the program again,'
    $null = Assert-Line 0 "probe-$again" -What 'Once Enter started the program again'
    Wait-Quiet 400
    $from = @(Get-Log).Count
    Send-Chord 'Ctrl+Shift+Home'
    Wait-For { @(Get-Frames $from).Count -gt 0 } { 'Ctrl+Shift+Home drew nothing: the view did not move to the history.' }
    Wait-Quiet 400
    $what = 'In the history, once Enter started the program again'
    # The console of Windows clears the screen when it starts, which puts
    # nothing in the history of a blank screen without history (subphase
    # 8.6): the history starts with what the last program wrote.
    $null = Assert-Line 0 "probe-$second" -What $what
    $null = Assert-Line 2 $code3 -What $what
    $from = @(Get-Log).Count
    Send-Chord 'Ctrl+Shift+End'
    Wait-For { @(Get-Frames $from).Count -gt 0 } { 'Ctrl+Shift+End drew nothing: the view did not move back.' }
    Wait-Quiet 400
    Write-Host 'OK: Enter starts the program again in its tab, with the same command line and folder, and shows it with one full frame, and the new program gets neither the repeat of Enter nor Enter going up; what the last program wrote goes to the history.'

    # 7. While the program of a tab runs, Restart tab is disabled in its
    # menu: Shift+F10 opens it with Rename tab highlighted, Down goes to
    # Duplicate tab, Down again to Add tab to new group, past Restart tab
    # and the separator, and Down once more to Close tab, past Add tab to
    # group and Remove from group, disabled without other groups nor a
    # group, and the separator.
    $seventh = Open-Tab 'Ctrl+Shift+T' @($again)
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Chord 'Shift+F10'
    Wait-For { @(Get-Frames $start).Count -gt 0 } { 'Shift+F10 did not open the menu of the tab.' }
    Wait-Quiet 400
    $down = @((Get-Chord 'DownArrow').Messages)
    Send-Keys ($down + $down + $down + @((Get-Chord 'Enter').Messages))
    Wait-Gone $seventh 'After Shift+F10, Down three times and Enter, on the menu of a tab whose program runs, the program'
    Wait-Shown $again @() 'After Close tab'
    Write-Host 'OK: while the program of a tab runs, Restart tab is disabled in the menu of the tab: Shift+F10 and Down three times highlight Close tab, past Duplicate tab and Add tab to new group, which Enter chooses.'

    # 8. The program ends with exit code 1 at the start of a row, below the
    # line of its number: its line goes in that row.
    Stop-Probe $again 1
    Wait-Gone $again 'The program that Enter started'
    $code1 = '[process exited with code 1 (0x00000001)]'
    $what = 'After the program ended with exit code 1 at the start of a row'
    $null = Assert-Line 1 $code1 -What $what
    $null = Assert-Line 2 $hint -What $what
    Write-Host "OK: when the program ends with exit code 1 at the start of a row, '$code1' goes in that row."

    # 9. The first tab, whose program ended, is shown again, and the program
    # of the second one, which is hidden then, writes a line and gives a
    # title: the window draws only the title of its tab, and does not copy
    # its screen, so the reader does not wake it up again for the screen.
    # Then the program ends with exit code 4: its reader wakes the window up
    # all the same, and the tab stays, and only its tab is drawn again, with
    # the mark of the end before its title. On the menu that the right
    # button opens on it, nothing is highlighted: Down goes to Rename tab,
    # Down again to Duplicate tab, and once more to Restart tab, which starts
    # the program again in the tab, without showing it, and with the lower
    # priority of a hidden tab from the start (see Assert-LowerReader).
    $eighth = Open-Tab 'Ctrl+Shift+T' @()
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Chord 'Ctrl+1'
    Wait-Shown 0 @($eighth) 'After Ctrl+1'
    Wait-OneFull $start 'Ctrl+1, which showed the first tab,'
    $start = @(Get-Log).Count
    Write-Probe $eighth "hidden`r`n$([char]27)]0;hidden$([char]7)"
    Assert-Inside $start (Get-Bar 2).Tabs[1].Rect 'When the program of a hidden tab wrote a line and gave a title'
    $start = @(Get-Log).Count
    Stop-Probe $eighth 4
    Wait-Gone $eighth 'The program of the hidden tab'
    Assert-Inside $start (Get-Bar 2).Tabs[1].Rect 'When the program of a hidden tab ended with exit code 4'
    Open-TabMenu 2 1 'the tab'
    Wait-Quiet 400
    $down = @((Get-Chord 'DownArrow').Messages)
    Send-Keys ($down + $down + $down + @((Get-Chord 'Enter').Messages))
    $what = 'Down three times and Enter, on the menu of a hidden tab whose program ended,'
    Assert-LowerReader $what
    $behind = Wait-NewShell @() $what
    Wait-Shown 0 @($behind) 'After Restart tab, on a hidden tab'
    Assert-Folder $behind $work 'After Restart tab, on a hidden tab'
    Wait-Quiet 400
    $full = @(Get-Frames $start | Where-Object { Test-Full $_ })
    if ($full.Count -gt 0) {
        Show-Lines (Get-Frames $start)
        throw "Restart tab, on a hidden tab, made $($full.Count) full frames: it showed the tab."
    }
    Write-Host 'OK: when the program of a hidden tab ends with exit code 4, also after it wrote a line and gave a title, which drew only its tab in the bar, its tab stays, and only its tab is drawn again, which tells it; on the menu that the right button opens on it, Down three times highlights Restart tab, which Enter chooses: the program starts again in the tab, in its folder, with the lower priority of a hidden tab from the start, and the tab is not shown.'

    # 10. Ctrl+D closes the tab that is shown, whose program ended, and
    # shows the next one, whose program gets neither D nor Ctrl going up:
    # meiga took them when they went down.
    Wait-Quiet 400
    $start = @(Get-Log).Count
    $from = (Get-KeyText $behind).Length
    Send-Chord 'Ctrl+D'
    Wait-Shown $behind @() 'After Ctrl+D'
    Wait-OneFull $start 'Ctrl+D, which closed the tab whose program ended,'
    $keys = Get-KeysBefore $behind $from
    if ($keys) {
        throw "Ctrl+D closed the tab whose program ended, and the program of the next tab got the keys '$keys' before Z, instead of none."
    }
    if (@(Get-Shells).Count -ne 1) {
        throw "After Ctrl+D, $exe has $(@(Get-Shells).Count) programs instead of one."
    }
    Write-Host 'OK: Ctrl+D closes the tab that is shown, whose program ended, and shows the next one, with one full frame; its program gets neither D nor Ctrl going up.'

    # 11. Ctrl+Shift+2 opens Later, whose folder is not there: its tab
    # tells why its program could not start, that its folder is not there,
    # and below that what can be done then. Enter tries again, and once the
    # folder is there, starts it.
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Chord 'Ctrl+Shift+2'
    Wait-OneFull $start 'Ctrl+Shift+2, which opened Later,'
    if (@(Get-Shells).Count -ne 1) {
        throw "Ctrl+Shift+2 opened Later, whose folder is not there, and $exe has $(@(Get-Shells).Count) programs instead of one."
    }
    # The rest is the error of Windows, in its language.
    $failure = Assert-Line 0 ('[could not start `' + $probeLine + '` in `' + $later + '`: ') ']' 'The tab of Later'
    # The line wraps into the rows that its characters take, two columns for
    # a wide one, as in an error of Windows in Chinese: a triple click on any
    # of them copies the whole line. The line that tells that the folder is
    # not there follows it, as in Windows Terminal, and may wrap too; and the
    # hint follows that one, on the first row that does not.
    $folderLine = 'Could not access starting directory "' + $later + '"'
    $folderRow = 1
    while ((Assert-Line $folderRow $folderLine -What 'The tab of Later' -Or $failure) -cne $folderLine) { $folderRow++ }
    $hintRow = $folderRow + 1
    while ((Assert-Line $hintRow $hint -What 'The tab of Later' -Or $folderLine) -cne $hint) { $hintRow++ }
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Chord 'Enter'
    Wait-OneFull $start 'Enter, which tried to start Later again,'
    if (@(Get-Shells).Count -ne 1) {
        throw "Enter tried to start Later again, whose folder is not there, and $exe has $(@(Get-Shells).Count) programs instead of one."
    }
    $null = Assert-Line 0 $failure -What 'Once Enter tried to start Later again'
    $null = New-Item -ItemType Directory -Path $later
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Chord 'Enter'
    $ninth = Wait-NewShell @($behind) 'Enter, once the folder of Later was there,'
    Wait-Shown $ninth @($behind) 'After Enter started Later'
    $keys = Get-KeysBefore $ninth 0
    if ($keys) {
        throw "Enter started Later, whose program got the keys '$keys' before Z, instead of none."
    }
    Assert-Folder $ninth $later 'Later'
    Wait-OneFull $start 'Enter, which started Later,'
    Write-Host 'OK: Ctrl+Shift+2 opens Later, whose folder is not there, and its tab tells why its program could not start, that its folder is not there, and what can be done then; Enter tries again, with one full frame, and once the folder is there, starts the program in it.'

    # 12. Ctrl+V, with two lines in the clipboard, opens the message box that
    # asks before pasting. While it is open, the programs of both tabs end
    # with exit code 0, and the window does not get their wake-ups: once it
    # closes, both tabs close, the hidden one and the one that is shown, and
    # the last one closes the window.
    Set-Text "echo un`r`necho dous"
    Wait-Quiet 400
    Send-Chord 'Ctrl+V'
    $dialog = Wait-Dialog 'Ctrl+V, with two lines in the clipboard,'
    Stop-Probe $behind 0
    Stop-Probe $ninth 0
    Wait-Gone $behind 'While the message box was open, the program of the hidden tab'
    Wait-Gone $ninth 'While the message box was open, the program of the tab that was shown'
    if (-not $api::PostMessageW($dialog, $WM_COMMAND, [UIntPtr]::new([uint64]$IDCANCEL), [IntPtr]::Zero)) {
        throw "Could not press Cancel on the message box: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after the message box closed, once the programs of its two tabs had ended with exit code 0."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0."
    }
    Wait-ConsolesEnded
    Write-Host 'OK: while a message box is open, the programs of a hidden tab and of the tab that is shown end with exit code 0, and once it closes, both tabs close: the last one closes the window, which ends with exit code 0, and the consoles end too.'

    # 13. The program of the command line of meiga ends with exit code 0:
    # its tab, the only one, closes, and the window too.
    Split-Input
    $process.Dispose()
    $process = $null
    $log = Join-Path $work 'frames-command.csv'
    # Without the session that the last start saved, which meiga would
    # restore (ADR 0050).
    Remove-Item -LiteralPath (Join-Path $localappdata 'meiga\session.toml') -ErrorAction SilentlyContinue
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.WorkingDirectory = $work
    $info.Environment['APPDATA'] = $appdata
    $info.Environment['LOCALAPPDATA'] = $localappdata
    foreach ($argument in '--trace-frames', $log, 'cmd', '/c', 'exit', '0') {
        $info.ArgumentList.Add($argument)
    }
    $process = [Diagnostics.Process]::Start($info)
    $started = $process.StartTime
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after it started cmd /c exit 0."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0, once cmd /c exit 0 ended."
    }
    if (@(Get-Log | Where-Object kind -In 'compose', 'paint', 'frame').Count -eq 0) {
        throw "$exe ended with exit code 0 without drawing its window."
    }
    Wait-ConsolesEnded
    Write-Host 'OK: when the program of its command line ends with exit code 0, meiga.exe ends with exit code 0 too, and its console ends.'

    # 14. When the window closes, the program of the first tab, as its
    # console closes, starts another one in it, as the shell of a tab can,
    # such as the git of its prompt: the new program connects to the console
    # while ConPTY closes it, and the session of the tab does not end. meiga
    # waits for it before it ends, also once the sessions of the second tab,
    # which it closes after the first one, and of a third one, which opens
    # right before the window closes, have ended; and the writer thread of
    # the session ends the programs left in it 10 s after the last of its
    # programs ended (ADR 0011, ADR 0026 and ADR 0028). meiga runs in a job
    # of the check, where the check sees what it leaves, and which ends it if
    # the check fails.
    $process.Dispose()
    $process = $null
    $log = Join-Path $work 'frames-close.csv'
    # Without the session that the last start saved, which meiga would
    # restore (ADR 0050).
    Remove-Item -LiteralPath (Join-Path $localappdata 'meiga\session.toml') -ErrorAction SilentlyContinue
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.WorkingDirectory = $work
    $info.Environment['APPDATA'] = $appdata
    $info.Environment['LOCALAPPDATA'] = $localappdata
    $info.Environment['MEIGA_CHECK_WORK'] = $work
    foreach ($argument in @('--trace-frames', $log, '--') + $closerArguments) {
        $info.ArgumentList.Add($argument)
    }
    $job = $api::NewJob()
    $process = $api::StartInJob($info, $job)
    $started = $process.StartTime
    Wait-For { $api::WindowOf($process.Id, 'meiga') -ne [IntPtr]::Zero } { "$exe did not open its window." }
    $window = $api::WindowOf($process.Id, 'meiga')
    $processId = [uint32]0
    $thread = $api::GetWindowThreadProcessId($window, [ref]$processId)
    $layout = $api::GetKeyboardLayout($thread)
    $dpi = $api::GetDpiForWindow($window)
    $closer = Wait-NewShell @() 'The first tab' $closerLine
    Join-Input
    $quick = Open-Tab 'Ctrl+Shift+T' @($closer)
    Split-Input
    $inJob = $api::ProcessesIn($job)
    $consoleIds = @(Get-Consoles | ForEach-Object { [int]$_.ProcessId })
    $missing = @(@($process.Id, $closer, $quick) + $consoleIds | Where-Object { $_ -notin $inJob })
    if ($missing.Count -gt 0) {
        throw "The processes $($missing -join ', '), of $exe and of its tabs, are not in the job of the check."
    }
    # With their handles open, to read when they ended once they have.
    $closerProgram = [Diagnostics.Process]::GetProcessById($closer)
    $null = $closerProgram.Handle
    $tabConsoles = @($consoleIds | ForEach-Object { [Diagnostics.Process]::GetProcessById($_) })
    foreach ($console in $tabConsoles) {
        $null = $console.Handle
    }
    # A third tab opens right before the window closes: once the check sees
    # the writer of its session, which starts with the session, it closes
    # the window at once, while that writer creates the pseudoconsole and
    # the program, or has just done it (ADR 0028). meiga waits for that
    # session too, and it leaves nothing either. What this step cannot tell
    # is whether meiga waits for it, nor whether its program gets the close:
    # the first tab keeps meiga waiting for 10 s, which hides both; the unit
    # tests of meiga-win, and the last step of check-window.ps1, check them.
    # Ctrl and Shift stay down in the state of the keys that the check
    # shares with the thread of the window until meiga ends: the thread
    # reads it only when it takes the key, after the check has posted it.
    Join-Input
    $typed = Get-Chord 'Ctrl+Shift+T'
    Send-Keys $typed.Messages $typed.Down
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while ($true) {
        $writers = $api::PrioritiesOf($process.Id, 'conpty writer')
        $count = if ($null -eq $writers) { 0 } else { $writers.Count }
        if ($count -ge 3) { break }
        if ($process.HasExited -or [DateTime]::UtcNow -gt $deadline) {
            $names = if ($count -gt 0) { " ('$($writers.Keys -join "', '")')" } else { '' }
            throw "Ctrl+Shift+T opened no third tab: $exe has $count writer threads$names."
        }
        $null = [Threading.Thread]::Yield()
    }
    $closing = [DateTime]::UtcNow
    Send-Keys @($WM_CLOSE, 0, 0) $typed.Down
    if (-not $process.WaitForExit((17 + $TimeoutSeconds) * 1000)) {
        throw "$exe was still running $(17 + $TimeoutSeconds) s after its window closed."
    }
    Split-Input
    if (-not $closerProgram.WaitForExit($TimeoutSeconds * 1000)) {
        throw "The program of the first tab was still running $TimeoutSeconds s after $exe ended."
    }
    # The number of the program that it started, or why it could not.
    $closerFile = Join-Path $work "closer-$closer.txt"
    $other = if (Test-Path -LiteralPath $closerFile) { [IO.File]::ReadAllText($closerFile) }
    if (-not $other) {
        throw 'When the window closed, the program of the first tab did not start another one in its console.'
    }
    if ($other -notmatch '^\d+$') {
        throw "When the window closed, the program of the first tab could not start another one in its console: $other"
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0, once its window closed."
    }
    # The times when the processes ended, as Windows tells them, change every
    # 15.6 ms or less.
    $after = ($process.ExitTime - $closerProgram.ExitTime).TotalSeconds
    $waited = ($process.ExitTime.ToUniversalTime() - $closing).TotalSeconds
    if ($after -lt 9.9) {
        $when = if ($after -lt 0) { 'before the program of the first tab' } else { "$(Format-Seconds $after) s after the program of the first tab" }
        # A session that does not get stuck ends at once, with its console,
        # and meiga ends then too: this step cannot check it. A meiga that
        # does not wait for a stuck session leaves its console running.
        if (@($tabConsoles | Where-Object { -not $_.HasExited }).Count -eq 0) {
            throw "$exe ended $(Format-Seconds $waited) s after its window closed, $when, once the consoles of its tabs had ended: with this ConPTY, the session of the first tab did not get stuck, and this step needs one where it does, such as the ConPTY of meiga, which tools\package.ps1 copies next to $exe."
        }
        throw "$exe ended $(Format-Seconds $waited) s after its window closed, $when, and not 10 s after it: it did not wait for the session of that tab, which ends then the programs left in it."
    }
    if ($waited -ge 17) {
        throw "$exe ended $(Format-Seconds $waited) s after its window closed: the session of the first tab did not end 10 s after its program, which ended $(Format-Seconds ($waited - $after)) s after the window closed."
    }
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while (($left = $api::ProcessesIn($job)).Count -gt 0) {
        if ([DateTime]::UtcNow -gt $deadline) {
            $names = foreach ($id in $left) {
                $leftover = Get-Process -Id $id -ErrorAction Ignore
                if ($leftover) { "$($leftover.ProcessName) $id" } else { "$id" }
            }
            throw "$TimeoutSeconds s after $exe ended, $($left.Count) processes of its tabs were still running: $($names -join ', ')."
        }
        Start-Sleep -Milliseconds 20
    }
    Write-Host "OK: when its window closes, right after a third tab opens, and the program of the first tab, as its console closes, starts another one in it, the session of that tab does not end; meiga waits for it, also once the sessions of the second tab and of the third one, which was starting, have ended: 10 s after the program of the first tab ended, its session ends the programs left in it, and meiga ends with exit code 0, $(Format-Seconds $waited) s after its window closed, and leaves nothing of its tabs."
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
    if ($closerProgram) {
        $closerProgram.Dispose()
    }
    foreach ($console in $tabConsoles) {
        $console.Dispose()
    }
    # What meiga left in the job of the last run ends with it.
    if ($job -ne [IntPtr]::Zero) {
        $api::CloseJob($job)
    }
    if ($null -ne $pointer) {
        $null = $api::SetCursorPos($pointer.X, $pointer.Y)
    }
    $null = $api::SetThreadDpiAwarenessContext($previousDpi)
    # The text that the clipboard had, or nothing.
    for ($try = 0; $try -lt 20; $try++) {
        $restored = if ($null -ne $saved) {
            $api::SetText($saved) -and (Get-Text) -ceq $saved
        }
        else {
            $api::ClearClipboard()
        }
        if ($restored) { break }
        Start-Sleep -Milliseconds 50
    }
    if ($passed) {
        Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    }
    if (Test-Path -LiteralPath $work) {
        Write-Host "Kept $work"
    }
}
