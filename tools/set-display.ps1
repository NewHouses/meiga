<#
.SYNOPSIS
Puts the primary screen at a resolution and at a scale, for the checks with a
window at another scale on GitHub Actions (subphase 8.6).

.DESCRIPTION
The screen of the runners of GitHub Actions is of 1024 × 768 at 100 %, and
the largest scale that Windows allows at that resolution is 100 %. The script
changes the resolution of the primary screen (ChangeDisplaySettingsW) to
-Width × -Height, which has to be one of its modes, and then its scale to
-Percent, with SPI_SETLOGICALDPIOVERRIDE, the action of SystemParametersInfo
with which the Settings of Windows change it: it counts in steps of the list
of scales of Windows (100, 125, 150, 175, 200, 225, 250, 300 and 350 %) from
the one that Windows recommends for the screen, which the script does not
know, so it moves a step at a time until the screen has the dots per inch of
-Percent (GetDpiForMonitor). Windows keeps the scale below a maximum for each
resolution: at 1920 × 1080, 175 %.

It changes the screen of the session of the user, which keeps the resolution
and the scale after it ends: it runs only on GitHub Actions, or with -Force.

.PARAMETER Width
The width of the resolution, in pixels.

.PARAMETER Height
The height of the resolution, in pixels.

.PARAMETER Percent
The scale, from the list of scales of Windows.

.PARAMETER Force
Runs also outside GitHub Actions.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidateRange(640, 7680)]
    [int]$Width,
    [Parameter(Mandatory)]
    [ValidateRange(480, 4320)]
    [int]$Height,
    [Parameter(Mandatory)]
    [ValidateSet(100, 125, 150, 175, 200, 225, 250, 300, 350)]
    [int]$Percent,
    [switch]$Force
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

if ($env:GITHUB_ACTIONS -ne 'true' -and -not $Force) {
    throw 'This script changes the resolution and the scale of the screen, which stay after it ends: it runs only on GitHub Actions, or with -Force.'
}

if (-not ('Meiga.Tools.SetDisplay' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name SetDisplay -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct POINT { public int X, Y; }

[StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
public struct DEVMODEW
{
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)]
    public string DeviceName;
    public ushort SpecVersion;
    public ushort DriverVersion;
    public ushort Size;
    public ushort DriverExtra;
    public uint Fields;
    public int PositionX;
    public int PositionY;
    public uint DisplayOrientation;
    public uint DisplayFixedOutput;
    public short Color;
    public short Duplex;
    public short YResolution;
    public short TTOption;
    public short Collate;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)]
    public string FormName;
    public ushort LogPixels;
    public uint BitsPerPel;
    public uint PelsWidth;
    public uint PelsHeight;
    public uint DisplayFlags;
    public uint DisplayFrequency;
    public uint IcmMethod;
    public uint IcmIntent;
    public uint MediaType;
    public uint DitherType;
    public uint Reserved1;
    public uint Reserved2;
    public uint PanningWidth;
    public uint PanningHeight;
}

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool EnumDisplaySettingsW(string device, int mode, ref DEVMODEW devMode);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern int ChangeDisplaySettingsW(ref DEVMODEW devMode, uint flags);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SystemParametersInfoW(uint action, int parameter, IntPtr data, uint flags);

[DllImport("user32.dll")]
static extern IntPtr MonitorFromPoint(POINT point, uint flags);

[DllImport("shcore.dll")]
static extern int GetDpiForMonitor(IntPtr monitor, int type, out uint x, out uint y);

[DllImport("user32.dll")]
public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

// Whether the primary screen has a mode of that resolution.
public static bool HasMode(int width, int height)
{
    DEVMODEW mode = new DEVMODEW();
    mode.Size = (ushort)Marshal.SizeOf(typeof(DEVMODEW));
    for (int i = 0; EnumDisplaySettingsW(null, i, ref mode); i++)
    {
        if (mode.PelsWidth == width && mode.PelsHeight == height) return true;
    }
    return false;
}

// Changes the resolution of the primary screen, for the session
// (CDS_UPDATEREGISTRY). DISP_CHANGE_SUCCESSFUL is 0.
public static int SetResolution(int width, int height)
{
    DEVMODEW mode = new DEVMODEW();
    mode.Size = (ushort)Marshal.SizeOf(typeof(DEVMODEW));
    // ENUM_CURRENT_SETTINGS.
    if (!EnumDisplaySettingsW(null, -1, ref mode)) return -1;
    mode.PelsWidth = (uint)width;
    mode.PelsHeight = (uint)height;
    // DM_PELSWIDTH and DM_PELSHEIGHT.
    mode.Fields = 0x80000 | 0x100000;
    return ChangeDisplaySettingsW(ref mode, 0x01);
}

// The resolution of the primary screen now.
public static string Resolution()
{
    DEVMODEW mode = new DEVMODEW();
    mode.Size = (ushort)Marshal.SizeOf(typeof(DEVMODEW));
    if (!EnumDisplaySettingsW(null, -1, ref mode)) return "unknown";
    return mode.PelsWidth + " × " + mode.PelsHeight;
}

// The dots per inch of the primary screen, which has the point (0, 0)
// (MDT_EFFECTIVE_DPI), or 0.
public static uint PrimaryDpi()
{
    uint x, y;
    // MONITOR_DEFAULTTOPRIMARY.
    IntPtr monitor = MonitorFromPoint(new POINT(), 1);
    return GetDpiForMonitor(monitor, 0, out x, out y) == 0 ? x : 0;
}
'@
}
$api = [Meiga.Tools.SetDisplay]

# As per monitor (v2), the same as meiga, GetDpiForMonitor gives the dots per
# inch of the screen, and not 96.
$previousDpi = $api::SetThreadDpiAwarenessContext([IntPtr]::new(-4))
try {
    Write-Host "Before: $($api::Resolution()) at $($api::PrimaryDpi()) DPI."
    if (-not $api::HasMode($Width, $Height)) {
        throw "The primary screen has no mode of $Width × $Height."
    }
    $result = $api::SetResolution($Width, $Height)
    if ($result -ne 0) {
        throw "ChangeDisplaySettingsW gave $result for $Width × $Height."
    }
    Start-Sleep -Seconds 3

    $scales = 100, 125, 150, 175, 200, 225, 250, 300, 350
    $expected = [int][Math]::Round($Percent * 96 / 100)
    # The first step, as if Windows recommended the scale that the screen has
    # now; then, one more or one fewer, until it has -Percent.
    $now = [int][Math]::Round($api::PrimaryDpi() * 100 / 96)
    $steps = $scales.IndexOf($Percent) - [Math]::Max(0, $scales.IndexOf($now))
    $dpi = $api::PrimaryDpi()
    for ($try = 0; $try -lt 8 -and $dpi -ne $expected; $try++) {
        # SPI_SETLOGICALDPIOVERRIDE, for the session (SPIF_UPDATEINIFILE).
        if (-not $api::SystemParametersInfoW(0x009F, $steps, [IntPtr]::Zero, 0x01)) {
            throw "SystemParametersInfoW(SPI_SETLOGICALDPIOVERRIDE, $steps) failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
        }
        $deadline = [DateTime]::UtcNow.AddSeconds(10)
        $before = $dpi
        while ([DateTime]::UtcNow -lt $deadline) {
            Start-Sleep -Milliseconds 250
            $dpi = $api::PrimaryDpi()
            if ($dpi -ne $before -and $dpi -ne 0) { break }
        }
        Write-Host "Step $steps from the recommended scale: $dpi DPI."
        $steps += if ($dpi -lt $expected) { 1 } else { -1 }
    }
    if ($dpi -ne $expected) {
        throw "The primary screen has $dpi DPI, and not $expected, the ones of $Percent %: Windows may not allow that scale at $Width × $Height."
    }
    Write-Host "OK: the primary screen is of $($api::Resolution()) at $Percent % ($dpi DPI)."
}
finally {
    $null = $api::SetThreadDpiAwarenessContext($previousDpi)
}
