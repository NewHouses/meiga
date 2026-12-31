<#
.SYNOPSIS
Checks the icon of meiga: the one of meiga.exe, and the one of its window.

.DESCRIPTION
Checks that (maintenance M9):

- meiga.exe has every image of assets\icon\meiga.ico, byte by byte, and its
  name and version, which Windows shows in the Task Manager;
- its window, as soon as it opens, answers with its icons when it is asked for
  them, as the taskbar of each monitor does: the small one and the large one,
  at each scale of Windows, with the images of the .ico, pixel by pixel.

If a check fails, the script ends meiga.exe, so that it never stays open.

.PARAMETER Path
The executable to check. Defaults to target\release\meiga.exe.

.PARAMETER TimeoutSeconds
How long to wait for the window, and for the process to end.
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
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
if (-not $Path) {
    $Path = Join-Path $root 'target\release\meiga.exe'
}
$Path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path)
if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
    throw "$Path does not exist. Build it first with: cargo build --release"
}
$exe = Split-Path -Leaf $Path

if (-not ('Meiga.Tools.IconCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name IconCheck -MemberDefinition @"
[StructLayout(LayoutKind.Sequential)]
struct ICONINFO { public int IsIcon, X, Y; public IntPtr Mask, Color; }

[StructLayout(LayoutKind.Sequential)]
struct BITMAPINFO
{
    public int Size, Width, Height;
    public short Planes, BitCount;
    public int Compression, SizeImage, XPelsPerMeter, YPelsPerMeter, ClrUsed, ClrImportant, Colors;
}

[DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
static extern IntPtr LoadLibraryExW(string path, IntPtr file, uint flags);
[DllImport("kernel32.dll")] static extern bool FreeLibrary(IntPtr module);
[DllImport("kernel32.dll")] static extern IntPtr FindResourceW(IntPtr module, IntPtr name, IntPtr type);
[DllImport("kernel32.dll")] static extern int SizeofResource(IntPtr module, IntPtr resource);
[DllImport("kernel32.dll")] static extern IntPtr LoadResource(IntPtr module, IntPtr resource);
[DllImport("kernel32.dll")] static extern IntPtr LockResource(IntPtr data);
[DllImport("user32.dll")] static extern IntPtr SendMessageTimeoutW(IntPtr window, uint message, IntPtr wparam, IntPtr lparam, uint flags, uint timeout, out IntPtr result);
[DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
static extern IntPtr LoadImageW(IntPtr module, string path, uint type, int width, int height, uint flags);
[DllImport("user32.dll")] static extern bool DestroyIcon(IntPtr icon);
[DllImport("user32.dll")] static extern bool GetIconInfo(IntPtr icon, out ICONINFO info);
[DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr window);
[DllImport("user32.dll")] static extern int ReleaseDC(IntPtr window, IntPtr dc);
[DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr item);
[DllImport("gdi32.dll")] static extern int GetDIBits(IntPtr dc, IntPtr bitmap, uint start, uint lines, byte[] bits, ref BITMAPINFO info, uint usage);
[DllImport("user32.dll")] public static extern int GetDpiForWindow(IntPtr window);

// The data of a resource of a program, with its type and its name as numbers,
// or null.
public static byte[] Resource(string path, int type, int name)
{
    // LOAD_LIBRARY_AS_DATAFILE and LOAD_LIBRARY_AS_IMAGE_RESOURCE.
    IntPtr module = LoadLibraryExW(path, IntPtr.Zero, 0x22);
    if (module == IntPtr.Zero) throw new System.ComponentModel.Win32Exception();
    try
    {
        IntPtr resource = FindResourceW(module, new IntPtr(name), new IntPtr(type));
        if (resource == IntPtr.Zero) return null;
        byte[] data = new byte[SizeofResource(module, resource)];
        Marshal.Copy(LockResource(LoadResource(module, resource)), data, 0, data.Length);
        return data;
    }
    finally { FreeLibrary(module); }
}

// The pixels of the icon that a window answers with, and its width in 'size';
// or null without an icon.
public static byte[] OfWindow(IntPtr window, int kind, int dpi, out int size)
{
    IntPtr icon;
    // WM_GETICON, and SMTO_ABORTIFHUNG.
    if (SendMessageTimeoutW(window, 0x7F, new IntPtr(kind), new IntPtr(dpi), 2, 5000, out icon) == IntPtr.Zero) throw new Exception("The window does not answer.");
    return Pixels(icon, out size);
}

// The pixels of the icon of an .ico file at a size.
public static byte[] OfFile(string path, int size)
{
    // IMAGE_ICON, and LR_LOADFROMFILE.
    IntPtr icon = LoadImageW(IntPtr.Zero, path, 1, size, size, 0x10);
    if (icon == IntPtr.Zero) throw new System.ComponentModel.Win32Exception();
    try { return Pixels(icon, out size); }
    finally { DestroyIcon(icon); }
}

static byte[] Pixels(IntPtr icon, out int size)
{
    size = 0;
    ICONINFO info;
    if (icon == IntPtr.Zero || !GetIconInfo(icon, out info)) return null;
    IntPtr dc = GetDC(IntPtr.Zero);
    try
    {
        BITMAPINFO bitmap = new BITMAPINFO();
        bitmap.Size = 40;
        if (GetDIBits(dc, info.Color, 0, 0, null, ref bitmap, 0) == 0) return null;
        size = bitmap.Width;
        byte[] pixels = new byte[4 * bitmap.Width * bitmap.Height];
        bitmap.BitCount = 32;
        bitmap.Compression = 0;
        return GetDIBits(dc, info.Color, 0, (uint)bitmap.Height, pixels, ref bitmap, 0) == 0 ? null : pixels;
    }
    finally
    {
        ReleaseDC(IntPtr.Zero, dc);
        DeleteObject(info.Color);
        DeleteObject(info.Mask);
    }
}
"@
}
$api = [Meiga.Tools.IconCheck]

# Whether two arrays have the same bytes.
function Test-Same([byte[]]$First, [byte[]]$Second) {
    $null -ne $First -and $null -ne $Second -and [Linq.Enumerable]::SequenceEqual($First, $Second)
}

# The images of the .ico, by their size.
$icoPath = Join-Path $root 'assets\icon\meiga.ico'
$ico = [IO.File]::ReadAllBytes($icoPath)
$images = [ordered]@{}
for ($i = 0; $i -lt [BitConverter]::ToUInt16($ico, 4); $i++) {
    $entry = 6 + 16 * $i
    $side = if ($ico[$entry]) { [int]$ico[$entry] } else { 256 }
    $start = [BitConverter]::ToInt32($ico, $entry + 12)
    $images["$side"] = [byte[]]$ico[$start..($start + [BitConverter]::ToInt32($ico, $entry + 8) - 1)]
}

# RT_GROUP_ICON is 14 and RT_ICON is 3. Each entry of the group, of 14 bytes,
# has the side of an image and, at its end, the name of its resource.
$group = $api::Resource($Path, 14, 1)
if (-not $group) { throw "$exe has no icon." }
$count = [BitConverter]::ToUInt16($group, 4)
if ($count -ne $images.Count) { throw "$exe has $count images of its icon, and not the $($images.Count) of meiga.ico." }
for ($i = 0; $i -lt $count; $i++) {
    $entry = 6 + 14 * $i
    $side = if ($group[$entry]) { [int]$group[$entry] } else { 256 }
    if (-not (Test-Same $api::Resource($Path, 3, [BitConverter]::ToUInt16($group, $entry + 12)) $images["$side"])) {
        throw "The image of $side pixels of $exe is not the one of meiga.ico: build it again."
    }
}
Write-Host "OK: $exe has the $count images of the icon, from $(@($images.Keys)[0]) to $(@($images.Keys)[-1]) pixels."

$cargo = Get-Content -LiteralPath (Join-Path $root 'Cargo.toml') -Raw
if ($cargo -notmatch '(?m)^version = "([^"]+)"') { throw 'Cargo.toml has no version.' }
$expected = "meiga $($Matches[1])"
$info = [Diagnostics.FileVersionInfo]::GetVersionInfo($Path)
$found = "$($info.FileDescription) $($info.FileVersion)"
if ($found -ne $expected -or "$($info.ProductName) $($info.ProductVersion)" -ne $expected) {
    throw "$exe says that it is '$found', and not '$expected'."
}
Write-Host "OK: Windows knows it as '$found'."

# Checks that the window answers with an icon of the size of a scale, and with
# the image of meiga.ico. A $Dpi of 0 asks for the ones of the scale of the
# window. The kinds are ICON_SMALL, ICON_BIG and ICON_SMALL2.
function Assert-Icons([IntPtr]$Window, [int]$Dpi) {
    $scale = if ($Dpi) { $Dpi } else { $api::GetDpiForWindow($Window) }
    foreach ($kind in @{ Name = 'small'; Side = 16; Value = 0 }, @{ Name = 'large'; Side = 24; Value = 1 }, @{ Name = 'small'; Side = 16; Value = 2 }) {
        $size = [int][math]::Floor($kind.Side * $scale / 96)
        $has = 0
        $pixels = $api::OfWindow($Window, $kind.Value, $Dpi, [ref]$has)
        if (-not $pixels) { throw "The window has no $($kind.Name) icon at $scale DPI." }
        if ($has -ne $size) { throw "The $($kind.Name) icon of the window is of $has pixels, and not of $size, at $scale DPI." }
        if (-not (Test-Same $pixels $api::OfFile($icoPath, $size))) { throw "The $($kind.Name) icon of the window at $scale DPI is not the one of $size pixels of meiga.ico." }
    }
}
# meiga reads its configuration from %APPDATA% and saves its session in
# %LOCALAPPDATA%: folders of its own, whatever the user has there.
$work = Join-Path ([IO.Path]::GetTempPath()) "meiga-check-icon-$PID"
$null = New-Item -ItemType Directory -Force -Path "$work\appdata", "$work\local"
$start = [Diagnostics.ProcessStartInfo]::new($Path)
$start.UseShellExecute = $false
$start.Environment['APPDATA'] = "$work\appdata"
$start.Environment['LOCALAPPDATA'] = "$work\local"
foreach ($argument in 'cmd', '/d', '/c', 'pause >nul') { $start.ArgumentList.Add($argument) }
$process = [Diagnostics.Process]::Start($start)
try {
    $idle = try { $process.WaitForInputIdle($TimeoutSeconds * 1000) } catch { $false }
    if (-not $idle) { throw "$exe did not open its window within $TimeoutSeconds s." }
    $process.Refresh()
    $window = $process.MainWindowHandle
    Assert-Icons $window 0
    $percents = 100, 125, 150, 175, 200, 225, 250, 300, 350, 400, 500
    foreach ($percent in $percents) { Assert-Icons $window ($percent * 96 / 100) }
    Write-Host "OK: its window has the small icon and the large one, at the scale of its monitor, $([math]::Round($api::GetDpiForWindow($window) * 100 / 96)) %, and at $($percents.Count) scales from $($percents[0]) to $($percents[-1]) %."
    $null = $process.CloseMainWindow()
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) { throw "$exe was still running $TimeoutSeconds s after its window was asked to close." }
    if ($process.ExitCode -ne 0) { throw "$exe ended with exit code $($process.ExitCode) instead of 0." }
}
finally {
    if (-not $process.HasExited) {
        # With the program of its tab, and its console.
        try { $process.Kill($true) }
        catch { Write-Host "Could not end $exe and the program of its tab: $($_.Exception.Message)" }
    }
    $process.Dispose()
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
