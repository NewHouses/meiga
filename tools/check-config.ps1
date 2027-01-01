<#
.SYNOPSIS
Checks that meiga.exe takes config.toml again when its window gets the focus
back: the theme and the font in the pixels, a shortcut, the message boxes of
its problems, and the file that Ctrl+Shift+Comma creates and opens.

.DESCRIPTION
Starts meiga.exe with an APPDATA and a LOCALAPPDATA of its own, without a
config.toml, and a program that writes a full block in the first cell and
waits. Each step writes config.toml, and the check gives the window the
focus again, as the system does: it posts WM_KILLFOCUS and WM_SETFOCUS. It
reads the pixels that the window has (from its device context: with
PrintWindow, meiga would paint them again), and measures the height of the
block, which meiga draws filling its cell. It checks that (subphase 8.4):

- without the file, the bar, the margin and the block have the colours of
  fraga, the theme by default;
- a file with an own theme of [[themes]], chosen by its name in
  [appearance], and the size 24, gives the margin its background, the bar
  the colour that meiga derives from it, and the block its text, twice as
  high; and a shortcut of [shortcuts], Ctrl+Shift+Y for new_tab, opens a
  tab;
- a file that is not TOML shows a message box that says that meiga keeps
  the configuration that it had, which it does; and the same file, with the
  focus again, shows no box;
- a file with a wrong value, a theme that is not there and a font that is
  not installed shows a message box with each problem, with its line and
  its column, and the font that meiga uses instead; the rest has its
  default value, fraga and 12 points;
- without the file, Ctrl+Shift+Comma creates it, with its folder, with the
  example of meiga (crates/meiga-core/src/config.example.toml), and opens
  it: a window with config.toml in its title shows, which the check closes
  if it is a Notepad that started for it; and the example, read again,
  shows no box.

Then it checks that meiga.exe ends with exit code 0 when its window closes.

It types the keys as check-shortcuts.ps1 does: it posts their messages while
the thread of the window is suspended, with the key state that they need.
Do not use the computer while it runs: Notepad, or the program that Windows
associates with .toml, opens config.toml. It needs PowerShell 7 (pwsh) in
the PATH, for the program in the terminal.

.PARAMETER Path
The executable to check. Defaults to target\release\meiga.exe.

.PARAMETER TimeoutSeconds
How long to wait for the window, for what it shows, and for the process to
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
# The example that meiga writes, as the repository has it.
$example = [IO.File]::ReadAllText((Join-Path $PSScriptRoot '..\crates\meiga-core\src\config.example.toml')).Replace("`r`n", "`n")

if (-not ('Meiga.Tools.ConfigCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name ConfigCheck -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct RECT { public int Left, Top, Right, Bottom; }

[StructLayout(LayoutKind.Sequential)]
public struct POINT { public int X, Y; }

[StructLayout(LayoutKind.Sequential)]
public struct MSG { public IntPtr hwnd; public uint message; public UIntPtr wParam; public IntPtr lParam; public uint time; public int x, y; }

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
static extern bool EnumWindows(EnumProc callback, IntPtr parameter);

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
// reads the posted messages first. The thread of the window gets `state` as
// its key state, which this thread shares: the key state changes as the
// thread reads its input, so it is set while the thread is suspended, for
// the keys of the messages.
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
            if (!SetKeyboardState(state)) throw new System.ComponentModel.Win32Exception();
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
$api = [Meiga.Tools.ConfigCheck]

$WM_SETFOCUS = 0x0007
$WM_KILLFOCUS = 0x0008
$WM_CLOSE = 0x0010
$WM_COMMAND = 0x0111
$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$MAPVK_VK_TO_VSC = 0
$GW_OWNER = 4
# The console of each tab: the one of the ConPTY of meiga, or the one of
# Windows if the ConPTY is not next to meiga.exe.
$consoles = 'OpenConsole.exe', 'conhost.exe'
# The modifier keys of the chords: the key whose messages go down and up,
# and the keys that it sets down in the key state.
$chordKeys = @{
    Ctrl = @{ Code = 0x11; Down = 0x11, 0xA2 }
    Shift = @{ Code = 0x10; Down = 0x10, 0xA0 }
}

# fraga, the theme by default, as crates/meiga-core/src/theme.rs has it: its
# background and its text. And the own theme of the check.
$fraga = @{ Background = 0x0f2f2d; Text = 0xeef5f3 }
$pez = @{ Background = 0x102030; Text = 0xe0e8f0 }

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

function Format-Colour([int]$Pixel) { '#{0:x6}' -f $Pixel }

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
    $rect = [Meiga.Tools.ConfigCheck+RECT]::new()
    $corner = [Meiga.Tools.ConfigCheck+POINT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect) -or -not $api::ClientToScreen($window, [ref]$corner)) {
        throw "Could not read where the window of $exe is."
    }
    if ($corner.Y -ne $rect.Top) { return 0 }
    # SM_CXPADDEDBORDER and SM_CYSIZEFRAME.
    $api::GetSystemMetricsForDpi(92, $dpi) + $api::GetSystemMetricsForDpi(33, $dpi)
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
        $script:shotHeight = $height
        if ($shot) {
            $found = & $Problem
            if (-not $found) { return }
        }
        if ([DateTime]::UtcNow -gt $deadline) { throw $found }
        Start-Sleep -Milliseconds 50
    }
}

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

# The height of the block in the first cell of the grid, in the colour
# $Text, at its left edge: the rows of pixels of that colour from the top of
# the grid. Zero if the first one is not.
function Get-BlockHeight([int]$Text) {
    $x = $margin + 1
    $y = $barHeight + $margin
    $height = 0
    while ($y + $height -lt $shotHeight -and (Get-Pixel $x ($y + $height)) -eq $Text) { $height++ }
    $height
}

# What is wrong with the colours of $Theme in the last capture, or nothing:
# the bar, between its buttons and the one of the mode, the colour that meiga
# derives from the background, as Ui::derive does; the margin on the left of
# the grid, the background; and the block, the text.
function Get-ThemeProblem($Theme, [string]$Name) {
    $bar = Get-Mix $Theme.Background 0 102
    # The buttons of the window, and the ones of the settings and of the
    # mode, with their gaps.
    $x = $client.Right - 3 * (Get-Scaled 46) - 2 * ((Get-Scaled 28) + (Get-Scaled 4)) - (Get-Scaled 20)
    $y = [Math]::Floor($barHeight / 2)
    $pixel = Get-Pixel $x $y
    if ($pixel -ne $bar) {
        return "With $Name, the bar is $(Format-Colour $pixel) at ($x, $y), instead of $(Format-Colour $bar)."
    }
    $y = $barHeight + [Math]::Floor(($client.Bottom - $barHeight) / 2)
    $pixel = Get-Pixel 1 $y
    if ($pixel -ne $Theme.Background) {
        return "With $Name, the margin on the left of the grid is $(Format-Colour $pixel) at (1, $y), instead of $(Format-Colour $Theme.Background)."
    }
    if ((Get-BlockHeight $Theme.Text) -eq 0) {
        $pixel = Get-Pixel ($margin + 1) ($barHeight + $margin)
        return "With $Name, the block in the first cell is $(Format-Colour $pixel) instead of $(Format-Colour $Theme.Text)."
    }
    $null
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

# Writes $Text in config.toml, as an editor saves it.
function Set-Config([string]$Text) {
    [IO.File]::WriteAllText($config, $Text)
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

# Checks that the window shows no message box for a while.
function Assert-NoDialog([string]$What) {
    Start-Sleep -Milliseconds 500
    $dialogs = @($api::DialogsOf($thread))
    if ($dialogs.Count -gt 0) {
        throw "$What, the window showed a message box: $($api::MessageOf($dialogs[0]))"
    }
}

# Shares the input of this thread with the one of the window, whose key
# state Send-Chord sets: SetKeyboardState sets the key state of the thread
# that calls it. This thread needs a message queue, which PeekMessageW
# creates.
function Join-Input {
    $message = [Meiga.Tools.ConfigCheck+MSG]::new()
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
    $scan = $api::MapVirtualKeyExW($Code, $MAPVK_VK_TO_VSC, $layout)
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

# Types $Chord, such as "Ctrl+Shift+Y" or "Ctrl+Shift+OemComma", as a
# keyboard does: its modifier keys go down, its key goes down and up, and its
# modifier keys go up, the other way round. The thread of the window gets the
# key state of the chord while it reads them (see PostAll).
function Send-Chord([string]$Chord) {
    $parts = $Chord -split '\+'
    $modifiers = @(foreach ($part in ($parts | Select-Object -SkipLast 1)) { $chordKeys[$part] })
    $key = $parts[-1]
    $code = if ($key -cmatch '^[0-9A-Z]$') { [int][char]$key } else { [int][ConsoleKey]$key }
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

# The programs of the tabs: the processes that meiga started, but for the
# consoles.
function Get-Shells {
    @(Get-CimInstance Win32_Process -Filter "ParentProcessId = $($process.Id)" |
            Where-Object { $_.Name -notin $consoles -and $_.CreationDate -ge $started })
}

$name = "meiga-check-config-$PID"
$work = Join-Path ([IO.Path]::GetTempPath()) $name
$appdata = Join-Path $work 'appdata'
$localappdata = Join-Path $work 'local'
# Where meiga reads its configuration: its folder is not there yet, as for a
# new user.
$config = Join-Path $appdata 'meiga\config.toml'
$null = New-Item -ItemType Directory -Force -Path $appdata, $localappdata
# The program of the tabs: a full block in the first cell, without the
# cursor, which meiga draws filling the cell.
$block = Join-Path $work 'block.ps1'
Set-Content -LiteralPath $block -Encoding utf8NoBOM -Value @'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
[Console]::Out.Write("$([char]27)[?25l$([char]27)[2J$([char]27)[H$([char]0x2588)")
while ($true) { Start-Sleep -Seconds 1 }
'@
$blockCommand = 'pwsh -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "%MEIGA_CHECK_WORK%\block.ps1"'

# As per monitor (v2), as meiga, this thread sees the pixels of the window as
# they are on the screen.
$previousDpi = $api::SetThreadDpiAwarenessContext([IntPtr]::new(-4))
$process = $null
$window = [IntPtr]::Zero
$shot = $null
$shotWidth = 0
$shotHeight = 0
$attached = $false
$editors = @()
try {
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.WorkingDirectory = $work
    $info.Environment['APPDATA'] = $appdata
    $info.Environment['LOCALAPPDATA'] = $localappdata
    $info.Environment['MEIGA_CHECK_WORK'] = $work
    foreach ($argument in 'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', $block) {
        $info.ArgumentList.Add($argument)
    }
    $process = [Diagnostics.Process]::Start($info)
    $started = $process.StartTime
    Wait-For { $api::WindowOf($process.Id, 'meiga') -ne [IntPtr]::Zero } { "$exe did not open its window." }
    $window = $api::WindowOf($process.Id, 'meiga')
    $processId = [uint32]0
    $thread = $api::GetWindowThreadProcessId($window, [ref]$processId)
    $layout = $api::GetKeyboardLayout($thread)
    $dpi = $api::GetDpiForWindow($window)
    $client = [Meiga.Tools.ConfigCheck+RECT]::new()
    if (-not $api::GetClientRect($window, [ref]$client)) { throw "Could not read the size of the window of $exe." }
    $barHeight = (Get-Band) + (Get-Scaled 32)
    $margin = Get-Scaled 8

    # 1. Without config.toml: fraga, and the block of 12 points.
    Wait-Capture { Get-ThemeProblem $fraga 'no config.toml' }
    $small = Get-BlockHeight $fraga.Text
    Write-Host "OK: without config.toml, the bar, the margin and the block have the colours of fraga; the block is $small pixels high."

    # 2. An own theme, the size 24, and a shortcut: the window takes them
    # when it gets the focus back. New tabs run the block too.
    $null = New-Item -ItemType Directory -Force -Path (Split-Path $config)
    Set-Config @"
default_profile = "Block"

[appearance]
theme = "Pez"
size = 24

[shortcuts]
"ctrl+shift+y" = "new_tab"

[[profiles]]
name = "Block"
command = '$blockCommand'

[[themes]]
name = "pez"
background = "$(Format-Colour $pez.Background)"
foreground = "$(Format-Colour $pez.Text)"
"@
    Send-Focus
    Wait-Capture {
        $problem = Get-ThemeProblem $pez 'the own theme of [[themes]]'
        if ($problem) { return $problem }
        $big = Get-BlockHeight $pez.Text
        if ($big -lt 1.8 * $small -or $big -gt 2.2 * $small) {
            return "With the size 24, the block is $big pixels high, instead of about twice $small."
        }
        $null
    }
    Assert-NoDialog 'With the own theme'
    Write-Host 'OK: with the focus back, the window takes the own theme of [[themes]], in the bar, the margin and the text, and the size 24, which makes the block twice as high.'
    Join-Input
    $before = @(Get-Shells).Count
    Send-Chord 'Ctrl+Shift+Y'
    Wait-For { @(Get-Shells).Count -gt $before } { 'Ctrl+Shift+Y, new_tab in [shortcuts], did not open a tab.' }
    # Back to the first tab, with the block.
    Send-Chord 'Ctrl+1'
    Wait-Capture { Get-ThemeProblem $pez 'the own theme, in the first tab again' }
    Write-Host 'OK: Ctrl+Shift+Y, which the new [shortcuts] gives to new_tab, opens a tab.'

    # 3. A file that is not TOML: the configuration of before stays, and the
    # box says so, once.
    Set-Config "theme = `n"
    Send-Focus
    $dialog = Get-Dialog
    $head = "There are errors in $($config):`n`n"
    $tail = "`n`nmeiga ignored the file, and keeps the configuration it had."
    if (-not $dialog.Text.StartsWith($head, [StringComparison]::Ordinal) -or -not $dialog.Text.EndsWith($tail, [StringComparison]::Ordinal)) {
        throw "The message box of a file that is not TOML says:`n$($dialog.Text)"
    }
    Close-Dialog $dialog
    Wait-Capture { Get-ThemeProblem $pez 'a file that is not TOML' }
    Send-Focus
    Assert-NoDialog 'With the same file that is not TOML, and the focus again'
    Write-Host 'OK: a file that is not TOML keeps the configuration of before, and a message box says so, once.'

    # 4. A wrong value, a theme that is not there and a font that is not
    # installed: each one with its place, and the rest by default.
    Set-Config "max_fps = 45`n[appearance]`ntheme = `"pez`"`nfont = `"No Font of meiga`"`n"
    Send-Focus
    $dialog = Get-Dialog
    $pattern = '^' + [regex]::Escape("There are errors in $($config):`n`n" +
        "Line 1, column 11: ``max_fps`` has to be `"auto`", 30 or 60, not 45`n" +
        "Line 3, column 9: ``pez`` is not a theme: fraga, noite, queimada or lousa`n" +
        "Line 4, column 8: ``No Font of meiga`` is not installed: meiga uses ") +
        '(Cascadia Mono|Consolas)' + [regex]::Escape("`n`nmeiga ignored them, and uses its default values instead.") + '$'
    if ($dialog.Text -cnotmatch $pattern) {
        throw "The message box of the problems says:`n$($dialog.Text)"
    }
    Close-Dialog $dialog
    Wait-Capture {
        $problem = Get-ThemeProblem $fraga 'a theme that is not there'
        if ($problem) { return $problem }
        $height = Get-BlockHeight $fraga.Text
        if ($height -ne $small) { return "Back to 12 points, the block is $height pixels high instead of $small." }
        $null
    }
    Write-Host 'OK: a message box tells each problem, with its line and its column, and the font that meiga uses instead; the rest has its default value: fraga, at 12 points.'

    # 5. Without the file, Ctrl+Shift+Comma creates it with the example, and
    # opens it: in a window that was not there.
    Remove-Item -LiteralPath (Split-Path $config) -Recurse -Force
    Send-Focus
    Assert-NoDialog 'Without config.toml'
    $known = @($api::WindowsWith('config.toml'))
    $opened = Get-Date
    Send-Chord 'Ctrl+Shift+OemComma'
    Wait-For { Test-Path -LiteralPath $config } { 'Ctrl+Shift+Comma did not create config.toml.' }
    # The window before the text: a Notepad that started for the check
    # closes also when the text is not the example.
    $new = { @($api::WindowsWith('config.toml') | Where-Object { $_ -notin $known }) }
    Wait-For { @(& $new).Count -gt 0 } { 'Ctrl+Shift+Comma did not open config.toml in a window.' }
    foreach ($editor in & $new) {
        $owner = [uint32]0
        $null = $api::GetWindowThreadProcessId($editor, [ref]$owner)
        $program = Get-Process -Id $owner -ErrorAction Ignore
        # Only a Notepad that started for the check closes: not a window
        # of the user.
        if ($program -and $program.ProcessName -eq 'notepad' -and $program.StartTime -ge $opened.AddSeconds(-1)) {
            $editors += $editor
            $null = $api::PostMessageW($editor, $WM_CLOSE, [UIntPtr]::Zero, [IntPtr]::Zero)
        }
        else {
            $what = if ($program) { $program.ProcessName } else { "process $owner" }
            Write-Host "config.toml opened in a window of $what, which the check leaves open: close it."
        }
    }
    $text = ''
    Wait-For {
        $script:text = try { [IO.File]::ReadAllText($config) } catch { '' }
        $text -ceq $example
    } { "Ctrl+Shift+Comma created config.toml with another text:`n$text" }
    Send-Focus
    Wait-Capture { Get-ThemeProblem $fraga 'the example' }
    Assert-NoDialog 'With the example'
    Write-Host 'OK: without config.toml, Ctrl+Shift+Comma creates it, with its folder, with the example of meiga, and opens it; the example changes nothing.'

    Split-Input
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
}
finally {
    Split-Input
    if ($process -and -not $process.HasExited) {
        # With the programs of its tabs, and their consoles.
        try { $process.Kill($true) }
        catch { Write-Host "Could not end $exe and the programs of its tabs: $($_.Exception.Message)" }
    }
    if ($process) { $process.Dispose() }
    foreach ($editor in $editors) {
        if ($api::IsWindow($editor)) { $null = $api::PostMessageW($editor, $WM_CLOSE, [UIntPtr]::Zero, [IntPtr]::Zero) }
    }
    $null = $api::SetThreadDpiAwarenessContext($previousDpi)
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
