<#
.SYNOPSIS
Checks the links of the output of meiga.exe (subphase 8.5): Ctrl and a
click on a link of OSC 8, the question before a file that runs a program,
the links that meiga does not open, the underline and the tooltip of the
link that the pointer is on, the end of a program that leaves a link open,
and the owner of the window of the console of the program.

.DESCRIPTION
Starts meiga.exe with a PowerShell script in its terminal, which writes the
owner of the window of its console (GetConsoleWindow) to a file, and then
writes five links (OSC 8): to a file of text and to a file of commands of a
work folder of the check, to the same file of commands without its
extension, which is not there, to a scheme that meiga does not open
(ms-settings:), and to a web page, in magenta, next to the same text without
the link. Then it reads its input as a terminal sends it, asks for the mouse
in SGR, and writes what it reads to the file. The check posts mouse and key
messages to the window of meiga, as Windows does with the ones of the user,
and reads the pixels that the window has (from its device context: with
PrintWindow, meiga would paint them again). It checks that:

- the window of the console of the program has the window of meiga as its
  owner (ConptyReparentPseudoConsole), so that the dialogs of the programs
  of the console go in front of it;
- Ctrl and a click on the link to the file of text open it, in a new
  window with its name in its title, which the check closes if it is a
  Notepad that started for it; the program, which asked for the mouse, gets
  neither the press nor the release of that click, and gets a click
  without Ctrl, and one with Ctrl out of the link, which tell that it reads
  the mouse;
- Ctrl and a click on the link to the file of commands without its
  extension ask nothing and run nothing, where Windows would look for the
  file of commands: a message box says that meiga could not open it;
- Ctrl and a click on the link to the file of commands ask first, in a
  message box with its path; Cancel does not run it, and OK does: it writes
  a file;
- Ctrl and a click on the link to ms-settings: say in a message box that
  meiga only opens web pages and files;
- the link to the web page has a dotted underline, and the same text
  without it, none: the rows of pixels of both are the same but for the
  underline;
- with the pointer of the system on the link, the link has a straight
  underline, and, once the pointer stays for the hover time of Windows, a
  tooltip shows below it; when the pointer leaves the window, both go;
- the program ends leaving a link open (TAIL), to another file of text,
  with exit code 3, so the tab stays with its end line: Ctrl and a click on
  the end line open nothing for 3 s, and on TAIL, that file.

Then it checks that meiga.exe ends with exit code 0 when its window closes.

The underline and the tooltip of the pointer need the pointer of the system,
which a posted move does not give (Windows tells the window that the pointer
left it right after it): the check puts the window above the others, without
activating it, moves the pointer onto the link, and puts it back at the end.
Windows does not let a program read nor move it with the client of the
Remote Desktop minimized: then the check fails, saying so.

It needs the ConPTY of meiga next to meiga.exe, which tools\package.ps1
copies there: the console of Windows swallows the question of the size of
the text area, which the check reads its cells from, and cannot give the
window of the console an owner.

Do not use the mouse nor the keyboard while it runs: Notepad, or the program
that Windows associates with .txt, opens the file of text, and a console runs
the file of commands. It needs PowerShell 7 (pwsh) in the PATH, for the
script in the terminal.

.PARAMETER Path
The executable to check. Defaults to target\release\meiga.exe.

.PARAMETER TimeoutSeconds
How long to wait for the window, for each step, and for the process to end.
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
# The ConPTY of meiga, next to it: only it gives an owner to the window of
# the console, and tells the size of the text area in pixels.
$bundled = (Test-Path -LiteralPath (Join-Path (Split-Path $Path) 'conpty.dll')) -and
(Test-Path -LiteralPath (Join-Path (Split-Path $Path) 'OpenConsole.exe'))
if (-not $bundled) {
    throw "The check of the links needs the ConPTY of meiga next to $exe, which tools\package.ps1 copies there: the console of Windows swallows the question of the size of the text area, and cannot give the window of the console an owner."
}

if (-not ('Meiga.Tools.LinksCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name LinksCheck -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct RECT { public int Left, Top, Right, Bottom; }

[StructLayout(LayoutKind.Sequential)]
public struct POINT { public int X, Y; }

[StructLayout(LayoutKind.Sequential)]
struct BITMAPINFOHEADER {
    public uint Size; public int Width, Height; public ushort Planes, BitCount;
    public uint Compression, SizeImage; public int XPelsPerMeter, YPelsPerMeter;
    public uint ClrUsed, ClrImportant;
}

public delegate bool EnumProc(IntPtr window, IntPtr parameter);

[DllImport("user32.dll")]
public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);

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
public static extern bool ClientToScreen(IntPtr window, ref POINT point);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsZoomed(IntPtr window);

[DllImport("user32.dll")]
public static extern uint GetDpiForWindow(IntPtr window);

[DllImport("user32.dll")]
public static extern int GetSystemMetricsForDpi(int index, uint dpi);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool PostMessageW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);

[DllImport("user32.dll")]
public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsWindowVisible(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetCursorPos(out POINT point);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetCursorPos(int x, int y);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);

[DllImport("user32.dll")]
public static extern IntPtr WindowFromPoint(POINT point);

[DllImport("user32.dll")]
public static extern IntPtr GetAncestor(IntPtr window, uint flags);

[DllImport("user32.dll")]
public static extern IntPtr MonitorFromPoint(POINT point, uint flags);

[DllImport("user32.dll")]
public static extern int GetDlgCtrlID(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsWindow(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool EnumChildWindows(IntPtr parent, EnumProc callback, IntPtr parameter);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool EnumWindows(EnumProc callback, IntPtr parameter);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern int GetClassNameW(IntPtr window, System.Text.StringBuilder name, int count);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern int GetWindowTextW(IntPtr window, System.Text.StringBuilder text, int count);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern uint GetDlgItemTextW(IntPtr dialog, int id, System.Text.StringBuilder text, int count);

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
// reads the posted messages first. The key state does not matter: meiga
// reads Ctrl for the mouse in the wParam of its messages (MK_CONTROL), and
// Q, the only key, needs no modifier.
public static void PostAll(IntPtr window, uint thread, long[] messages)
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

// The text of a window: the title of a top-level one.
public static string TextOf(IntPtr window)
{
    var text = new System.Text.StringBuilder(1024);
    GetWindowTextW(window, text, text.Capacity);
    return text.ToString();
}

// The visible top-level windows whose title has `text`.
public static IntPtr[] WindowsWith(string text)
{
    var found = new System.Collections.Generic.List<IntPtr>();
    EnumWindows((window, parameter) =>
    {
        if (IsWindowVisible(window) && TextOf(window).Contains(text)) found.Add(window);
        return true;
    }, IntPtr.Zero);
    return found.ToArray();
}

// The visible dialog boxes of the process `process`, as a message box, of
// any of its threads.
public static IntPtr[] DialogsOf(uint process)
{
    var dialogs = new System.Collections.Generic.List<IntPtr>();
    EnumWindows((window, parameter) =>
    {
        uint owner;
        GetWindowThreadProcessId(window, out owner);
        if (owner == process && ClassOf(window) == "#32770" && IsWindowVisible(window)) dialogs.Add(window);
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

// The buttons of the dialog box `dialog`.
public static IntPtr[] ButtonsOf(IntPtr dialog)
{
    var buttons = new System.Collections.Generic.List<IntPtr>();
    EnumChildWindows(dialog, (window, parameter) =>
    {
        if (ClassOf(window) == "Button") buttons.Add(window);
        return true;
    }, IntPtr.Zero);
    return buttons.ToArray();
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
$api = [Meiga.Tools.LinksCheck]

$WM_CLOSE = 0x0010
$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_COMMAND = 0x0111
$WM_LBUTTONDOWN = 0x0201
$WM_LBUTTONUP = 0x0202
$MK_LBUTTON = 0x0001
$MK_CONTROL = 0x0008
$MAPVK_VK_TO_VSC = 0
$IDOK = 1
$IDCANCEL = 2
$HWND_TOPMOST = [IntPtr]::new(-1)
$SWP_NOSIZE = 0x0001
$SWP_NOMOVE = 0x0002
$SWP_NOACTIVATE = 0x0010
# The colour of the links of the web page, and of the same text without the
# link: magenta, which the theme does not have.
$magenta = 0xFF00FF

# The script that runs in the terminal. It writes to the log its process,
# the size of the terminal, with the size in pixels of its text area, the
# owner of the window of its console, and what it reads, and sets the title
# of the window when it is ready: the title goes after what it wrote
# before, so, when the window shows it, meiga has read the rest.
$program = @'
param(
    [Parameter(Mandatory)][string]$Log,
    [Parameter(Mandatory)][string]$Work
)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
Add-Type -Namespace MeigaCheck -Name Console -MemberDefinition @"
[DllImport("kernel32.dll")] public static extern System.IntPtr GetStdHandle(int handle);
[DllImport("kernel32.dll")] public static extern bool SetConsoleMode(System.IntPtr handle, uint mode);
[DllImport("kernel32.dll")] public static extern bool ReadConsoleInputW(System.IntPtr handle, [System.Runtime.InteropServices.Out] byte[] records, uint count, out uint read);
[DllImport("kernel32.dll")] public static extern bool FlushConsoleInputBuffer(System.IntPtr handle);
[DllImport("kernel32.dll")] public static extern System.IntPtr GetConsoleWindow();
[DllImport("user32.dll")] public static extern System.IntPtr GetWindow(System.IntPtr window, uint command);
"@
function Write-Log([string]$Line) { [IO.File]::AppendAllText($Log, "$Line`n") }
function Set-Title([string]$Title) { [Console]::Write("`e]0;$Title`a") }
# A link of OSC 8 to $Uri, with $Text.
function Get-Link([string]$Uri, [string]$Text) { "`e]8;;$Uri`e\$Text`e]8;;`e\" }
$in = [MeigaCheck.Console]::GetStdHandle(-10)
# Up to 64 INPUT_RECORD of 20 bytes: the type of the event in the first two,
# and the event from byte 4.
$records = [byte[]]::new(20 * 64)
function Read-Records {
    $read = 0
    $null = [MeigaCheck.Console]::ReadConsoleInputW($in, $records, 64, [ref]$read)
    for ($at = 0; $at -lt 20 * $read; $at += 20) { $at }
}
Write-Log "pid $PID"
# The size in pixels of the text area of the terminal, which tells the size
# of its cells: the script asks for it (CSI 14 t), and then for the
# attributes of the terminal (DA1), whose answer always comes. The answers
# come as keys, which the script reads until the one of DA1.
[Console]::Write("`e[14t`e[c")
$answer = [Text.StringBuilder]::new()
$deadline = [DateTime]::UtcNow.AddSeconds(10)
while ($answer.ToString() -notmatch '\x1b\[\?[0-9;]*c' -and [DateTime]::UtcNow -lt $deadline) {
    if ([Console]::KeyAvailable) { $null = $answer.Append([Console]::ReadKey($true).KeyChar) }
    else { [Threading.Thread]::Sleep(5) }
}
$null = [MeigaCheck.Console]::FlushConsoleInputBuffer($in)
$pixels = if ($answer.ToString() -match '\x1b\[4;(\d+);(\d+)t') { " $($Matches[1]) $($Matches[2])" } else { '' }
Write-Log "size $([Console]::WindowWidth) $([Console]::WindowHeight)$pixels"
# The owner of the window of its console, which ConPTY gives on its own, so
# maybe after the program started; or 0 after 10 s. GW_OWNER.
$console = [MeigaCheck.Console]::GetConsoleWindow()
$deadline = [DateTime]::UtcNow.AddSeconds(10)
$owner = [MeigaCheck.Console]::GetWindow($console, 4)
while ($owner -eq [IntPtr]::Zero -and [DateTime]::UtcNow -lt $deadline) {
    [Threading.Thread]::Sleep(20)
    $owner = [MeigaCheck.Console]::GetWindow($console, 4)
}
Write-Log ('owner {0:x}' -f $owner.ToInt64())
# The links: to a file of text, to a file of commands, and to the same
# without its extension, which is not there, to a scheme that meiga does not
# open, and to a web page, in magenta, next to the same text without the
# link.
$note = [Uri]::new((Join-Path $Work 'note.txt')).AbsoluteUri
$run = [Uri]::new((Join-Path $Work 'run.cmd')).AbsoluteUri
$bare = [Uri]::new((Join-Path $Work 'run')).AbsoluteUri
$tail = [Uri]::new((Join-Path $Work 'tail.txt')).AbsoluteUri
[Console]::Write((Get-Link $note 'NOTE') + " plain`r`n")
[Console]::Write((Get-Link $run 'RUN') + ' ' + (Get-Link $bare 'BARE') + "`r`n")
[Console]::Write((Get-Link 'ms-settings:display' 'SETTINGS') + "`r`n")
[Console]::Write("`e[38;2;255;0;255m" + (Get-Link 'https://example.com/meiga' 'WEB') + " WEB`e[0m`r`n")
# The input as a terminal sends it, the mouse too:
# ENABLE_VIRTUAL_TERMINAL_INPUT and ENABLE_EXTENDED_FLAGS. Then, the mouse
# in SGR.
$null = [MeigaCheck.Console]::SetConsoleMode($in, 0x280)
[Console]::Write("`e[?1000;1006h")
Set-Title 'meiga-links-ready'
while ($true) {
    # The characters of the keys that go down.
    $units = @(foreach ($at in Read-Records) {
            if ([BitConverter]::ToUInt16($records, $at) -eq 1 -and [BitConverter]::ToInt32($records, $at + 4) -ne 0) {
                $unit = [BitConverter]::ToUInt16($records, $at + 14)
                if ($unit -ne 0) { $unit }
            }
        })
    if ($units.Count -eq 0) { continue }
    Write-Log ('in ' + (($units | ForEach-Object { '{0:X2}' -f $_ }) -join ' '))
    # Q: the end, without the mouse, with a link that it leaves open, and an
    # exit code that keeps the tab with its end line.
    if ((-join [char[]]$units) -eq 'q') {
        [Console]::Write("`e[?1000;1006l`e]8;;$tail`e\TAIL")
        Write-Log 'quit'
        exit 3
    }
}
'@

$name = "meiga-check-links-$PID"
$work = Join-Path ([IO.Path]::GetTempPath()) $name
$null = New-Item -ItemType Directory -Force -Path $work
$log = Join-Path $work 'log.txt'
$script = Join-Path $work 'links.ps1'
$note = Join-Path $work 'note.txt'
$tail = Join-Path $work 'tail.txt'
$run = Join-Path $work 'run.cmd'
$bare = Join-Path $work 'run'
$ran = Join-Path $work 'ran.txt'
Set-Content -LiteralPath $script -Value $program -Encoding utf8NoBOM
Set-Content -LiteralPath $note -Value 'A note of the check of the links of meiga.' -Encoding utf8NoBOM
Set-Content -LiteralPath $tail -Value 'The link that the program of the check of the links of meiga left open.' -Encoding utf8NoBOM
# The file of commands writes a file next to it, and ends.
Set-Content -LiteralPath $run -Value "@echo ran>`"%~dp0ran.txt`"" -Encoding ascii
# meiga reads its configuration from %APPDATA%\meiga\config.toml: an empty
# folder instead gives it its default values, whatever the user has there.
# And it saves its session in %LOCALAPPDATA%\meiga\session.toml (ADR
# 0049), and restores it (ADR 0050): a folder of its own keeps the one of
# the user as it is, and does not restore it.
$appdata = Join-Path $work 'appdata'
$null = New-Item -ItemType Directory -Force -Path $appdata
$localappdata = Join-Path $work 'local'
$null = New-Item -ItemType Directory -Force -Path $localappdata

# The lines that the script wrote. It appends them while the check reads.
function Get-Lines {
    if (-not (Test-Path -LiteralPath $log)) { return @() }
    $stream = [IO.File]::Open($log, 'Open', 'Read', 'ReadWrite')
    try { $text = [IO.StreamReader]::new($stream).ReadToEnd() }
    finally { $stream.Dispose() }
    # Only the whole lines.
    @($text.Substring(0, $text.LastIndexOf("`n") + 1) -split "`n" | Where-Object { $_ })
}

# Waits until $Done gives true. If it does not in time, fails with the
# message that $Failure gives then.
function Wait-For([scriptblock]$Done, [scriptblock]$Failure, [int]$Seconds = $TimeoutSeconds) {
    $deadline = [DateTime]::UtcNow.AddSeconds($Seconds)
    while (-not (& $Done)) {
        if ($process -and $process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) during the check."
        }
        if ([DateTime]::UtcNow -gt $deadline) { throw (& $Failure) }
        Start-Sleep -Milliseconds 20
    }
}

# What the script read from line $From, as text: the input of the mouse, in
# SGR, and of the keys.
function Get-Input([int]$From) {
    -join @(foreach ($line in @(Get-Lines | Select-Object -Skip $From | Where-Object { $_ -like 'in *' })) {
            foreach ($unit in @($line -split ' ' | Select-Object -Skip 1)) { [char][Convert]::ToInt32($unit, 16) }
        })
}

# Text with its control characters in sight.
function Show-Text([string]$Text) {
    $Text -replace "`e", '\e' -replace "`r", '\r' -replace "`n", '\n'
}

# `$Pixels` at a scale of 100 %, at the scale of the window, as meiga does:
# rounded, and at least one.
function Get-Scaled([int]$Pixels) {
    [int][Math]::Max(1, [Math]::Floor(($Pixels * $dpi + 48) / 96))
}

# The band above the row of tabs, where the pointer resizes the window, as
# meiga computes it (see crates/meiga-win/src/window.rs): as high as the
# frame that Windows gives a window to resize it, while the window has the
# title bar of meiga and is not maximized, and none otherwise.
function Get-Band {
    if ($api::IsZoomed($window)) { return 0 }
    $rect = [Meiga.Tools.LinksCheck+RECT]::new()
    $corner = [Meiga.Tools.LinksCheck+POINT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect) -or -not $api::ClientToScreen($window, [ref]$corner)) {
        throw "Could not read where the window of $exe is."
    }
    if ($corner.Y -ne $rect.Top) { return 0 }
    # SM_CXPADDEDBORDER and SM_CYSIZEFRAME.
    $api::GetSystemMetricsForDpi(92, $dpi) + $api::GetSystemMetricsForDpi(33, $dpi)
}

# The size of the grid, which the script wrote, and of its cells, below the
# tab bar: the band where the window is resized, and a row 32 pixels high at
# a scale of 100 %. The grid starts after the margins of meiga, 8 pixels at a
# scale of 100 %, on its left and above it (ADR 0054). The script asked the
# terminal for the size in pixels of its text area, which meiga gives: the
# grid times the cells.
function Measure-Cells {
    $size = @(Get-Lines | Where-Object { $_ -like 'size *' })[0] -split ' '
    if ($size.Count -lt 5) {
        throw 'The terminal did not tell the size of its text area in pixels: the console of the tab is the one of Windows, which swallows the question. tools\package.ps1 copies the ConPTY of meiga next to meiga.exe.'
    }
    $script:dpi = $api::GetDpiForWindow($window)
    $script:bar = (Get-Band) + (Get-Scaled 32)
    $script:margin = Get-Scaled 8
    $columns = [int]$size[1]
    $rows = [int]$size[2]
    $script:cell = [pscustomobject]@{
        Width = [int]([int]$size[4] / $columns)
        Height = [int]([int]$size[3] / $rows)
    }
}

# The left edge of a column of the grid, and the top edge of a row, in the
# pixels of the client area; and the middle of a cell.
function Get-Left([int]$Column) { $margin + $Column * $cell.Width }
function Get-Top([int]$Row) { $bar + $margin + $Row * $cell.Height }
function Get-X([int]$Column) { (Get-Left $Column) + [Math]::Floor($cell.Width / 2) }
function Get-Y([int]$Row) { (Get-Top $Row) + [Math]::Floor($cell.Height / 2) }

# Posts messages to the window at once: see PostAll.
function Send-Messages([long[]]$Messages) {
    $api::PostAll($window, $thread, $Messages)
}

# A mouse message at a pixel: the message, its wParam and its lParam.
function Get-Mouse([int]$Message, [int]$Keys, [int]$X, [int]$Y) {
    $Message, $Keys, (($X -band 0xFFFF) -bor (($Y -band 0xFFFF) -shl 16))
}

# Clicks the middle of a cell with the left button, with Ctrl if $Ctrl:
# meiga reads Ctrl in the wParam of the messages of the mouse.
function Send-Click([int]$Column, [int]$Row, [switch]$Ctrl) {
    $keys = if ($Ctrl) { $MK_CONTROL } else { 0 }
    $x = Get-X $Column
    $y = Get-Y $Row
    Send-Messages @(
        Get-Mouse $WM_LBUTTONDOWN ($keys -bor $MK_LBUTTON) $x $y
        Get-Mouse $WM_LBUTTONUP $keys $x $y
    )
}

# Types a key, such as "Q", without modifier keys: the messages of the key
# going down and up.
function Send-Key([string]$Key) {
    $code = [int][ConsoleKey]$Key
    $scan = $api::MapVirtualKeyExW($code, $MAPVK_VK_TO_VSC, $api::GetKeyboardLayout($thread))
    [long]$bits = 1 -bor ($scan -shl 16)
    Send-Messages @($WM_KEYDOWN, $code, $bits, $WM_KEYUP, $code, ($bits -bor 0xC0000000L))
}

# The message box of meiga, if one shows: a dialog of its process, of the
# thread of its window, as its questions, or of the one that opens a link,
# which says why it could not.
function Get-Dialog {
    $dialogs = @($api::DialogsOf([uint32]$process.Id))
    if ($dialogs.Count -gt 0) { $dialogs[0] } else { [IntPtr]::Zero }
}

# Waits for a message box of meiga whose text has all of $Parts, presses
# its button $Button, IDOK or IDCANCEL, or its only button if it has one,
# as its keyboard or its mouse does, and waits until it closes.
function Close-Dialog([string[]]$Parts, [int]$Button, [string]$What) {
    Wait-For { (Get-Dialog) -ne [IntPtr]::Zero } { "$What`: $exe did not show a message box." }
    $dialog = Get-Dialog
    $text = $api::MessageOf($dialog)
    foreach ($part in $Parts) {
        if (-not $text.Contains($part)) {
            throw "$What`: the message box of $exe does not say '$part'. It says:`n$text"
        }
    }
    $buttons = @($api::ButtonsOf($dialog))
    $pressed = if ($buttons.Count -eq 1) { $buttons[0] } else {
        @($buttons | Where-Object { $api::GetDlgCtrlID($_) -eq $Button })[0]
    }
    $id = $api::GetDlgCtrlID($pressed)
    if (-not $api::PostMessageW($dialog, $WM_COMMAND, [UIntPtr]::new([uint64]$id), $pressed)) {
        throw "PostMessageW failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    Wait-For { -not $api::IsWindow($dialog) } { "$What`: the message box did not close." }
}

# Waits a moment, and fails if a message box of meiga shows then.
function Assert-NoDialog([string]$What) {
    Start-Sleep -Milliseconds 700
    $dialog = Get-Dialog
    if ($dialog -ne [IntPtr]::Zero) {
        throw "$What`: $exe showed a message box that says:`n$($api::MessageOf($dialog))"
    }
}

# Waits for a new window with $Name in its title, after $Known, the ones
# that there were, which $Opened opened: the check closes it if it is a
# Notepad that started for it, and not a window of the user. A Notepad that
# opens files in tabs may show it in a window of the user, whose title
# changes.
function Close-Note([string]$Name, [IntPtr[]]$Known, [datetime]$Opened, [string]$What) {
    $new = { @($api::WindowsWith($Name) | Where-Object { $_ -notin $Known }) }
    Wait-For { @(& $new).Count -gt 0 } { "$What`: $Name did not open in a window." }
    foreach ($editor in & $new) {
        $owner = [uint32]0
        $null = $api::GetWindowThreadProcessId($editor, [ref]$owner)
        $program = Get-Process -Id $owner -ErrorAction Ignore
        if ($program -and $program.ProcessName -eq 'notepad' -and $program.StartTime -ge $Opened.AddSeconds(-1)) {
            $null = $api::PostMessageW($editor, $WM_CLOSE, [UIntPtr]::Zero, [IntPtr]::Zero)
            Wait-For { -not $api::IsWindowVisible($editor) } { "$What`: the Notepad of $Name did not close." }
        }
        else {
            $which = if ($program) { $program.ProcessName } else { "process $owner" }
            Write-Host "$Name opened in a window of $which, which the check leaves open: close it."
        }
    }
}

# Fails if a window with $Name in its title, besides $Known, shows within 3
# s: long enough for Notepad, which opens in the background.
function Assert-NoNote([string]$Name, [IntPtr[]]$Known, [string]$What) {
    $deadline = [DateTime]::UtcNow.AddSeconds(3)
    while ([DateTime]::UtcNow -lt $deadline) {
        if (@($api::WindowsWith($Name) | Where-Object { $_ -notin $Known }).Count -gt 0) {
            throw "$What opened $Name."
        }
        Start-Sleep -Milliseconds 100
    }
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
        if ($shot) {
            $found = & $Problem
            if (-not $found) { return }
        }
        if ([DateTime]::UtcNow -gt $deadline) { throw $found }
        Start-Sleep -Milliseconds 50
    }
}

# How the link to the web page is underlined in the last capture: for each
# row of pixels of row 3 of the grid, the part of its three cells in magenta,
# minus the same part of the three cells of the same text without the link,
# two columns on its right, which are the same but for the underline. A
# dotted underline gives about half a row; a straight one, a whole row.
function Get-Underline {
    $width = 3 * $cell.Width
    $best = 0.0
    for ($y = (Get-Top 3); $y -lt (Get-Top 4); $y++) {
        $linked = 0
        $plain = 0
        for ($x = 0; $x -lt $width; $x++) {
            if ((Get-Pixel ((Get-Left 0) + $x) $y) -eq $magenta) { $linked++ }
            if ((Get-Pixel ((Get-Left 4) + $x) $y) -eq $magenta) { $plain++ }
        }
        $best = [Math]::Max($best, ($linked - $plain) / $width)
    }
    $best
}

# What is wrong with a dotted underline of the link to the web page in the
# last capture, or nothing.
function Get-DottedProblem {
    $part = Get-Underline
    if ($part -lt 0.3 -or $part -gt 0.75) {
        return "The link to the web page is not underlined with dots: a row of its pixels has {0:P0} more in magenta than the text without the link." -f $part
    }
}

# What is wrong with a straight underline of the link to the web page in the
# last capture, or nothing.
function Get-StraightProblem {
    $part = Get-Underline
    if ($part -lt 0.95) {
        return "The link that the pointer is on is not underlined straight: a row of its pixels has {0:P0} more in magenta than the text without the link." -f $part
    }
}

# The point of the screen of the point ($X, $Y) of the client area.
function Get-OnScreen([int]$X, [int]$Y) {
    $point = [Meiga.Tools.LinksCheck+POINT]::new()
    $point.X = $X
    $point.Y = $Y
    if (-not $api::ClientToScreen($window, [ref]$point)) {
        throw "Could not read where the window of $exe is."
    }
    $point
}

# Puts the window above the other ones, without activating it: Windows opens
# the window of a program that a program in the background starts behind the
# window in the foreground, which would get the pointer. A window kept above
# the others (HWND_TOPMOST) needs no activation.
function Set-OnTop {
    if (-not $api::SetWindowPos($window, $HWND_TOPMOST, 0, 0, 0, 0, $SWP_NOSIZE -bor $SWP_NOMOVE -bor $SWP_NOACTIVATE)) {
        throw "Could not put the window of $exe above the other ones: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# Moves the pointer of the system to the point ($X, $Y) of the client area,
# which has to be on the window, and not under another one.
function Set-Pointer([int]$X, [int]$Y) {
    $point = Get-OnScreen $X $Y
    # GA_ROOT: the window of the point, not a child of it.
    if ($api::GetAncestor($api::WindowFromPoint($point), 2) -ne $window) {
        throw "Another window covers the point ($X, $Y) of the window of $exe."
    }
    if (-not $api::SetCursorPos($point.X, $point.Y)) {
        throw "Could not move the pointer: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# Moves the pointer of the system out of the window, to the first place next
# to it that is on a monitor: above it, on its left, on its right or below
# it. Without a pointer, there is nothing to move.
function Move-Out {
    if ($null -eq $pointer) { return }
    $rect = [Meiga.Tools.LinksCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect)) {
        throw "Could not read where the window of $exe is."
    }
    $middleX = [int][Math]::Floor(($rect.Left + $rect.Right) / 2)
    $middleY = [int][Math]::Floor(($rect.Top + $rect.Bottom) / 2)
    foreach ($place in @($middleX, ($rect.Top - 20)), @(($rect.Left - 20), $middleY),
        @(($rect.Right + 20), $middleY), @($middleX, ($rect.Bottom + 20))) {
        $point = [Meiga.Tools.LinksCheck+POINT]::new()
        $point.X, $point.Y = $place
        # MONITOR_DEFAULTTONULL: zero out of the monitors.
        if ($api::MonitorFromPoint($point, 0) -eq [IntPtr]::Zero) { continue }
        if ($api::GetAncestor($api::WindowFromPoint($point), 2) -eq $window) { continue }
        if ($api::SetCursorPos($point.X, $point.Y)) { return }
    }
    throw "There is no place on a monitor next to the window of $exe for the pointer."
}

# As per monitor (v2), as meiga, this thread sees the pixels of the window as
# they are on the screen.
$previousDpi = $api::SetThreadDpiAwarenessContext([IntPtr]::new(-4))
$process = $null
$window = [IntPtr]::Zero
$thread = [uint32]0
$dpi = 96
$bar = 0
$margin = 0
$cell = $null
$shot = $null
$shotWidth = 0
# Where the pointer of the system was, which the check puts back at the end;
# null if Windows does not let a program read it.
$pointer = [Meiga.Tools.LinksCheck+POINT]::new()
if (-not $api::GetCursorPos([ref]$pointer)) { $pointer = $null }
try {
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.Environment['APPDATA'] = $appdata
    $info.Environment['LOCALAPPDATA'] = $localappdata
    foreach ($argument in 'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass',
        '-File', $script, '-Log', $log, '-Work', $work) {
        $info.ArgumentList.Add($argument)
    }
    $process = [Diagnostics.Process]::Start($info)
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
    Move-Out
    # The script waits up to 10 s for the answers of the terminal, and up to
    # 10 s more for the owner of its console: without it, step 1 says so.
    Wait-For { $process.Refresh(); $process.MainWindowTitle -eq 'meiga-links-ready' } `
    { "The title of the window of $exe did not become 'meiga-links-ready': it is '$($process.MainWindowTitle)'." } ($TimeoutSeconds + 20)
    Measure-Cells
    Write-Host "The grid has cells of $($cell.Width) x $($cell.Height) pixels, at $dpi dots per inch."

    # 1. The owner of the window of the console of the program.
    $owner = [Convert]::ToInt64((@(Get-Lines | Where-Object { $_ -like 'owner *' })[0] -split ' ')[1], 16)
    if ($owner -ne $window.ToInt64()) {
        throw ('The window of the console of the program has the owner 0x{0:x}, and not the window of {1}, 0x{2:x}.' -f $owner, $exe, $window.ToInt64())
    }
    Write-Host "OK: the window of the console of the program, the one of GetConsoleWindow, has the window of $exe as its owner, with the ConPTY of meiga."

    # 2. A link to a file of text: Ctrl and a click open it, and the program,
    # which asked for the mouse, gets nothing of that click; without Ctrl,
    # or out of the link, it gets the clicks.
    $from = @(Get-Lines).Count
    $known = @($api::WindowsWith('note.txt'))
    $opened = Get-Date
    Send-Click 1 0 -Ctrl
    Close-Note 'note.txt' $known $opened 'Ctrl and a click on the link to note.txt'
    Assert-NoDialog 'Ctrl and a click on the link to note.txt'
    # The columns and the rows of SGR start at 1; Ctrl adds 16 to the button.
    Send-Click 6 0
    Send-Click 6 0 -Ctrl
    $expected = "`e[<0;7;1M`e[<0;7;1m`e[<16;7;1M`e[<16;7;1m"
    Wait-For { (Get-Input $from) -ceq $expected } `
    { "The program read '$(Show-Text (Get-Input $from))' instead of '$(Show-Text $expected)': only the clicks out of the link, without Ctrl and with it." }
    Write-Host 'OK: Ctrl and a click on a link to a file of text open it, note.txt, in a new window; the program, which asked for the mouse, gets neither the press nor the release of that click, and gets the clicks without Ctrl, and with Ctrl out of the link.'

    # 3. A link to the file of commands without its extension, which is not
    # there: Windows would look for run.cmd, and run it, but meiga opens only
    # what the link names, so a message box says that it could not, without
    # a question; and nothing runs.
    Send-Click 5 1 -Ctrl
    Close-Dialog "meiga could not open $bare`:" $IDOK 'Ctrl and a click on the link to run, without its extension'
    Start-Sleep -Seconds 2
    if (Test-Path -LiteralPath $ran) {
        throw 'run.cmd ran after Ctrl and a click on the link to run, without its extension.'
    }
    Write-Host 'OK: Ctrl and a click on a link to a file that is not there, run, next to run.cmd, run nothing and ask nothing: a message box says that meiga could not open it.'

    # 4. A link to a file of commands: Ctrl and a click ask first; Cancel
    # does not run it, and OK does.
    $question = 'This link opens a file that can run a program', "`n`n$run`n`n", 'Open it?'
    Send-Click 1 1 -Ctrl
    Close-Dialog $question $IDCANCEL 'Ctrl and a click on the link to run.cmd'
    Start-Sleep -Seconds 2
    if (Test-Path -LiteralPath $ran) {
        throw 'run.cmd ran after Cancel.'
    }
    Send-Click 1 1 -Ctrl
    Close-Dialog $question $IDOK 'Ctrl and a click again on the link to run.cmd'
    Wait-For { Test-Path -LiteralPath $ran } { 'run.cmd did not run after OK.' }
    Write-Host 'OK: Ctrl and a click on a link to a file of commands ask first, with its path: Cancel does not run it, and OK does.'

    # 5. A link to another scheme: a message box says that meiga does not
    # open it.
    Send-Click 2 2 -Ctrl
    Close-Dialog 'meiga only opens links to web pages (http and https) and to files (file).', "`n`nms-settings:display" $IDOK `
        'Ctrl and a click on the link to ms-settings:'
    Write-Host 'OK: Ctrl and a click on a link to ms-settings: say in a message box that meiga only opens links to web pages and to files, with the link.'

    # 6. The link to the web page has a dotted underline, and the same text
    # without the link, none.
    Wait-Capture { Get-DottedProblem }
    Write-Host 'OK: a link has a dotted underline, and the same text without the link, none.'

    # 7. With the pointer of the system on it, the link has a straight
    # underline, and then its tooltip, below it; out of the window, neither.
    if ($null -ne $pointer) {
        # A pixel inside the tooltip, on the left of its text: below the
        # cell of the pointer, after the gap, its border and a few pixels.
        $tipX = (Get-Left 1) + (Get-Scaled 4)
        $tipY = (Get-Top 4) + (Get-Scaled 4) + (Get-Scaled 8)
        $ground = Get-Pixel $tipX $tipY
        Set-OnTop
        Set-Pointer (Get-X 1) (Get-Y 3)
        Wait-Capture { Get-StraightProblem }
        Wait-Capture {
            $pixel = Get-Pixel $tipX $tipY
            if ($pixel -eq $ground) { "No tooltip below the link that the pointer is on: ($tipX, $tipY) is $('#{0:x6}' -f $pixel), as without it." }
        }
        Move-Out
        Wait-Capture {
            $problem = Get-DottedProblem
            if ($problem) { return $problem }
            $pixel = Get-Pixel $tipX $tipY
            if ($pixel -ne $ground) { "The tooltip of the link did not hide once the pointer left the window: ($tipX, $tipY) is $('#{0:x6}' -f $pixel)." }
        }
        Write-Host 'OK: with the pointer of the system on the link, the link is underlined straight, and its tooltip shows below it; once the pointer leaves the window, both go.'
    }

    # 8. The program ends with a link open, to tail.txt: the end line is not
    # part of it. A file of its own, and not note.txt: a Notepad that opens
    # files in tabs would only show again the tab of note.txt.
    $probe = [int]((@(Get-Lines | Where-Object { $_ -like 'pid *' })[0] -split ' ')[1])
    # The row below the line of TAIL, where the end line goes, as it is
    # before the end: empty.
    $area = { -join @(foreach ($y in (Get-Top 5)..((Get-Top 6) - 1)) { foreach ($x in (Get-Left 0)..((Get-Left 10) - 1)) { '{0:x6}' -f (Get-Pixel $x $y) } }) }
    Wait-Capture { }
    $empty = & $area
    Send-Key 'Q'
    Wait-For { -not (Get-Process -Id $probe -ErrorAction Ignore) } { 'The program did not end after Q.' }
    Wait-Capture {
        if ((& $area) -eq $empty) { 'The end line of the program did not show below TAIL.' }
    }
    $known = @($api::WindowsWith('tail.txt'))
    Send-Click 3 5 -Ctrl
    Assert-NoNote 'tail.txt' $known 'Ctrl and a click on the end line, which is not part of the link that the program left open,'
    Assert-NoDialog 'Ctrl and a click on the end line'
    $known = @($api::WindowsWith('tail.txt'))
    $opened = Get-Date
    Send-Click 1 4 -Ctrl
    Close-Note 'tail.txt' $known $opened 'Ctrl and a click on TAIL'
    Write-Host 'OK: a program that ends with a link open leaves the end line out of it: Ctrl and a click on the end line open nothing, and on the link, TAIL, tail.txt.'

    if (-not $process.CloseMainWindow()) {
        throw "Could not ask the window of $exe to close."
    }
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after its window was asked to close."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0."
    }
    Write-Host 'OK: it ends with exit code 0 when its window closes.'
    if ($null -eq $pointer) {
        throw 'Could not check the underline and the tooltip of the link that the pointer is on: they need the pointer of the system, which Windows does not let a program read nor move, as with the client of the Remote Desktop minimized. Run the check again with it on the screen.'
    }
}
finally {
    if ($process -and -not $process.HasExited) {
        # With the programs of its tab, and their console.
        try { $process.Kill($true) }
        catch { Write-Host "Could not end $exe and the programs of its tab: $($_.Exception.Message)" }
    }
    if ($process) { $process.Dispose() }
    if ($null -ne $pointer) { $null = $api::SetCursorPos($pointer.X, $pointer.Y) }
    $null = $api::SetThreadDpiAwarenessContext($previousDpi)
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
