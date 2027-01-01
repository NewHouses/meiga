<#
.SYNOPSIS
Checks by the pixels of its window that meiga.exe takes the theme and the
gradient that its config.toml chooses, and draws its menus and its tooltips
in their colours.

.DESCRIPTION
For each theme of meiga, the dark ones, fraga, noite, queimada and lousa,
and the light one, clareira, and for fraga with its gradient, starts
meiga.exe with a folder of its own as its %APPDATA%, with a config.toml that
chooses them in its table [appearance] (ADR 0054, ADR 0067), and a program
that writes nothing. Then it reads the pixels that the window has (from its
device context: with PrintWindow, meiga would paint them again), and checks
that:

- the bar has the colour of the window of the theme, darker than its
  background; the margin on the left of the grid, from the top of the
  terminal to its bottom, the background, or the colour of the gradient at
  each row of pixels, from its top colour below the bar to its bottom
  colour in the last row; and the active tab, the background or that top
  colour, with its top corners rounded over the bar;
- the menu of the tab, which the right button opens on the tab, has its
  corners rounded over what is below it, its border, its background and
  the line of its first separator in the colours of the theme, and, on the
  right of its first item, Rename tab, its shortcut, Ctrl+Shift+R, dimmer
  than its text;
- while the pointer of the system stays on the button that opens a tab,
  its tooltip shows below the bar, in the middle of the button, with its
  border, its background and its text in the colours of the theme; and it
  hides once the pointer leaves the window.

Then it checks that meiga.exe ends with exit code 0 when its window closes.

The tooltip needs the pointer of the system: the check puts the window above
the other ones, without activating it, moves the pointer onto the button,
and at the end back where it was. Do not use the computer while it runs. It
needs PowerShell 7 (pwsh) in the PATH, for the program in the terminal.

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

if (-not ('Meiga.Tools.ThemeCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name ThemeCheck -MemberDefinition @'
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
public static extern bool IsZoomed(IntPtr window);

[DllImport("user32.dll")]
public static extern int GetSystemMetricsForDpi(int index, uint dpi);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool ClientToScreen(IntPtr window, ref POINT point);

[DllImport("user32.dll")]
public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetCursorPos(out POINT point);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetCursorPos(int x, int y);

[DllImport("user32.dll")]
public static extern IntPtr WindowFromPoint(POINT point);

[DllImport("user32.dll")]
public static extern IntPtr MonitorFromPoint(POINT point, uint flags);

[DllImport("user32.dll")]
public static extern IntPtr GetAncestor(IntPtr window, uint flags);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool PostMessageW(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);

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
$api = [Meiga.Tools.ThemeCheck]

$WM_MOUSEMOVE = 0x0200
$WM_LBUTTONDOWN = 0x0201
$WM_LBUTTONUP = 0x0202
$WM_RBUTTONDOWN = 0x0204
$WM_RBUTTONUP = 0x0205
$MK_LBUTTON = 1
$MK_RBUTTON = 2
$HWND_TOPMOST = [IntPtr]::new(-1)
$SWP_NOSIZE = 0x0001
$SWP_NOMOVE = 0x0002
$SWP_NOACTIVATE = 0x0010

# The colours of the themes, as crates/meiga-core/src/theme.rs has them: the
# background, the text, and the top and the bottom of the gradient; whether
# it is light; and the colours of the window of lousa, which are written, not
# derived.
$themes = [ordered]@{
    fraga = @{ Background = 0x0f2f2d; Text = 0xeef5f3; Top = 0x174a4a; Bottom = 0x072823 }
    noite = @{ Background = 0x111317; Text = 0xf2f3f5; Top = 0x20232b; Bottom = 0x080c11 }
    queimada = @{ Background = 0x16142b; Text = 0xefedfb; Top = 0x241f43; Bottom = 0x0b0b25 }
    lousa = @{
        Background = 0x16181d; Text = 0xd4d7dd; Top = 0x252831; Bottom = 0x0c1118
        Bar = 0x0e1014; Surface = 0x1c1f25; Border = 0x3a3f49; Line = 0x2b2f37
    }
    clareira = @{ Background = 0xf2f8f5; Text = 0x17312f; Top = 0xffffff; Bottom = 0xe5f6ec; Light = $true }
}
# What the check runs: each theme, and the first one with its gradient.
$runs = @($themes.Keys | ForEach-Object { [pscustomobject]@{ Theme = $_; Gradient = $false } })
$runs += [pscustomobject]@{ Theme = 'fraga'; Gradient = $true }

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

# The colours of the window of $Theme, as Ui::derive and Ui::derive_light
# give them, or as lousa has them.
function Get-Ui($Theme) {
    $background = $Theme.Background
    $text = $Theme.Text
    $dimmer = 89
    if ($Theme.ContainsKey('Bar')) {
        $bar, $surface, $border, $line = $Theme.Bar, $Theme.Surface, $Theme.Border, $Theme.Line
    }
    elseif ($Theme.ContainsKey('Light')) {
        $bar = Get-Mix $background $text 26
        $surface = Get-Mix $background 0xffffff 140
        $border = Get-Mix $background $text 56
        $line = Get-Mix $surface $text 20
        $dimmer = 77
    }
    else {
        $bar = Get-Mix $background 0 102
        $surface = Get-Mix $background $text 13
        $border = Get-Mix $background $text 41
        $line = Get-Mix $background $text 26
    }
    [pscustomobject]@{
        Bar = $bar; Surface = $surface; Border = $border; Line = $line; Text = $text
        Shortcut = Get-Mix $text $surface $dimmer
    }
}

# The colour of the row $Row of a gradient of $Rows rows from $Top to
# $Bottom, as Gradient::at gives it.
function Get-GradientAt([int]$Top, [int]$Bottom, [int]$Row, [int]$Rows) {
    if ($Rows -lt 2) { return $Top }
    $last = $Rows - 1
    $Row = [Math]::Min($Row, $last)
    $color = 0
    foreach ($shift in 16, 8, 0) {
        $a = ($Top -shr $shift) -band 0xFF
        $b = ($Bottom -shr $shift) -band 0xFF
        $color = $color -bor ([int][Math]::Floor(($a * ($last - $Row) + $b * $Row + [Math]::Floor($last / 2)) / $last) -shl $shift)
    }
    $color
}

function Format-Colour([int]$Pixel) { '#{0:x6}' -f $Pixel }

# The sum of the channels of $Pixel: how bright it is.
function Get-Brightness([int]$Pixel) {
    (($Pixel -shr 16) -band 0xFF) + (($Pixel -shr 8) -band 0xFF) + ($Pixel -band 0xFF)
}

# How much $Pixel stands out on the background $Ground: how far its
# brightness is from the one of it, as the text of a dark theme is brighter
# than what is behind it, and the one of a light theme, darker.
function Get-Strength([int]$Pixel, [int]$Ground) {
    [Math]::Abs((Get-Brightness $Pixel) - (Get-Brightness $Ground))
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
    $rect = [Meiga.Tools.ThemeCheck+RECT]::new()
    $corner = [Meiga.Tools.ThemeCheck+POINT]::new()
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

# How much the pixel that stands out the most on the background $Ground does
# (Get-Strength), in the area from ($Left, $Top) to ($Right, $Bottom) of the
# last capture, and how many pixels there are not $Ground.
function Measure-Area([int]$Left, [int]$Top, [int]$Right, [int]$Bottom, [int]$Ground) {
    $strongest = 0
    $ink = 0
    for ($y = $Top; $y -lt $Bottom; $y++) {
        for ($x = $Left; $x -lt $Right; $x++) {
            $pixel = Get-Pixel $x $y
            if ($pixel -eq $Ground) { continue }
            $ink++
            $strongest = [Math]::Max($strongest, (Get-Strength $pixel $Ground))
        }
    }
    [pscustomobject]@{ Strongest = $strongest; Ink = $ink }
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

# Posts a mouse message at the point ($X, $Y) of the client area.
function Send-Mouse([int]$Message, [int]$Keys, [int]$X, [int]$Y) {
    $param = [IntPtr](($X -band 0xFFFF) -bor (($Y -band 0xFFFF) -shl 16))
    if (-not $api::PostMessageW($window, $Message, [IntPtr]$Keys, $param)) {
        throw "PostMessageW failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# The point of the screen of the point ($X, $Y) of the client area.
function Get-OnScreen([int]$X, [int]$Y) {
    $point = [Meiga.Tools.ThemeCheck+POINT]::new()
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
# the others (HWND_TOPMOST) needs no activation; it closes before the next
# run.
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
# it. The moves that Windows makes at its place would reach the window.
# Without a pointer, there is nothing to move.
function Move-Out {
    if ($null -eq $pointer) { return }
    $rect = [Meiga.Tools.ThemeCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect)) {
        throw "Could not read where the window of $exe is."
    }
    $middleX = [int][Math]::Floor(($rect.Left + $rect.Right) / 2)
    $middleY = [int][Math]::Floor(($rect.Top + $rect.Bottom) / 2)
    foreach ($place in @($middleX, ($rect.Top - 20)), @(($rect.Left - 20), $middleY),
        @(($rect.Right + 20), $middleY), @($middleX, ($rect.Bottom + 20))) {
        $point = [Meiga.Tools.ThemeCheck+POINT]::new()
        $point.X, $point.Y = $place
        # MONITOR_DEFAULTTONULL: zero out of the monitors.
        if ($api::MonitorFromPoint($point, 0) -eq [IntPtr]::Zero) { continue }
        if ($api::GetAncestor($api::WindowFromPoint($point), 2) -eq $window) { continue }
        if ($api::SetCursorPos($point.X, $point.Y)) { return }
    }
    throw "There is no place on a monitor next to the window of $exe for the pointer."
}

# What is wrong with the bar, the margin on the left of the grid and the
# active tab in the last capture, or nothing.
function Get-WindowProblem {
    # The room to drag the window, between the buttons of the bar and the
    # ones of the mode and of the settings, which go before the ones of the
    # window.
    $x = $client.Right - 3 * (Get-Scaled 46) - 2 * ((Get-Scaled 28) + (Get-Scaled 4)) - (Get-Scaled 20)
    $pixel = Get-Pixel $x ([Math]::Floor($barHeight / 2))
    if ($pixel -ne $ui.Bar) {
        return "The bar is $(Format-Colour $pixel) at ($x, $([Math]::Floor($barHeight / 2))), instead of $(Format-Colour $ui.Bar)."
    }
    foreach ($y in $barHeight, ($barHeight + [Math]::Floor($view / 2)), ($client.Bottom - 1)) {
        $expected = Get-Ground $y
        $pixel = Get-Pixel 1 $y
        if ($pixel -ne $expected) {
            return "The margin on the left of the grid is $(Format-Colour $pixel) at (1, $y), instead of $(Format-Colour $expected)."
        }
    }
    # Near its bottom, away from its title; and its top-left corner, rounded
    # over the bar.
    $pixel = Get-Pixel ($lead + (Get-Scaled 3)) ($barHeight - 2)
    if ($pixel -ne $tabColour) {
        return "The active tab is $(Format-Colour $pixel) instead of $(Format-Colour $tabColour)."
    }
    $pixel = Get-Pixel $lead $tabTop
    if ($pixel -eq $tabColour) {
        return "The top-left corner of the active tab, at ($lead, $tabTop), is not rounded: it has the colour of the tab."
    }
    $null
}

# The colour of the default background of the terminal at the row $Y of the
# window: the background of the theme, or the one of the gradient there.
function Get-Ground([int]$Y) {
    if ($gradient) { Get-GradientAt $theme.Top $theme.Bottom ($Y - $barHeight) $view } else { $theme.Background }
}

# The menu of the tab, open at ($menuLeft, $menuTop): what is wrong with it
# in the last capture, or nothing.
function Get-MenuProblem {
    $border = Get-Scaled 1
    $radius = Get-Scaled 8
    $pixel = Get-Pixel ($menuLeft + $radius + 2) $menuTop
    if ($pixel -ne $ui.Border) {
        return "The top of the menu is $(Format-Colour $pixel) instead of the border, $(Format-Colour $ui.Border)."
    }
    $pixel = Get-Pixel $menuLeft $menuTop
    if ($pixel -eq $ui.Border) { return 'The top-left corner of the menu is not rounded: it has the colour of the border.' }
    $pixel = Get-Pixel ($menuLeft + $border + 1) ($menuTop + $radius + 2)
    if ($pixel -ne $ui.Surface) {
        return "The menu is $(Format-Colour $pixel) inside its border, instead of $(Format-Colour $ui.Surface)."
    }
    # The line of the first separator, after three items, from border to
    # border: the menu is as wide as it.
    $item = (Get-Scaled 28) + 2 * (Get-Scaled 2)
    $first = $menuTop + $border + (Get-Scaled 2)
    $lineY = $first + 3 * $item + (Get-Scaled 1)
    $x = $menuLeft + $border
    if ((Get-Pixel $x $lineY) -ne $ui.Line) {
        return "The first separator of the menu is $(Format-Colour (Get-Pixel $x $lineY)) instead of $(Format-Colour $ui.Line)."
    }
    while ($x -lt $shotWidth - 1 -and (Get-Pixel $x $lineY) -eq $ui.Line) { $x++ }
    $right = $x + $border
    # The first item, Rename tab: its text on the left half of the menu, and
    # its shortcut on the right half, before the room of the chevrons, dimmer
    # than the text, without a pixel that stands out more than its colour.
    $top = $first + (Get-Scaled 2)
    $bottom = $top + (Get-Scaled 28)
    $middle = [Math]::Floor(($menuLeft + $right) / 2)
    $textLeft = $menuLeft + $border + (Get-Scaled 4) + (Get-Scaled 11)
    $chordRight = $right - $border - (Get-Scaled 4) - (Get-Scaled 11) - (Get-Scaled 16)
    $label = Measure-Area $textLeft $top $middle $bottom $ui.Surface
    $chord = Measure-Area $middle $top $chordRight $bottom $ui.Surface
    $dim = Get-Strength $ui.Shortcut $ui.Surface
    if ($chord.Ink -eq 0) { return 'The first item of the menu, Rename tab, shows no shortcut on its right.' }
    if ($chord.Strongest -gt $dim + 3) {
        return "The shortcut of Rename tab stands out more ($($chord.Strongest)) than the colour of the shortcuts, $(Format-Colour $ui.Shortcut) ($dim)."
    }
    if ($label.Strongest -le $dim + 20) {
        return "The text of Rename tab ($($label.Strongest)) does not stand out more than its shortcut ($dim)."
    }
    $null
}

# The tooltip of the button that opens a tab, below the bar, in the middle
# of the button: what is wrong with it in the last capture, or nothing.
function Get-TipProblem {
    $pixel = Get-Pixel $newX $tipTop
    if ($pixel -ne $ui.Border) {
        return "The tooltip of the button that opens a tab does not show: ($newX, $tipTop) is $(Format-Colour $pixel) instead of its border, $(Format-Colour $ui.Border)."
    }
    $pixel = Get-Pixel $newX ($tipTop + (Get-Scaled 1) + 1)
    if ($pixel -ne $ui.Surface) {
        return "The tooltip is $(Format-Colour $pixel) inside its border, instead of $(Format-Colour $ui.Surface)."
    }
    # Its text, New tab (Ctrl+Shift+T), in the colour of the text: it stands
    # out more than the shortcuts of the menus.
    $top = $tipTop + (Get-Scaled 5)
    $text = Measure-Area ($newX - (Get-Scaled 40)) $top ($newX + (Get-Scaled 40)) ($top + (Get-Scaled 12)) $ui.Surface
    if ($text.Strongest -le (Get-Strength $ui.Shortcut $ui.Surface)) {
        return "The tooltip has no text in the colour of the text ($($text.Strongest))."
    }
    $null
}

# The tooltip hid: below the bar there is the terminal again.
function Get-NoTipProblem {
    $pixel = Get-Pixel $newX $tipTop
    $expected = Get-Ground $tipTop
    if ($pixel -ne $expected) {
        return "The tooltip did not hide when the pointer left the window: ($newX, $tipTop) is $(Format-Colour $pixel) instead of $(Format-Colour $expected)."
    }
    $null
}

$name = "meiga-check-theme-$PID"
# meiga reads its configuration from %APPDATA%\meiga\config.toml, and saves
# its session in %LOCALAPPDATA%\meiga\session.toml (ADR 0049), and restores
# it (ADR 0050): folders of its own keep the ones of the user as they are.
$appdata = Join-Path ([IO.Path]::GetTempPath()) "$name-appdata"
$null = New-Item -ItemType Directory -Force -Path (Join-Path $appdata 'meiga')
$localappdata = Join-Path ([IO.Path]::GetTempPath()) "$name-local"
$null = New-Item -ItemType Directory -Force -Path $localappdata

# As per monitor (v2), as meiga, this thread sees the pixels of the window as
# they are on the screen.
$previousDpi = $api::SetThreadDpiAwarenessContext([IntPtr]::new(-4))
$process = $null
$window = [IntPtr]::Zero
$shot = $null
$shotWidth = 0
# Where the pointer of the system is, to put it back at the end; or nothing
# if Windows does not let a program read it, as with the client of the
# Remote Desktop minimized: then the check cannot show the tooltips.
$pointer = [Meiga.Tools.ThemeCheck+POINT]::new()
if (-not $api::GetCursorPos([ref]$pointer)) { $pointer = $null }
try {
    foreach ($run in $runs) {
        $theme = $themes[$run.Theme]
        $gradient = $run.Gradient
        $ui = Get-Ui $theme
        $label = if ($gradient) { "$($run.Theme) with its gradient" } else { $run.Theme }
        $mode, $key = if ($theme.ContainsKey('Light')) { 'light', 'light_theme' } else { 'dark', 'theme' }
        $config = "[appearance]`nmode = `"$mode`"`n$key = `"$($run.Theme)`"`ngradient = $($gradient.ToString().ToLowerInvariant())`n"
        [IO.File]::WriteAllText((Join-Path $appdata 'meiga\config.toml'), $config)
        # Without the session that the meiga before saved, which this one
        # would restore.
        Remove-Item -LiteralPath $localappdata -Recurse -Force -ErrorAction SilentlyContinue
        $null = New-Item -ItemType Directory -Force -Path $localappdata
        $info = [Diagnostics.ProcessStartInfo]::new($Path)
        $info.UseShellExecute = $false
        $info.Environment['APPDATA'] = $appdata
        $info.Environment['LOCALAPPDATA'] = $localappdata
        foreach ($argument in 'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive', '-Command', 'while ($true) { Start-Sleep -Seconds 1 }') {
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
        # Nothing of the window under the pointer of the system.
        Move-Out
        $dpi = $api::GetDpiForWindow($window)
        $client = [Meiga.Tools.ThemeCheck+RECT]::new()
        if (-not $api::GetClientRect($window, [ref]$client)) { throw "Could not read the size of the window of $exe." }
        $band = Get-Band
        $barHeight = $band + (Get-Scaled 32)
        $view = $client.Bottom - $barHeight
        # The bar, as crates/meiga-core/src/ui/tabbar.rs places it: the button
        # of the explorer, with a gap on each side; the tab, from the band
        # and a gap, 240 pixels wide at a scale of 100 %; and after it and a
        # gap, the button that opens a tab, a square of 28.
        $gap = Get-Scaled 4
        $lead = 2 * $gap + (Get-Scaled 28)
        $tabTop = $band + $gap
        $tabColour = if ($gradient) { $theme.Top } else { $theme.Background }
        $newX = $lead + (Get-Scaled 240) + $gap + (Get-Scaled 14)
        $newY = $tabTop + (Get-Scaled 14)
        $tipTop = $barHeight + $gap

        Wait-Capture { Get-WindowProblem }
        Write-Host "OK: $label`: the bar, the margins and the active tab have the colours of the theme, and the top corners of the tab are rounded."

        # The menu of the tab: the right button goes down and up on its
        # title, and the menu opens there. A button that goes down outside
        # it closes it, and does nothing else.
        $menuLeft = $lead + (Get-Scaled 30)
        $menuTop = $newY
        Send-Mouse $WM_MOUSEMOVE 0 $menuLeft $menuTop
        Send-Mouse $WM_RBUTTONDOWN $MK_RBUTTON $menuLeft $menuTop
        Send-Mouse $WM_RBUTTONUP 0 $menuLeft $menuTop
        Wait-Capture { Get-MenuProblem }
        $farX = $client.Right - (Get-Scaled 40)
        $farY = $client.Bottom - (Get-Scaled 40)
        Send-Mouse $WM_LBUTTONDOWN $MK_LBUTTON $farX $farY
        Send-Mouse $WM_LBUTTONUP 0 $farX $farY
        $lineY = $menuTop + (Get-Scaled 1) + (Get-Scaled 2) + 3 * ((Get-Scaled 28) + 2 * (Get-Scaled 2)) + (Get-Scaled 1)
        Wait-Capture {
            $pixel = Get-Pixel ($menuLeft + 1) $lineY
            if ($pixel -ne (Get-Ground $lineY)) { "The menu of the tab did not close: ($($menuLeft + 1), $lineY) is $(Format-Colour $pixel)." }
        }
        Write-Host "OK: $label`: the menu of the tab has its corners rounded and the colours of the theme, and the shortcut of Rename tab, dimmer than its text."

        # The tooltip, while the pointer of the system stays on the button.
        if ($null -ne $pointer) {
            Wait-Capture { Get-NoTipProblem }
            Set-OnTop
            Set-Pointer $newX $newY
            Wait-Capture { Get-TipProblem }
            Move-Out
            Wait-Capture { Get-NoTipProblem }
            Write-Host "OK: $label`: the tooltip of the button that opens a tab shows below the bar while the pointer stays on it, and hides when it leaves."
        }

        if (-not $process.CloseMainWindow()) {
            throw "Could not ask the window of $exe to close."
        }
        if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
            throw "$exe was still running $TimeoutSeconds s after its window was asked to close."
        }
        if ($process.ExitCode -ne 0) {
            throw "$exe ended with exit code $($process.ExitCode) instead of 0."
        }
        Write-Host "OK: $label`: it ends with exit code 0 when its window closes."
        $process.Dispose()
        $process = $null
    }
    if ($null -eq $pointer) {
        throw 'Could not check the tooltips: they need the pointer of the system, which Windows does not let a program read nor move, as with the client of the Remote Desktop minimized. Run the check again with it on the screen.'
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
    Remove-Item -LiteralPath $appdata, $localappdata -Recurse -Force -ErrorAction SilentlyContinue
}
