<#
.SYNOPSIS
Checks the panel of the explorer of meiga.exe, with the keyboard and with the
mouse: where it opens, what each change draws, where it goes, the keys that it
keeps from the program, and when it closes.

.DESCRIPTION
Makes a folder with folders and files in the temporary folder, and starts
meiga.exe there, with its frame log (--trace-frames) and, in its first tab, a
PowerShell script that does one step at a time, when this check tells it to,
and reports it in a file. The copies of the tab run the same script, with the
same arguments: they tell the terminal that their shell is in a folder of the
folder of the check (OSC 9;9), give their tab a title, tell it in a file of
their own, and end with exit code 0 when the check says so. While the event
<Name>-shell is there, a copy runs instead an interactive PowerShell, with the
shell integration of meiga, from the folder meiga in the LOCALAPPDATA of its
own that the check gives it, whose prompt writes its folder in a file, and
whose history goes to another one: what meiga writes at its prompt. The folder
of the check has five entries, the folders first: beta, with one file, empty,
locked, which nobody can list, many, with 60 files, and notes.md; and hidden, a
hidden folder, with a folder of one file. Out of the hidden folder, no name
below the folder has the letters that the check types to filter it. The check
posts mouse and key messages to the window, at the places of the layouts of the
bar and of the panel, which it computes as meiga does (ADR 0020 and ADR 0038):
only the width of the cells of the text of the bar, which depends on the font,
comes from the frame that opens the menu of the tab. It sees what the panel
shows by what each change draws: a selection that moves draws its two rows, and
none at the first or the last entry. It checks that:

- the button of the explorer, on the left of the bar, opens the panel at the
  folder of the tab, where meiga started its program: over the left of the
  terminal, a third of the window wide, from 240 to 480 pixels at a scale of
  100 %, from the bar to the bottom; it draws only the panel and the button;
  while it is open, nothing is drawn when nothing changes, nor when the
  program writes under it, and what it writes across its right side is drawn
  only on its right;
- in the folder, Down, End and Home draw only the rows of the selection that
  changes, and nothing at the first and the last of its five entries, nor
  with Tab; Ctrl+H shows the hidden folder, six entries, and hides it again;
- → goes into a folder, Backspace, ← and Alt+Up go up, with the folder where
  it was selected, and F5 reads the folder again, with the same entry
  selected: the folder of one entry, the one that is empty, and the one that
  cannot be read, which show no entries;
- the letters filter the entries, also the character of an Alt code, which
  comes when Alt goes up, in a row below the path, from the best one,
  selected: the first letter and the last one draw the panel, and the
  others the row and the entries; Backspace deletes the last letter, and the
  one that empties the filter does not go up while it repeats, but the next
  one, once it went up, does; Esc deletes the filter, with the same entry
  selected; Ctrl+V pastes in the filter; and without the focus the caret of
  the filter goes, and with it, it comes back, and blinks if Windows lets
  it, drawing only the row of the filter, which the check lets it do while
  the filter has letters;
- the letters search below the folder too, on a thread of its own, named
  folder search, of a lower priority: a name that only a file below has
  finds it, and → goes to its folder, which ends the search and its
  thread, with the file selected; a folder below the hidden one is found
  only once Ctrl+H shows the hidden entries, and → goes into it; Esc
  deletes the filter, with the folder on the way to the file selected, and
  the search keeps its thread while the panel stays in the folder; once the
  panel closes, the thread ends, and meiga uses next to no processor;
- in the folder of 60 entries, Page Down, End and Home scroll the rows, and
  Page Up within them draws only its two rows; the wheel scrolls them
  without moving the selection; a press on the scroll bar below its thumb
  scrolls them, while the window keeps the mouse;
- Backspace goes up to the root of the drive, and once more to This PC, which
  has the drives of the computer and then its distributions of WSL, with
  the drive of the folder selected; Esc closes the panel, and draws again
  what it covered, and the button;
- Ctrl+Shift+E opens it too; while it is open, the keys are for it: Tab
  draws nothing, Ctrl+Shift+T opens no tab, X writes in the filter and Esc
  deletes it, and the program gets none of them, neither going down nor
  going up, but it gets Ctrl and Shift going up, which went down for it
  before Ctrl+Shift+E; opened again in the folder that it showed, it keeps
  the selection; and Ctrl+Shift+E closes it;
- it stays open, in its new place, when the window changes size, when it is
  minimized and restored, and when the right button goes down on the band
  above the tabs, where Windows handles the mouse: Esc closes it then, and
  does not reach the program;
- the pointer highlights a row; a click selects an entry, and a double click
  goes into a folder; a click on a part of the path goes to its folder, with
  the folder where it was selected, and one on This PC, on its left, goes
  there, with the drive where it was selected; a button that goes down
  outside the panel closes it, and does nothing else: the middle button on
  the tab does not close the tab;
- in a copy of the tab, whose shell says that it is in another folder, the
  panel opens there; a click on another tab closes it, and does not show
  that tab; and when the program of its tab ends, the tab closes, and the
  panel with it: Esc reaches the program of the other tab;
- Enter, in a tab whose program tells no prompt, says so in a note at the
  bottom of the panel, which stays in its folder; in a copy of the tab with
  the interactive PowerShell, Enter on a folder takes the shell there,
  without a Ctrl+C when nothing was typed, Enter on a file writes its path
  at the prompt, Enter on a folder after a line typed at the prompt cancels
  it with Ctrl+C first, and, when Ctrl+C does not cancel it, the note says
  so after 2 s, unless a key or a click came first; Ctrl+Enter on a folder
  opens a tab there, right after the tab of the panel, also when another
  tab follows it; and the panel closes after each (subphase 5.5);
- with WSL, in a bash of a distribution of WSL inside a copy of the tab with
  the interactive PowerShell, in a folder of the check made in its
  /var/tmp: the panel opens at the folder of the bash, through
  \\wsl.localhost, and Enter on a folder takes the bash there; from the root
  of the distribution, the folder where it mounts the drive of Windows goes
  to the drive, and Shift+Enter in its Windows takes the bash there, as
  /mnt/c/Windows (subphase 5.6); without WSL, as in CI, or without bash 5.1
  in the distribution, the check says so;
- the button >_ of a folder opens a tab in it, and the one of the path, in the
  folder that the panel shows, with the profile of the tab; the star of a
  folder writes it in config.toml, at the end of the favourites, as Ctrl+D
  does on the one that is selected, and the rest of the file stays as it was;
  the favourites go above the path: Up from the first entry goes to them, and
  Ctrl+Enter, or a click, opens a tab in one; the menu of the profiles has
  them after the profiles, and opens the tab at the end, with the default
  one; while another program keeps config.toml open, a star changes nothing,
  and the note says why; and the star of a favourite takes it away (subphase
  11.1);
- with the panel open, closing the window ends meiga.exe with exit code 0.

The first OK line tells how long the frames that opened the panel took to
compose and present, and how long after the first one its entries came.

On a screen so tall that the panel would have 60 rows or more, as at a
scale of 100 %, the check makes the window lower first, with 40 rows: the
folder of 60 entries has to scroll.

As check-menu.ps1 does, the check moves the pointer out of the window,
posts its messages while the thread of the window is suspended, and does not
count on the highlights that the pointer makes staying. It types each key
with the key state that it needs, which it shares with the thread of the
window (see check-tabs.ps1).

The check uses the clipboard, to paste in the filter: if it had a plain
text, the check puts it back at the end; if it has something else, such as
an image, files or a rich text, which it could not put back, or a text that
its program keeps out of the clipboard history, such as a password, which
it clears later, the check stops before it changes it.

It needs PowerShell 7 (pwsh) in the PATH, for the script in the terminal,
and icacls, to make the folder that nobody can list.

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

if (-not ('Meiga.Tools.ExplorerCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name ExplorerCheck -MemberDefinition @'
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
public static extern bool ShowWindowAsync(IntPtr window, int command);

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

[DllImport("user32.dll")]
public static extern uint GetCaretBlinkTime();

[DllImport("user32.dll")]
public static extern int GetSystemMetrics(int index);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SystemParametersInfoW(uint action, uint param, ref uint value, uint winIni);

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

// The window that has the mouse captured in the thread `thread`, or zero.
public static IntPtr CaptureOf(uint thread)
{
    GUITHREADINFO info = new GUITHREADINFO();
    info.cbSize = Marshal.SizeOf(typeof(GUITHREADINFO));
    if (!GetGUIThreadInfo(thread, ref info)) throw new System.ComponentModel.Win32Exception();
    return info.hwndCapture;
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

// Whether the thread of a process whose name is `name` waits on its condition
// variable, as the thread of the search below a folder of the explorer does
// once it has given all that it found; null if the process has none, or has
// ended. That wait, WrAlertByThreadId (37), is Unknown for .NET, which only
// knows the older reasons; the waits for the disk while it walks are
// Executive.
public static bool? WaitsOf(int process, string name)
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
                if (description == name)
                {
                    return thread.ThreadState == System.Diagnostics.ThreadState.Wait
                        && thread.WaitReason == System.Diagnostics.ThreadWaitReason.Unknown;
                }
            }
            finally { CloseHandle(handle); }
        }
    }
    return null;
}
'@
}
$api = [Meiga.Tools.ExplorerCheck]

$WM_SETFOCUS = 0x0007
$WM_KILLFOCUS = 0x0008
$WM_CLOSE = 0x0010
$WM_NCRBUTTONDOWN = 0x00A4
$WM_NCRBUTTONUP = 0x00A5
$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_CHAR = 0x0102
$WM_SYSKEYDOWN = 0x0104
$WM_SYSKEYUP = 0x0105
$WM_MOUSEMOVE = 0x0200
$WM_LBUTTONDOWN = 0x0201
$WM_LBUTTONUP = 0x0202
$WM_MBUTTONDOWN = 0x0207
$WM_MBUTTONUP = 0x0208
$WM_MOUSEWHEEL = 0x020A
$MK_LBUTTON = 0x0001
$MK_MBUTTON = 0x0010
$WHEEL_DELTA = 120
$HTTOP = 12
$MAPVK_VK_TO_VSC = 0
$VK_BACK = 0x08
$VK_TAB = 0x09
$VK_RETURN = 0x0D
$VK_SHIFT = 0x10
$VK_CONTROL = 0x11
$VK_MENU = 0x12
$VK_ESCAPE = 0x1B
$VK_SPACE = 0x20
$VK_PRIOR = 0x21
$VK_NEXT = 0x22
$VK_END = 0x23
$VK_HOME = 0x24
$VK_LEFT = 0x25
$VK_UP = 0x26
$VK_RIGHT = 0x27
$VK_DOWN = 0x28
$VK_A = 0x41
$VK_B = 0x42
$VK_C = 0x43
$VK_D = 0x44
$VK_E = 0x45
$VK_H = 0x48
$VK_I = 0x49
$VK_M = 0x4D
$VK_N = 0x4E
$VK_O = 0x4F
$VK_S = 0x53
$VK_T = 0x54
$VK_V = 0x56
$VK_W = 0x57
$VK_X = 0x58
$VK_Y = 0x59
$VK_Z = 0x5A
$VK_APPS = 0x5D
$VK_F5 = 0x74
$VK_LSHIFT = 0xA0
$VK_LCONTROL = 0xA2
$VK_LMENU = 0xA4
# The keys that a keyboard sends as extended ones: Page Up, Page Down, End,
# Home and the arrows.
$extendedKeys = 0x21..0x28
# The keys that each modifier sets down: itself and the left one.
$ctrlKeys = $VK_CONTROL, $VK_LCONTROL
$ctrlShiftKeys = $VK_CONTROL, $VK_LCONTROL, $VK_SHIFT, $VK_LSHIFT
$altKeys = $VK_MENU, $VK_LMENU
$SM_CARETBLINKINGENABLED = 0x2002
$SPI_GETCARETTIMEOUT = 0x2022
$SW_MINIMIZE = 6
$SW_RESTORE = 9
# SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS
$SWP_RESIZE_ONLY = 0x0002 -bor 0x0004 -bor 0x0010 -bor 0x4000
$THREAD_PRIORITY_NORMAL = 0
$THREAD_PRIORITY_BELOW_NORMAL = -1
# The console of each tab: the one of the ConPTY of meiga, or the one of
# Windows if the ConPTY is not next to meiga.exe.
$consoles = 'OpenConsole.exe', 'conhost.exe'

# Whether the caret of the filter blinks, as meiga reads it (see
# caret_settings in crates/meiga-win/src/window.rs): every $blinkTime ms, up
# to 10 s, until the timeout of the caret after the last key, 5 s by default.
# Its frames draw only the row of the filter, which the check lets them do
# while the filter has letters. The check waits for it if it blinks fast
# enough, and long enough: then it changes at least twice in $blinkWait
# milliseconds.
$blinkTime = $api::GetCaretBlinkTime()
$caretTimeout = [uint32]0
if (-not $api::SystemParametersInfoW($SPI_GETCARETTIMEOUT, 0, [ref]$caretTimeout, 0) -or $caretTimeout -eq 0) {
    $caretTimeout = 5000
}
$blinking = $api::GetSystemMetrics($SM_CARETBLINKINGENABLED) -ne 0 -and $blinkTime -ge 1 -and $blinkTime -le 10000
$blinks = $blinking -and $blinkTime -le 1000 -and $caretTimeout -ge 2 * $blinkTime + 400
$blinkWait = if ($blinks) { 2 * $blinkTime + 200 } else { 1200 }

# The script of the first tab. Each time the check sets the event
# <Name>-go, it does its next step and reports it in $Log, and sets
# <Name>-done. Its copies run it with the same arguments.
$program = @'
param(
    [Parameter(Mandatory)][string]$Name,
    [Parameter(Mandatory)][string]$Log,
    [Parameter(Mandatory)][string]$Folder
)
$ErrorActionPreference = 'Stop'
$e = [char]27
$out = [Console]::Out
# A copy of the first tab tells the terminal that its shell is in the folder
# beta, gives its tab a title, tells it in a file of its own, and ends with
# exit code 0 when the check says so.
$created = $false
$first = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::ManualReset, "$Name-first", [ref]$created)
if (-not $created) {
    # With the event <Name>-shell, an interactive PowerShell, which the check
    # sets up in a script of its own, in the folder where the copy started,
    # which it tells; the copy ends when that PowerShell ends.
    $shell = $null
    if ([Threading.EventWaitHandle]::TryOpenExisting("$Name-shell", [ref]$shell)) {
        [IO.File]::WriteAllText("$Log.$PID", "shell $((Get-Location).ProviderPath)")
        & pwsh -NoLogo -NoProfile -NoExit -ExecutionPolicy Bypass -File "$Log.shell.ps1"
        exit 0
    }
    $out.Write("$e[?25l$e]9;9;`"$Folder\beta`"$e\$e]0;meiga-explorer-copy$e\")
    [IO.File]::WriteAllText("$Log.$PID", 'copy')
    $quit = [Threading.EventWaitHandle]::OpenExisting("$Name-quit")
    $null = $quit.WaitOne()
    exit 0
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
    # Hide the cursor, so that it never blinks, give the tab a title, and
    # tell the process.
    { $out.Write("$e[?25l$e]0;meiga-explorer-1$e\$e[2J$e[H"); "ready $PID" },
    # Write on the third row, from the third column: under the panel.
    { $out.Write("$e[3;3Hhidden"); 'wrote' },
    # And on the fourth one, from the third column, across its right side.
    { $out.Write("$e[4;3H" + ('across' * 12)); 'wrote' },
    { "keys $(Read-Keys)" },
    { "keys $(Read-Keys)" },
    { "keys $(Read-Keys)" },
    { "keys $(Read-Keys)" },
    { "keys $(Read-Keys)" },
    { "keys $(Read-Keys)" }
)
foreach ($step in $steps) {
    # The check uses four or five of the steps that read the keys, and its
    # last steps, with the shells, take more than a minute: it waits up to
    # 10 min for each, and then ends with exit code 1, if the check stopped
    # without closing the window.
    if (-not $go.WaitOne(600000)) { exit 1 }
    [IO.File]::AppendAllText($Log, "$(& $step)`n")
    $null = $done.Set()
}
# Until the window closes, which ends this script.
$null = $go.WaitOne()
'@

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

$name = "meiga-check-explorer-$PID"
$temp = [IO.Path]::GetTempPath()
$log = Join-Path $temp "$name.csv"
$reports = Join-Path $temp "$name.txt"
$script = Join-Path $temp "$name.ps1"
# A very short name: the header of the panel shows the path of its folders, in
# as few as 22 cells in the window of CI, since it has its buttons.
$folder = Join-Path $temp "mei-$PID"
if ($folder -notmatch '^[A-Za-z]:\\') {
    throw "The temporary folder, $temp, is not on a drive with a letter: the check goes up from it to This PC."
}
Set-Content -LiteralPath $script -Value $program -Encoding utf8NoBOM
# meiga reads its configuration from %APPDATA%\meiga\config.toml: an empty
# folder instead gives it its default values, whatever the user has there,
# until step 15 writes one.
# And it saves its session in %LOCALAPPDATA%\meiga\session.toml (ADR
# 0049), and restores it (ADR 0050): a folder of its own keeps the one of
# the user as it is, and does not restore it.
# The programs in its tabs get those folders too.
$appdata = Join-Path $temp "$name-appdata"
$null = New-Item -ItemType Directory -Force -Path $appdata
$localappdata = Join-Path $temp "$name-local"
$null = New-Item -ItemType Directory -Force -Path $localappdata
Remove-Item -LiteralPath $reports -ErrorAction SilentlyContinue
$go = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-go")
$done = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-done")
$quit = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::ManualReset, "$name-quit")

# The folder of the check: beta, with one file, empty, hidden, which is
# hidden, with a folder of one file, locked, which nobody can list, many,
# with 60 files, and notes.md. Out of the hidden folder, the names below the
# folder have none of the letters that the check types to filter it, e, m, z
# and x, nor man; w 02 finds one of them, and nest, with the hidden entries,
# the folder in hidden.
$locked = Join-Path $folder 'locked'
$null = New-Item -ItemType Directory -Force -Path $folder
foreach ($inner in 'beta', 'empty', 'hidden', 'locked', 'many') {
    $null = New-Item -ItemType Directory -Path (Join-Path $folder $inner)
}
$null = New-Item -ItemType File -Path (Join-Path $folder 'notes.md')
$null = New-Item -ItemType File -Path (Join-Path $folder 'beta\info.log')
foreach ($number in 1..60) {
    $null = New-Item -ItemType File -Path (Join-Path $folder ('many\row {0:00}.csv' -f $number))
}
$null = New-Item -ItemType Directory -Path (Join-Path $folder 'hidden\nest')
$null = New-Item -ItemType File -Path (Join-Path $folder 'hidden\nest\egg.log')
(Get-Item -LiteralPath (Join-Path $folder 'hidden')).Attributes = 'Directory, Hidden'
# Everyone (S-1-1-0) is denied listing it.
$null = icacls $locked /deny '*S-1-1-0:(RD)'
if ($LASTEXITCODE -ne 0) { throw "icacls could not deny listing $locked`: exit code $LASTEXITCODE." }

# The distributions of WSL that meiga finds, as check-shell.ps1 finds one:
# installed (State 1), and not the engines of Docker Desktop or Rancher
# Desktop, if the folder of the system has wsl.exe; in the order of meiga,
# the default one first and then the others by name. This PC lists them
# after the drives (ADR 0042). Step 14 makes the folder of the check in
# /var/tmp of the first one, through its share, with beta and notes.md, and
# the files of its bash next to it: the bash of the check reads one, and its
# prompts write the other. Not in /tmp: systemd empties it when the
# distribution starts, which the share does when the distribution is
# stopped, after it wrote there. Its bash has to be 5.1 or newer, as for
# meiga.bash, which it loads: otherwise, as without WSL, the check says that
# it leaves out the step. And it mounts the drives in /mnt/, as WSL does
# unless /etc/wsl.conf says another folder, which the check does not read.
$lxss = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Lxss'
# The key can be there without DefaultDistribution, as in CI: GetValue gives
# $null then, where a missing property stops strict mode.
$lxssKey = Get-Item -LiteralPath $lxss -ErrorAction Ignore
$default = if ($lxssKey) { $lxssKey.GetValue('DefaultDistribution') }
$wslExe = Test-Path -LiteralPath (Join-Path ([Environment]::SystemDirectory) 'wsl.exe')
$distributions = @(Get-ChildItem $lxss -ErrorAction Ignore |
        Where-Object { $wslExe } |
        ForEach-Object { Get-ItemProperty -LiteralPath $_.PSPath } |
        Where-Object {
            $_.PSObject.Properties['DistributionName'] -and $_.PSObject.Properties['State'] -and
            $_.State -eq 1 -and $_.DistributionName -notmatch '^(docker|rancher)-desktop'
        } |
        Sort-Object { $_.PSChildName -ne $default }, DistributionName |
        ForEach-Object DistributionName)
$distribution = $distributions | Select-Object -First 1
$bashVersion = if ($distribution) {
    "$(& wsl.exe -d $distribution -e bash -c 'echo $((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1]))' 2>$null)".Trim()
}
$linux = "/var/tmp/meiga-explorer-$PID"
$linuxShare = if ($bashVersion -match '^\d+$' -and [int]$bashVersion -ge 501) {
    "\\wsl.localhost\$distribution$($linux.Replace('/', '\'))"
}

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

# Waits until meiga has written nothing in its log for $Milliseconds. While
# the filter has letters, its caret blinks: then it waits between two
# changes, or until the caret stops blinking.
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

# The same, while the filter has letters: its caret may blink, and draw its
# row, but nothing else.
function Assert-Caret([int]$From, [string]$What) {
    Wait-Quiet 400
    $lines = @(Get-Log | Select-Object -Skip $From)
    $stray = @($lines | Where-Object { $_.kind -ne 'frame' -or @(Get-Areas $_ | Where-Object { -not (Test-Inside $_ $panel.Filter) }).Count -gt 0 })
    if ($stray.Count -gt 0) {
        Show-Lines $lines
        throw "$What`: the window drew more than the caret of the filter, in $(Show-Rect $panel.Filter)."
    }
}

# Waits until the window draws all of the panel after the first $From lines
# of the log, as it does when the entries of a folder come, and then until
# it stops drawing. A folder that takes more than 0.3 s to read shows
# "Reading…" first, also over all of the panel, and never before: if the
# panel was drawn that late after the key or the click, the check waits
# longer, for its entries.
function Wait-Panel([int]$From, [string]$What) {
    $called = [DateTime]::UtcNow
    Wait-For { @(Get-Areas (Get-Frames $From) | Where-Object { Test-Inside $panel.Rect $_ }).Count -gt 0 } {
        "$What`: the window did not draw the panel, $(Show-Rect $panel.Rect)."
    }
    $late = ([DateTime]::UtcNow - $called).TotalMilliseconds -ge 250
    Wait-Quiet $(if ($late) { 1500 } else { 400 })
}

# → on the entry that the search below the folder found, which goes to its
# folder, as Wait-Panel waits for. The search, in the background mode of
# Windows, gives way to everything else: on a busy machine, it may not have
# found the entry yet, and → without entries does nothing. So, while the
# panel does not go there, → again, every second.
function Send-RightOnFound([string]$What) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while ($true) {
        $start = @(Get-Log).Count
        Send-Press $VK_RIGHT
        $again = [DateTime]::UtcNow.AddSeconds(1)
        while ([DateTime]::UtcNow -lt $again) {
            if (@(Get-Areas (Get-Frames $start) | Where-Object { Test-Inside $panel.Rect $_ }).Count -gt 0) {
                Wait-Panel $start $What
                return
            }
            Start-Sleep -Milliseconds 20
        }
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode): $What`: the window did not draw the panel, $(Show-Rect $panel.Rect)."
        }
        if ([DateTime]::UtcNow -gt $deadline) {
            throw "$What`: the window did not draw the panel, $(Show-Rect $panel.Rect)."
        }
    }
}

# Waits until the search below the folder has given all that it found for
# its filter, and the window has drawn it: then its thread waits for another
# filter, on its condition variable, for 200 ms in a row. While it walks, it
# also waits for the disk, at times for longer, which does not count.
function Wait-Search([string]$What) {
    $state = @{ Since = $null }
    Wait-For {
        if ($api::WaitsOf($process.Id, 'folder search')) {
            if ($null -eq $state.Since) { $state.Since = [DateTime]::UtcNow }
            ([DateTime]::UtcNow - $state.Since).TotalMilliseconds -ge 200
        }
        else {
            $state.Since = $null
            $false
        }
    } {
        "$What`: the thread of the search below the folder, folder search, did not end its walk."
    }
    Wait-Quiet 400
}

# Waits until meiga stops drawing, and checks that the frames after the first
# $From lines of the log drew the panel and the button of the explorer, and
# nothing outside them, as when the panel opens or closes; otherwise throws
# $What.
function Assert-PanelAndButton([int]$From, [string]$What) {
    $frames = @(Assert-Inside $From (Get-Union @($panel.Rect, $button)) $What)
    $areas = @(Get-Areas $frames)
    foreach ($rect in $panel.Rect, $button) {
        if (-not @($areas | Where-Object { Test-Inside $rect $_ })) {
            Show-Lines $frames
            throw "$What`: the window did not draw $(Show-Rect $rect)."
        }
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

# The programs of the tabs: the processes that meiga started, but for the
# consoles. A process that ended before meiga started may have had a
# process with the same number as its parent.
function Get-Shells {
    @(Get-CimInstance Win32_Process -Filter "ParentProcessId = $($process.Id)" |
            Where-Object { $_.Name -notin $consoles -and $_.CreationDate -ge $started })
}

# The consoles of the tabs. The window of the console of each tab has the
# window of meiga as its owner, with the ConPTY of meiga (subphase 8.5), so
# Windows attaches the input of their threads: when a console ends, Windows
# attaches them again, and the thread of the window gets the key state that
# the keyboard has, which drops the one that a shortcut set. Before the next
# shortcut, the console of a closed tab ends, as in check-tabs.ps1.
function Get-Consoles {
    @(Get-CimInstance Win32_Process -Filter "ParentProcessId = $($process.Id)" |
            Where-Object { $_.Name -in $consoles -and $_.CreationDate -ge $started })
}

# The priority of the reader thread of the tab whose program is $Program,
# or $null if it has none.
function Get-Priority([int]$Program) {
    $api::PriorityOf($process.Id, "conpty reader $Program")
}

# Waits until the tab of $Shown is the one with the reader of normal
# priority, and the ones of $Hidden have the lower one.
function Wait-Shown([int]$Shown, [int[]]$Hidden, [string]$What) {
    Wait-For {
        (Get-Priority $Shown) -eq $THREAD_PRIORITY_NORMAL -and
        @($Hidden | Where-Object { (Get-Priority $_) -ne $THREAD_PRIORITY_BELOW_NORMAL }).Count -eq 0
    } {
        $all = @($Shown) + $Hidden | ForEach-Object { "$_ $(Get-Priority $_)" }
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
    $point = [Meiga.Tools.ExplorerCheck+POINT]::new()
    if (-not $api::GetCursorPos([ref]$point)) { return }
    $inside = [Meiga.Tools.ExplorerCheck+POINT]::new()
    $inside.X = $point.X
    $inside.Y = $point.Y
    $rect = [Meiga.Tools.ExplorerCheck+RECT]::new()
    if (-not $api::ScreenToClient($window, [ref]$inside) -or -not $api::GetClientRect($window, [ref]$rect) -or
        $inside.X -lt 0 -or $inside.Y -lt 0 -or $inside.X -ge $rect.Right -or $inside.Y -ge $rect.Bottom) {
        return
    }
    if ($null -eq $script:pointer) { $script:pointer = $point }
    $title = [Meiga.Tools.ExplorerCheck+POINT]::new()
    $title.X = [Math]::Floor($rect.Right / 2)
    $title.Y = -8
    $null = $api::ClientToScreen($window, [ref]$title)
    if (-not $api::SetCursorPos($title.X, $title.Y)) {
        throw "Could not move the pointer out of the window: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# The client area of the window.
function Get-Client {
    $client = [Meiga.Tools.ExplorerCheck+RECT]::new()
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
    $rect = [Meiga.Tools.ExplorerCheck+RECT]::new()
    $corner = [Meiga.Tools.ExplorerCheck+POINT]::new()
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
    $padding = Get-Scaled 8
    $closeSide = Get-Scaled 24
    $newSide = Get-Scaled 28
    $profilesSide = Get-Scaled 24
    # The button of the explorer, with a gap on each side, before the tabs.
    $lead = 2 * $gap + (Get-Scaled 28)
    # The buttons of the mode and of the settings, each with a gap on its
    # right, before the buttons of the window.
    $settings = 2 * ((Get-Scaled 28) + $gap)
    $fixed = $lead + 2 * $gap + $newSide + $profilesSide + (Get-Scaled 45) + $settings + 3 * (Get-Scaled 46)
    $width = [int][Math]::Min((Get-Scaled 240), [Math]::Floor([Math]::Max(0, $client.Right - $fixed) / $Count))
    $tabs = foreach ($index in 0..($Count - 1)) {
        $left = $lead + $index * $width
        $right = $left + $width
        $close = New-Rect ($right - $gap - $closeSide) 0 ($right - $gap) 0
        [pscustomobject]@{
            Rect = New-Rect $left $top $right $height
            Title = New-Rect ($left + $padding) $top $close.Left $height
        }
    }
    [pscustomobject]@{
        Rect = New-Rect 0 0 $client.Right $height
        Height = $height
        Tabs = @($tabs)
        # The button of the explorer: a gap from the left, as high as the
        # button +.
        Explorer = New-Rect $gap $top ($gap + (Get-Scaled 28)) ($top + $newSide)
    }
}

# The panel of the explorer, as meiga places it (see
# crates/meiga-core/src/ui/explorer.rs): below the bar, down to the bottom of
# the window, a third of its width, from 240 to 480 pixels at a scale of 100
# %, or all of it if it is narrower; a border of 1 on its right, the header
# with This PC and the path, 28 high, a line of 1, and then the rows of the
# entries, 24 high, with the strip of the scroll bar, 12 wide, on their
# right. While the filter has letters, a row of 28 and another line go
# between the header and the rows. And $Favorites favourite folders go above
# the header, in rows as the ones of the entries, with a line of 1 below them:
# the check has so few that they fit in the third of the panel that they have
# at most.
function Get-Panel([int]$Favorites = 0) {
    $client = Get-Client
    $top = (Get-Band) + (Get-Scaled 32)
    $width = [int][Math]::Min([Math]::Min([Math]::Max([Math]::Floor($client.Right / 3), (Get-Scaled 240)), (Get-Scaled 480)), $client.Right)
    $inside = [Math]::Max(0, $width - (Get-Scaled 1))
    $row = Get-Scaled 24
    $headerTop = $top
    if ($Favorites -gt 0) { $headerTop += $Favorites * $row + (Get-Scaled 1) }
    $headerBottom = $headerTop + (Get-Scaled 28)
    $listTop = $headerBottom + (Get-Scaled 1)
    $filterBottom = $listTop + (Get-Scaled 28)
    $filteredTop = $filterBottom + (Get-Scaled 1)
    $stripLeft = [Math]::Max(0, $inside - (Get-Scaled 12))
    [pscustomobject]@{
        Rect = New-Rect 0 $top $width $client.Bottom
        Header = New-Rect 0 $headerTop $inside $headerBottom
        List = New-Rect 0 $listTop $stripLeft $client.Bottom
        Strip = New-Rect $stripLeft $listTop $inside $client.Bottom
        # The list, with its strip.
        Entries = New-Rect 0 $listTop $inside $client.Bottom
        Row = $row
        Rows = [int][Math]::Floor(($client.Bottom - $listTop) / $row)
        # This PC, an icon of 16, 8 from the left of the header, in the
        # middle of its height.
        ThisPc = [pscustomobject]@{ X = (Get-Scaled 8) + [Math]::Floor((Get-Scaled 16) / 2); Y = [Math]::Floor(($headerTop + $headerBottom) / 2) }
        # Where the text of the header goes: after This PC and a gap of 6,
        # and 4 before its two buttons (see Get-Tool).
        TextLeft = (Get-Scaled 8) + (Get-Scaled 16) + (Get-Scaled 6)
        TextRight = $stripLeft - 2 * (Get-Scaled 4) - 2 * (Get-Scaled 20) - (Get-Scaled 2)
        # With the filter: its row, and the list and its strip below it.
        Filter = New-Rect 0 $listTop $inside $filterBottom
        FilteredList = New-Rect 0 $filteredTop $stripLeft $client.Bottom
        FilteredStrip = New-Rect $stripLeft $filteredTop $inside $client.Bottom
    }
}

# The row of the panel $Place rows below the top of its list, inside it.
function Get-Row([int]$Place) {
    $top = $panel.List.Top + $Place * $panel.Row
    New-Rect $panel.List.Left $top $panel.List.Right ([Math]::Min($top + $panel.Row, $panel.List.Bottom))
}

# The row of the favourite $Place, from the top of the panel.
function Get-Favorite([int]$Place) {
    $top = $panel.Rect.Top + $Place * $panel.Row
    New-Rect $panel.List.Left $top $panel.List.Right ($top + $panel.Row)
}

# A button of $Row, the one of an entry or of a favourite, or the header: a
# square of 20 in the middle of its height, 4 from the strip, or 2 from the
# next one. $Place is the one of the button from the right: 0 for >_, or for
# the › of a favourite, and 1 for the star.
function Get-Tool($Row, [int]$Place) {
    $side = Get-Scaled 20
    $right = $panel.List.Right - (Get-Scaled 4) - $Place * ($side + (Get-Scaled 2))
    $top = $Row.Top + [Math]::Floor(($Row.Bottom - $Row.Top - $side) / 2)
    New-Rect ($right - $side) $top $right ($top + $side)
}

# The row $Place below the top of the list, while the filter has letters.
function Get-FilteredRow([int]$Place) {
    $top = $panel.FilteredList.Top + $Place * $panel.Row
    New-Rect $panel.FilteredList.Left $top $panel.FilteredList.Right ([Math]::Min($top + $panel.Row, $panel.FilteredList.Bottom))
}

# A point in the middle of the row $Place.
function Get-RowPoint([int]$Place) {
    $row = Get-Row $Place
    [pscustomobject]@{ X = [Math]::Floor(($row.Left + $row.Right) / 2); Y = [Math]::Floor(($row.Top + $row.Bottom) / 2) }
}

# Waits until meiga stops drawing, and checks that the frames after the first
# $From lines of the log drew the rows $Places, and nothing else but the
# rows $Optional, which they may draw or not.
function Assert-Rows([int]$From, [int[]]$Places, [string]$What, [int[]]$Optional = @()) {
    Assert-Drawn $From @($Places | ForEach-Object { Get-Row $_ }) $What @($Optional | ForEach-Object { Get-Row $_ })
}

# The same, while the filter has letters, whose caret may blink in its row.
function Assert-FilteredRows([int]$From, [int[]]$Places, [string]$What) {
    Assert-Drawn $From @($Places | ForEach-Object { Get-FilteredRow $_ }) $What @($panel.Filter)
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
    { "Could not put '$Text' in the clipboard." }
}

# The point of the part of the path $Path that is $FromEnd parts before its
# last one, in the header of the panel, as meiga writes it there (see
# crates/meiga-core/src/ui/explorer.rs): the whole path if it fits or, if
# not, its last parts that fit, after "…\". Each character of the paths of
# the check is a cell.
function Get-CrumbPoint([string]$Path, [int]$FromEnd) {
    # Not a cell: the wide characters, as the ones of Chinese, the ones that
    # go on another, and the ones of two UTF-16 units, as an emoji.
    if ($Path -match '[\u0300-\u036F\u1100-\u115F\u2E80-\uA4CF\uAC00-\uD7A3\uD800-\uDFFF\uF900-\uFAFF\uFE30-\uFE4F\uFF00-\uFF60\uFFE0-\uFFE6]') {
        throw "The path $Path has characters that are not a cell each, and the check cannot tell where its parts are."
    }
    $columns = [Math]::Floor(($panel.TextRight - $panel.TextLeft) / $cell)
    # The root, with its \, and then each name.
    $parts = [Collections.Generic.List[object]]::new()
    $parts.Add([pscustomobject]@{ Start = 0; End = 3 })
    $start = 3
    foreach ($part in $Path.Substring(3).Split('\')) {
        if ($part) { $parts.Add([pscustomobject]@{ Start = $start; End = $start + $part.Length }) }
        $start += $part.Length + 1
    }
    $first, $offset = if ($Path.Length -le $columns) { 0, 0 } else {
        $fits = @(1..($parts.Count - 1) | Where-Object { 2 + $Path.Length - $parts[$_].Start -le $columns })
        if ($fits.Count -eq 0) { throw "The header of the panel, $columns cells, is too narrow for the check." }
        $fits[0], 2
    }
    $index = $parts.Count - 1 - $FromEnd
    if ($index -lt $first) { throw "The header of the panel, $columns cells, does not show the folder that the check clicks." }
    $part = $parts[$index]
    $from = $parts[$first].Start
    $middle = $offset + [Math]::Floor(($part.Start + $part.End) / 2) - $from
    [pscustomobject]@{
        X = $panel.TextLeft + $middle * $cell + [Math]::Floor($cell / 2)
        Y = [Math]::Floor(($panel.Header.Top + $panel.Header.Bottom) / 2)
    }
}

# A point in the middle of $Rect.
function Get-Middle($Rect) {
    [pscustomobject]@{ X = [Math]::Floor(($Rect.Left + $Rect.Right) / 2); Y = [Math]::Floor(($Rect.Top + $Rect.Bottom) / 2) }
}

# A point of a tab, on its title, away from its close button.
function Get-TabPoint($Tab) {
    [pscustomobject]@{ X = $Tab.Title.Left + 4; Y = [Math]::Floor(($Tab.Rect.Top + $Tab.Rect.Bottom) / 2) }
}

# A mouse message at a point: the message, its wParam and its lParam.
function Get-Mouse([int]$Message, [long]$WParam, $Point) {
    $Message, $WParam, (([int]$Point.X -band 0xFFFF) -bor (([int]$Point.Y -band 0xFFFF) -shl 16))
}

# A mouse message of a part of the window where Windows handles the mouse,
# at $Point of the client area: the message, what that part is for Windows,
# $Hit, its answer to WM_NCHITTEST, and the point on the screen, as Windows
# sends them.
function Get-FrameMouse([int]$Message, [int]$Hit, $Point) {
    Get-Mouse $Message $Hit (Get-Screen $Point)
}

# $Point of the client area, on the screen.
function Get-Screen($Point) {
    $screen = [Meiga.Tools.ExplorerCheck+POINT]::new()
    $screen.X = $Point.X
    $screen.Y = $Point.Y
    if (-not $api::ClientToScreen($window, [ref]$screen)) {
        throw "Could not read where the window of $exe is."
    }
    $screen
}

# A turn of the wheel by $Notches, forward if positive, with the pointer at
# $Point of the client area, which Windows gives on the screen.
function Get-Wheel([int]$Notches, $Point) {
    Get-Mouse $WM_MOUSEWHEEL ((($Notches * $WHEEL_DELTA) -band 0xFFFF) -shl 16) (Get-Screen $Point)
}

# Posts mouse messages at once: see PostAll.
function Send-Mouse([long[]]$Messages) {
    $api::PostAll($window, $thread, $Messages, $null)
}

# A click of the left button at $Point, or of the middle one: the pointer
# moves there, and the button goes down and up.
function Send-Click($Point, [string]$Button = 'Left') {
    $down, $up, $keys = if ($Button -eq 'Middle') {
        $WM_MBUTTONDOWN, $WM_MBUTTONUP, $MK_MBUTTON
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

# The window that has the mouse captured in the thread of the window of
# meiga, or zero.
function Get-Capture {
    $api::CaptureOf($thread)
}

# Shares the input of this thread with the one of the window, whose key
# state Send-Keys sets: SetKeyboardState sets the key state of the thread
# that calls it. This thread needs a message queue, which PeekMessageW
# creates.
function Join-Input {
    $message = [Meiga.Tools.ExplorerCheck+MSG]::new()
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
# the context code, Alt down; and with the bit of the extended keys for the
# keys that a keyboard sends so.
function Get-Key([int]$Code, [bool]$Down, [bool]$System = $false) {
    $scan = $api::MapVirtualKeyExW($Code, $MAPVK_VK_TO_VSC, $api::GetKeyboardLayout($thread))
    [long]$bits = 1 -bor ($scan -shl 16)
    if ($Code -in $extendedKeys) { $bits = $bits -bor 0x01000000L }
    if ($System) { $bits = $bits -bor 0x20000000L }
    if ($Down) {
        $message = if ($System) { $WM_SYSKEYDOWN } else { $WM_KEYDOWN }
    }
    else {
        # The key was down (bit 30), and goes up (bit 31).
        $bits = $bits -bor 0xC0000000L
        $message = if ($System) { $WM_SYSKEYUP } else { $WM_KEYUP }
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

# Types $Code: it goes down and up, with the keys of $Down down.
function Send-Press([int]$Code, [int[]]$Down = @()) {
    Send-Keys @((Get-Key $Code $true) + (Get-Key $Code $false)) $Down
}

# Types Ctrl+Shift and $Code, in one go, with Ctrl and Shift down meanwhile:
# they go down for the program, $Code goes down and up, and they go up. In
# one go, the thread of the window reads them all with that key state:
# another key state that came before it read $Code would make it $Code
# alone.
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

# Types Ctrl and $Code, in one go (see Send-CtrlShift), with Ctrl down
# meanwhile.
function Send-Ctrl([int]$Code) {
    Send-Keys @(
        Get-Key $VK_CONTROL $true
        Get-Key $Code $true
        Get-Key $Code $false
        Get-Key $VK_CONTROL $false
    ) $ctrlKeys
}

# Types Shift and $Code, in one go (see Send-CtrlShift), with Shift down
# meanwhile.
function Send-Shift([int]$Code) {
    Send-Keys @(
        Get-Key $VK_SHIFT $true
        Get-Key $Code $true
        Get-Key $Code $false
        Get-Key $VK_SHIFT $false
    ) $VK_SHIFT, $VK_LSHIFT
}

# Types Alt+Up, as Windows sends it, in one go (see Send-CtrlShift): system
# keys while Alt is down, and Alt going up as a key that is not a system one,
# which does not open the menu of the window.
function Send-AltUp {
    Send-Keys @(
        Get-Key $VK_MENU $true $true
        Get-Key $VK_UP $true $true
        Get-Key $VK_UP $false $true
        Get-Key $VK_MENU $false
    ) $altKeys
}

# An Alt code that writes $Character, as Windows sends it once Alt goes up
# after the digits of the numeric keypad, which the panel does not take: Alt
# goes down, as a system key, with the bit that says that Alt is down (29),
# and then up, as a key that is not a system one after another key, with the
# character in the queue. They go apart: the window takes a character that
# is in the queue when a key goes down as the one of that key.
function Send-AltCode([int]$Character) {
    $scan = $api::MapVirtualKeyExW($VK_MENU, $MAPVK_VK_TO_VSC, $api::GetKeyboardLayout($thread))
    Send-Keys @($WM_SYSKEYDOWN, $VK_MENU, (1 -bor ($scan -shl 16) -bor 0x20000000L)) $altKeys
    Wait-Quiet 400
    Send-Keys @((Get-Key $VK_MENU $false) + @($WM_CHAR, $Character, 1))
}

# Makes the window lower, with the same width, if its panel would have 60
# rows or more: the folder of 60 entries has to scroll. On a tall screen at
# a scale of 100 %, meiga opens its window that high. 40 rows, as at 150 %
# on a screen of 1080 lines.
function Resize-Short {
    $panel = Get-Panel
    if ($panel.Rows -lt 60) { return }
    $client = Get-Client
    $outer = [Meiga.Tools.ExplorerCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$outer)) {
        throw "Could not read the size of the window of $exe."
    }
    $height = $client.Bottom - ($panel.Rows - 40) * $panel.Row
    $outerHeight = $height + ($outer.Bottom - $outer.Top - $client.Bottom)
    if (-not $api::SetWindowPos($window, [IntPtr]::Zero, 0, 0, $outer.Right - $outer.Left, $outerHeight, $SWP_RESIZE_ONLY)) {
        throw 'SetWindowPos could not change the size of the window.'
    }
    Wait-For { (Get-Client).Bottom -eq $height } { "The window of $exe did not get a client area $height pixels high." }
    Wait-Quiet 400
}

# Opens the panel with a click on its button, and waits until it draws the
# entries of its folder.
function Open-Panel([string]$What) {
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $bar.Explorer)
    Wait-Panel $start $What
}

$info = [Diagnostics.ProcessStartInfo]::new($Path)
$info.UseShellExecute = $false
# meiga starts its program in its own folder: the panel opens there.
$info.WorkingDirectory = $folder
$info.Environment['APPDATA'] = $appdata
$info.Environment['LOCALAPPDATA'] = $localappdata
foreach ($argument in '--trace-frames', $log, 'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive',
    '-ExecutionPolicy', 'Bypass', '-File', $script, '-Name', $name, '-Log', $reports, '-Folder', $folder) {
    $info.ArgumentList.Add($argument)
}
$process = $null
$pointer = $null
$attached = $false
$passed = $false
$shellEvent = $null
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

    # 1. The first tab, alone. The menu of the tab, which the Menu key opens,
    # gives the width of the cells of the text of the bar, which the panel
    # uses: its longest item, Close tabs to the right, has 23 characters, and
    # the chord of the shortcut of Rename tab, Ctrl+Shift+R, 12, after a gap
    # of 24 pixels at a scale of 100 % (since subphase 8.3, ADR 0054),
    # between a border, some space and the highlight on each side, and the
    # room for the chevron of Add tab to group, which opens a submenu (see
    # crates/meiga-core/src/ui/menu.rs).
    $first = [int]((Invoke-Step 'start') -split ' ')[1]
    Wait-Title 'meiga-explorer-1' 'With one tab'
    Wait-Shown $first @() 'With one tab'
    Resize-Short
    Move-Pointer
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Press $VK_APPS
    Wait-Quiet 400
    $areas = @(Get-Areas (Get-Frames $start))
    if ($areas.Count -ne 1) {
        Show-Lines (Get-Frames $start)
        throw "The Menu key drew $($areas.Count) areas instead of the menu."
    }
    $sides = 2 * ((Get-Scaled 1) + (Get-Scaled 4) + (Get-Scaled 11)) + (Get-Scaled 16) + (Get-Scaled 24)
    $cell = ($areas[0].Right - $areas[0].Left - $sides) / (23 + 12)
    if ($cell -lt 1 -or $cell -ne [Math]::Floor($cell)) {
        throw "The menu of the tab is $($areas[0].Right - $areas[0].Left) pixels wide: not 23 cells, the 12 of its shortcuts, and $sides pixels."
    }
    Send-Press $VK_ESCAPE
    Wait-Quiet 400

    # 2. The button of the explorer opens the panel at the folder where
    # meiga started the program of the tab, which says no folder: the frame
    # draws the panel, with its button lit, and then the panel with the
    # entries, when they come. While it is open, nothing is drawn when
    # nothing changes, nor when the program writes under it, and what it
    # writes across its side is drawn only on its right.
    $bar = Get-Bar 1
    $panel = Get-Panel
    $button = $bar.Explorer
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $button)
    Wait-Panel $start 'The button of the explorer'
    $frames = @(Assert-PanelAndButton $start 'The button of the explorer')
    if ((Get-Capture) -ne [IntPtr]::Zero) {
        throw 'The window kept the mouse after a click on the button of the explorer.'
    }
    $drawn = @($frames | Where-Object { @(Get-Areas $_ | Where-Object { Test-Inside $panel.Rect $_ }).Count -gt 0 })
    $invariant = [Globalization.CultureInfo]::InvariantCulture
    $took = @($drawn | ForEach-Object { (([double]$_.compose_us + [double]$_.present_us) / 1000).ToString('0.00', $invariant) })
    $timing = if ($drawn.Count -gt 1) {
        $later = ([double]$drawn[-1].time_ms - [double]$drawn[0].time_ms).ToString('0.0', $invariant)
        "the frame that opened it took $($took[0]) ms to compose and present, and the one of its entries, $($took[-1]) ms, $later ms later"
    }
    else {
        "one frame, with its entries, took $($took[0]) ms to compose and present"
    }
    $start = @(Get-Log).Count
    Start-Sleep -Seconds 1
    Assert-Nothing $start 'While the panel was open and nothing changed'
    $start = @(Get-Log).Count
    $null = Invoke-Step 'write under the panel'
    Assert-Nothing $start 'While the panel was open, the program wrote under it'
    $start = @(Get-Log).Count
    $null = Invoke-Step 'write across the side of the panel'
    Wait-For { @(Get-Frames $start).Count -gt 0 } { 'While the panel was open, the program wrote across its right side, and the window drew nothing.' }
    Wait-Quiet 400
    $frames = @(Get-Frames $start)
    $left = @(Get-Areas $frames | Where-Object { $_.Left -lt $panel.Rect.Right })
    if ($left.Count -gt 0) {
        Show-Lines $frames
        throw "While the panel was open, the program wrote across its right side, and the window drew under it, on the left of $($panel.Rect.Right)."
    }
    $size = "$($panel.Rect.Right) x $($panel.Rect.Bottom - $panel.Rect.Top)"
    Write-Host "OK: the button of the explorer opens the panel at the folder where meiga started the program of the tab, over the left of the terminal ($size pixels), and draws only the panel and the button ($timing); while it is open, nothing is drawn when nothing changes (1 s), nor when the program writes under it, and what it writes across its right side is drawn only on its right."

    # 3. The folder has five entries: beta, empty, locked, many and
    # notes.md, the first one selected. A selection that moves draws its two
    # rows, and none at the first or the last entry, nor Tab, which writes
    # nothing in the filter. Ctrl+H shows hidden, a sixth one, after empty.
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Rows $start 0, 1 'Down'
    $start = @(Get-Log).Count
    Send-Press $VK_END
    Assert-Rows $start 1, 4 'End'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Nothing $start 'Down on the last entry'
    $start = @(Get-Log).Count
    Send-Press $VK_HOME
    Assert-Rows $start 4, 0 'Home'
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Send-Press $VK_TAB
    Assert-Nothing $start 'Up on the first entry, and Tab'
    $start = @(Get-Log).Count
    Send-Press $VK_H $ctrlKeys
    Assert-Drawn $start @($panel.List) 'Ctrl+H'
    $start = @(Get-Log).Count
    Send-Press $VK_END
    Assert-Rows $start 0, 5 'End, with the hidden entries'
    $start = @(Get-Log).Count
    Send-Press $VK_H $ctrlKeys
    Assert-Drawn $start @($panel.List) 'Ctrl+H again'
    $start = @(Get-Log).Count
    Send-Press $VK_HOME
    Assert-Rows $start 4, 0 'Home, without the hidden entries'
    Write-Host 'OK: in the folder, with five entries, Down, End and Home draw only the rows of the selection that changes, and Down and Up draw nothing at the last and the first entry, nor does Tab; Ctrl+H shows the hidden folder, six entries, and hides it again, drawing the entries.'

    # 4. → goes into beta, which has one entry, and Backspace goes up, with
    # beta selected; → goes into empty, and ← up; → goes into locked, which
    # cannot be read, and Alt+Up goes up; F5 reads the folder again, with
    # many selected. Enter, which asks the tab for the folder, is step 13.
    $start = @(Get-Log).Count
    Send-Press $VK_RIGHT
    Wait-Panel $start 'Right on beta'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Nothing $start 'Down in beta, which has one entry'
    $start = @(Get-Log).Count
    Send-Press $VK_BACK
    Wait-Panel $start 'Backspace in beta'
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Assert-Nothing $start 'Up after Backspace from beta, the first entry'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Rows $start 0, 1 'Down to empty'
    $start = @(Get-Log).Count
    Send-Press $VK_RIGHT
    Wait-Panel $start 'Right on empty'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Send-Press $VK_UP
    Assert-Nothing $start 'Down and Up in empty, which has no entries'
    $start = @(Get-Log).Count
    Send-Press $VK_LEFT
    Wait-Panel $start 'Left in empty'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Rows $start 1, 2 'Down from empty, which Left selected, to locked'
    $start = @(Get-Log).Count
    Send-Press $VK_RIGHT
    Wait-Panel $start 'Right on locked'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Nothing $start 'Down in locked, which cannot be read'
    $start = @(Get-Log).Count
    Send-AltUp
    Wait-Panel $start 'Alt+Up in locked'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Rows $start 2, 3 'Down from locked, which Alt+Up selected, to many'
    $start = @(Get-Log).Count
    Send-Press $VK_F5
    Wait-Panel $start 'F5'
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Assert-Rows $start 3, 2 'Up from many, which F5 kept selected'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Rows $start 2, 3 'Down to many'
    Write-Host 'OK: Right goes into a folder, and Backspace, Left and Alt+Up go up, with the folder where it was selected: beta, with one entry, empty, and locked, which cannot be read, show no other entries; F5 reads the folder again, with the same entry selected.'

    # 5. The letters filter the entries, in a row below the path, from the
    # best one, selected: the first letter brings the row, and the panel is
    # drawn again, as when the filter goes; the next ones, the row and the
    # entries. E leaves empty first, and beta, locked and notes.md; em, with
    # the m of an Alt code, which comes when Alt goes up, empty and notes.md;
    # and Backspace takes the m back. Esc deletes the filter, with notes.md
    # still selected. Z leaves no entry. The Backspace that empties the
    # filter does not go up while it repeats, but once it went up, the next
    # one does, with the folder of the check selected. Ctrl+V pastes in the
    # filter: man leaves many. Without the focus, the caret of the filter
    # goes, and with the focus it comes back, and blinks if Windows lets it.
    # Esc keeps many selected.
    $start = @(Get-Log).Count
    Send-Press $VK_E
    Assert-Drawn $start @($panel.Rect) 'E'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-FilteredRows $start 0, 1 'Down, with the filter e'
    $start = @(Get-Log).Count
    Send-Press $VK_END
    Assert-FilteredRows $start 1, 3 'End, with the filter e'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Caret $start 'Down on the last of the four entries of the filter e'
    $start = @(Get-Log).Count
    Send-AltCode 0x6D
    Assert-Drawn $start @($panel.Filter, $panel.FilteredList) 'The m of an Alt code, after e' @($panel.FilteredStrip)
    $start = @(Get-Log).Count
    Send-Press $VK_END
    Assert-FilteredRows $start 0, 1 'End, with the filter em'
    $start = @(Get-Log).Count
    Send-Press $VK_BACK
    Assert-Drawn $start @($panel.Filter, $panel.FilteredList) 'Backspace, from em' @($panel.FilteredStrip)
    $start = @(Get-Log).Count
    Send-Press $VK_END
    Assert-FilteredRows $start 0, 3 'End, with the filter e again'
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    Assert-Drawn $start @($panel.Rect) 'Esc, with the filter e'
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Assert-Rows $start 4, 3 'Up from notes.md, which the filter selected'
    $start = @(Get-Log).Count
    Send-Press $VK_Z
    Assert-Drawn $start @($panel.Rect) 'Z'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Caret $start 'Down, with no entry that matches z'
    $start = @(Get-Log).Count
    Send-Keys @(Get-Key $VK_BACK $true)
    Assert-Drawn $start @($panel.Rect) 'Backspace going down, with the filter z'
    $start = @(Get-Log).Count
    Send-Keys @(Get-Key $VK_BACK $true)
    Assert-Nothing $start 'Backspace again, still down, without a filter'
    $start = @(Get-Log).Count
    Send-Keys @((Get-Key $VK_BACK $false) + (Get-Key $VK_BACK $true) + (Get-Key $VK_BACK $false))
    Wait-Panel $start 'Backspace, once it went up'
    $start = @(Get-Log).Count
    Send-Press $VK_RIGHT
    Wait-Panel $start 'Right on the folder of the check, which Backspace selected'
    Set-Text 'man'
    $start = @(Get-Log).Count
    Send-Press $VK_V $ctrlKeys
    Assert-Drawn $start @($panel.Rect) 'Ctrl+V, with man in the clipboard'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Caret $start 'Down, with the filter man, which only many matches'
    # Without the focus, the caret goes, and its row is drawn, with what the
    # focus changes in the bar and the terminal, and then nothing; with the
    # focus again, the caret comes back, and blinks if Windows lets it.
    $whole = Get-Client
    $anywhere = New-Rect 0 0 $whole.Right $whole.Bottom
    $start = @(Get-Log).Count
    $api::PostAll($window, $thread, @($WM_KILLFOCUS, 0, 0), $null)
    Assert-Drawn $start @($panel.Filter) 'Without the focus, with the filter man' @($anywhere)
    $start = @(Get-Log).Count
    Start-Sleep -Milliseconds $blinkWait
    Assert-Nothing $start 'Without the focus, with the filter man, later'
    $start = @(Get-Log).Count
    $api::PostAll($window, $thread, @($WM_SETFOCUS, 0, 0), $null)
    Assert-Drawn $start @($panel.Filter) 'With the focus again, with the filter man' @($anywhere)
    $blinked = @(Get-Log).Count
    Start-Sleep -Milliseconds $blinkWait
    $frames = @(Get-Frames $blinked)
    if ($blinks -and @($frames | Where-Object { @(Get-Areas $_ | Where-Object { -not (Test-Inside $_ $panel.Filter) }).Count -eq 0 }).Count -lt 2) {
        Show-Lines $frames
        throw 'With the focus again, the caret of the filter did not blink.'
    }
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    Assert-Drawn $start @($panel.Rect) 'Esc, with the filter man'
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Assert-Rows $start 3, 2 'Up from many, which the filter selected'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Rows $start 2, 3 'Down to many'
    $caret = if ($blinks) {
        "comes back, and blinks every $blinkTime ms"
    }
    elseif ($blinking) {
        "comes back, and blinks every $blinkTime ms for $caretTimeout ms, which the check does not wait for"
    }
    else {
        'comes back, and Windows does not let it blink'
    }
    Write-Host "OK: the letters filter the entries, also the character of an Alt code when Alt goes up, in a row below the path, from the best one, selected: the first letter and the last one draw the panel, and the others the row and the entries; Backspace deletes the last letter, and the one that empties the filter does not go up while it repeats, but the next one, once it went up, does; Esc deletes the filter, with the same entry selected; Ctrl+V pastes in the filter; and without the focus the caret of the filter goes, and with it, it $caret."

    # 6. The letters search below the folder too, on a thread of its own,
    # named folder search, which lowers its priority: w 02, which no entry
    # of the folder has, finds many\row 02.csv, and → goes to many,
    # with it selected, the second of its entries, which ends the search,
    # and its thread: Down draws its row and the next one. Backspace goes
    # up, with many selected. nest finds nothing, as the folder hidden is
    # hidden, and Enter does nothing; Ctrl+H walks again with the hidden
    # entries, and finds hidden\nest, into which → goes: Down draws
    # nothing there, with one entry. Backspace twice goes up to the folder
    # of the check, with hidden selected, and Ctrl+H hides it again, with
    # locked selected. From notes.md, with w 02 again, Esc deletes the
    # filter, with many selected, on the way to row 02.csv, and the search
    # keeps its thread, and what it walked; Esc closes the panel, which
    # ends it, and then meiga uses next to no processor. Opened again, the
    # panel keeps its selection. → on an entry found below goes again until
    # the search has found it (Send-RightOnFound).
    $start = @(Get-Log).Count
    Set-Text 'w 02'
    Send-Press $VK_V $ctrlKeys
    Assert-Drawn $start @($panel.Rect) 'Ctrl+V, with w 02 in the clipboard'
    Wait-For {
        $priority = $api::PriorityOf($process.Id, 'folder search')
        $null -ne $priority -and $priority -lt $THREAD_PRIORITY_NORMAL
    } {
        "With the filter w 02, the thread of the search, folder search, did not have a priority lower than normal, but '$($api::PriorityOf($process.Id, 'folder search'))'."
    }
    $priority = $api::PriorityOf($process.Id, 'folder search')
    Send-RightOnFound 'Right on row 02.csv, found below the folder, in many'
    Wait-For { $null -eq $api::PriorityOf($process.Id, 'folder search') } {
        'In many, the thread of the search below the folder of the check did not end.'
    }
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Rows $start 1, 2 'Down in many, from row 02.csv, which Right on it selected'
    $start = @(Get-Log).Count
    Send-Press $VK_BACK
    Wait-Panel $start 'Backspace in many'
    $start = @(Get-Log).Count
    Set-Text 'nest'
    Send-Press $VK_V $ctrlKeys
    Assert-Drawn $start @($panel.Rect) 'Ctrl+V, with nest in the clipboard'
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Assert-Caret $start 'Enter, with the filter nest, which no entry matches without the hidden ones'
    $start = @(Get-Log).Count
    Send-Press $VK_H $ctrlKeys
    $null = Assert-Inside $start $panel.Rect 'Ctrl+H, with the filter nest'
    Send-RightOnFound 'Right on nest, found below the folder, in hidden'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Nothing $start 'Down in nest, where Right went'
    foreach ($from in 'nest', 'hidden') {
        $start = @(Get-Log).Count
        Send-Press $VK_BACK
        Wait-Panel $start "Backspace in $from"
    }
    $start = @(Get-Log).Count
    Send-Press $VK_H $ctrlKeys
    Assert-Drawn $start @($panel.List) 'Ctrl+H, with hidden selected'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Send-Press $VK_DOWN
    Assert-Rows $start 2, 3, 4 'Down twice, from locked, which Ctrl+H selected, to notes.md'
    $start = @(Get-Log).Count
    Set-Text 'w 02'
    Send-Press $VK_V $ctrlKeys
    Assert-Drawn $start @($panel.Rect) 'Ctrl+V, with w 02 in the clipboard again'
    Wait-Search 'With the filter w 02 again'
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    Assert-Drawn $start @($panel.Rect) 'Esc, with the filter w 02'
    if ($null -eq $api::PriorityOf($process.Id, 'folder search')) {
        throw 'Without the letters of the filter, the thread of the search ended: it has to keep what it walked while the panel stays in the folder.'
    }
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Assert-Rows $start 3, 2 'Up from many, which Esc selected, on the way to row 02.csv'
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    $null = Assert-PanelAndButton $start 'Esc, after the search'
    Wait-For { $null -eq $api::PriorityOf($process.Id, 'folder search') } {
        'Once the panel closed, the thread of the search did not end.'
    }
    $process.Refresh()
    $before = $process.TotalProcessorTime
    Start-Sleep -Seconds 1
    $process.Refresh()
    $used = [int]($process.TotalProcessorTime - $before).TotalMilliseconds
    if ($used -ge 100) {
        throw "Once the panel closed, meiga used $used ms of processor in a second."
    }
    Open-Panel 'The button of the explorer, after the search'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Rows $start 2, 3 'Down from locked, which the panel kept, to many'
    Write-Host "OK: the letters search below the folder too, on a thread of its own, folder search, with the priority $($priority): w 02 finds many\row 02.csv, and Right goes to many, with it selected, which ends the search and its thread; nest finds hidden\nest only once Ctrl+H shows the hidden entries, and Right goes into it; Esc deletes the filter, with many selected, on the way to row 02.csv, and the search keeps its thread until the panel closes; then meiga used $used ms of processor in a second."

    # 7. Many has 60 entries: more than the rows. Page Down and End scroll
    # the rows, and the thumb of the scroll bar; Page Up within them draws
    # only its two rows; Home scrolls them back. The wheel scrolls them
    # without moving the selection: Up does nothing after it. A press on
    # the scroll bar below its thumb scrolls them a page, while the window
    # keeps the mouse.
    $rows = $panel.Rows
    if ($rows -lt 3 -or $rows -ge 60) {
        throw "The panel has $rows rows: the check needs from 3 to 59."
    }
    $start = @(Get-Log).Count
    Send-Press $VK_RIGHT
    Wait-Panel $start 'Right on many'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Rows $start 0, 1 'Down in many'
    foreach ($key in $VK_NEXT, $VK_END) {
        $start = @(Get-Log).Count
        Send-Press $key
        $frames = @(Assert-Inside $start $panel.Entries "$([ConsoleKey]$key) in many")
        if (-not @(Get-Areas $frames | Where-Object { Test-Inside $panel.List $_ })) {
            Show-Lines $frames
            throw "$([ConsoleKey]$key) in many did not scroll the rows: the window did not draw them, $(Show-Rect $panel.List)."
        }
    }
    $start = @(Get-Log).Count
    Send-Press $VK_PRIOR
    Assert-Rows $start ($rows - 1), 0 'Page Up within the rows'
    $start = @(Get-Log).Count
    Send-Press $VK_HOME
    $null = Assert-Inside $start $panel.Entries 'Home in many'
    $start = @(Get-Log).Count
    Send-Mouse (Get-Wheel -1 (Get-RowPoint 2))
    $frames = @(Assert-Inside $start $panel.Entries 'The wheel in many')
    if (-not @(Get-Areas $frames | Where-Object { Test-Inside $panel.List $_ })) {
        Show-Lines $frames
        throw "The wheel in many did not scroll the rows: the window did not draw them, $(Show-Rect $panel.List)."
    }
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Assert-Nothing $start 'Up after the wheel: the wheel moved the selection'
    $below = [pscustomobject]@{ X = [Math]::Floor(($panel.Strip.Left + $panel.Strip.Right) / 2); Y = $panel.Strip.Bottom - (Get-Scaled 4) }
    $start = @(Get-Log).Count
    Send-Mouse @(
        Get-Mouse $WM_MOUSEMOVE 0 $below
        Get-Mouse $WM_LBUTTONDOWN $MK_LBUTTON $below
    )
    Wait-For { (Get-Capture) -ne [IntPtr]::Zero } { 'A press on the scroll bar of the panel did not capture the mouse.' }
    Send-Mouse (Get-Mouse $WM_LBUTTONUP 0 $below)
    Wait-For { (Get-Capture) -eq [IntPtr]::Zero } { 'The window kept the mouse after the button went up on the scroll bar of the panel.' }
    $frames = @(Assert-Inside $start $panel.Entries 'A press on the scroll bar below its thumb')
    if (-not @(Get-Areas $frames | Where-Object { Test-Inside $panel.List $_ })) {
        Show-Lines $frames
        throw "A press on the scroll bar below its thumb did not scroll the rows: the window did not draw them, $(Show-Rect $panel.List)."
    }
    Move-Pointer
    $start = @(Get-Log).Count
    Send-Press $VK_BACK
    Wait-Panel $start 'Backspace in many'
    Write-Host "OK: in a folder of 60 entries, more than its $rows rows, Page Down, End and Home scroll the rows, and Page Up within them draws only its two rows; the wheel scrolls them without moving the selection; and a press on the scroll bar below its thumb scrolls them, while the window keeps the mouse."

    # 8. Backspace, once for each folder of the path, goes up to the root of
    # its drive, and once more to This PC, with that drive selected: End and
    # Home show how many entries it has, the drives and then the
    # distributions of WSL, and which one is selected. Esc closes the panel:
    # the frame draws again what it covered, and the button.
    $depth = @($folder.Substring(3).Split('\') | Where-Object { $_ }).Count
    $drives = @([IO.Directory]::GetLogicalDrives() | ForEach-Object { $_.ToUpperInvariant() } | Sort-Object)
    $drive = $drives.IndexOf($folder.Substring(0, 3).ToUpperInvariant())
    $roots = @($drives) + @($distributions | ForEach-Object { "\\wsl.localhost\$_\" })
    if ($drive -lt 0 -or $roots.Count -gt $rows) {
        throw "The drives of the computer and its distributions of WSL, $($roots -join ' '), do not fit the check."
    }
    $start = @(Get-Log).Count
    Send-Keys @(foreach ($up in 0..$depth) { Get-Key $VK_BACK $true; Get-Key $VK_BACK $false })
    Wait-Panel $start "Backspace $($depth + 1) times"
    $last = $roots.Count - 1
    $start = @(Get-Log).Count
    Send-Press $VK_END
    if ($drive -eq $last) { Assert-Nothing $start 'End in This PC, on its last entry' } else { Assert-Rows $start $drive, $last 'End in This PC' }
    $start = @(Get-Log).Count
    Send-Press $VK_HOME
    if ($last -eq 0) { Assert-Nothing $start 'Home in This PC, with one entry' } else { Assert-Rows $start $last, 0 'Home in This PC' }
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    $null = Assert-PanelAndButton $start 'Esc'
    Write-Host "OK: Backspace goes up to the root of the drive of the folder, and once more to This PC, which has the drives of the computer and then its distributions of WSL, $($roots -join ' '), with $($drives[$drive]) selected; Esc closes the panel, and draws again what it covered, and the button."

    # 9. Ctrl+Shift+E opens the panel at the folder of the tab. While it is
    # open, the keys are for it: Tab draws nothing, Ctrl+Shift+T opens no
    # tab, and X writes in the filter, which Esc deletes. Opened again in the
    # folder that it showed, it keeps the selection, and Ctrl+Shift+E closes
    # it. The program gets none of those keys, but Ctrl and Shift, which went
    # down for it before Ctrl+Shift+E opened the panel, also going up.
    $start = @(Get-Log).Count
    Send-CtrlShift $VK_E
    Wait-Panel $start 'Ctrl+Shift+E'
    $null = Assert-PanelAndButton $start 'Ctrl+Shift+E'
    $start = @(Get-Log).Count
    Send-Press $VK_TAB
    Send-CtrlShift $VK_T
    Assert-Nothing $start 'Tab and Ctrl+Shift+T on the panel'
    if (@(Get-Shells).Count -ne 1) {
        throw 'Ctrl+Shift+T opened a tab while the panel was open.'
    }
    $start = @(Get-Log).Count
    Send-Press $VK_X
    Assert-Drawn $start @($panel.Rect) 'X on the panel'
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    Assert-Drawn $start @($panel.Rect) 'Esc, with the filter x'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Send-Press $VK_DOWN
    Assert-Rows $start 0, 1, 2 'Down twice'
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    $null = Assert-PanelAndButton $start 'Esc'
    $start = @(Get-Log).Count
    Send-CtrlShift $VK_E
    Wait-Panel $start 'Ctrl+Shift+E again'
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Assert-Rows $start 2, 1 'Up, opened again in the same folder'
    $start = @(Get-Log).Count
    Send-CtrlShift $VK_E
    $null = Assert-PanelAndButton $start 'Ctrl+Shift+E on the panel'
    Assert-Keys '17+ 16+ 16- 17- 17+ 16+ 16- 17- 90+ 90-' 'After Ctrl+Shift+E three times, and keys on the panel'
    Write-Host 'OK: Ctrl+Shift+E opens the panel too; while it is open, the keys are for it: Tab draws nothing, Ctrl+Shift+T opens no tab, X writes in the filter and Esc deletes it, and the program gets none of them, neither going down nor going up, but it gets Ctrl and Shift going up, which went down for it before Ctrl+Shift+E; opened again in the folder that it showed, it keeps the selection; and Ctrl+Shift+E closes it.'

    # 10. The panel stays open when the window changes size, in its new place,
    # when it is minimized and restored, and when the right button goes down
    # on the band above the tabs: Esc closes it then, and does not reach the
    # program.
    Open-Panel 'The button of the explorer'
    $rect = [Meiga.Tools.ExplorerCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect)) {
        throw "Could not read the size of the window of $exe."
    }
    $start = @(Get-Log).Count
    $width = $rect.Right - $rect.Left - 90
    $height = $rect.Bottom - $rect.Top - 60
    if (-not $api::SetWindowPos($window, [IntPtr]::Zero, 0, 0, $width, $height, $SWP_RESIZE_ONLY)) {
        throw 'SetWindowPos could not change the size of the window.'
    }
    Wait-For { @(Get-Log | Select-Object -Skip $start | Where-Object kind -EQ 'compose').Count -gt 0 } `
    { 'The window was not composed at its new size.' }
    Wait-Quiet 400
    $bar = Get-Bar 1
    $panel = Get-Panel
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    $null = Assert-PanelAndButton $start 'Esc, after the window changed size'
    Assert-Keys '90+ 90-' 'After the window changed size, and Esc'
    Open-Panel 'The button of the explorer'
    $null = $api::ShowWindowAsync($window, $SW_MINIMIZE)
    Wait-For { $api::IsIconic($window) } { 'The window was not minimized.' }
    $start = @(Get-Log).Count
    $null = $api::ShowWindowAsync($window, $SW_RESTORE)
    Wait-For { -not $api::IsIconic($window) -and @(Get-Log | Select-Object -Skip $start | Where-Object kind -EQ 'paint').Count -gt 0 } `
    { 'The window was not restored.' }
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    $null = Assert-PanelAndButton $start 'Esc, after the window was minimized and restored'
    Assert-Keys '90+ 90-' 'After the window was minimized and restored, and Esc'
    $band = Get-Band
    if ($band -gt 0) {
        Open-Panel 'The button of the explorer'
        $point = [pscustomobject]@{ X = (Get-TabPoint $bar.Tabs[0]).X; Y = [Math]::Floor($band / 2) }
        Send-Mouse @(
            Get-FrameMouse $WM_NCRBUTTONDOWN $HTTOP $point
            Get-FrameMouse $WM_NCRBUTTONUP $HTTOP $point
        )
        Wait-Quiet 400
        $start = @(Get-Log).Count
        Send-Press $VK_ESCAPE
        $null = Assert-PanelAndButton $start 'Esc, after the right button on the band above the tabs'
        Assert-Keys '90+ 90-' 'After the right button on the band above the tabs, and Esc'
    }
    Write-Host 'OK: the panel stays open, in its new place, when the window changes size, when it is minimized and restored, and when the right button goes down on the band above the tabs, where Windows handles the mouse: Esc closes it then, and does not reach the program.'

    # 11. The mouse: the pointer highlights a row, a click selects an entry,
    # and a double click on empty goes into it; a click on the folder of the
    # check in the path goes there, with empty selected; a click on This PC
    # goes there, with the drive of the folder selected; and the middle
    # button on the tab closes the panel, and not the tab.
    Open-Panel 'The button of the explorer'
    Send-Press $VK_HOME
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 (Get-RowPoint 2))
    $null = Assert-Inside $start (Get-Row 2) 'The pointer on a row'
    $start = @(Get-Log).Count
    Send-Click (Get-RowPoint 3)
    # The pointer may still highlight locked, which it leaves.
    Assert-Rows $start 0, 3 'A click on many' @(2)
    $start = @(Get-Log).Count
    $point = Get-RowPoint 1
    Send-Mouse @(
        Get-Mouse $WM_MOUSEMOVE 0 $point
        Get-Mouse $WM_LBUTTONDOWN $MK_LBUTTON $point
        Get-Mouse $WM_LBUTTONUP 0 $point
        Get-Mouse $WM_LBUTTONDOWN $MK_LBUTTON $point
        Get-Mouse $WM_LBUTTONUP 0 $point
    )
    Wait-Panel $start 'A double click on empty'
    if ((Get-Capture) -ne [IntPtr]::Zero) {
        throw 'The window kept the mouse after a double click on a row.'
    }
    $start = @(Get-Log).Count
    Send-Click (Get-CrumbPoint "$folder\empty" 1)
    Wait-Panel $start 'A click on the folder of the check in the path'
    Move-Pointer
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Assert-Rows $start 1, 0 'Up from empty, which the path selected'
    # This PC, on the left of the path, goes there, with the drive of the
    # folder of the check selected: End and Home tell which one, as after
    # Backspace from the root.
    $start = @(Get-Log).Count
    Send-Click $panel.ThisPc
    Wait-Panel $start 'A click on This PC'
    Move-Pointer
    $start = @(Get-Log).Count
    Send-Press $VK_END
    if ($drive -eq $last) { Assert-Nothing $start 'End in This PC, after the click' } else { Assert-Rows $start $drive, $last 'End in This PC, after the click' }
    $start = @(Get-Log).Count
    Send-Press $VK_HOME
    if ($last -eq 0) { Assert-Nothing $start 'Home in This PC, after the click, with one entry' } else { Assert-Rows $start $last, 0 'Home in This PC, after the click' }
    $start = @(Get-Log).Count
    Send-Click (Get-TabPoint $bar.Tabs[0]) 'Middle'
    $frames = @(Assert-Inside $start (Get-Union @($panel.Rect, $bar.Rect)) 'The middle button on the tab')
    if (-not @(Get-Areas $frames | Where-Object { Test-Inside $panel.Rect $_ })) {
        Show-Lines $frames
        throw 'The middle button on the tab did not close the panel.'
    }
    if ($process.HasExited -or @(Get-Shells).Count -ne 1) {
        throw 'The middle button on the tab closed it, while the panel was open.'
    }
    Write-Host 'OK: the pointer highlights a row; a click selects an entry, and a double click goes into a folder; a click on a part of the path goes to its folder, with the folder where it was selected, and one on This PC, on its left, goes there, with the drive where it was selected; a button that goes down outside the panel closes it, and does nothing else: the middle button on the tab does not close the tab.'

    # 12. A copy of the tab, whose shell says that it is in beta: the panel
    # opens there, with one entry, and Backspace goes up with beta selected.
    # A click on the first tab closes the panel, and does not show the tab.
    # When the program of the copy ends, its tab closes, and the panel with
    # it: the first tab is shown, and Esc reaches its program.
    Send-Press $VK_APPS
    Wait-Quiet 400
    Send-Press $VK_DOWN
    Send-Press $VK_RETURN
    Wait-For { @(Get-Shells).Count -eq 2 } { 'Duplicate tab did not open a tab with a program.' }
    $copy = [int](@(Get-Shells | Where-Object { [int]$_.ProcessId -ne $first })[0].ProcessId)
    Wait-Shown $copy @($first) 'After Duplicate tab'
    Wait-For { Test-Path -LiteralPath "$reports.$copy" } { 'The program of the copy did not start.' }
    Wait-Title 'meiga-explorer-copy' 'After Duplicate tab'
    Wait-Quiet 400
    $bar = Get-Bar 2
    Open-Panel 'The button of the explorer, in the copy'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Nothing $start 'Down in the folder of the copy: it is not beta, which has one entry'
    $start = @(Get-Log).Count
    Send-Press $VK_BACK
    Wait-Panel $start 'Backspace in beta'
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Assert-Nothing $start 'Up after Backspace from beta, the first entry'
    $start = @(Get-Log).Count
    Send-Click (Get-TabPoint $bar.Tabs[0])
    $frames = @(Assert-Inside $start (Get-Union @($panel.Rect, $bar.Rect)) 'A click on the first tab')
    if (-not @(Get-Areas $frames | Where-Object { Test-Inside $panel.Rect $_ })) {
        Show-Lines $frames
        throw 'A click on the first tab did not close the panel.'
    }
    if ((Get-Priority $copy) -ne $THREAD_PRIORITY_NORMAL -or (Get-Priority $first) -ne $THREAD_PRIORITY_BELOW_NORMAL) {
        throw 'A click on the first tab showed it, while the panel was open.'
    }
    Open-Panel 'The button of the explorer, in the copy, again'
    $null = $quit.Set()
    Wait-Ended $copy 'The program of the copy'
    Wait-Shown $first @() 'After the program of the copy ended'
    Wait-Title 'meiga-explorer-1' 'After the program of the copy ended'
    Wait-Quiet 400
    Send-Press $VK_ESCAPE
    Assert-Keys '27+ 27- 90+ 90-' 'After the tab of the panel closed, and Esc'
    Write-Host 'OK: in a copy of the tab, whose shell says that it is in another folder, the panel opens there; a click on another tab closes it, and does not show that tab; and when the program of its tab ends, the tab closes, and the panel with it: Esc reaches the program of the other tab.'

    # 13. Enter, in the first tab, whose program tells no prompt, does not go
    # into beta: the note says why, and the next Down takes it away. Then a
    # copy of the tab is an interactive PowerShell with the shell integration
    # of meiga, whose prompt adds its folder to a file, one line for each
    # prompt, and whose history goes to another one: Enter on beta takes it
    # there, with one prompt more, without a Ctrl+C before; Enter on info.log
    # writes its path at its prompt, which Enter runs; Enter on many, after
    # abc at the prompt, cancels the line with Ctrl+C, a prompt more, and
    # takes it there; with xyz selected at the prompt, which Ctrl+C copies
    # instead, the note says after 2 s that the shell did not cancel its
    # line, unless a key or a click in the panel came first; and Ctrl+Enter
    # on many opens a tab in it, right after the one of the shell, which
    # Ctrl+Page Up shows, and before the next one, a copy of the first tab
    # that waits, which Ctrl+Page Down shows. After each, the panel closed:
    # its button opens it again. Ctrl+Shift+W closes the three tabs.
    $bar = Get-Bar 1
    Open-Panel 'The button of the explorer, for Enter without a prompt'
    Send-Press $VK_HOME
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Wait-Panel $start 'Enter in a tab whose program tells no prompt'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Wait-Panel $start 'Down, which takes the note away'
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Rows $start 1, 2 'Down again: the panel stayed in the folder of the check'
    Send-Press $VK_ESCAPE
    Wait-Quiet 400
    # A copy of the first tab, which waits, as the one of step 12 did: the
    # tab of the shell goes between the two, as Duplicate tab puts a tab
    # right after its own, and the one of Ctrl+Enter has to go right after
    # the tab of the shell, before this one, not at the end.
    $null = $quit.Reset()
    Send-Press $VK_APPS
    Wait-Quiet 400
    Send-Press $VK_DOWN
    Send-Press $VK_RETURN
    Wait-For { @(Get-Shells).Count -eq 2 } { 'Duplicate tab did not open the copy that goes after the tab of the shell.' }
    $otherTab = [int](@(Get-Shells | Where-Object { [int]$_.ProcessId -ne $first })[0].ProcessId)
    Wait-Shown $otherTab @($first) 'After Duplicate tab, with the copy that goes after the tab of the shell'
    Wait-Quiet 400
    Send-Ctrl $VK_PRIOR
    Wait-Shown $first @($otherTab) 'Ctrl+Page Up, back to the first tab'
    Wait-Title 'meiga-explorer-1' 'Ctrl+Page Up, back to the first tab'
    Wait-Quiet 400
    $prompts = "$reports.prompts"
    $history = "$reports.history"
    $integration = Join-Path $localappdata 'meiga\meiga.ps1'
    if (-not (Test-Path -LiteralPath $integration)) {
        throw "$exe did not write its shell integration to $integration."
    }
    # A path between the single quotes of PowerShell, as meiga writes it.
    $quoted = { param([string]$Text) "'" + ($Text -replace "['‘’‚‛]", '$0$0') + "'" }
    Set-Content -LiteralPath "$reports.shell.ps1" -Encoding utf8NoBOM -Value @"
Set-PSReadLineOption -HistorySavePath $(& $quoted $history)
Set-PSReadLineOption -PredictionSource None
function global:prompt {
    [IO.File]::AppendAllText($(& $quoted $prompts), `$ExecutionContext.SessionState.Path.CurrentLocation.ProviderPath + "``n")
    'PS> '
}
# For step 14: w runs the bash of WSL of the check, in its folder.
function global:w {
    wsl.exe -d $(& $quoted "$distribution") --cd $(& $quoted $linux) -- bash --noprofile --rcfile $(& $quoted "$linux.bashrc") -i
}
. $(& $quoted $integration)
"@
    $shellEvent = [Threading.EventWaitHandle]::new($true, [Threading.EventResetMode]::ManualReset, "$name-shell")
    # The folder of each prompt of the shell, and of the last one: none
    # before the first one.
    $readPrompts = { if (Test-Path -LiteralPath $prompts) { @(Get-Content -LiteralPath $prompts) } else { @() } }
    $readShown = { @(& $readPrompts) | Select-Object -Last 1 }
    $assertPrompts = {
        param([int]$Count, [string]$What)
        $all = @(& $readPrompts)
        if ($all.Count -ne $Count) {
            throw "$What`: the shell showed $($all.Count) prompts instead of $Count, in $($all -join ', ')."
        }
    }
    $readHistory = { if (Test-Path -LiteralPath $history) { @(Get-Content -LiteralPath $history) -join ' | ' } }
    Send-Press $VK_APPS
    Wait-Quiet 400
    Send-Press $VK_DOWN
    Send-Press $VK_RETURN
    Wait-For { @(Get-Shells).Count -eq 3 } { 'Duplicate tab did not open the tab of the shell.' }
    $shellTab = [int](@(Get-Shells | Where-Object { [int]$_.ProcessId -notin $first, $otherTab })[0].ProcessId)
    Wait-Shown $shellTab @($first, $otherTab) 'After Duplicate tab, with the shell'
    Wait-For { (& $readShown) -eq $folder } { "The PowerShell of the copy showed no prompt in $folder`: $(& $readShown)." }
    Wait-Quiet 400
    $bar = Get-Bar 3
    Open-Panel 'The button of the explorer, in the shell'
    Send-Press $VK_HOME
    Wait-Quiet 400
    Send-Press $VK_RETURN
    Wait-For { (& $readShown) -eq "$folder\beta" } { "Enter on beta took the shell to $(& $readShown)." }
    Wait-Quiet 400
    & $assertPrompts 2 'Enter on beta, with nothing typed at the prompt'
    Open-Panel 'The button of the explorer, in beta'
    Send-Press $VK_HOME
    Wait-Quiet 400
    Send-Press $VK_RETURN
    Wait-Quiet 400
    Send-Press $VK_RETURN
    $expected = @(
        "Set-Location -LiteralPath $(& $quoted "$folder\beta")"
        (& $quoted "$folder\beta\info.log")
    )
    Wait-For { (& $readHistory) -eq ($expected -join ' | ') } { "The history of the shell is '$(& $readHistory)' instead of '$($expected -join ' | ')'." }
    Wait-For { @(& $readPrompts).Count -eq 3 } { "The path of info.log ran without a prompt after it: $(@(& $readPrompts) -join ', ')." }
    Wait-Quiet 400
    foreach ($key in $VK_A, $VK_B, $VK_C) { Send-Press $key }
    Wait-Quiet 400
    Open-Panel 'The button of the explorer, after abc'
    $start = @(Get-Log).Count
    Send-Press $VK_LEFT
    Wait-Panel $start 'Left from beta'
    foreach ($down in 1..3) { Send-Press $VK_DOWN }
    Wait-Quiet 400
    Send-Press $VK_RETURN
    Wait-For { (& $readShown) -eq "$folder\many" } { "Enter on many, after abc, took the shell to $(& $readShown)." }
    $expected += "Set-Location -LiteralPath $(& $quoted "$folder\many")"
    Wait-For { (& $readHistory) -eq ($expected -join ' | ') } { "The history of the shell is '$(& $readHistory)' instead of '$($expected -join ' | ')'." }
    Wait-Quiet 400
    & $assertPrompts 5 'Enter on many, after abc: the prompt of Ctrl+C, and the one of many'
    # xyz at the prompt, selected with Shift+Home: Ctrl+C copies it, and
    # does not cancel the line. Enter on many waits for a new prompt, with
    # the panel open, and after 2 s the note says that the shell did not
    # cancel its line; a key in the panel, while it waits, leaves the cd
    # unwritten, without a note. Esc, at the prompt, takes xyz away.
    foreach ($key in $VK_X, $VK_Y, $VK_Z) { Send-Press $key }
    Send-Shift $VK_HOME
    Wait-Quiet 400
    Open-Panel 'The button of the explorer, with xyz selected at the prompt'
    $start = @(Get-Log).Count
    Send-Press $VK_LEFT
    Wait-Panel $start 'Left from many, with xyz selected at the prompt'
    $sent = [DateTime]::UtcNow
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Wait-Panel $start 'Enter on many, which waits for a prompt that does not come'
    $waited = ([DateTime]::UtcNow - $sent).TotalSeconds
    if ($waited -lt 2) {
        throw "Enter on many, with xyz selected at the prompt, drew the panel after $([Math]::Round($waited, 2)) s, before the 2 s of the wait."
    }
    & $assertPrompts 5 'Ctrl+C with xyz selected copied it, and did not cancel the line'
    Send-Press $VK_ESCAPE
    Wait-Quiet 400
    Send-Press $VK_END
    Send-Shift $VK_HOME
    Wait-Quiet 400
    Open-Panel 'The button of the explorer, with xyz selected again'
    $start = @(Get-Log).Count
    Send-Press $VK_LEFT
    Wait-Panel $start 'Left from many, with xyz selected again'
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Send-Press $VK_DOWN
    Start-Sleep -Milliseconds 2500
    Assert-Rows $start 3, 4 'Enter on many, and Down while it waits: no note after 2 s'
    Send-Press $VK_ESCAPE
    Wait-Quiet 400
    Send-Press $VK_END
    Send-Shift $VK_HOME
    Wait-Quiet 400
    Open-Panel 'The button of the explorer, with xyz selected a third time'
    $start = @(Get-Log).Count
    Send-Press $VK_LEFT
    Wait-Panel $start 'Left from many, with xyz selected a third time'
    # The pointer on empty first: leaving the button of the bar draws it.
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 (Get-RowPoint 1))
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Press $VK_RETURN
    Send-Click (Get-RowPoint 1)
    Start-Sleep -Milliseconds 2500
    Assert-Rows $start 1, 3 'Enter on many, and a click on empty while it waits: no note after 2 s'
    Move-Pointer
    Send-Press $VK_ESCAPE
    Wait-Quiet 400
    Send-Press $VK_ESCAPE
    Wait-Quiet 400
    & $assertPrompts 5 'Ctrl+C with xyz selected copied it three times, and cancelled no line'
    Open-Panel 'The button of the explorer, in many'
    $start = @(Get-Log).Count
    Send-Press $VK_LEFT
    Wait-Panel $start 'Left from many'
    Send-Ctrl $VK_RETURN
    Wait-For { @(Get-Shells).Count -eq 4 } { 'Ctrl+Enter on many opened no tab with a program.' }
    $newTab = [int](@(Get-Shells | Where-Object { [int]$_.ProcessId -notin $first, $shellTab, $otherTab })[0].ProcessId)
    Wait-Shown $newTab @($first, $shellTab, $otherTab) 'After Ctrl+Enter on many'
    Wait-For { (Test-Path -LiteralPath "$reports.$newTab") -and (Get-Content -LiteralPath "$reports.$newTab" -Raw) -eq "shell $folder\many" } {
        "The tab of Ctrl+Enter on many did not start there: $(Get-Content -LiteralPath "$reports.$newTab" -Raw -ErrorAction Ignore)."
    }
    Wait-Quiet 400
    Send-Ctrl $VK_PRIOR
    Wait-Shown $shellTab @($first, $newTab, $otherTab) 'Ctrl+Page Up from the tab of Ctrl+Enter, which is right after the one of the shell'
    Send-Ctrl $VK_NEXT
    Wait-Shown $newTab @($first, $shellTab, $otherTab) 'Ctrl+Page Down, back to the tab of Ctrl+Enter'
    Send-Ctrl $VK_NEXT
    Wait-Shown $otherTab @($first, $shellTab, $newTab) 'Ctrl+Page Down from the tab of Ctrl+Enter, which is right before the copy after the tab of the shell'
    Wait-Quiet 400
    $open = @(Get-Consoles).Count
    Send-CtrlShift $VK_W
    Wait-Ended $otherTab 'The program of the copy after the tab of the shell, which Ctrl+Shift+W closed'
    Wait-For { @(Get-Consoles).Count -eq $open - 1 } { 'The console of the copy after the tab of the shell, which Ctrl+Shift+W closed, did not end.' }
    Wait-Shown $newTab @($first, $shellTab) 'After Ctrl+Shift+W closed the copy, the last tab'
    Send-CtrlShift $VK_W
    Wait-Ended $newTab 'The program of the tab of Ctrl+Enter, which Ctrl+Shift+W closed'
    Wait-For { @(Get-Consoles).Count -eq $open - 2 } { 'The console of the tab of Ctrl+Enter, which Ctrl+Shift+W closed, did not end.' }
    Wait-Shown $shellTab @($first) 'After Ctrl+Shift+W closed the tab of Ctrl+Enter'
    Send-CtrlShift $VK_W
    Wait-Ended $shellTab 'The program of the tab of the shell, which Ctrl+Shift+W closed'
    Wait-Shown $first @() 'After Ctrl+Shift+W closed the tabs of the shell'
    Wait-Title 'meiga-explorer-1' 'After Ctrl+Shift+W closed the tabs of the shell'
    Wait-Quiet 400
    Write-Host 'OK: Enter in a tab whose program tells no prompt does not go into the folder, and the note says why; in a copy with PowerShell and the shell integration, Enter on beta takes the shell there, without a Ctrl+C before, Enter on info.log writes its path at the prompt, Enter on many after abc at the prompt cancels it with Ctrl+C and takes the shell there, as the history of the shell and its prompts tell, with xyz selected, which Ctrl+C copies, the note says after 2 s that the shell did not cancel its line, unless a key or a click came first, and Ctrl+Enter on many opens a tab in it, right after the one of the shell, before the next one; the panel closed after each.'

    # 14. A bash of WSL (ADR 0042), which w runs in a copy of the tab with the
    # interactive PowerShell, in the folder of the check made in /var/tmp of
    # the distribution: the panel opens there, through \\wsl.localhost, and
    # Enter on beta takes the bash there, as its prompts tell. From the root
    # of the distribution, mnt and c, which the filter finds, go to the drive
    # of Windows, where WSL mounts it, which the share does not serve: there,
    # → goes into the folder of Windows, and Shift+Enter takes the bash to
    # it, as /mnt/c/Windows. exit ends the bash, and Ctrl+Shift+W closes the
    # tab. Without WSL, as in CI, or without bash 5.1 in the distribution,
    # the check says so.
    if ($linuxShare) {
        $null = New-Item -ItemType Directory -Force -Path (Join-Path $linuxShare 'beta')
        $null = New-Item -ItemType File -Force -Path (Join-Path $linuxShare 'notes.md')
        $bashrc = @(
            'unset HISTFILE'
            "PROMPT_COMMAND='printf ""%s\n"" ""`$PWD"" >> $linux.prompts'"
            "PS1='\$ '"
            'if [ -r "${MEIGA_BASH-}" ]; then . "$MEIGA_BASH"; fi'
        )
        [IO.File]::WriteAllText("$linuxShare.bashrc", ($bashrc -join "`n") + "`n", [Text.UTF8Encoding]::new($false))
        $readWsl = { if (Test-Path -LiteralPath "$linuxShare.prompts") { @(Get-Content -LiteralPath "$linuxShare.prompts") | Select-Object -Last 1 } }
        # The folder of Windows on its drive, with its name as it is there.
        $systemLetter = [char]::ToUpperInvariant($env:SystemDrive[0])
        $windows = (Get-ChildItem -LiteralPath "$env:SystemDrive\" -Directory |
                Where-Object Name -EQ (Split-Path -Leaf $env:SystemRoot)).Name
        $before = @(& $readPrompts).Count
        Send-Press $VK_APPS
        Wait-Quiet 400
        Send-Press $VK_DOWN
        Send-Press $VK_RETURN
        Wait-For { @(Get-Shells).Count -eq 2 } { 'Duplicate tab did not open the tab of the shell, for WSL.' }
        $wslTab = [int](@(Get-Shells | Where-Object { [int]$_.ProcessId -ne $first })[0].ProcessId)
        Wait-Shown $wslTab @($first) 'After Duplicate tab, with the shell, for WSL'
        Wait-For { @(& $readPrompts).Count -gt $before } { 'The PowerShell of the copy, for WSL, showed no prompt.' }
        Wait-Quiet 400
        $before = @(& $readPrompts).Count
        Send-Press $VK_W
        Send-Press $VK_RETURN
        Wait-For { (& $readWsl) -eq $linux } { "The bash of WSL showed no prompt in $linux`: $(& $readWsl)." }
        Wait-Quiet 400
        $bar = Get-Bar 2
        Open-Panel 'The button of the explorer, in the bash of WSL'
        Send-Press $VK_HOME
        Wait-Quiet 400
        Send-Press $VK_RETURN
        Wait-For { (& $readWsl) -eq "$linux/beta" } { "Enter on beta took the bash of WSL to $(& $readWsl)." }
        Wait-Quiet 400
        Open-Panel 'The button of the explorer, in beta, in WSL'
        foreach ($from in 'beta', 'the folder of the check', '/var/tmp', '/var') {
            $start = @(Get-Log).Count
            Send-Press $VK_BACK
            Wait-Panel $start "Backspace from $from, in WSL"
            Wait-Quiet 400
        }
        foreach ($key in $VK_M, $VK_N, $VK_T) { Send-Press $key }
        Wait-Quiet 400
        $start = @(Get-Log).Count
        Send-Press $VK_RIGHT
        Wait-Panel $start 'Right on mnt, in the root of the distribution'
        Wait-Quiet 400
        Send-Press ([int]$systemLetter)
        Wait-Quiet 400
        $start = @(Get-Log).Count
        Send-Press $VK_RIGHT
        Wait-Panel $start "Right on $("$systemLetter".ToLowerInvariant()), in mnt: the drive $systemLetter`:"
        Wait-Quiet 400
        foreach ($key in $VK_W, $VK_I, $VK_N, $VK_D, $VK_O, $VK_W, $VK_S) { Send-Press $key }
        Wait-Quiet 400
        $start = @(Get-Log).Count
        Send-Press $VK_RIGHT
        Wait-Panel $start "Right on $windows, in $systemLetter`:"
        Wait-Quiet 400
        $mounted = "/mnt/$("$systemLetter".ToLowerInvariant())/$windows"
        Send-Shift $VK_RETURN
        Wait-For { (& $readWsl) -eq $mounted } { "Shift+Enter in $env:SystemDrive\$windows took the bash of WSL to $(& $readWsl), not $mounted." }
        Wait-Quiet 400
        foreach ($key in $VK_E, $VK_X, $VK_I, $VK_T, $VK_RETURN) { Send-Press $key }
        Wait-For { @(& $readPrompts).Count -gt $before } { 'After exit, the bash of WSL did not give the PowerShell its prompt back.' }
        Wait-Quiet 400
        Send-CtrlShift $VK_W
        Wait-Ended $wslTab 'The program of the tab of the bash of WSL, which Ctrl+Shift+W closed'
        Wait-Shown $first @() 'After Ctrl+Shift+W closed the tab of the bash of WSL'
        Wait-Title 'meiga-explorer-1' 'After Ctrl+Shift+W closed the tab of the bash of WSL'
        Wait-Quiet 400
        Write-Host "OK: in a bash of WSL, in $distribution, inside a copy of the tab with PowerShell, the panel opens at its folder through \\wsl.localhost, and Enter on beta takes the bash there; from the root of the distribution, mnt and $("$systemLetter".ToLowerInvariant()) go to the drive $systemLetter`:, where Shift+Enter in $windows takes the bash to $mounted."
    }
    elseif ($distribution) {
        $found = if ($bashVersion -match '^\d+$') { "bash $([Math]::Floor([int]$bashVersion / 100)).$([int]$bashVersion % 100)" } else { 'no bash that answers' }
        Write-Host "OK: $distribution, the first distribution of WSL here, has $found, not bash 5.1 or newer: the panel in a bash of WSL is left out."
    }
    else {
        Write-Host 'OK: WSL has no distribution here: the panel in a bash of WSL is left out.'
    }

    # 15. The buttons of the folders, and the favourites (subphase 11.1). The
    # check writes a config.toml, which meiga takes with the focus back: its
    # default profile tells where it starts, and its [explorer] has a comment.
    # >_ of many opens a tab in it, a copy of the first one, and >_ of the path,
    # one in the folder of the check. The star of many writes it in config.toml,
    # and many goes above the path once the pointer leaves the star, as Windows
    # says at once, since the real one is out of the window: Down draws the
    # rows where they are then. Ctrl+D on empty, which Down selected, adds it
    # after many. Up twice goes to empty, the last favourite, and Ctrl+Enter
    # opens a tab there; and a click on many, one there, which stays. Its item
    # of the menu of the profiles opens another one, with the default profile:
    # Ctrl+Shift+Space highlights the first item, and Up goes round to Open
    # config.toml, and then to empty and many; at the end, since Ctrl+Page Up
    # shows the other tab of many. While the check keeps config.toml open, the
    # star of many changes nothing, and the next key takes the note away; then
    # it takes many away, and the one of empty, empty.
    $config = Join-Path $appdata 'meiga\config.toml'
    # $Text as meiga writes it in config.toml.
    $tomlText = {
        param([string]$Text)
        if ($Text.Contains("'")) { '"' + $Text.Replace('\', '\\').Replace('"', '\"') + '"' } else { "'$Text'" }
    }
    Set-Content -LiteralPath "$reports.default.ps1" -Encoding utf8NoBOM -Value @"
[IO.File]::WriteAllText($(& $quoted "$reports.") + `$PID, "default `$((Get-Location).ProviderPath)")
Start-Sleep -Seconds 600
"@
    $command = "pwsh -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File `"$reports.default.ps1`""
    $mine = @(
        '# The config.toml of the check.'
        'default_profile = "Tell"'
        ''
        '[[profiles]]'
        'name = "Tell"'
        "command = $(& $tomlText $command)"
        ''
        '[explorer]'
        'ignore = [] # none'
        ''
    ) -join "`n"
    $null = New-Item -ItemType Directory -Force -Path (Split-Path $config)
    [IO.File]::WriteAllText($config, $mine, [Text.UTF8Encoding]::new($false))
    # Checks that config.toml has the favourites $Names, folders of the one of
    # the check, in a line of its own, and that the rest is as it was.
    $assertFavorites = {
        param([string[]]$Names, [string]$What)
        $expected = "${mine}favorites = [$(($Names | ForEach-Object { & $tomlText "$folder\$_" }) -join ', ')]`n"
        $found = [IO.File]::ReadAllText($config)
        if ($found -cne $expected) { throw "$What left this config.toml:`n$found`ninstead of this one:`n$expected" }
    }
    # Waits for the tab that $What opened, the only one that is not $Known,
    # shown, whose program tells that it is of $Kind, and that it starts in
    # $In, and returns its process.
    $waitNewTab = {
        param([int[]]$Known, [string]$Kind, [string]$In, [string]$What)
        Wait-For { @(Get-Shells).Count -eq $Known.Count + 1 } { "$What opened no tab with a program." }
        $tab = [int](@(Get-Shells | Where-Object { [int]$_.ProcessId -notin $Known })[0].ProcessId)
        Wait-Shown $tab $Known "After $What"
        Wait-For { (Test-Path -LiteralPath "$reports.$tab") -and (Get-Content -LiteralPath "$reports.$tab" -Raw) -eq "$Kind $In" } {
            "The tab of $What did not start in $In, as $Kind`: $(Get-Content -LiteralPath "$reports.$tab" -Raw -ErrorAction Ignore)."
        }
        Wait-Quiet 400
        $tab
    }
    # Closes $Tab, the one that is shown, with Ctrl+Shift+W: $Next is shown.
    $closeTab = {
        param([int]$Tab, [int]$Next, [int[]]$Hidden, [string]$What)
        $open = @(Get-Consoles).Count
        Send-CtrlShift $VK_W
        Wait-Ended $Tab "The program of the tab of $What, which Ctrl+Shift+W closed"
        Wait-For { @(Get-Consoles).Count -eq $open - 1 } { "The console of the tab of $What, which Ctrl+Shift+W closed, did not end." }
        Wait-Shown $Next $Hidden "After Ctrl+Shift+W closed the tab of $What"
        Wait-Quiet 400
    }
    $api::PostAll($window, $thread, @($WM_KILLFOCUS, 0, 0), $null)
    $api::PostAll($window, $thread, @($WM_SETFOCUS, 0, 0), $null)
    Wait-Quiet 400
    $bar = Get-Bar 1
    $panel = Get-Panel
    Open-Panel 'The button of the explorer, for the buttons of the folders'
    Send-Press $VK_HOME
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 (Get-Middle (Get-Tool (Get-Row 3) 0)))
    $null = Assert-Inside $start (Get-Row 3) 'The pointer on the button >_ of many'
    Send-Click (Get-Middle (Get-Tool (Get-Row 3) 0))
    $tab = & $waitNewTab @($first) 'shell' "$folder\many" 'the button >_ of many'
    & $closeTab $tab $first @() 'the button >_ of many'
    Open-Panel 'The button of the explorer, for the button >_ of the path'
    $start = @(Get-Log).Count
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 (Get-Middle (Get-Tool $panel.Header 0)))
    $null = Assert-Inside $start (Get-Tool $panel.Header 0) 'The pointer on the button >_ of the path'
    Send-Click (Get-Middle (Get-Tool $panel.Header 0))
    $tab = & $waitNewTab @($first) 'shell' $folder 'the button >_ of the path'
    & $closeTab $tab $first @() 'the button >_ of the path'
    Open-Panel 'The button of the explorer, for the stars'
    $start = @(Get-Log).Count
    Send-Click (Get-Middle (Get-Tool (Get-Row 3) 1))
    Wait-Panel $start 'The star of many'
    & $assertFavorites @('many') 'The star of many'
    $panel = Get-Panel 1
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Rows $start 0, 1 'Down, with many above the path'
    $start = @(Get-Log).Count
    Send-Press $VK_D $ctrlKeys
    Wait-Panel $start 'Ctrl+D on empty'
    & $assertFavorites @('many', 'empty') 'Ctrl+D on empty'
    $panel = Get-Panel 2
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Assert-Rows $start 1, 0 'Up, with many and empty above the path'
    $start = @(Get-Log).Count
    Send-Press $VK_UP
    Assert-Drawn $start @((Get-Favorite 1), (Get-Row 0)) 'Up from the first entry, to the last favourite'
    Send-Ctrl $VK_RETURN
    $tab = & $waitNewTab @($first) 'shell' "$folder\empty" 'Ctrl+Enter on the favourite empty'
    & $closeTab $tab $first @() 'Ctrl+Enter on the favourite empty'
    Open-Panel 'The button of the explorer, for the favourites'
    $start = @(Get-Log).Count
    Send-Mouse (Get-Mouse $WM_MOUSEMOVE 0 (Get-Middle (Get-Favorite 0)))
    $null = Assert-Inside $start (Get-Favorite 0) 'The pointer on the favourite many'
    Send-Click (Get-Middle (Get-Favorite 0))
    $manyTab = & $waitNewTab @($first) 'shell' "$folder\many" 'a click on the favourite many'
    Send-Ctrl $VK_PRIOR
    Wait-Shown $first @($manyTab) 'Ctrl+Page Up from the tab of the favourite many'
    Wait-Quiet 400
    Send-CtrlShift $VK_SPACE
    Wait-Quiet 400
    foreach ($up in 1..3) { Send-Press $VK_UP }
    Send-Press $VK_RETURN
    $tab = & $waitNewTab @($first, $manyTab) 'default' "$folder\many" 'many, in the menu of the profiles'
    Send-Ctrl $VK_PRIOR
    Wait-Shown $manyTab @($first, $tab) 'Ctrl+Page Up from the tab of the menu of the profiles, which is the last one'
    Send-Ctrl $VK_NEXT
    Wait-Shown $tab @($first, $manyTab) 'Ctrl+Page Down, back to the tab of the menu of the profiles'
    Wait-Quiet 400
    & $closeTab $tab $manyTab @($first) 'many, in the menu of the profiles'
    & $closeTab $manyTab $first @() 'a click on the favourite many'
    Open-Panel 'The button of the explorer, for the star of a favourite'
    $held = [IO.File]::Open($config, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    try {
        $start = @(Get-Log).Count
        Send-Click (Get-Middle (Get-Tool (Get-Favorite 0) 1))
        Wait-Panel $start 'The star of the favourite many, with config.toml open in another program'
        & $assertFavorites @('many', 'empty') 'The star of the favourite many, with config.toml open in another program,'
    }
    finally {
        $held.Dispose()
    }
    $start = @(Get-Log).Count
    Send-Press $VK_HOME
    Wait-Panel $start 'Home, which takes the note away'
    $start = @(Get-Log).Count
    Send-Click (Get-Middle (Get-Tool (Get-Favorite 0) 1))
    Wait-Panel $start 'The star of the favourite many'
    & $assertFavorites @('empty') 'The star of the favourite many'
    $panel = Get-Panel 1
    $start = @(Get-Log).Count
    Send-Click (Get-Middle (Get-Tool (Get-Favorite 0) 1))
    Wait-Panel $start 'The star of the favourite empty'
    & $assertFavorites @() 'The star of the favourite empty'
    $panel = Get-Panel
    $start = @(Get-Log).Count
    Send-Press $VK_DOWN
    Assert-Rows $start 0, 1 'Down, without favourites'
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    $null = Assert-PanelAndButton $start 'Esc, after the favourites'
    Write-Host 'OK: the button >_ of many opens a tab in it, and the one of the path, in the folder of the check, with the profile of the tab; the star of many, and Ctrl+D on empty, write them in the favorites of config.toml, whose other lines stay as they were, and they go above the path; Up from the first entry goes to the last one, where Ctrl+Enter opens a tab, as a click on many does, and as its item of the menu of the profiles, at the end, with the default profile; while another program keeps config.toml open, the star of many changes nothing, and the note says why; and then the stars take both away.'

    # 16. With the panel open, closing the window ends meiga.
    $bar = Get-Bar 1
    Open-Panel 'The button of the explorer'
    Send-Mouse @($WM_CLOSE, 0, 0)
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after its window closed with the panel open."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0."
    }
    Wait-Ended $first 'The program of the first tab'
    Write-Host 'OK: with the panel open, closing the window ends meiga.exe with exit code 0.'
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
    $go.Dispose()
    $done.Dispose()
    $quit.Dispose()
    if ($shellEvent) { $shellEvent.Dispose() }
    if (Test-Path -LiteralPath $locked) {
        $null = icacls $locked /remove:d '*S-1-1-0'
    }
    Remove-Item -LiteralPath $folder -Recurse -Force -ErrorAction SilentlyContinue
    if ($linuxShare) {
        foreach ($made in $linuxShare, "$linuxShare.bashrc", "$linuxShare.prompts") {
            Remove-Item -LiteralPath $made -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
    Remove-Item -LiteralPath $script -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $appdata -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $localappdata -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item -Path "$reports.*" -ErrorAction SilentlyContinue
    if ($passed) {
        Remove-Item -LiteralPath $log, $reports -ErrorAction SilentlyContinue
    }
    else {
        foreach ($file in $log, $reports) {
            if (Test-Path -LiteralPath $file) { Write-Host "Kept $file" }
        }
    }
}
