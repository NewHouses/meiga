<#
.SYNOPSIS
Checks the tabs of meiga.exe: opening, showing and closing them with their
shortcuts, and what a hidden tab does and does not do.

.DESCRIPTION
Starts meiga.exe with its frame log (--trace-frames) and, in its first tab, a
PowerShell script that writes to its screen one step at a time, when this
check tells it to, and reports what it sees in a file. The check types the
shortcuts of the tabs in the window of meiga.exe, as check-keyboard.ps1
types its keys: Ctrl+Shift+T opens a tab with the default shell, Ctrl+Tab
and Ctrl+Shift+Tab show the next and the previous tab, and Ctrl+Shift+W
closes the tab that is shown. It checks that:

- a new tab runs the default shell, and is shown with one full frame;
- the reader thread of each tab has the normal priority while its tab is
  shown, and below normal while it is hidden, which tells which tab is
  shown;
- while a tab is hidden, the output of its program draws only its tab in
  the bar, once, which tells that its program wrote something (ADR 0025),
  and its program still gets the answers to its questions, also when it
  leaves a synchronized update (DECSET 2026) open: the window ends it at
  its deadline, without drawing;
- the title of a hidden tab does not reach the window, only its tab in the
  bar (check-tabbar.ps1 checks what that draws), until the tab is shown;
  the text that it copies to the clipboard (OSC 52) never does, also in a
  synchronized update that its program keeps open until the tab is shown,
  while the text that the tab copies once shown does, also in a
  synchronized update that the program leaves open, which the window ends
  at its deadline. A program only copies text while the window is in the
  foreground, as in the CI: when it is not, the check only shows that no
  tab copies any;
- a hidden tab keeps its grid while the window changes size, and gets the
  one of the window when it is shown;
- Ctrl+Tab and Ctrl+Shift+Tab go round the tabs;
- Ctrl+Shift+W closes the tab that is shown, and its programs end; the tab
  on its right is shown or, if it was the last one, the one on its left;
- closing the last tab closes the window, and meiga.exe ends with exit code
  0.

The key state of a thread changes as it reads its input, and Windows also
gives the window input of its own (see check-mouse.ps1). So the check types
each shortcut while the thread of the window is suspended: it sets the key
state and posts the keys, and once the thread runs again, it reads the
posted keys before any input.

Before the output of the hidden tab, the check waits until the shell of the
new tab, and the programs that it starts, have used no processor time for
a second, once it has written its prompt, and then until the window draws
nothing for a second: until the cursor of the shown tab stops blinking, if
Windows lets it blink. With the settings of Windows by default, the cursor
changes about every half a second while it blinks, and stops blinking 5 s
after the screen last changed. It also waits for the shell of the third
tab, and its programs, before it closes the tab: a program that starts as
its console closes keeps the console from closing, and the session ends
its programs 10 s later, which meiga waits for when it ends (ADR 0011 and
ADR 0026).

It needs PowerShell 7 (pwsh) in the PATH, for the script in the terminal.
The new tabs run the default profile of meiga, which is PowerShell 7 if
meiga finds it, and load the profile of PowerShell: one that draws
something seconds after the prompt can make the check fail. The check uses
the clipboard: if it had a plain text, the check puts it back at the end;
if it has something else, such as an image, files or a rich text, which it
could not put back, or a text that its program keeps out of the clipboard
history, such as a password, which it clears later, the check stops before
it changes it.

It works with the ConPTY that meiga ships, which tools\package.ps1 puts next
to meiga.exe, and with the one of Windows, when that one is not there. Then
the consoles of the tabs are conhost.exe, which answer the questions of
their programs themselves: the question of the hidden tab never reaches
meiga, so the check only sees that its program gets an answer, and warns
that it does not really check the answers of meiga.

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

if (-not ('Meiga.Tools.TabsCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name TabsCheck -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct MSG { public IntPtr hwnd; public uint message; public UIntPtr wParam; public IntPtr lParam; public uint time; public int x, y; }

[StructLayout(LayoutKind.Sequential)]
public struct RECT { public int Left, Top, Right, Bottom; }

[StructLayout(LayoutKind.Sequential)]
public struct POINT { public int X, Y; }

[StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
struct PROCESSENTRY32W
{
    public uint dwSize, cntUsage, th32ProcessID;
    public IntPtr th32DefaultHeapID;
    public uint th32ModuleID, cntThreads, th32ParentProcessID;
    public int pcPriClassBase;
    public uint dwFlags;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 260)] public string szExeFile;
}

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetClientRect(IntPtr window, out RECT rect);

[DllImport("user32.dll")]
public static extern uint GetDpiForWindow(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetWindowRect(IntPtr window, out RECT rect);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool ClientToScreen(IntPtr window, ref POINT point);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsZoomed(IntPtr window);

[DllImport("user32.dll")]
public static extern int GetSystemMetricsForDpi(int index, uint dpi);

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

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool PostMessageW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);

[DllImport("user32.dll")]
public static extern IntPtr GetKeyboardLayout(uint thread);

[DllImport("user32.dll")]
public static extern IntPtr GetForegroundWindow();

[DllImport("user32.dll")]
public static extern uint MapVirtualKeyExW(uint code, uint type, IntPtr layout);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);

[DllImport("user32.dll")]
public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

[DllImport("user32.dll")]
static extern int CountClipboardFormats();

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool OpenClipboard(IntPtr owner);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool EmptyClipboard();

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool CloseClipboard();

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

[DllImport("kernel32.dll", SetLastError = true)]
static extern IntPtr OpenProcess(uint access, [MarshalAs(UnmanagedType.Bool)] bool inherit, int id);

[DllImport("kernel32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool GetProcessTimes(IntPtr process, out long creation, out long exit, out long kernel, out long user);

[DllImport("kernel32.dll")]
static extern uint WaitForSingleObject(IntPtr handle, uint milliseconds);

[DllImport("kernel32.dll", SetLastError = true)]
static extern IntPtr CreateToolhelp32Snapshot(uint flags, uint process);

[DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool Process32FirstW(IntPtr snapshot, ref PROCESSENTRY32W entry);

[DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool Process32NextW(IntPtr snapshot, ref PROCESSENTRY32W entry);

// Types a key in the window: sets the key state of its thread, which this
// thread shares, to `state`, and posts the messages of the key `code` going
// down and up, with the lParams `down` and `up`. The thread of the window is
// suspended meanwhile: the key state changes as the thread reads its input,
// and Windows gives the window input of its own, such as mouse moves. Once
// the thread runs again, it reads the posted messages before any input.
public static void TypeKey(IntPtr window, uint thread, byte[] state, uint code, long down, long up)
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
            if (!SetKeyboardState(state)) throw new System.ComponentModel.Win32Exception();
            // WM_KEYDOWN and WM_KEYUP
            if (!PostMessageW(window, 0x0100, new UIntPtr(code), new IntPtr(down)) ||
                !PostMessageW(window, 0x0101, new UIntPtr(code), new IntPtr(up)))
                throw new System.ComponentModel.Win32Exception();
        }
        finally { ResumeThread(handle); }
    }
    finally
    {
        Marshal.FreeHGlobal(memory);
        CloseHandle(handle);
    }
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

// The process `process` and the ones under it, the programs that it started
// and the ones that they started, as a text that changes when one of them
// starts or ends, or uses processor time: the number of each one and its
// time, in ticks of 100 ns. A process keeps the number of its parent after
// the parent ends, and Windows can give that number to another process:
// only the ones that started after their parent count. Null if `process`
// has ended.
public static string TreeOf(int process)
{
    // TH32CS_SNAPPROCESS
    IntPtr snapshot = CreateToolhelp32Snapshot(0x2, 0);
    if (snapshot == new IntPtr(-1)) throw new System.ComponentModel.Win32Exception();
    var children = new System.Collections.Generic.Dictionary<uint, System.Collections.Generic.List<uint>>();
    try
    {
        var entry = new PROCESSENTRY32W();
        entry.dwSize = (uint)Marshal.SizeOf(typeof(PROCESSENTRY32W));
        for (bool more = Process32FirstW(snapshot, ref entry); more; more = Process32NextW(snapshot, ref entry))
        {
            System.Collections.Generic.List<uint> list;
            if (!children.TryGetValue(entry.th32ParentProcessID, out list))
            {
                list = new System.Collections.Generic.List<uint>();
                children[entry.th32ParentProcessID] = list;
            }
            list.Add(entry.th32ProcessID);
        }
    }
    finally { CloseHandle(snapshot); }
    long created, used;
    if (!TimesOf((uint)process, out created, out used)) return null;
    var tree = new System.Collections.Generic.SortedDictionary<uint, long>();
    tree[(uint)process] = used;
    var pending = new System.Collections.Generic.Queue<Tuple<uint, long>>();
    pending.Enqueue(Tuple.Create((uint)process, created));
    while (pending.Count > 0)
    {
        var parent = pending.Dequeue();
        System.Collections.Generic.List<uint> list;
        if (!children.TryGetValue(parent.Item1, out list)) continue;
        foreach (uint child in list)
        {
            long childCreated, childUsed;
            if (tree.ContainsKey(child) || !TimesOf(child, out childCreated, out childUsed) || childCreated < parent.Item2) continue;
            tree[child] = childUsed;
            pending.Enqueue(Tuple.Create(child, childCreated));
        }
    }
    var text = new System.Text.StringBuilder();
    foreach (var pair in tree) text.Append(pair.Key).Append(' ').Append(pair.Value).Append(';');
    return text.ToString();
}

// When the process `process` started, and the processor time that it has
// used, in ticks of 100 ns; false if it has ended, or cannot be opened.
static bool TimesOf(uint process, out long created, out long used)
{
    created = used = 0;
    // PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE
    IntPtr handle = OpenProcess(0x1000 | 0x100000, false, (int)process);
    if (handle == IntPtr.Zero) return false;
    try
    {
        // A process that has ended, but that somebody holds open, is not
        // WAIT_TIMEOUT.
        if (WaitForSingleObject(handle, 0) != 0x102) return false;
        long exited, kernel, user;
        if (!GetProcessTimes(handle, out created, out exited, out kernel, out user)) return false;
        used = kernel + user;
        return true;
    }
    finally { CloseHandle(handle); }
}
'@
}
$api = [Meiga.Tools.TabsCheck]

$THREAD_PRIORITY_NORMAL = 0
$THREAD_PRIORITY_BELOW_NORMAL = -1
# The console of each tab: the one of the ConPTY of meiga, or the one of
# Windows if the ConPTY is not next to meiga.exe.
$consoles = 'OpenConsole.exe', 'conhost.exe'
$MAPVK_VK_TO_VSC = 0
# SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS
$SWP_RESIZE_ONLY = 0x0002 -bor 0x0004 -bor 0x0010 -bor 0x4000
# The keys that each modifier sets down: Shift and the left Shift, and Ctrl
# and the left Ctrl.
$modifierKeys = @{
    Shift = 0x10, 0xA0
    Ctrl = 0x11, 0xA2
}

# The script of the first tab. Each time the check sets the event
# <Name>-go, it does its next step and reports it in $Log, and sets
# <Name>-done.
$program = @'
param([Parameter(Mandatory)][string]$Name, [Parameter(Mandatory)][string]$Log)
$ErrorActionPreference = 'Stop'
$go = [Threading.EventWaitHandle]::OpenExisting("$Name-go")
$done = [Threading.EventWaitHandle]::OpenExisting("$Name-done")
$e = [char]27
$out = [Console]::Out
function Get-Size { '{0}x{1}' -f [Console]::WindowWidth, [Console]::WindowHeight }
# The answer to a question, which comes as keys, up to $Last or for
# $Milliseconds at most, and how long it took.
function Read-Answer([char]$Last, [int]$Milliseconds) {
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $answer = ''
    while ($watch.ElapsedMilliseconds -lt $Milliseconds) {
        if ([Console]::KeyAvailable) {
            $char = [Console]::ReadKey($true).KeyChar
            $answer += $char
            if ($char -eq $Last) { break }
        }
        else { Start-Sleep -Milliseconds 5 }
    }
    '{0} {1}' -f ($answer -replace $e, '\e'), $watch.ElapsedMilliseconds
}
$hidden = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes('meiga-tabs-hidden'))
$open = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes('meiga-tabs-open'))
$shown = [Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes('meiga-tabs-shown'))
$steps = @(
    # Hide the cursor, so that it never blinks, give the tab a title, and
    # tell the process and the size.
    { $out.Write("$e[?25l$e]0;meiga-tabs-1$e\$e[2J$e[H"); "ready $PID $(Get-Size)" },
    # Output for a second.
    { foreach ($i in 1..20) { $out.Write("$e[$($i + 1);3Hline $i"); Start-Sleep -Milliseconds 50 }; 'burst' },
    # A question in a synchronized update that is never ended.
    { $out.Write("$e[?2026h$e[c"); "sync $(Read-Answer 'c' 5000)" },
    # A title, and text for the clipboard.
    { $out.Write("$e]0;meiga-tabs-hidden$e\$e]52;c;$hidden$e\"); 'title' },
    # The size, which it also writes on its screen.
    { $size = Get-Size; $out.Write("$e[1;1Hsize $size"); "size $size" },
    # Other text for the clipboard, in a synchronized update that it keeps
    # open until the next step.
    { $out.Write("$e[?2026h$e]52;c;$open$e\"); $script:extend = $true; 'open' },
    # The size again.
    { $size = Get-Size; $out.Write("$e[1;1Hsize $size"); "size $size" },
    # Other text for the clipboard, in a synchronized update that is never
    # ended: the window takes it when it ends the update, at its deadline.
    { $out.Write("$e[?2026h$e]52;c;$shown$e\"); 'copy' }
)
$extend = $false
foreach ($step in $steps) {
    # While it keeps its synchronized update open, it starts it again every
    # 20 ms: each ESC[?2026h puts the deadline of the update 150 ms later.
    $wait = if ($extend) { 20 } else { 60000 }
    $watch = [Diagnostics.Stopwatch]::StartNew()
    while (-not $go.WaitOne($wait)) {
        if (-not $extend -or $watch.ElapsedMilliseconds -ge 60000) { exit 1 }
        $out.Write("$e[?2026h")
    }
    $extend = $false
    [IO.File]::AppendAllText($Log, "$(& $step)`n")
    $null = $done.Set()
}
# Until the tab closes, which ends this script.
$null = $go.WaitOne()
'@

$name = "meiga-check-tabs-$PID"
$temp = [IO.Path]::GetTempPath()
$log = Join-Path $temp "$name.csv"
$reports = Join-Path $temp "$name.txt"
$script = Join-Path $temp "$name.ps1"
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

Set-Content -LiteralPath $script -Value $program -Encoding utf8NoBOM
# meiga reads its configuration from %APPDATA%\meiga\config.toml: an empty
# folder instead gives it its default values, whatever the user has there.
# And it saves its session in %LOCALAPPDATA%\meiga\session.toml (ADR
# 0049), and restores it (ADR 0050): a folder of its own keeps the one of
# the user as it is, and does not restore it.
# The programs in its tabs get those folders too.
$appdata = Join-Path ([IO.Path]::GetTempPath()) "$name-appdata"
$null = New-Item -ItemType Directory -Force -Path $appdata
$localappdata = Join-Path ([IO.Path]::GetTempPath()) "$name-local"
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

function Test-Full($Line) {
    [long]$Line.pixels -eq [long]$Line.width * [long]$Line.height -and [long]$Line.pixels -gt 0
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

# The areas that the frames of $Lines presented: "x y w h;x y w h".
function Get-Areas($Lines) {
    foreach ($line in $Lines) {
        foreach ($area in ($line.areas -split ';' | Where-Object { $_ })) {
            $x, $y, $w, $h = [int[]]($area -split ' ')
            New-Rect $x $y ($x + $w) ($y + $h)
        }
    }
}

# The first of two tabs, as meiga lays out its bar (see
# crates/meiga-core/src/ui/tabbar.rs): after the button of the explorer, with
# a gap on each side of it, and from a gap below the band where the window
# is resized, to the bottom of the bar, and as wide as two tabs fit beside
# the buttons + and of the profiles, the room to drag the window, the buttons
# of the mode and of the settings, and the ones of the window, up to 240
# pixels at a scale of 100 %.
# The band is as high as the frame that Windows gives a window to resize it
# (see crates/meiga-win/src/window.rs), while the window has the title bar of
# meiga, whose client area goes up to the top of the window, and is not
# maximized; and none otherwise.
function Get-FirstTab {
    $client = [Meiga.Tools.TabsCheck+RECT]::new()
    $rect = [Meiga.Tools.TabsCheck+RECT]::new()
    $corner = [Meiga.Tools.TabsCheck+POINT]::new()
    if (-not $api::GetClientRect($window, [ref]$client) -or -not $api::GetWindowRect($window, [ref]$rect) -or
        -not $api::ClientToScreen($window, [ref]$corner)) {
        throw "Could not read the size of the window of $exe."
    }
    $dpi = $api::GetDpiForWindow($window)
    $scale = { param([int]$Pixels) [int][Math]::Max(1, [Math]::Floor(($Pixels * $dpi + 48) / 96)) }
    # SM_CXPADDEDBORDER and SM_CYSIZEFRAME.
    $band = if ($api::IsZoomed($window) -or $corner.Y -ne $rect.Top) { 0 }
    else { $api::GetSystemMetricsForDpi(92, $dpi) + $api::GetSystemMetricsForDpi(33, $dpi) }
    $gap = & $scale 4
    $lead = 2 * $gap + (& $scale 28)
    # The buttons of the mode and of the settings, each with a gap on its
    # right, before the buttons of the window.
    $settings = 2 * ((& $scale 28) + $gap)
    $fixed = $lead + 2 * $gap + (& $scale 28) + (& $scale 24) + (& $scale 45) + $settings + 3 * (& $scale 46)
    $room = [Math]::Max(0, $client.Right - $fixed)
    $width = [int][Math]::Min((& $scale 240), [Math]::Floor($room / 2))
    New-Rect $lead ($band + $gap) ($lead + $width) ($band + (& $scale 32))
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

# The consoles of the tabs.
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

function Get-Title {
    $process.Refresh()
    $process.MainWindowTitle
}

# The text of the clipboard: nothing if it has none, or if another program
# keeps it open.
function Get-Text {
    $api::GetText()
}

# Types a shortcut, such as "Ctrl+Shift+T": sets its modifier keys down, and
# no other key, and posts the messages of the key going down and up (see
# TypeKey).
function Send-Key([string]$Key) {
    $parts = $Key -split '\+'
    $code = [int][ConsoleKey]$parts[-1]
    $state = [byte[]]::new(256)
    foreach ($modifier in ($parts | Select-Object -SkipLast 1)) {
        foreach ($down in $modifierKeys[$modifier]) { $state[$down] = 0x80 }
    }
    $scan = $api::MapVirtualKeyExW($code, $MAPVK_VK_TO_VSC, $keyboard)
    [long]$bits = 1 -bor ($scan -shl 16)
    # Going up: the key was down (bit 30), and goes up (bit 31).
    $api::TypeKey($window, $thread, $state, $code, $bits, ($bits -bor 0xC0000000L))
}

# Opens a tab with Ctrl+Shift+T, and returns the process of its program once
# its tab is shown, with the tabs of $Hidden hidden.
function Open-Tab([int[]]$Hidden) {
    $before = @(Get-Shells | ForEach-Object ProcessId)
    Send-Key 'Ctrl+Shift+T'
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while (-not ($opened = Get-Shells | Where-Object { $_.ProcessId -notin $before } | Select-Object -First 1)) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) after Ctrl+Shift+T."
        }
        if ([DateTime]::UtcNow -gt $deadline) {
            throw "Ctrl+Shift+T did not open a tab with a program within $TimeoutSeconds s."
        }
        Start-Sleep -Milliseconds 20
    }
    Wait-Shown $opened.ProcessId $Hidden 'After Ctrl+Shift+T'
    $opened
}

# Waits until the process $Id, and the ones under it, have used no processor
# time for a second, and no other one has started or ended: a shell that
# starts has loaded its profile and written its prompt, also when its
# prompt runs programs, as git for the folder. A program that starts as the
# console of its tab closes keeps the console from closing, and the session
# ends its programs 10 s later, which meiga waits for when it ends (ADR 0011
# and ADR 0026).
function Wait-Settled([int]$Id, [string]$What) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds + 10)
    $last = $null
    $since = [DateTime]::UtcNow
    while ($true) {
        $tree = $api::TreeOf($Id)
        if ($null -eq $tree) { throw "$What ended." }
        if ($tree -cne $last) {
            $last = $tree
            $since = [DateTime]::UtcNow
        }
        elseif (([DateTime]::UtcNow - $since).TotalMilliseconds -ge 1000) {
            return
        }
        if ([DateTime]::UtcNow -gt $deadline) {
            throw "$What, or the programs that it started, kept running for $($TimeoutSeconds + 10) s."
        }
        Start-Sleep -Milliseconds 100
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

$info = [Diagnostics.ProcessStartInfo]::new($Path)
$info.UseShellExecute = $false
$info.Environment['APPDATA'] = $appdata
$info.Environment['LOCALAPPDATA'] = $localappdata
foreach ($argument in '--trace-frames', $log, 'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive',
    '-ExecutionPolicy', 'Bypass', '-File', $script, '-Name', $name, '-Log', $reports) {
    $info.ArgumentList.Add($argument)
}
$process = $null
$attached = $false
$passed = $false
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
    $keyboard = $api::GetKeyboardLayout($thread)

    # 1. The first tab, alone.
    $ready = Invoke-Step 'start'
    $first, $firstSize = ($ready -split ' ')[1, 2]
    $first = [int]$first
    Wait-For { (Get-Title) -eq 'meiga-tabs-1' } { "The title of the window is '$(Get-Title)' instead of 'meiga-tabs-1'." }
    Wait-Shown $first @() 'With one tab'
    # The console of Windows answers the questions of its programs itself:
    # only the ConPTY that meiga ships gives them to the terminal.
    $windows = @(Get-Consoles | Where-Object Name -EQ 'conhost.exe').Count -gt 0
    if ($windows) {
        Write-Warning 'The consoles of the tabs are the ones of Windows (conhost.exe), which answer the questions of their programs themselves, so the answers of meiga to a hidden tab are not really checked. tools\package.ps1 copies the ConPTY of meiga next to meiga.exe.'
    }

    # SetKeyboardState sets the key state of the thread that calls it: share
    # it with the thread of the window. This thread needs a message queue,
    # which PeekMessageW creates.
    $message = [Meiga.Tools.TabsCheck+MSG]::new()
    $null = $api::PeekMessageW([ref]$message, [IntPtr]::Zero, 0, 0, 0)
    $attached = $api::AttachThreadInput($api::GetCurrentThreadId(), $thread, $true)
    if (-not $attached) {
        throw "AttachThreadInput failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }

    # 2. A second tab, with the default shell.
    Wait-Quiet 400
    $start = @(Get-Log).Count
    $second = Open-Tab @($first)
    Wait-For { @(Get-Frames $start).Count -gt 0 } { 'The window drew nothing after Ctrl+Shift+T.' }
    $frame = (Get-Frames $start)[0]
    if (-not (Test-Full $frame)) {
        Show-Lines (Get-Frames $start)
        throw 'The first frame after Ctrl+Shift+T does not draw the whole window.'
    }
    if ((Get-Title) -eq 'meiga-tabs-1') {
        throw 'The window kept the title of the first tab after Ctrl+Shift+T.'
    }
    Write-Host "OK: Ctrl+Shift+T opens a tab with the default shell ($($second.Name)), and shows it with a full frame; the reader of the hidden tab gets a lower priority."
    $second = [int]$second.ProcessId

    # 3. The new tab has written its prompt, and nothing is drawn for a
    # second: its cursor, if it blinks, has stopped.
    Wait-Settled $second 'The program of the new tab'
    Wait-Quiet 1000 ($TimeoutSeconds + 10)

    # 4. The hidden tab writes for a second: only its first output wakes the
    # window up, which draws its tab in the bar, once, with the mark that
    # tells that its program wrote something.
    $start = @(Get-Log).Count
    $null = Invoke-Step 'write while it is hidden'
    Start-Sleep -Milliseconds 300
    $frames = @(Get-Frames $start)
    $tab = Get-FirstTab
    $outside = @(Get-Areas $frames | Where-Object { -not (Test-Inside $_ $tab) })
    if ($frames.Count -ne 1 -or $outside.Count -gt 0) {
        Show-Lines $frames
        throw "While the output of a hidden tab changed, the window drew $($frames.Count) frames, instead of one only inside its tab, $(Show-Rect $tab)."
    }
    Write-Host 'OK: while a tab is hidden, the output of its program draws only its tab in the bar, once.'

    # 5. A question in a synchronized update that the program never ends.
    $start = @(Get-Log).Count
    $sync = Invoke-Step 'ask in a synchronized update while it is hidden'
    $answer, $milliseconds = ($sync -split ' ')[1, 2]
    # The console of Windows says what it can do itself, and the question
    # never reaches meiga.
    $valid = if ($windows) { $answer -match '^\\e\[\?[0-9;]+c$' } else { $answer -eq '\e[?6c' }
    if (-not $valid -or [int]$milliseconds -gt 1000) {
        throw "A hidden tab that left a synchronized update open did not get the answer to its question in time: '$sync'."
    }
    Start-Sleep -Milliseconds 200
    $frames = @(Get-Frames $start)
    if ($frames.Count -gt 0) {
        Show-Lines $frames
        throw 'The window drew when it ended the synchronized update of a hidden tab.'
    }
    if ($windows) {
        Write-Host "OK: a hidden tab gets the answers to its questions, also when it leaves a synchronized update open, without drawing: the console of Windows answers them itself ($milliseconds ms)."
    }
    else {
        Write-Host "OK: a hidden tab gets the answers to its questions, also when it leaves a synchronized update open, which ends at its deadline ($milliseconds ms), without drawing."
    }

    # 6. A title, and text for the clipboard, while it is hidden.
    $sentinel = "meiga-check-tabs-$PID"
    Wait-For { $api::SetText($sentinel) -and (Get-Text) -ceq $sentinel } `
    { "Could not put '$sentinel' in the clipboard." }
    $title = Get-Title
    $null = Invoke-Step 'write a title and copy text while it is hidden'
    Start-Sleep -Milliseconds 300
    if ((Get-Title) -ne $title) {
        throw "The title of a hidden tab reached the window: '$(Get-Title)'."
    }
    if ((Get-Text) -cne $sentinel) {
        throw "A hidden tab copied text to the clipboard: '$(Get-Text)'."
    }

    # 7. The window changes size: the hidden tab keeps its grid.
    $start = @(Get-Log).Count
    if (-not $api::SetWindowPos($window, [IntPtr]::Zero, 0, 0, 640, 480, $SWP_RESIZE_ONLY)) {
        throw 'SetWindowPos could not change the size of the window.'
    }
    Wait-For { @(Get-Log | Select-Object -Skip $start | Where-Object kind -EQ 'compose').Count -gt 0 } `
    { 'The window was not composed at its new size.' }
    Wait-Quiet 400
    $hiddenSize = ((Invoke-Step 'tell its size while it is hidden') -split ' ')[1]
    if ($hiddenSize -ne $firstSize) {
        throw "A hidden tab got another grid while the window changed size: $hiddenSize instead of $firstSize."
    }

    # 8. Ctrl+Tab: the first tab again. Its program has text for the
    # clipboard in a synchronized update that it keeps open meanwhile, so
    # the window has not seen the text yet.
    $null = Invoke-Step 'open a synchronized update while it is hidden'
    # Longer than the deadline of the update, which the program moves.
    Start-Sleep -Milliseconds 300
    $start = @(Get-Log).Count
    Send-Key 'Ctrl+Tab'
    Wait-Shown $first @($second) 'After Ctrl+Tab'
    Wait-For { (Get-Title) -eq 'meiga-tabs-hidden' } `
    { "The window did not take the title of the tab that it shows: it is '$(Get-Title)' instead of 'meiga-tabs-hidden'." }
    Wait-Quiet 400
    $full = @(Get-Frames $start | Where-Object { Test-Full $_ })
    if ($full.Count -ne 1) {
        Show-Lines (Get-Frames $start)
        throw "Showing another tab made $($full.Count) full frames instead of 1."
    }
    # A program can only copy text while the window is in the foreground,
    # which has to stay so, or not, until the end of this step.
    $foreground = $api::GetForegroundWindow() -eq $window
    $moved = {
        if (($api::GetForegroundWindow() -eq $window) -ne $foreground) {
            ' The window went in or out of the foreground meanwhile: run the check again without using the mouse or the keyboard.'
        }
    }
    $shownSize = ((Invoke-Step 'tell its size once it is shown') -split ' ')[1]
    if ($shownSize -eq $firstSize) {
        throw "Once shown, the tab still has the grid that it had before the window changed size: $shownSize."
    }
    # The program no longer keeps its synchronized update open: if the
    # window had not ended it when it showed the tab, it would end it now,
    # at its deadline, and take the text in it for the clipboard. What the
    # program writes now also wakes the window up for it, which would take
    # the text for the clipboard, if it were still waiting.
    Start-Sleep -Milliseconds 400
    if ((Get-Text) -cne $sentinel) {
        throw "The text that a tab copied to the clipboard while it was hidden reached it once it was shown: '$(Get-Text)'."
    }
    # The text that it copies now does, if the window can take it: then the
    # window could have taken the other one too. The program leaves it in a
    # synchronized update that it never ends, which the window ends at its
    # deadline: nothing else wakes the window up for the text.
    $null = Invoke-Step 'copy text once it is shown'
    if ($foreground) {
        Wait-For { (Get-Text) -ceq 'meiga-tabs-shown' } `
        { "The text that a tab copied to the clipboard once it was shown did not reach it: it has '$(Get-Text)'.$(& $moved)" }
    }
    else {
        Start-Sleep -Milliseconds 300
        if ((Get-Text) -cne $sentinel) {
            throw "A tab copied text to the clipboard while the window was not in the foreground: '$(Get-Text)'.$(& $moved)"
        }
    }
    Write-Host "OK: Ctrl+Tab shows the other tab with one full frame and gives it the grid of the window ($firstSize -> $shownSize), which it did not get while it was hidden."
    if ($foreground) {
        Write-Host 'OK: the title of a hidden tab reaches the window once the tab is shown; the text that it copied to the clipboard never does, also in a synchronized update still open then, and the text that it copies once shown does, also in a synchronized update that the window ends.'
    }
    else {
        Write-Host 'OK: the title of a hidden tab reaches the window once the tab is shown; the window is not in the foreground, so no tab copies text to the clipboard, hidden or shown.'
    }

    # 9. A third tab, and around the tabs. Its shell has started before its
    # tab closes: a program that starts as its console closes keeps the
    # session from ending for 10 s (ADR 0011).
    $third = [int](Open-Tab @($first, $second)).ProcessId
    Wait-Settled $third 'The program of the third tab'
    Send-Key 'Ctrl+Tab'
    Wait-Shown $first @($second, $third) 'Ctrl+Tab from the last tab'
    Send-Key 'Ctrl+Shift+Tab'
    Wait-Shown $third @($first, $second) 'Ctrl+Shift+Tab from the first tab'
    Send-Key 'Ctrl+Shift+Tab'
    Wait-Shown $second @($first, $third) 'Ctrl+Shift+Tab'
    Write-Host 'OK: Ctrl+Tab and Ctrl+Shift+Tab go round the tabs: 3 -> 1 -> 3 -> 2.'

    # 10. Closing the tabs. The window of the console of each tab has the
    # window of meiga as its owner, with the ConPTY of meiga (subphase 8.5),
    # so Windows attaches the input of their threads: when a console ends,
    # Windows attaches them again, and the thread of the window gets the key
    # state that the keyboard has, which drops the one that a shortcut set.
    # Before the next shortcut, the console of the closed tab ends.
    Send-Key 'Ctrl+Shift+W'
    Wait-Ended $second 'The program of the closed tab'
    Wait-For { (Get-Consoles).Count -eq 2 } { "With two tabs left, $exe does not have two consoles." }
    Wait-Shown $third @($first) 'After closing the second tab'
    Send-Key 'Ctrl+Shift+W'
    Wait-Ended $third 'The program of the closed tab'
    Wait-Shown $first @() 'After closing the last tab of the bar'
    Wait-For { (Get-Consoles).Count -eq 1 } { "With one tab left, $exe does not have one console." }
    Write-Host 'OK: Ctrl+Shift+W closes the tab that is shown, and its programs end; then the tab on its right is shown or, after the last one, the one on its left.'

    Send-Key 'Ctrl+Shift+W'
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after its last tab was closed."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0."
    }
    Wait-Ended $first 'The program of the first tab'
    Write-Host 'OK: closing the last tab closes the window, and it ends with exit code 0.'
    $passed = $true
}
finally {
    if ($attached) {
        $null = $api::AttachThreadInput($api::GetCurrentThreadId(), $thread, $false)
    }
    if ($process) {
        if (-not $process.HasExited) {
            $process.Kill()
        }
        $process.Dispose()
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
