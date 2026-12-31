<#
.SYNOPSIS
Checks by the pixels of its window that meiga.exe draws the box drawing,
block and Powerline characters without gaps between their cells.

.DESCRIPTION
Starts meiga.exe with a PowerShell script in its terminal, which asks the
terminal for the size of its text area in pixels, writes seven known rows
in colours of its own, and puts a known title in the window. Then the check
reads the pixels that the window has (from its device context: with
PrintWindow, meiga would paint them again), and checks that (ADR 0053):

- the light, heavy and double lines meet from cell to cell, also through
  their junctions, and from row to row, without a gap: a box with a cross,
  four rows of vertical lines, a heavy line and two double ones;
- the rounded corners end on the lines of their neighbours;
- the full blocks fill their cells, two rows of five without a seam, and the
  upper and lower halves meet in the middle of their cells;
- the shades are uniform, a quarter, a half and three quarters of the way
  from the background to the colour of the text;
- the separators of Powerline join their segments of colour without a gap:
  two triangles, which the font of the cells does not have, and two half
  circles.

Then it checks that meiga.exe ends with exit code 0 when its window
closes. The window does not need the focus. It needs PowerShell 7 (pwsh) in
the PATH, for the script in the terminal; and the ConPTY of meiga next to
meiga.exe, which tools\package.ps1 copies there.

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

if (-not ('Meiga.Tools.BoxesCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name BoxesCheck -MemberDefinition @'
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
$api = [Meiga.Tools.BoxesCheck]

# The script in the terminal. It asks for the size of the text area in
# pixels (CSI 14 t), as tools\check-mouse.ps1, hides the cursor, writes the
# rows, and puts a known title in the window. The characters are escapes,
# `u{...}, which PowerShell 7 reads in double quotes.
$program = @'
param([string]$Log)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
function Write-Log([string]$Line) { [IO.File]::AppendAllText($Log, "$Line`n") }
# The answers come as keys, which the script reads until the one of the
# attributes of the terminal (DA1), which always comes.
[Console]::Write("`e[14t`e[c")
$answer = [Text.StringBuilder]::new()
$deadline = [DateTime]::UtcNow.AddSeconds(10)
while ($answer.ToString() -notmatch '\x1b\[\?[0-9;]*c' -and [DateTime]::UtcNow -lt $deadline) {
    if ([Console]::KeyAvailable) { $null = $answer.Append([Console]::ReadKey($true).KeyChar) }
    else { [Threading.Thread]::Sleep(5) }
}
$pixels = if ($answer.ToString() -match '\x1b\[4;(\d+);(\d+)t') { " $($Matches[1]) $($Matches[2])" } else { '' }
Write-Log "size $([Console]::WindowWidth) $([Console]::WindowHeight)$pixels"
# White on black, and back to the colours of the terminal.
$w = "`e[38;2;255;255;255;48;2;0;0;0m"
$r = "`e[0m"
$h = "`u{2500}"
[Console]::Write("`e[?25l")
# 0: a box with a cross in columns 0-6, a rounded one in 8-13 and a double
# one in 15-20; and their rows 1 to 4.
[Console]::Write("$w`u{250C}$h$h`u{252C}$h$h`u{2510}$r $w`u{256D}$h$h$h$h`u{256E}$r $w`u{2554}`u{2550}`u{2550}`u{2550}`u{2550}`u{2557}$r`r`n")
[Console]::Write("$w`u{2502}  `u{2502}  `u{2502}$r $w`u{2502}    `u{2502}$r $w`u{2551}    `u{2551}$r`r`n")
[Console]::Write("$w`u{251C}$h$h`u{253C}$h$h`u{2524}$r $w`u{2570}$h$h$h$h`u{256F}$r $w`u{255A}`u{2550}`u{2550}`u{2550}`u{2550}`u{255D}$r`r`n")
# 3 and 4: full blocks in columns 8-12, and upper and lower halves in 15-19.
[Console]::Write("$w`u{2502}  `u{2502}  `u{2502}$r $w$("`u{2588}" * 5)$r  $w$("`u{2580}" * 5)$r`r`n")
[Console]::Write("$w`u{2514}$h$h`u{2534}$h$h`u{2518}$r $w$("`u{2588}" * 5)$r  $w$("`u{2584}" * 5)$r`r`n")
# 5: the three shades in columns 0-2, and a heavy line in 4-9.
[Console]::Write("$w`u{2591}`u{2592}`u{2593}$r $w$("`u{2501}" * 6)$r`r`n")
# 6: Powerline: blue in column 0, a triangle from blue to red in 1, red in
# 2, a triangle from red to black in 3; and a green segment with round ends
# on black, in 7-9.
[Console]::Write("`e[48;2;0;0;255m `e[38;2;0;0;255;48;2;255;0;0m`u{E0B0}`e[48;2;255;0;0m `e[38;2;255;0;0;48;2;0;0;0m`u{E0B0}$r   ")
[Console]::Write("`e[38;2;0;255;0;48;2;0;0;0m`u{E0B6}`e[48;2;0;255;0m `e[38;2;0;255;0;48;2;0;0;0m`u{E0B4}$r`r`n")
[Console]::Write("`e]0;meiga-boxes`a")
while ($true) { Start-Sleep -Seconds 1 }
'@

$name = "meiga-check-boxes-$PID"
$log = Join-Path ([IO.Path]::GetTempPath()) "$name.txt"
$script = Join-Path ([IO.Path]::GetTempPath()) "$name.ps1"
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

# Waits until $Done gives true. If it does not in time, fails with the
# message that $Failure gives then.
function Wait-For([scriptblock]$Done, [scriptblock]$Failure) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while (-not (& $Done)) {
        if ($process -and $process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) during the check."
        }
        if ([DateTime]::UtcNow -gt $deadline) { throw (& $Failure) }
        Start-Sleep -Milliseconds 20
    }
}

# The band above the row of tabs, where the pointer resizes the window, as
# meiga computes it (see crates/meiga-win/src/window.rs): as high as the
# frame that Windows gives a window to resize it, while the window has the
# title bar of meiga and is not maximized, and none otherwise.
function Get-Band([uint32]$Dpi) {
    if ($api::IsZoomed($window)) { return 0 }
    $rect = [Meiga.Tools.BoxesCheck+RECT]::new()
    $corner = [Meiga.Tools.BoxesCheck+POINT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect) -or -not $api::ClientToScreen($window, [ref]$corner)) {
        throw "Could not read where the window of $exe is."
    }
    if ($corner.Y -ne $rect.Top) { return 0 }
    # SM_CXPADDEDBORDER and SM_CYSIZEFRAME.
    $api::GetSystemMetricsForDpi(92, $Dpi) + $api::GetSystemMetricsForDpi(33, $Dpi)
}

# The cells of the grid, below the tab bar: the band where the window is
# resized, and a row 32 pixels high at a scale of 100 %, and after the
# margins of meiga, 8 pixels at a scale of 100 %, on its left and above it
# (ADR 0054). The terminal of meiga gives the size of its text area in
# pixels, the grid times the cells; the console of Windows swallows the
# question.
function Measure-Cells {
    $line = @(Get-Content -LiteralPath $log)[0]
    $size = $line -split ' '
    if ($size.Count -lt 5) {
        throw "The terminal did not tell the size of its text area in pixels ($line): is the console of the tab the one of Windows? tools\package.ps1 copies the ConPTY of meiga next to meiga.exe."
    }
    $dpi = $api::GetDpiForWindow($window)
    $script:bar = (Get-Band $dpi) + [Math]::Max(1, [Math]::Floor((32 * $dpi + 48) / 96))
    $script:margin = [Math]::Floor((8 * $dpi + 48) / 96)
    $script:cell = [pscustomobject]@{
        Width = [int]([int]$size[4] / [int]$size[1])
        Height = [int]([int]$size[3] / [int]$size[2])
    }
}

# The pixels of $Count cells from $Column of $Row, row after row, in the
# last capture.
function Get-Cells([int]$Column, [int]$Row, [int]$Count = 1) {
    $left = $margin + $Column * $cell.Width
    $top = $bar + $margin + $Row * $cell.Height
    $width = $Count * $cell.Width
    for ($y = $top; $y -lt $top + $cell.Height; $y++) {
        , $shot[($y * $shotWidth + $left)..($y * $shotWidth + $left + $width - 1)]
    }
}

# The pixel $X of the row $Y of pixels of the cell in $Column of $Row.
function Get-Pixel([int]$Column, [int]$Row, [int]$X, [int]$Y) {
    $shot[($bar + $margin + $Row * $cell.Height + $Y) * $shotWidth + $margin + $Column * $cell.Width + $X]
}

# Whether every pixel of the rows of pixels $Rows is $Color.
function Test-All($Rows, [int]$Color) {
    foreach ($row in $Rows) { foreach ($pixel in $row) { if ($pixel -ne $Color) { return $false } } }
    $true
}

# How many runs of rows of pixels of $Rows are all $Color.
function Measure-Lines($Rows, [int]$Color) {
    $runs = 0
    $inside = $false
    foreach ($row in $Rows) {
        $all = @($row | Where-Object { $_ -ne $Color }).Count -eq 0
        if ($all -and -not $inside) { $runs++ }
        $inside = $all
    }
    $runs
}

# The rows of pixels, from 0, of the cell in $Column of $Row that are all
# $Color.
function Get-FullRows([int]$Column, [int]$Row, [int]$Color) {
    $y = 0
    foreach ($line in (Get-Cells $Column $Row)) {
        if (@($line | Where-Object { $_ -ne $Color }).Count -eq 0) { $y }
        $y++
    }
}

# The columns of pixels, from 0, of the cell in $Column from $Row to $Last
# (rows of the grid) that are all $Color from the top of the first to the
# bottom of the last.
function Get-FullColumns([int]$Column, [int]$Row, [int]$Last, [int]$Color) {
    for ($x = 0; $x -lt $cell.Width; $x++) {
        $all = $true
        for ($r = $Row; $r -le $Last -and $all; $r++) {
            for ($y = 0; $y -lt $cell.Height; $y++) {
                if ((Get-Pixel $Column $r $x $y) -ne $Color) { $all = $false; break }
            }
        }
        if ($all) { $x }
    }
}

# Whether the pixels $A and $B are at most $By apart in each channel.
function Test-Close([int]$A, [int]$B, [int]$By) {
    foreach ($shift in 16, 8, 0) {
        if ([Math]::Abs((($A -shr $shift) -band 0xFF) - (($B -shr $shift) -band 0xFF)) -gt $By) { return $false }
    }
    $true
}

# What is wrong with the last capture, or nothing.
function Get-Problem {
    $white = 0xFFFFFF
    $black = 0x000000
    # The lines, from cell to cell: light through the crosses, double, and
    # heavy.
    foreach ($row in 0, 2, 4) {
        if ((Measure-Lines (Get-Cells 1 $row 5) $white) -ne 1) { return "The light line of row $row breaks between its cells." }
    }
    foreach ($row in 0, 2) {
        $lines = Measure-Lines (Get-Cells 16 $row 4) $white
        if ($lines -ne 2) { return "The double line of row $row has $lines lines through its cells, and not 2." }
    }
    if ((Measure-Lines (Get-Cells 4 5 6) $white) -ne 1) { return 'The heavy line breaks between its cells.' }
    # And from row to row, also into the corners and the crosses of rows 0
    # and 4, from and to their middle, rounded away from 0 as meiga does.
    $half = [int][Math]::Round($cell.Height / 2, [MidpointRounding]::AwayFromZero)
    foreach ($column in 0, 3, 6) {
        $lines = @(Get-FullColumns $column 1 3 $white)
        if ($lines.Count -eq 0) { return "The vertical line of column $column breaks between rows 1 and 3." }
        foreach ($x in $lines) {
            foreach ($y in $half..($cell.Height - 1)) {
                if ((Get-Pixel $column 0 $x $y) -ne $white) { return "The vertical line of column $column does not go on into row 0." }
            }
            foreach ($y in 0..($half - 1)) {
                if ((Get-Pixel $column 4 $x $y) -ne $white) { return "The vertical line of column $column does not go on into row 4." }
            }
        }
    }
    # The arms of the rounded corners, on the edges of their cells: as the
    # lines of their neighbours next to them, 20 of 255 off at most, as in
    # the tests of meiga-render.
    $right = $cell.Width - 1
    $bottom = $cell.Height - 1
    foreach ($corner in @(0, 8, $right, 9, 0), @(0, 13, 0, 12, $right), @(2, 8, $right, 9, 0), @(2, 13, 0, 12, $right)) {
        $row, $column, $x, $next, $nextX = $corner
        $lines = @(Get-FullRows $next $row $white)
        if ($lines.Count -eq 0) { return "The line next to the corner in column $column of row $row is not drawn." }
        foreach ($y in 0..$bottom) {
            if (-not (Test-Close (Get-Pixel $column $row $x $y) (Get-Pixel $next $row $nextX $y) 20)) {
                return "The rounded corner in column $column of row $row does not end on the line of its neighbour."
            }
        }
    }
    foreach ($column in 8, 13) {
        $lines = @(Get-FullColumns $column 1 1 $white)
        if ($lines.Count -eq 0) { return "The vertical line in column $column of row 1 is not drawn." }
        foreach ($x in 0..$right) {
            if (-not (Test-Close (Get-Pixel $column 0 $x $bottom) (Get-Pixel $column 1 $x 0) 20) -or
                -not (Test-Close (Get-Pixel $column 2 $x 0) (Get-Pixel $column 1 $x $bottom) 20)) {
                return "A rounded corner in column $column does not end on the vertical line below or above it."
            }
        }
    }
    # The full blocks, two rows of five, without a seam; and the halves.
    if (-not (Test-All (@(Get-Cells 8 3 5) + @(Get-Cells 8 4 5)) $white)) { return 'The full blocks do not fill their cells: a seam between them.' }
    $upper = @(Get-Cells 15 3 5)
    $lower = @(Get-Cells 15 4 5)
    $middle = @(Get-FullRows 15 3 $black) | Select-Object -First 1
    if ($middle -ne $half -or -not (Test-All $upper[0..($middle - 1)] $white) -or -not (Test-All $upper[$middle..$bottom] $black) -or
        -not (Test-All $lower[0..($middle - 1)] $black) -or -not (Test-All $lower[$middle..$bottom] $white)) {
        return 'The upper and lower halves of a block do not meet in the middle of their cells.'
    }
    # The shades: a quarter, a half and three quarters of white on black.
    foreach ($shade in @(0, 0x404040, 'light'), @(1, 0x808080, 'medium'), @(2, 0xBFBFBF, 'dark')) {
        $column, $color, $what = $shade
        if (-not (Test-All (Get-Cells $column 5) $color)) { return "The $what shade in column $column is not uniform, $('{0:X6}' -f $color)." }
    }
    # Powerline: each segment, and the edges of the separators next to it.
    $blue = 0x0000FF
    $red = 0xFF0000
    $green = 0x00FF00
    if (-not (Test-All (Get-Cells 0 6) $blue) -or -not (Test-All (Get-Cells 2 6) $red) -or -not (Test-All (Get-Cells 8 6) $green)) {
        return 'The segments of Powerline do not have their colours.'
    }
    foreach ($separator in @(1, $blue, $red), @(3, $red, $black)) {
        $column, $from, $to = $separator
        foreach ($y in 2..($bottom - 2)) {
            if ((Get-Pixel $column 6 0 $y) -ne $from) { return "The triangle of Powerline in column $column does not join the segment before it: a gap." }
        }
        if ((Get-Pixel $column 6 $right 0) -ne $to -or (Get-Pixel $column 6 $right $bottom) -ne $to) {
            return "The triangle of Powerline in column $column covers the corners of its cell."
        }
    }
    foreach ($y in 1..($bottom - 1)) {
        if ((Get-Pixel 7 6 $right $y) -ne $green -or (Get-Pixel 9 6 0 $y) -ne $green) {
            return 'The round ends of Powerline in columns 7 and 9 do not join the segment between them: a gap.'
        }
    }
    $null
}

# As per monitor (v2), as meiga, this thread sees the pixels of the window as
# they are on the screen.
$previousDpi = $api::SetThreadDpiAwarenessContext([IntPtr]::new(-4))
$process = $null
$window = [IntPtr]::Zero
$cell = $null
$bar = 0
$margin = 0
$shot = $null
$shotWidth = 0
$passed = $false
try {
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.Environment['APPDATA'] = $appdata
    $info.Environment['LOCALAPPDATA'] = $localappdata
    foreach ($argument in 'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass',
        '-File', $script, '-Log', $log) {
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
    Wait-For { $process.Refresh(); $process.MainWindowTitle -like 'meiga-boxes*' } `
    { "The script in the terminal did not write its rows: the title of the window is '$($process.MainWindowTitle)'." }
    Measure-Cells
    Write-Host "The cells are of $($cell.Width) x $($cell.Height) pixels, below a bar $bar pixels high."

    # What the window shows can come a frame after the title.
    $problem = 'No capture of the window.'
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while ($true) {
        $width = 0
        $height = 0
        $shot = $api::Capture($window, [ref]$width, [ref]$height)
        $shotWidth = $width
        if ($shot) {
            $problem = Get-Problem
            if (-not $problem) { break }
        }
        if ([DateTime]::UtcNow -gt $deadline) { throw $problem }
        Start-Sleep -Milliseconds 100
    }
    Write-Host 'OK: the light, heavy and double lines meet from cell to cell, also through their crosses, and from row to row, without a gap.'
    Write-Host 'OK: the rounded corners end on the lines of their neighbours.'
    Write-Host 'OK: the full blocks fill their cells without a seam, and the upper and lower halves meet in the middle.'
    Write-Host 'OK: the shades are uniform: a quarter, a half and three quarters of the colour of the text.'
    Write-Host 'OK: the separators of Powerline join their segments of colour without a gap.'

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
    $passed = $true
}
finally {
    if ($process -and -not $process.HasExited) {
        # With the programs of its tab, and their console.
        try { $process.Kill($true) }
        catch { Write-Host "Could not end $exe and the programs of its tab: $($_.Exception.Message)" }
    }
    if ($process) { $process.Dispose() }
    $null = $api::SetThreadDpiAwarenessContext($previousDpi)
    if (-not $passed -and (Test-Path -LiteralPath $log)) {
        Write-Host "What the script in the terminal wrote: $(Get-Content -LiteralPath $log -Raw)"
    }
    Remove-Item -LiteralPath $log, $script -Force -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $appdata, $localappdata -Recurse -Force -ErrorAction SilentlyContinue
}
