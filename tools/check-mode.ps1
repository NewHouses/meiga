<#
.SYNOPSIS
Checks that meiga.exe goes from its dark theme to its light one and back,
with the button next to the one of the settings, with Ctrl+Shift+L and with
Windows: what it draws, what it writes in config.toml, the colours of the
text, and what it tells the programs.

.DESCRIPTION
Starts meiga.exe with its frame log (--trace-frames), with an APPDATA and a
LOCALAPPDATA of its own, without a config.toml, and in its first tab a
PowerShell script that reads its input as a terminal sends it. The script
asks whether the theme is dark or light, and to know it when that changes,
and reports in a file all that it gets. The check posts mouse and key
messages to the window, at the places of the layout of the bar, which it
computes as meiga does (ADR 0020), and reads the pixels that the window has,
as check-config.ps1 does. It checks that (subphase 10.2, ADR 0067):

- without a config.toml, meiga has its dark theme, and answers that to the
  script (CSI ? 996 n), and that it knows the mode 2031, which was not set,
  and is once the script sets it;
- a click on the button of the mode, the disc before the gear, draws the
  whole window in one frame, with the colours of the light theme, lets the
  mouse go, and creates config.toml, with the example of meiga and the mode
  below the line that has it commented; then nothing is drawn while nothing
  changes; and another click takes the window back to the dark theme, and
  changes only that value;
- with the dark theme, the text of the programs has the colours that they
  say; with the light one, white text and yellow text take a colour that
  reads well on it, with a contrast of 4.5 or more, while a red that already
  does stays, and so do a block, which is part of a drawing, and a text and a
  background that the program chose for each other;
- the program gets a report of each change, and nothing else, neither of the
  mouse nor of the keys;
- Ctrl+Shift+L does the same as the button; and both work while the settings
  page is open, which takes the colours and stays open;
- with mode = "system" in the config.toml of the user, the window has the
  mode that the apps of Windows have, and a message of Windows that does not
  change it draws nothing; the button writes the other mode, and leaves the
  comments of the user, and then meiga no longer follows Windows;
- a tab that is not shown changes too: its program gets the report
  meanwhile, and it has the new colours when it shows;
- while another program keeps config.toml open, and does not let anybody
  change it, a click on the button shows a message box that says so, and the
  file and the colours stay as they were; once it can change, the same click
  works;
- closing the window ends meiga.exe with exit code 0, and its programs;
- on GitHub Actions only, where it can change the mode of Windows: with mode
  = "system", the window follows it when Windows tells that its colours
  changed, and config.toml stays as it was. Elsewhere, it says that it did
  not check it.

As check-tabbar.ps1 does, the check moves the pointer out of the window,
posts its messages while the thread of the window is suspended, and does not
count on the highlights that the pointer makes staying. It types each key
with the key state that it needs, which it shares with the thread of the
window (see check-tabs.ps1).

It needs PowerShell 7 (pwsh) in the PATH, for the script in the terminal; and
the ConPTY of meiga next to meiga.exe, which tools\package.ps1 copies there:
the console of Windows does not pass on the questions about the theme.

If a check fails, the script ends meiga.exe and keeps the frame log and the
reports of the script; on GitHub Actions, it gives Windows back its mode.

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
# The ConPTY of meiga, next to it: only it passes on what the programs ask
# about the theme, and the answers.
$bundled = (Test-Path -LiteralPath (Join-Path (Split-Path $Path) 'conpty.dll')) -and
(Test-Path -LiteralPath (Join-Path (Split-Path $Path) 'OpenConsole.exe'))
if (-not $bundled) {
    throw "The check of the mode needs the ConPTY of meiga next to $exe, which tools\package.ps1 copies there: the console of Windows does not pass on the questions about the theme."
}
# The example that meiga writes, as the repository has it.
$example = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '..\crates\meiga-core\src\config.example.toml')).Replace("`r`n", "`n")

if (-not ('Meiga.Tools.ModeCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name ModeCheck -MemberDefinition @'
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

[StructLayout(LayoutKind.Sequential)]
struct BITMAPINFOHEADER {
    public uint Size; public int Width, Height; public ushort Planes, BitCount;
    public uint Compression, SizeImage; public int XPelsPerMeter, YPelsPerMeter;
    public uint ClrUsed, ClrImportant;
}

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

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool GetGUIThreadInfo(uint thread, ref GUITHREADINFO info);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsWindow(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsWindowVisible(IntPtr window);

[DllImport("user32.dll")]
public static extern IntPtr GetWindow(IntPtr window, uint command);

[DllImport("user32.dll")]
public static extern int GetDlgCtrlID(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool EnumThreadWindows(uint thread, EnumProc callback, IntPtr parameter);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool EnumChildWindows(IntPtr parent, EnumProc callback, IntPtr parameter);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern int GetClassNameW(IntPtr window, System.Text.StringBuilder name, int count);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern int GetWindowTextW(IntPtr window, System.Text.StringBuilder text, int count);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern uint GetDlgItemTextW(IntPtr dialog, int id, System.Text.StringBuilder text, int count);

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

[DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
static extern IntPtr SendMessageTimeoutW(IntPtr window, uint message, UIntPtr wParam, string lParam, uint flags, uint timeout, out IntPtr result);

[DllImport("user32.dll")]
public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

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

// Tells the window that the colours of Windows changed, as Windows does when
// its mode changes: with WM_SETTINGCHANGE sent, because it cannot be posted
// to another process. Whether the window answered within 5 s
// (SMTO_ABORTIFHUNG).
public static bool SendColorsChanged(IntPtr window)
{
    IntPtr result;
    return SendMessageTimeoutW(window, 0x001A, UIntPtr.Zero, "ImmersiveColorSet", 0x0002, 5000, out result) != IntPtr.Zero;
}

// The window that has the mouse captured in the thread `thread`, or zero.
public static IntPtr CaptureOf(uint thread)
{
    GUITHREADINFO info = new GUITHREADINFO();
    info.cbSize = Marshal.SizeOf(typeof(GUITHREADINFO));
    if (!GetGUIThreadInfo(thread, ref info)) throw new System.ComponentModel.Win32Exception();
    return info.hwndCapture;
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

// The text of a message box: the one of its control 0xFFFF.
public static string MessageOf(IntPtr dialog)
{
    var text = new System.Text.StringBuilder(16384);
    GetDlgItemTextW(dialog, 0xFFFF, text, text.Capacity);
    return text.ToString();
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
$api = [Meiga.Tools.ModeCheck]

$WM_SETFOCUS = 0x0007
$WM_KILLFOCUS = 0x0008
$WM_CLOSE = 0x0010
$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_COMMAND = 0x0111
$WM_MOUSEMOVE = 0x0200
$WM_LBUTTONDOWN = 0x0201
$WM_LBUTTONUP = 0x0202
$MK_LBUTTON = 0x0001
$MAPVK_VK_TO_VSC = 0
$GW_OWNER = 4
$VK_ESCAPE = 0x1B
$VK_Z = 0x5A
# The modifier keys of the chords: the key whose messages go down and up,
# and the keys that it sets down in the key state.
$chordKeys = @{
    Ctrl = @{ Code = 0x11; Down = 0x11, 0xA2 }
    Shift = @{ Code = 0x10; Down = 0x10, 0xA0 }
}
# The console of each tab, of the ConPTY of meiga.
$consoles = 'OpenConsole.exe', 'conhost.exe'
# Where Windows keeps whether its apps are light (AppsUseLightTheme): dark if
# it is 0, and light if it is anything else, or if it is not there.
$personalize = 'HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'

# The themes that meiga has without a config.toml, as
# crates/meiga-core/src/theme.rs has them: the dark one and the light one,
# with their background and their text.
$fraga = @{ Background = 0x0f2f2d; Text = 0xeef5f3 }
$clareira = @{ Background = 0xf2f8f5; Text = 0x17312f; Light = $true }
# What the script of the first tab writes in the third row, in every other
# cell: a space with an underline, which is text, or a block, which is a
# drawing. Its colour with each theme, if it is one; without it, with the
# light one, it only has to read well on its background and not be the one of
# the dark one. And its background, if it is not the one of the terminal: the
# block covers it.
$samples = @(
    @{ What = 'The white text'; Dark = 0xffffff }
    @{ What = 'The light grey text'; Dark = 0xdfe7e5 }
    @{ What = 'The red text'; Dark = 0xff8a7a; Light = 0xb83221 }
    @{ What = 'The yellow block'; Dark = 0xffff00; Light = 0xffff00; Ground = 0xffff00 }
    @{ What = 'The yellow text'; Dark = 0xffff00 }
    @{ What = 'The grey text on white'; Dark = 0xc8c8c8; Light = 0xc8c8c8; Ground = 0xffffff }
)

# The script of the first tab. The first time that the check sets the event
# <Name>-go, it writes what the check looks at, asks about the theme, and
# reports the answers in $Log; the other ones, it reports what it got until a
# Z, which the check types. After each one, it sets <Name>-done. The tab that
# the check opens later runs it too, with the same arguments.
$program = @'
param([Parameter(Mandatory)][string]$Name, [Parameter(Mandatory)][string]$Log)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$e = [char]27
$block = [char]0x2588
$out = [Console]::Out
# The second tab only gets a title, and waits until it closes.
$created = $false
$first = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::ManualReset, "$Name-first", [ref]$created)
if (-not $created) {
    $out.Write("$e[?25l$e]0;meiga-mode-2$e\")
    $null = $first.WaitOne()
    exit
}
$go = [Threading.EventWaitHandle]::OpenExisting("$Name-go")
$done = [Threading.EventWaitHandle]::OpenExisting("$Name-done")
Add-Type -Namespace MeigaCheck -Name Console -MemberDefinition @"
[DllImport("kernel32.dll")] public static extern System.IntPtr GetStdHandle(int handle);
[DllImport("kernel32.dll")] public static extern bool SetConsoleMode(System.IntPtr handle, uint mode);
[DllImport("kernel32.dll")] public static extern bool ReadConsoleInputW(System.IntPtr handle, [System.Runtime.InteropServices.Out] byte[] records, uint count, out uint read);
"@
$in = [MeigaCheck.Console]::GetStdHandle(-10)
# The input as a terminal sends it, with what meiga tells: without this, the
# console keeps it. ENABLE_VIRTUAL_TERMINAL_INPUT and ENABLE_EXTENDED_FLAGS.
$null = [MeigaCheck.Console]::SetConsoleMode($in, 0x280)
# Up to 64 INPUT_RECORD of 20 bytes: the type of the event in the first two
# and, for a key, whether it goes down from byte 4, and its character from
# byte 14.
$records = [byte[]]::new(20 * 64)
# What the script gets until what $End matches, with \e in the place of ESC.
function Read-Text([string]$End) {
    $text = [Text.StringBuilder]::new()
    while ($text.ToString() -cnotmatch $End) {
        $read = 0
        $null = [MeigaCheck.Console]::ReadConsoleInputW($in, $records, 64, [ref]$read)
        for ($at = 0; $at -lt 20 * $read; $at += 20) {
            if ([BitConverter]::ToUInt16($records, $at) -ne 1 -or [BitConverter]::ToInt32($records, $at + 4) -eq 0) { continue }
            $unit = [BitConverter]::ToUInt16($records, $at + 14)
            if ($unit -ne 0) { $null = $text.Append([char]$unit) }
        }
    }
    $text.ToString().Replace("$e", '\e')
}
# Hide the cursor, so that it never blinks, give the tab a title, and write a
# full block in the first cell, which tells how big the cells are, and the
# samples in the third row: white, light grey and red, as the theme has them
# (SGR 97, 37 and 31), and yellow and grey, by their components.
if (-not $go.WaitOne(120000)) { exit 1 }
$out.Write("$e[?25l$e]0;meiga-mode-1$e\$e[2J$e[H$block$e[3;1H")
$yellow = '38;2;255;255;0'
$grey = '38;2;200;200;200;48;2;255;255;255'
foreach ($sample in @('97;4', ' '), @('37;4', ' '), @('31;4', ' '), @($yellow, $block), @("$yellow;4", ' '), @("$grey;4", ' ')) {
    $out.Write("$e[$($sample[0])m$($sample[1])$e[m ")
}
# Whether the theme is dark or light; whether meiga tells when that changes,
# which it does once the script sets the mode 2031; and the same again.
$out.Write("$e[?996n$e[?2031`$p$e[?2031h$e[?2031`$p")
[IO.File]::AppendAllText($Log, "$PID $(Read-Text '\?2031;1\$y$')`n")
$null = $done.Set()
while ($go.WaitOne(120000)) {
    [IO.File]::AppendAllText($Log, "$(Read-Text 'z$')`n")
    $null = $done.Set()
}
exit 1
'@

$name = "meiga-check-mode-$PID"
$temp = [IO.Path]::GetTempPath()
$log = Join-Path $temp "$name.csv"
$reports = Join-Path $temp "$name.txt"
$work = Join-Path $temp $name
$script = Join-Path $work 'program.ps1'
# meiga reads its configuration from %APPDATA%\meiga\config.toml, whose
# folder is not there yet, as for a new user. And it saves its session in
# %LOCALAPPDATA%\meiga\session.toml (ADR 0049), and restores it (ADR 0050).
# With folders of its own, the check leaves the files of the user as they
# are, and does not use them. The programs in the tabs get those folders too.
$appdata = Join-Path $work 'appdata'
$localappdata = Join-Path $work 'local'
$config = Join-Path $appdata 'meiga\config.toml'
$null = New-Item -ItemType Directory -Force -Path $appdata, $localappdata
Set-Content -LiteralPath $script -Value $program -Encoding utf8NoBOM
Remove-Item -LiteralPath $reports -ErrorAction SilentlyContinue
$go = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-go")
$done = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::AutoReset, "$name-done")

# The config.toml that the check writes later, as a user does: with comments
# of its own, and without the ones of the example. New tabs run the script.
$mine = @"
# The settings of the check.
default_profile = 'Check' # for the new tabs

[appearance]
mode = "system" # as Windows

[[profiles]]
name = "Check"
command = 'pwsh -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$script" -Name $name -Log "$reports"'

"@.Replace("`r`n", "`n")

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

# Waits until meiga stops drawing, and returns the frame after the first
# $From lines of the log that drew the whole window, which has to be only
# one, in the size that the window has; the other ones may only draw the
# button of the mode, which the pointer lights and leaves. Otherwise throws
# $What.
function Assert-Whole([int]$From, [string]$What) {
    Wait-Quiet 400
    $client = Get-Client
    $frames = @(Get-Frames $From)
    $whole, $rest = $frames.Where({ [long]$_.pixels -eq [long]$client.Right * $client.Bottom }, 'Split')
    $stray = @(Get-Areas $rest | Where-Object { -not (Test-Inside $_ $bar.Mode) })
    if (@($whole).Count -ne 1 -or $stray.Count -gt 0) {
        Show-Lines $frames
        throw "$What`: the window did not draw all its $($client.Right) x $($client.Bottom) pixels in one frame, and then only $(Show-Rect $bar.Mode)."
    }
    $whole[0]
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
    $point = [Meiga.Tools.ModeCheck+POINT]::new()
    if (-not $api::GetCursorPos([ref]$point)) { return }
    $inside = [Meiga.Tools.ModeCheck+POINT]::new()
    $inside.X = $point.X
    $inside.Y = $point.Y
    $rect = [Meiga.Tools.ModeCheck+RECT]::new()
    if (-not $api::ScreenToClient($window, [ref]$inside) -or -not $api::GetClientRect($window, [ref]$rect) -or
        $inside.X -lt 0 -or $inside.Y -lt 0 -or $inside.X -ge $rect.Right -or $inside.Y -ge $rect.Bottom) {
        return
    }
    if ($null -eq $script:pointer) { $script:pointer = $point }
    $title = [Meiga.Tools.ModeCheck+POINT]::new()
    $title.X = [Math]::Floor($rect.Right / 2)
    $title.Y = -8
    $null = $api::ClientToScreen($window, [ref]$title)
    if (-not $api::SetCursorPos($title.X, $title.Y)) {
        throw "Could not move the pointer out of the window: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# The client area of the window.
function Get-Client {
    $client = [Meiga.Tools.ModeCheck+RECT]::new()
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
    $rect = [Meiga.Tools.ModeCheck+RECT]::new()
    $corner = [Meiga.Tools.ModeCheck+POINT]::new()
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
    $newSide = Get-Scaled 28
    $profilesSide = Get-Scaled 24
    # The button of the explorer, with a gap on each side, before the tabs.
    $explorerSide = Get-Scaled 28
    $lead = 2 * $gap + $explorerSide
    # The buttons of the mode and of the settings, each one with a gap on its
    # right, before the buttons of the window.
    $settingsSide = Get-Scaled 28
    $captions = 3 * (Get-Scaled 46)
    $fixed = $lead + 2 * $gap + $newSide + $profilesSide + (Get-Scaled 45) + 2 * ($settingsSide + $gap) + $captions
    $width = [int][Math]::Min((Get-Scaled 240), [Math]::Floor([Math]::Max(0, $client.Right - $fixed) / $Count))
    $tabs = foreach ($index in 0..($Count - 1)) {
        New-Rect ($lead + $index * $width) $top ($lead + ($index + 1) * $width) $height
    }
    $settingsRight = $client.Right - $captions - $gap
    $modeRight = $settingsRight - $settingsSide - $gap
    [pscustomobject]@{
        Rect = New-Rect 0 0 $client.Right $height
        Height = $height
        Explorer = New-Rect $gap $top ($gap + $explorerSide) $height
        Tabs = @($tabs)
        Mode = New-Rect ($modeRight - $settingsSide) $top $modeRight $height
        Settings = New-Rect ($settingsRight - $settingsSide) $top $settingsRight $height
    }
}

# The middle of a rectangle.
function Get-Middle($Rect) {
    [pscustomobject]@{ X = [Math]::Floor(($Rect.Left + $Rect.Right) / 2); Y = [Math]::Floor(($Rect.Top + $Rect.Bottom) / 2) }
}

# A point of a tab, on its title, away from its close button.
function Get-TabPoint($Tab) {
    [pscustomobject]@{ X = $Tab.Left + (Get-Scaled 8) + 4; Y = [Math]::Floor(($Tab.Top + $Tab.Bottom) / 2) }
}

# A mouse message at a point: the message, its wParam and its lParam.
function Get-Mouse([int]$Message, [long]$WParam, $Point) {
    $Message, $WParam, (([int]$Point.X -band 0xFFFF) -bor (([int]$Point.Y -band 0xFFFF) -shl 16))
}

# Posts mouse messages at once: see PostAll.
function Send-Mouse([long[]]$Messages) {
    $api::PostAll($window, $thread, $Messages, $null)
}

# A click at $Point: the pointer moves there, and the left button goes down
# and up.
function Send-Click($Point) {
    Send-Mouse @(
        Get-Mouse $WM_MOUSEMOVE 0 $Point
        Get-Mouse $WM_LBUTTONDOWN $MK_LBUTTON $Point
        Get-Mouse $WM_LBUTTONUP 0 $Point
    )
}

# Gives the window the focus again: it loses it, and gets it back, as when
# the user goes to another window and comes back.
function Send-Focus {
    foreach ($message in $WM_KILLFOCUS, $WM_SETFOCUS) {
        if (-not $api::PostMessageW($window, $message, [UIntPtr]::Zero, [IntPtr]::Zero)) {
            throw "PostMessageW failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
        }
    }
}

# Shares the input of this thread with the one of the window, whose key
# state PostAll sets: SetKeyboardState sets the key state of the thread
# that calls it. This thread needs a message queue, which PeekMessageW
# creates.
function Join-Input {
    $message = [Meiga.Tools.ModeCheck+MSG]::new()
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
# lParam, with the scan code of the key.
function Get-Key([int]$Code, [bool]$Down) {
    $scan = $api::MapVirtualKeyExW($Code, $MAPVK_VK_TO_VSC, $api::GetKeyboardLayout($thread))
    [long]$bits = 1 -bor ($scan -shl 16)
    if ($Down) { return $WM_KEYDOWN, $Code, $bits }
    # The key was down (bit 30), and goes up (bit 31).
    $WM_KEYUP, $Code, ($bits -bor 0xC0000000L)
}

# Types each of $Codes: it goes down and up, with no other key down. The
# input has to be shared with the thread of the window: see Join-Input.
function Send-Press([int[]]$Codes) {
    $messages = @(foreach ($code in $Codes) { Get-Key $code $true; Get-Key $code $false })
    $api::PostAll($window, $thread, [long[]]$messages, [byte[]]::new(256))
}

# Types $Chord, such as "Ctrl+Shift+L", as a keyboard does: its modifier keys
# go down, its key goes down and up, and its modifier keys go up, the other
# way round. The thread of the window gets the key state of the chord while it
# reads them (see PostAll).
function Send-Chord([string]$Chord) {
    $parts = $Chord -split '\+'
    $modifiers = @(foreach ($part in ($parts | Select-Object -SkipLast 1)) { $chordKeys[$part] })
    $key = $parts[-1]
    $code = [int][char]$key
    $messages = @(
        foreach ($modifier in $modifiers) { Get-Key $modifier.Code $true }
        Get-Key $code $true
        Get-Key $code $false
        for ($index = $modifiers.Count - 1; $index -ge 0; $index--) { Get-Key $modifiers[$index].Code $false }
    )
    $state = [byte[]]::new(256)
    foreach ($down in $modifiers | ForEach-Object { $_.Down }) { $state[$down] = 0x80 }
    $api::PostAll($window, $thread, [long[]]$messages, $state)
}

# What meiga tells a program that set the mode 2031 when the theme becomes
# $Theme, as the script reports it.
function Get-Report($Theme) {
    if ($Theme.ContainsKey('Light')) { '\e[?997;2n' } else { '\e[?997;1n' }
}

# Checks that the program of the first tab, which the window shows, got
# $Expected, and nothing else, since the last time: the check types a Z after
# it. Otherwise throws what $What says.
function Assert-Reports([string]$Expected, [string]$What) {
    Send-Press $VK_Z
    $got = Invoke-Step 'read what it got'
    if ($got -cne "${Expected}z") {
        throw "$What, the program got '$got' instead of '${Expected}z'."
    }
}

# Waits for a message box of meiga, and checks that it is in front of its
# window, owned by it, with the title meiga and one button. Returns it, with
# its button and its text, with each line ending in a line feed.
function Get-Dialog {
    Wait-For { @($api::DialogsOf($thread)).Count -gt 0 } { 'The window did not show a message box.' }
    $dialogs = @($api::DialogsOf($thread))
    if ($dialogs.Count -ne 1) {
        throw "The window showed $($dialogs.Count) message boxes instead of one."
    }
    $dialog = $dialogs[0]
    $owner = $api::GetWindow($dialog, $GW_OWNER)
    if ($owner -ne $window) {
        throw "The owner of the message box is the window $owner, instead of the one of $exe, $window."
    }
    $title = $api::TextOf($dialog)
    if ($title -cne 'meiga') {
        throw "The message box has the title '$title' instead of 'meiga'."
    }
    $buttons = @($api::ButtonsOf($dialog))
    if ($buttons.Count -ne 1) {
        throw "The message box has $($buttons.Count) buttons instead of one."
    }
    [pscustomobject]@{
        Window = $dialog
        Button = $buttons[0]
        Text = $api::MessageOf($dialog).Replace("`r`n", "`n")
    }
}

# Presses the button of the message box $Dialog, as its keyboard or its
# mouse does, and waits until the box closes.
function Close-Dialog($Dialog) {
    $id = $api::GetDlgCtrlID($Dialog.Button)
    if (-not $api::PostMessageW($Dialog.Window, $WM_COMMAND, [UIntPtr]::new([uint64]$id), $Dialog.Button)) {
        throw "Could not press the button of the message box: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    Wait-For { -not $api::IsWindow($Dialog.Window) } { 'The message box did not close when its button was pressed.' }
}

# Whether the apps of Windows are light, as meiga reads it.
function Test-WindowsLight {
    [Microsoft.Win32.Registry]::GetValue($personalize, 'AppsUseLightTheme', $null) -ne 0
}

# Tells the window that the colours of Windows changed.
function Send-ColorsChanged {
    if (-not $api::SendColorsChanged($window)) {
        throw 'The window did not answer WM_SETTINGCHANGE within 5 s.'
    }
}

# Gives Windows back the mode that it had, if the check changed it.
function Restore-Windows {
    if (-not $script:changedWindows) { return }
    if ($null -eq $previousMode) {
        $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey($personalize.Substring($personalize.IndexOf('\') + 1), $true)
        $key.DeleteValue('AppsUseLightTheme', $false)
        $key.Dispose()
    }
    else {
        [Microsoft.Win32.Registry]::SetValue($personalize, 'AppsUseLightTheme', $previousMode, 'DWord')
    }
    $script:changedWindows = $false
}

# The colour $Amount of the way from $From to $To, out of 255, rounded, as
# Rgb::mix does.
function Get-Mix([int]$From, [int]$To, [int]$Amount) {
    $color = 0
    foreach ($shift in 16, 8, 0) {
        $a = ($From -shr $shift) -band 0xFF
        $b = ($To -shr $shift) -band 0xFF
        $color = $color -bor ([int][Math]::Floor(($a * (255 - $Amount) + $b * $Amount + 127) / 255) -shl $shift)
    }
    $color
}

# How bright $Colour is, from 0 to 1, as WCAG defines it.
function Get-Luminance([int]$Colour) {
    $luminance = 0
    foreach ($part in @(16, 0.2126), @(8, 0.7152), @(0, 0.0722)) {
        $channel = (($Colour -shr $part[0]) -band 0xFF) / 255
        $linear = if ($channel -le 0.04045) { $channel / 12.92 } else { [Math]::Pow(($channel + 0.055) / 1.055, 2.4) }
        $luminance += $part[1] * $linear
    }
    $luminance
}

# The contrast of two colours, from 1 to 21, as WCAG defines it.
function Get-Contrast([int]$One, [int]$Other) {
    $dark, $light = @((Get-Luminance $One), (Get-Luminance $Other)) | Sort-Object
    ($light + 0.05) / ($dark + 0.05)
}

# The colours of the bar and of the settings page with $Theme, as Ui::derive
# and Ui::derive_light give them.
function Get-Ui($Theme) {
    $background = $Theme.Background
    if ($Theme.ContainsKey('Light')) {
        $bar = Get-Mix $background $Theme.Text 26
        $page = Get-Mix $background 0xffffff 140
    }
    else {
        $bar = Get-Mix $background 0 102
        $page = Get-Mix $background $Theme.Text 13
    }
    [pscustomobject]@{ Bar = $bar; Page = $page }
}

function Format-Colour([int]$Pixel) { '#{0:x6}' -f $Pixel }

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
        $script:shotHeight = $height
        if ($shot) {
            $found = & $Problem
            if (-not $found) { return }
        }
        if ([DateTime]::UtcNow -gt $deadline) { throw $found }
        Start-Sleep -Milliseconds 50
    }
}

# What is wrong with the colour at ($X, $Y) of the last capture, or nothing:
# $What has to be $Colour.
function Get-ColourProblem([int]$X, [int]$Y, [int]$Colour, [string]$What) {
    $pixel = Get-Pixel $X $Y
    if ($pixel -ne $Colour) {
        "$What is $(Format-Colour $pixel) at ($X, $Y), instead of $(Format-Colour $Colour)."
    }
}

# What is wrong with the bar in the last capture, with $Theme, or nothing: it
# has its colour before the button of the mode, where the window is dragged
# from, and the disc of the button, in the middle of it, is full on its left
# half, and not on its right one.
function Get-BarProblem($Theme, [string]$When) {
    $colour = (Get-Ui $Theme).Bar
    $middle = Get-Middle $bar.Mode
    $problem = Get-ColourProblem ($bar.Mode.Left - (Get-Scaled 16)) $middle.Y $colour "$When, the bar"
    if ($problem) { return $problem }
    $problem = Get-ColourProblem ($middle.X + (Get-Scaled 3)) $middle.Y $colour "$When, the right half of the disc"
    if ($problem) { return $problem }
    $left = Get-Pixel ($middle.X - (Get-Scaled 3)) $middle.Y
    if ((Get-Contrast $left $colour) -lt 4.45) {
        "$When, the left half of the disc is $(Format-Colour $left), which does not stand out on the bar, $(Format-Colour $colour)."
    }
}

# What is wrong with the settings page in the last capture, with $Theme, or
# nothing: the bar, and the column of its sections, below the last one.
function Get-PageProblem($Theme, [string]$When) {
    $problem = Get-BarProblem $Theme $When
    if ($problem) { return $problem }
    Get-ColourProblem (Get-Scaled 12) ($bar.Height + (Get-Scaled 150)) (Get-Ui $Theme).Page "$When, the settings page"
}

# What is wrong with the terminal of the first tab in the last capture, with
# $Theme, or nothing: the bar; the margin on the left of the grid, with the
# background; the block in its first cell, with the text; and the samples.
function Get-TerminalProblem($Theme, [string]$When) {
    $problem = Get-BarProblem $Theme $When
    if ($problem) { return $problem }
    $problem = Get-ColourProblem 1 ([Math]::Floor(($bar.Height + $shotHeight) / 2)) $Theme.Background "$When, the margin of the terminal"
    if ($problem) { return $problem }
    $left = Get-Scaled 8
    $top = $bar.Height + (Get-Scaled 8)
    $width = 0
    while ($left + $width -lt $shotWidth -and (Get-Pixel ($left + $width) ($top + 1)) -eq $Theme.Text) { $width++ }
    $height = 0
    while ($top + $height -lt $shotHeight -and (Get-Pixel ($left + 1) ($top + $height)) -eq $Theme.Text) { $height++ }
    if ($width -lt 4 -or $height -lt 8) {
        return "$When, the block in the first cell is $width x $height pixels."
    }
    $light = $Theme.ContainsKey('Light')
    for ($index = 0; $index -lt $samples.Count; $index++) {
        # In the middle of the cell, from its top: its background, and below
        # it, the line.
        $sample = $samples[$index]
        $x = $left + 2 * $index * $width + [Math]::Floor($width / 2)
        $y = $top + 2 * $height
        $column = @(foreach ($row in 0..($height - 1)) { Get-Pixel $x ($y + $row) })
        $ground = $column[0]
        $ink = @($column | Where-Object { $_ -ne $ground }) + $ground | Select-Object -First 1
        $expected = if ($null -ne $sample['Ground']) { $sample['Ground'] } else { $Theme.Background }
        if ($ground -ne $expected) {
            return "$When, the background of sample $($index + 1) is $(Format-Colour $ground), instead of $(Format-Colour $expected)."
        }
        $expected = if ($light) { $sample['Light'] } else { $sample['Dark'] }
        if ($null -eq $expected) {
            $contrast = Get-Contrast $ink $ground
            if ($ink -eq $sample['Dark'] -or $contrast -lt 4.45) {
                $shown = $contrast.ToString('0.00', [Globalization.CultureInfo]::InvariantCulture)
                return "$When, $($sample['What'].Substring(0, 1).ToLowerInvariant() + $sample['What'].Substring(1)) is $(Format-Colour $ink) on $(Format-Colour $ground), with a contrast of $shown."
            }
        }
        elseif ($ink -ne $expected) {
            return "$When, $($sample['What'].Substring(0, 1).ToLowerInvariant() + $sample['What'].Substring(1)) is $(Format-Colour $ink), instead of $(Format-Colour $expected)."
        }
    }
}

# $Text with $New in a line of its own below the line $Line, as the page
# writes a value in the file: below the line that has it commented.
function Add-Line([string]$Text, [string]$Line, [string]$New) {
    $at = $Text.IndexOf("`n$Line`n", [StringComparison]::Ordinal)
    if ($at -lt 0) { throw "The example has no line '$Line'." }
    $Text.Insert($at + $Line.Length + 2, "$New`n")
}

# Waits until meiga stops drawing, and checks that config.toml has $Text,
# and that its folder has nothing else: meiga writes a file next to it, and
# puts it in its place.
function Assert-Config([string]$Text, [string]$What) {
    Wait-Quiet 400
    if (-not (Test-Path -LiteralPath $config)) { throw "$What did not create config.toml." }
    $found = [IO.File]::ReadAllText($config)
    if ($found -cne $Text) {
        throw "$What left this config.toml:`n$found`ninstead of this one:`n$Text"
    }
    $others = @(Get-ChildItem -LiteralPath (Split-Path $config) -Force | Where-Object Name -NE 'config.toml')
    if ($others.Count -gt 0) {
        throw "$What left $($others.Name -join ' and ') next to config.toml."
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
$pointer = $null
$attached = $false
$passed = $false
$locked = $null
$changedWindows = $false
$previousMode = [Microsoft.Win32.Registry]::GetValue($personalize, 'AppsUseLightTheme', $null)
$shot = $null
$shotWidth = 0
$shotHeight = 0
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

    # 1. Without config.toml, the dark theme, which is what the script gets
    # when it asks; and it can know when that changes.
    $id, $answers = (Invoke-Step 'get the answers about the theme') -split ' ', 2
    $first = [int]$id
    $expected = "$(Get-Report $fraga)\e[?2031;2`$y\e[?2031;1`$y"
    if ($answers -cne $expected) {
        throw "To its questions about the theme, the script of the first tab got '$answers' instead of '$expected'."
    }
    Wait-Title 'meiga-mode-1' 'With one tab'
    Move-Pointer
    Wait-Quiet 400
    $bar = Get-Bar 1
    $page = New-Rect 0 $bar.Height $bar.Rect.Right (Get-Client).Bottom
    Wait-Capture { Get-TerminalProblem $fraga 'Without config.toml' }
    Write-Host 'OK: without config.toml, meiga has its dark theme, with the colours that the programs say, and answers that to a program that asks (CSI ? 996 n), and that it can know when it changes (mode 2031).'

    # 2. A click on the button of the mode: one frame with the whole window,
    # in the light theme; config.toml, with the example and the mode below its
    # line; and nothing more is drawn. Another click goes back, and changes
    # only the value.
    if (Test-Path -LiteralPath (Split-Path $config)) { throw 'meiga created the folder of config.toml before any change.' }
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $bar.Mode)
    $frame = Assert-Whole $start 'A click on the button of the mode'
    $took = (([double]$frame.compose_us + [double]$frame.present_us) / 1000).ToString('0.00', [Globalization.CultureInfo]::InvariantCulture)
    if ($api::CaptureOf($thread) -ne [IntPtr]::Zero) {
        throw 'The window kept the mouse after a click on the button of the mode.'
    }
    $light = Add-Line $example '#mode = "dark"' 'mode = "light"'
    $dark = Add-Line $example '#mode = "dark"' 'mode = "dark"'
    Assert-Config $light 'A click on the button of the mode'
    Wait-Capture { Get-TerminalProblem $clareira 'After a click on the button of the mode' }
    $start = @(Get-Log).Count
    Start-Sleep -Seconds 1
    Assert-Nothing $start 'With the light theme, and nothing changing'
    Send-Click (Get-Middle $bar.Mode)
    $null = Assert-Whole $start 'Another click on the button of the mode'
    Assert-Config $dark 'Another click on the button of the mode'
    Wait-Capture { Get-TerminalProblem $fraga 'After another click on the button of the mode' }
    $both = (Get-Report $clareira) + (Get-Report $fraga)
    Assert-Reports $both 'After two clicks on the button of the mode'
    Write-Host "OK: a click on the button of the mode draws the whole window in one frame ($took ms to compose and present), with the light theme, where the text that the programs write in light colours reads well, and its drawings keep their colours; it creates config.toml, with the example of meiga and the mode below the line that has it commented; another click goes back to the dark theme; and the program gets a report of each change, and nothing else."

    # 3. Ctrl+Shift+L does the same, both ways. With the settings page open,
    # the button and the shortcut change the colours, and the page stays open
    # until Esc.
    foreach ($theme in $clareira, $fraga) {
        $start = @(Get-Log).Count
        Send-Chord 'Ctrl+Shift+L'
        $null = Assert-Whole $start 'Ctrl+Shift+L'
        Assert-Config $(if ($theme.ContainsKey('Light')) { $light } else { $dark }) 'Ctrl+Shift+L'
        Wait-Capture { Get-TerminalProblem $theme 'After Ctrl+Shift+L' }
    }
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $bar.Settings)
    Assert-Drawn $start @($page, $bar.Settings) 'A click on the button of the settings'
    Wait-Capture { Get-PageProblem $fraga 'With the settings page open' }
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $bar.Mode)
    $null = Assert-Whole $start 'A click on the button of the mode, with the settings page open'
    Assert-Config $light 'A click on the button of the mode, with the settings page open,'
    Wait-Capture { Get-PageProblem $clareira 'After a click on the button of the mode, with the settings page open' }
    $start = @(Get-Log).Count
    Send-Chord 'Ctrl+Shift+L'
    $null = Assert-Whole $start 'Ctrl+Shift+L, with the settings page open'
    Assert-Config $dark 'Ctrl+Shift+L, with the settings page open,'
    Wait-Capture { Get-PageProblem $fraga 'After Ctrl+Shift+L, with the settings page open' }
    $start = @(Get-Log).Count
    Send-Press $VK_ESCAPE
    Assert-Drawn $start @($page, $bar.Settings) 'Esc on the settings page'
    Wait-Capture { Get-TerminalProblem $fraga 'With the settings page closed' }
    Assert-Reports "$both$both" 'After Ctrl+Shift+L, and the button and the shortcut with the settings page open'
    Write-Host 'OK: Ctrl+Shift+L does the same as the button, and both work while the settings page is open, which takes the colours and stays open; the program gets the reports, and none of the keys.'

    # 4. The config.toml of the user, with the focus back: the window has the
    # mode of the apps of Windows. Its message that the colours changed, while
    # the mode is the same, draws nothing.
    $windows, $other = if (Test-WindowsLight) { $clareira, $fraga } else { $fraga, $clareira }
    [IO.File]::WriteAllText($config, $mine)
    Send-Focus
    Wait-Capture { Get-TerminalProblem $windows 'With mode = "system" and the focus back' }
    Wait-Quiet 400
    $told = if ($windows -eq $clareira) { Get-Report $clareira } else { '' }
    $start = @(Get-Log).Count
    Send-ColorsChanged
    Assert-Nothing $start 'When the colours of Windows changed, and not the mode of its apps'
    Write-Host "OK: with mode = `"system`" in the config.toml of the user, the window has the mode that the apps of Windows have, $(if ($windows -eq $clareira) { 'light' } else { 'dark' }), and draws nothing when Windows tells that its colours changed, and that did not."
    if ($env:GITHUB_ACTIONS -eq 'true') {
        # meiga reads the mode of Windows when Windows tells that its colours
        # changed, and not before.
        $changedWindows = $true
        [Microsoft.Win32.Registry]::SetValue($personalize, 'AppsUseLightTheme', $(if ($windows -eq $clareira) { 0 } else { 1 }), 'DWord')
        $start = @(Get-Log).Count
        Start-Sleep -Milliseconds 500
        Assert-Nothing $start 'Before Windows told that its colours changed'
        Send-ColorsChanged
        $null = Assert-Whole $start 'When the mode of the apps of Windows changed'
        Wait-Capture { Get-TerminalProblem $other 'With the other mode of the apps of Windows' }
        Restore-Windows
        $start = @(Get-Log).Count
        Send-ColorsChanged
        $null = Assert-Whole $start 'When the mode of the apps of Windows changed back'
        Wait-Capture { Get-TerminalProblem $windows 'With the mode of the apps of Windows back' }
        Assert-Config $mine 'The mode of the apps of Windows'
        $told += (Get-Report $other) + (Get-Report $windows)
        Write-Host 'OK: when the mode of the apps of Windows changes, and Windows tells so, the window follows it, in one frame each time, and config.toml stays as it was.'
    }
    else {
        Write-Host 'Not checked here, only on GitHub Actions: that the window follows the mode of the apps of Windows when it changes. The check would change the colours of the user.'
    }

    # 5. In a second tab, the button writes the mode that the window did not
    # have, with the comments of the user as they were, and meiga no longer
    # follows Windows. The first tab, which was not shown, has its colours
    # when a click shows it, and its program got its report.
    Send-Chord 'Ctrl+Shift+T'
    Wait-For { @(Get-Shells).Count -eq 2 } { 'Ctrl+Shift+T did not open a second tab.' }
    Wait-Title 'meiga-mode-2' 'After Ctrl+Shift+T'
    $second = @(Get-Shells | Where-Object ProcessId -NE $first)[0].ProcessId
    $bar = Get-Bar 2
    Wait-Quiet 400
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $bar.Mode)
    $null = Assert-Whole $start 'A click on the button of the mode, with two tabs'
    $changed = $mine.Replace('mode = "system" #', "mode = `"$(if ($other -eq $clareira) { 'light' } else { 'dark' })`" #")
    Assert-Config $changed 'A click on the button of the mode, with two tabs,'
    Wait-Capture { Get-BarProblem $other 'After a click on the button of the mode, with two tabs' }
    $start = @(Get-Log).Count
    Send-ColorsChanged
    Assert-Nothing $start 'When the colours of Windows changed, after the button of the mode'
    Send-Click (Get-TabPoint $bar.Tabs[0])
    Wait-Title 'meiga-mode-1' 'After a click on the first tab'
    Wait-Capture { Get-TerminalProblem $other 'After a click on the first tab' }
    Assert-Reports ($told + (Get-Report $other)) 'After the mode of Windows, and the button with the second tab'
    Write-Host 'OK: from mode = "system", the button writes the other mode, and leaves the comments of the user, and then meiga no longer follows Windows; a tab that was not shown has the new colours when it shows, and its program got its report.'

    # 6. While another program keeps config.toml open and does not let anybody
    # change it, a click on the button shows a message box, and nothing
    # changes. Once it can change, the same click works.
    Wait-Quiet 400
    $locked = [IO.File]::Open($config, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    Send-Click (Get-Middle $bar.Mode)
    $dialog = Get-Dialog
    $wanted = 'config.toml did not change: could not write the file: '
    if (-not $dialog.Text.StartsWith($wanted, [StringComparison]::Ordinal)) {
        throw "With config.toml open in another program, the message box says '$($dialog.Text)' instead of '$wanted…'."
    }
    Close-Dialog $dialog
    Assert-Config $changed 'A click on the button of the mode, with config.toml open in another program,'
    Wait-Capture { Get-TerminalProblem $other 'With config.toml open in another program' }
    $locked.Dispose()
    $locked = $null
    $start = @(Get-Log).Count
    Send-Click (Get-Middle $bar.Mode)
    $null = Assert-Whole $start 'A click on the button of the mode, with config.toml closed'
    $changed = $mine.Replace('mode = "system" #', "mode = `"$(if ($windows -eq $clareira) { 'light' } else { 'dark' })`" #")
    Assert-Config $changed 'A click on the button of the mode, with config.toml closed,'
    Wait-Capture { Get-TerminalProblem $windows 'After a click on the button of the mode, with config.toml closed' }
    Assert-Reports (Get-Report $windows) 'After a click on the button of the mode that could not change config.toml, and another one that could'
    Write-Host 'OK: while another program keeps config.toml open, a click on the button of the mode shows a message box that says that the file did not change, and the file, the colours and what the program knows stay as they were; then the same click works.'

    # 7. Closing the window ends meiga and its programs.
    if (-not $api::PostMessageW($window, $WM_CLOSE, [UIntPtr]::Zero, [IntPtr]::Zero)) {
        throw "Could not ask the window of $exe to close."
    }
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        throw "$exe was still running $TimeoutSeconds s after its window closed."
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0."
    }
    Wait-Ended $first 'The program of the first tab'
    Wait-Ended $second 'The program of the second tab'
    Write-Host 'OK: closing the window ends meiga.exe with exit code 0, and its programs.'
    $passed = $true
}
finally {
    Split-Input
    Restore-Windows
    if ($locked) { $locked.Dispose() }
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
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    if ($passed) {
        Remove-Item -LiteralPath $log, $reports -ErrorAction SilentlyContinue
    }
    else {
        foreach ($file in $log, $reports) {
            if (Test-Path -LiteralPath $file) { Write-Host "Kept $file" }
        }
    }
}
