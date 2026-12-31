<#
.SYNOPSIS
Checks by the pixels of its window that meiga.exe draws the emoji in colour,
each grapheme cluster in its cells, and the underlines in their colour.

.DESCRIPTION
Starts meiga.exe with a PowerShell script in its terminal, which asks the
terminal for the size of its text area in pixels, writes four known rows,
and puts in the title of the window the column and the row where its
console has the cursor. Then the check reads the pixels that the window has
(from its device context: with PrintWindow, meiga would paint them again),
and checks that (ADR 0052):

- the emoji (a thumb with a skin tone, a family, a heart and a warning sign
  with VS16, and a face) are in colour, each in its two cells, without ink
  in the blank cells around them;
- the symbols that Unicode shows as text without VS16 (a warning sign, a
  heart and a sun) are in the colour of the text, each in its cell, without
  ink in the blank cells around them;
- the underline that the program gives a colour (SGR 58) is in that
  colour; the one without, in the colour of the text; and the strikeout,
  also in the colour of the text, not in the one of the underline;
- the cursor, a steady block, is drawn in the column where the console of
  ConPTY has it, after a thumb with a skin tone, a family and an x: the
  terminal gives each cluster the cells that ConPTY gives it.

Then it checks that meiga.exe ends with exit code 0 when its window
closes. The window does not need the focus: without it, the cursor is the
outline of a block. It needs PowerShell 7 (pwsh) in the PATH, for the
script in the terminal; the ConPTY of meiga next to meiga.exe, which
tools\package.ps1 copies there, and which measures by graphemes; and Segoe
UI Emoji, the font of the emoji of Windows.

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

if (-not ('Meiga.Tools.EmojiCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name EmojiCheck -MemberDefinition @'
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
$api = [Meiga.Tools.EmojiCheck]

# The script in the terminal. It asks for the size of the text area in
# pixels (CSI 14 t), as tools\check-mouse.ps1, writes the rows, and puts the
# column and the row of the cursor in the title, which does not move it.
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
# 0: emoji in columns 1, 5, 9, 13 and 17, between blank cells.
[Console]::Write(" `u{1F44D}`u{1F3FD}  `u{1F468}`u{200D}`u{1F469}`u{200D}`u{1F467}  `u{2764}`u{FE0F}  `u{26A0}`u{FE0F}  `u{1F600} `r`n")
# 1: symbols as text in columns 1, 4 and 7, between blank cells.
[Console]::Write(" `u{26A0}  `u{2764}  `u{2600} `r`n")
# 2: underlined in red in columns 0-2, in the colour of the text in 4-7,
# and struck out with the red of the underlines in 9-11.
[Console]::Write("`e[4;58;2;255;0;0mred`e[0m `e[4mtext`e[0m `e[9;58;2;255;0;0mcut`e[0m`r`n")
# 3: a steady block after a thumb with a skin tone, a family and an x.
[Console]::Write("`e[2 q`u{1F44D}`u{1F3FD}`u{1F468}`u{200D}`u{1F469}`u{200D}`u{1F467}x")
[Console]::Write("`e]0;meiga-emoji $([Console]::CursorLeft) $([Console]::CursorTop)`a")
while ($true) { Start-Sleep -Seconds 1 }
'@

$name = "meiga-check-emoji-$PID"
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
    $rect = [Meiga.Tools.EmojiCheck+RECT]::new()
    $corner = [Meiga.Tools.EmojiCheck+POINT]::new()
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

# Whether $Pixel has a colour, unlike the text and the background of the
# default theme of meiga, nearly grey, and the shades between them.
function Test-Colour([int]$Pixel) {
    $red = ($Pixel -shr 16) -band 0xFF
    $green = ($Pixel -shr 8) -band 0xFF
    $blue = $Pixel -band 0xFF
    [Math]::Max($red, [Math]::Max($green, $blue)) - [Math]::Min($red, [Math]::Min($green, $blue)) -gt 48
}

# Whether every pixel of the rows of pixels $Rows is $Color.
function Test-All($Rows, [int]$Color) {
    foreach ($row in $Rows) { foreach ($pixel in $row) { if ($pixel -ne $Color) { return $false } } }
    $true
}

# Whether one of the rows of pixels $Rows is a line of a single colour,
# $Color, or, without it, any but $Not.
function Test-Line($Rows, [int]$Color = -1, [int[]]$Not = @()) {
    foreach ($row in $Rows) {
        $first = $row[0]
        if (@($row | Where-Object { $_ -ne $first }).Count -gt 0) { continue }
        if ($Color -ge 0 -and $first -eq $Color) { return $true }
        if ($Color -lt 0 -and $Not -notcontains $first) { return $true }
    }
    $false
}

# What is wrong with the last capture, or nothing.
function Get-Problem {
    # A blank cell of the first row.
    $background = (Get-Cells 0 0)[0][0]
    $emoji = @(
        @(1, 'a thumb with a skin tone'), @(5, 'a family'), @(9, 'a heart with VS16'),
        @(13, 'a warning sign with VS16'), @(17, 'a face'))
    foreach ($item in $emoji) {
        $column, $what = $item
        $coloured = @(Get-Cells $column 0 2 | ForEach-Object { $_ } | Where-Object { Test-Colour $_ }).Count
        if ($coloured -lt 10) { return "The emoji in columns $column-$($column + 1), $what, is not in colour: $coloured pixels have colour." }
        foreach ($side in ($column - 1), ($column + 2)) {
            if (-not (Test-All (Get-Cells $side 0) $background)) { return "The emoji in columns $column-$($column + 1), $what, has ink in column $side." }
        }
    }
    foreach ($item in @(1, 'a warning sign'), @(4, 'a heart'), @(7, 'a sun')) {
        $column, $what = $item
        $pixels = @(Get-Cells $column 1 | ForEach-Object { $_ })
        if (@($pixels | Where-Object { $_ -ne $background }).Count -eq 0) { return "The symbol in column $column, $what, is not drawn." }
        if (@($pixels | Where-Object { Test-Colour $_ }).Count -gt 0) { return "The symbol in column $column, $what, has colour: without VS16, it is text." }
        foreach ($side in ($column - 1), ($column + 1)) {
            if (-not (Test-All (Get-Cells $side 1) $background)) { return "The symbol in column $column, $what, has ink in column ${side}: it does not fit in its cell." }
        }
    }
    $red = 0xFF0000
    if (-not (Test-Line (Get-Cells 0 2 3) -Color $red)) { return 'The text underlined in red (SGR 58) has no red line.' }
    if (-not (Test-Line (Get-Cells 4 2 4) -Not $background, $red)) { return 'The text underlined without a colour has no line in the colour of the text.' }
    if ((Test-Line (Get-Cells 9 2 3) -Color $red) -or -not (Test-Line (Get-Cells 9 2 3) -Not $background, $red)) {
        return 'The text struck out with the red of the underlines has no line in the colour of the text, or has a red one.'
    }
    # The block, or its outline, covers the top row of the pixels of its
    # cell, and nothing else in the row of the cursor does.
    foreach ($column in 0..($cursor.Column + 2)) {
        $top = (Get-Cells $column $cursor.Row)[0]
        $covered = @($top | Where-Object { $_ -eq $background }).Count -eq 0
        if ($covered -and $column -ne $cursor.Column) { return "The cursor is in column $column, and ConPTY has it in column $($cursor.Column)." }
        if (-not $covered -and $column -eq $cursor.Column) { return "The cursor is not in column $($cursor.Column), where ConPTY has it." }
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
    Wait-For { $process.Refresh(); $process.MainWindowTitle -like 'meiga-emoji *' } `
    { "The script in the terminal did not write its rows: the title of the window is '$($process.MainWindowTitle)'." }
    $column, $row = ($process.MainWindowTitle -split ' ')[1..2]
    $cursor = [pscustomobject]@{ Column = [int]$column; Row = [int]$row }
    # 2 + 2 + 1 cells, as the ConPTY of meiga measures them, by graphemes.
    # The one of Windows measures 4 + 8 + 1.
    if ($cursor.Column -ne 5) {
        throw "ConPTY has the cursor in column $($cursor.Column) after a thumb with a skin tone, a family and an x, instead of 5: is the console of the tab the one of Windows? tools\package.ps1 copies the ConPTY of meiga next to meiga.exe."
    }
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
    Write-Host 'OK: the emoji are in colour, each in its two cells, with a skin tone, a family and VS16.'
    Write-Host 'OK: the symbols without VS16 are text, each in its cell.'
    Write-Host 'OK: the underline takes its colour (SGR 58), or the one of the text, and the strikeout the one of the text.'
    Write-Host "OK: the cursor is in column $($cursor.Column), where ConPTY has it, after the clusters."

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
