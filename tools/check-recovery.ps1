<#
.SYNOPSIS
Checks that meiga.exe always opens, whatever %LOCALAPPDATA%\meiga\session.toml
has (ADR 0051): a file with something wrong goes to a copy next to it, of
which the three newest stay, and meiga opens a new session; a file of a
newer meiga, one that meiga cannot read, and one that it cannot rename stay
as they are; and a message box tells why the session was not restored. And
that it reads version 1 of the file, and scales a window saved at other
dots per inch.

.DESCRIPTION
Starts meiga.exe twelve times, with folders of its own for its configuration
and for its local data, where the check writes session.toml, or a folder in
its place, before each start. The configuration makes its default profile,
"Proba ñ", run cmd, without the shell integration of meiga: its tabs never
tell a folder. It checks that:

- when meiga takes the file, it deletes the files of their own that meigas
  that ended abruptly left next to it, session.toml.<process>.tmp, and
  leaves the other files;
- over a file that is not UTF-8 text, the window opens and, once it is on
  the screen, a message box that it owns, with the title meiga and one
  button, tells the problem, with its line and its column, and the copy of
  the file that meiga kept next to it, session.broken-<date>-<time>.toml,
  with the date and the time when meiga started, and the bytes of the file;
  and meiga writes its new session in session.toml;
- over five more files with something wrong, one of each kind, an empty one,
  one of more than 1 MiB, one that is not TOML, one with a wrong value and
  one with an unknown key, each one goes to its copy, with its bytes, and
  only the three newest copies stay; the files of the user whose names look
  like the ones of the copies stay as they were;
- over a file of a later version, of a newer meiga, the message box tells
  it, and meiga neither restores it nor writes over it, also when its window
  closes;
- over a folder in the place of the file, which meiga cannot read, and over
  a file with something wrong that another program keeps open without
  letting it be renamed, the message box tells it, and meiga writes nothing;
- with errors in config.toml too, one message box tells both, the ones of
  the configuration first;
- a session of version 1, of meiga 7.1 and 7.2, restores without a message
  box, and meiga saves it as version 2, with the dots per inch of the
  window;
- a session saved at twice the dots per inch of the monitor opens with the
  same corner, and the size that keeps its client area in device-independent
  pixels; and a tab with a folder of Linux, which waits, keeps its home
  folder of Linux, which meiga saves again.

It needs nobody using the mouse or the keyboard on the window meanwhile.

If a check fails, the script ends meiga.exe, and the programs of its tabs.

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

if (-not ('Meiga.Tools.RecoveryCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name RecoveryCheck -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct RECT { public int Left, Top, Right, Bottom; }

[StructLayout(LayoutKind.Sequential)]
public struct POINT { public int X, Y; }

[StructLayout(LayoutKind.Sequential)]
public struct WINDOWPLACEMENT { public uint length, flags, showCmd; public POINT ptMinPosition, ptMaxPosition; public RECT rcNormalPosition; }

public delegate bool EnumProc(IntPtr window, IntPtr parameter);

[DllImport("user32.dll")]
public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetWindowPlacement(IntPtr window, ref WINDOWPLACEMENT placement);

[DllImport("user32.dll")]
public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

[DllImport("user32.dll")]
public static extern uint GetDpiForWindow(IntPtr window);

[DllImport("user32.dll")]
public static extern int GetSystemMetricsForDpi(int index, uint dpi);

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

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool PostMessageW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);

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
'@
}
$api = [Meiga.Tools.RecoveryCheck]

$WM_COMMAND = 0x0111
$GW_OWNER = 4
$SW_SHOWMINIMIZED = 2
$SW_SHOWMAXIMIZED = 3
$WPF_RESTORETOMAXIMIZED = 0x0002
# The 2 s that meiga waits after a change before it saves it, and 1 s more:
# then a change that meiga had to write is written.
$quietSeconds = 3

$name = "meiga-check-recovery-$PID"
$work = Join-Path ([IO.Path]::GetTempPath()) $name
# meiga reads its configuration from %APPDATA%\meiga\config.toml, and saves
# its session in %LOCALAPPDATA%\meiga\session.toml (ADR 0049), which it
# restores (ADR 0050): folders of its own keep the ones of the user as they
# are. The second configuration has an error.
$appdata = Join-Path $work 'appdata'
$appdataWrong = Join-Path $work 'appdata-wrong'
$localappdata = Join-Path $work 'local'
$meiga = Join-Path $localappdata 'meiga'
$session = Join-Path $meiga 'session.toml'
foreach ($folder in (Join-Path $appdata 'meiga'), (Join-Path $appdataWrong 'meiga'), $meiga) {
    $null = New-Item -ItemType Directory -Force -Path $folder
}
$utf8 = [Text.UTF8Encoding]::new($false)
# Throws on bytes that are not UTF-8.
$strictUtf8 = [Text.UTF8Encoding]::new($false, $true)
# The default profile runs cmd, without the shell integration of meiga: its
# tabs never tell their folder.
$profileName = "Proba $([char]0x00F1)"
$config = @"
default_profile = "$profileName"
shell_integration = false

[[profiles]]
name = "$profileName"
command = "cmd.exe /d"
"@
[IO.File]::WriteAllText((Join-Path $appdata 'meiga\config.toml'), $config, $utf8)
# The same, with an unknown key on its first line.
$wrongConfig = Join-Path $appdataWrong 'meiga\config.toml'
[IO.File]::WriteAllText($wrongConfig, "colour = `"red`"`n$config", $utf8)
$configProblems = "There are errors in $($wrongConfig):`n`nLine 1, column 1: unknown key ``colour```n`nmeiga ignored them, and uses its default values instead."

# What meiga says when it leaves the file as it is.
$left = 'left it as it is: it did not restore the session, and saves nothing of this window in it.'

# As per monitor (v2), the same as meiga, the places of the window are in
# pixels.
$previousDpi = $api::SetThreadDpiAwarenessContext([IntPtr]::new(-4))

# Waits until $Condition is true, or throws what $Failure says.
function Wait-For([scriptblock]$Condition, [scriptblock]$Failure) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while (-not (& $Condition)) {
        if ($process -and $process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode): $(& $Failure)"
        }
        if ([DateTime]::UtcNow -gt $deadline) { throw (& $Failure) }
        Start-Sleep -Milliseconds 20
    }
}

# Starts meiga.exe with $AppData as its APPDATA, and waits until it shows its
# window. Sets $process, its window, $window, the thread of its window,
# $thread, and its dots per inch, $dpi.
function Start-Meiga([string]$AppData = $appdata) {
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.WorkingDirectory = $work
    $info.Environment['APPDATA'] = $AppData
    $info.Environment['LOCALAPPDATA'] = $localappdata
    $script:process = [Diagnostics.Process]::Start($info)
    $script:processes.Add($process)
    # WaitForInputIdle returns when meiga waits for messages, also those of
    # its message box. It fails if the process has already ended.
    $idle = try { $process.WaitForInputIdle($TimeoutSeconds * 1000) } catch { $false }
    if (-not $idle) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) before it opened its window."
        }
        throw "$exe did not open its window within $TimeoutSeconds s."
    }
    Wait-For { $process.Refresh(); $process.MainWindowHandle -ne [IntPtr]::Zero } { "$exe did not show its window." }
    $script:window = $process.MainWindowHandle
    $processId = [uint32]0
    $script:thread = $api::GetWindowThreadProcessId($window, [ref]$processId)
    $script:dpi = $api::GetDpiForWindow($window)
}

# Asks the window to close, and waits until meiga.exe ends, with exit code 0,
# after $What: without asking, since no command runs.
function Stop-Meiga([string]$What) {
    if (-not $process.CloseMainWindow()) {
        throw "Could not ask the window of $exe to close, after $What."
    }
    if (-not $process.WaitForExit(($TimeoutSeconds + 10) * 1000)) {
        throw "$exe was still running $($TimeoutSeconds + 10) s after its window was asked to close, after ${What}: did it ask something?"
    }
    if ($process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($process.ExitCode) instead of 0, after $What."
    }
}

# The message box of meiga, after $What: one, which the window owns, once it
# is on the screen, with the title meiga and one button. Returns it, its
# button, and its text.
function Get-Dialog([string]$What) {
    Wait-For { @($api::DialogsOf($thread)).Count -gt 0 } { "$What, the window did not show a message box." }
    $dialogs = @($api::DialogsOf($thread))
    if ($dialogs.Count -ne 1) {
        throw "$What, the window showed $($dialogs.Count) message boxes instead of one."
    }
    $dialog = $dialogs[0]
    if (-not $api::IsWindowVisible($window)) {
        throw "$What, the message box opened before the window of $exe was on the screen."
    }
    $owner = $api::GetWindow($dialog, $GW_OWNER)
    if ($owner -ne $window) {
        throw "$What, the owner of the message box is the window $owner, instead of the one of $exe, $window."
    }
    $title = $api::TextOf($dialog)
    if ($title -cne 'meiga') {
        throw "$What, the message box has the title '$title' instead of 'meiga'."
    }
    $buttons = @($api::ButtonsOf($dialog))
    if ($buttons.Count -ne 1) {
        throw "$What, the message box has $($buttons.Count) buttons instead of one."
    }
    [pscustomobject]@{
        Window = $dialog
        Button = $buttons[0]
        Text = $api::MessageOf($dialog).Replace("`r`n", "`n")
    }
}

# Checks that the message box $Dialog says $Expected, after $What.
function Assert-Text($Dialog, [string]$Expected, [string]$What) {
    if ($Dialog.Text -cne $Expected) {
        throw "$What, the message box says:`n$($Dialog.Text)`n... instead of:`n$Expected"
    }
}

# Checks that the message box $Dialog starts with $Head, ends with $Tail,
# and has $Inside between them, after $What: the error of Windows, whose
# text depends on its language.
function Assert-Around($Dialog, [string]$Head, [string]$Inside, [string]$Tail, [string]$What) {
    $text = $Dialog.Text
    if (-not $text.StartsWith($Head, [StringComparison]::Ordinal) -or
        -not $text.EndsWith($Tail, [StringComparison]::Ordinal) -or
        $text.Length -lt $Head.Length + $Tail.Length -or
        -not $text.Substring($Head.Length, $text.Length - $Head.Length - $Tail.Length).Contains($Inside)) {
        throw "$What, the message box says:`n$text`n... instead of:`n$Head...$Inside...$Tail"
    }
}

# Presses the button of the message box $Dialog, as the mouse does, and waits
# until the box closes.
function Close-Dialog($Dialog) {
    $id = $api::GetDlgCtrlID($Dialog.Button)
    if (-not $api::PostMessageW($Dialog.Window, $WM_COMMAND, [UIntPtr]::new([uint64]$id), $Dialog.Button)) {
        throw "Could not press the button of the message box: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    Wait-For { -not $api::IsWindow($Dialog.Window) } { 'The message box did not close when its button was pressed.' }
}

# Checks that the window shows no message box, a second after it opened,
# after $What.
function Assert-NoDialog([string]$What) {
    Start-Sleep -Seconds 1
    $dialogs = @($api::DialogsOf($thread))
    if ($dialogs.Count -gt 0) {
        throw "$What, the window showed a message box: $($api::MessageOf($dialogs[0]).Replace("`r`n", "`n"))"
    }
}

# $Text as a string of TOML, as meiga writes it (see `Quoted` in
# crates/meiga-core/src/saved.rs): between double quotes if it needs no
# escape; between single quotes if it has no single quote nor control
# character; and otherwise between double quotes, with its escapes.
function ConvertTo-TomlString([string]$Text) {
    $control = @($Text.ToCharArray() | Where-Object { [char]::IsControl($_) }).Count -gt 0
    if (-not $control -and $Text.IndexOfAny([char[]]'"\') -lt 0) { return "`"$Text`"" }
    if (-not $control -and -not $Text.Contains("'")) { return "'$Text'" }
    $escaped = [Text.StringBuilder]::new('"')
    foreach ($character in $Text.ToCharArray()) {
        $null = switch ([int]$character) {
            0x22 { $escaped.Append('\"') }
            0x5C { $escaped.Append('\\') }
            default {
                if ([char]::IsControl($character)) { $escaped.Append(('\u{0:X4}' -f [int]$character)) }
                else { $escaped.Append($character) }
            }
        }
    }
    $escaped.Append('"').ToString()
}

# A window of the session: its rectangle, while it is not maximized, whether
# it is maximized, and the dots per inch of its monitor, if the session has
# them. The windows of this check are at least 900 pixels wide at the dots per
# inch of the monitor: wider than the narrowest window of meiga up to a scale
# of 200 %, of 880, so that Windows keeps their size; and, from their corners,
# they fit in the screen of the CI, of 1024 × 768.
function New-Window([int]$X, [int]$Y, [int]$Width, [int]$Height, [bool]$Maximized = $false, [int]$Dpi = 0) {
    [pscustomobject]@{ X = $X; Y = $Y; Width = $Width; Height = $Height; Maximized = $Maximized; Dpi = $Dpi }
}

# A tab of the session, of the default profile, with $Folder and
# $LinuxHome, its home folder of Linux, if it has them.
function New-Tab([string]$Folder, [string]$LinuxHome) {
    [pscustomobject]@{ Folder = $Folder; Home = $LinuxHome }
}

# The text of session.toml of the version $Version for the window $Window,
# and the tabs $Tabs, the first one active, as crates/meiga-core/src/saved.rs
# writes it.
function Format-Session($Window, [object[]]$Tabs, [int]$Version = 2) {
    $lines = [Collections.Generic.List[string]]::new()
    $lines.AddRange([string[]]@(
            "version = $Version"
            ''
            '[window]'
            "x = $($Window.X)"
            "y = $($Window.Y)"
            "width = $($Window.Width)"
            "height = $($Window.Height)"
        ))
    if ($Window.Dpi -gt 0) { $lines.Add("dpi = $($Window.Dpi)") }
    $lines.Add("maximized = $(if ($Window.Maximized) { 'true' } else { 'false' })")
    $lines.Add('active = 1')
    foreach ($tab in $Tabs) {
        $lines.AddRange([string[]]@('', '[[tab]]', "profile = $(ConvertTo-TomlString $profileName)"))
        if ($tab.Folder) { $lines.Add("folder = $(ConvertTo-TomlString $tab.Folder)") }
        if ($tab.Home) { $lines.Add("home = $(ConvertTo-TomlString $tab.Home)") }
    }
    ($lines -join "`n") + "`n"
}

# Where Windows says that the window is, as meiga writes it (see
# `placement_of` in crates/meiga-win/src/window.rs): the rectangle of the
# window while it is neither maximized nor minimized, and whether it is
# maximized, also while it is minimized after being maximized; and the dots
# per inch of its monitor.
function Get-Placement {
    $placement = [Meiga.Tools.RecoveryCheck+WINDOWPLACEMENT]::new()
    $placement.length = [uint32][Runtime.InteropServices.Marshal]::SizeOf($placement)
    if (-not $api::GetWindowPlacement($window, [ref]$placement)) {
        throw "Could not read where the window of $exe is: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    $rect = $placement.rcNormalPosition
    New-Window $rect.Left $rect.Top ($rect.Right - $rect.Left) ($rect.Bottom - $rect.Top) (
        $placement.showCmd -eq $SW_SHOWMAXIMIZED -or
        ($placement.showCmd -eq $SW_SHOWMINIMIZED -and ($placement.flags -band $WPF_RESTORETOMAXIMIZED) -ne 0)) (
        $api::GetDpiForWindow($window))
}

function Show-Placement($Window) {
    "$($Window.X), $($Window.Y), $($Window.Width) x $($Window.Height)$(if ($Window.Maximized) { ', maximized' })"
}

# Checks that the window is where $Expected says, after $What.
function Assert-Placement($Expected, [string]$What) {
    $placement = Get-Placement
    if ((Show-Placement $placement) -cne (Show-Placement $Expected)) {
        throw "$What, the window is at $(Show-Placement $placement), instead of $(Show-Placement $Expected)."
    }
}

# The size of a window of $Width × $Height pixels at $From dots per inch, at
# $To, as meiga gives it (see `scaled` in crates/meiga-win/src/window.rs):
# its client area keeps its size in device-independent pixels, rounded to
# the nearest pixel, and the frame of Windows of $To, which resizes the
# window (SM_CXPADDEDBORDER and SM_CYSIZEFRAME), goes on its sides and below
# it, as the title bar of meiga has it.
function Get-ScaledSize([int]$Width, [int]$Height, [int]$From, [int]$To) {
    $before = $api::GetSystemMetricsForDpi(92, $From) + $api::GetSystemMetricsForDpi(33, $From)
    $after = $api::GetSystemMetricsForDpi(92, $To) + $api::GetSystemMetricsForDpi(33, $To)
    $scale = { param([long]$Pixels) [long][Math]::Floor(($Pixels * $To + [Math]::Floor($From / 2)) / $From) }
    [Math]::Max(1, (& $scale ([Math]::Max(0, $Width - 2 * $before))) + 2 * $after)
    [Math]::Max(1, (& $scale ([Math]::Max(0, $Height - $before))) + $after)
}

# The bytes of session.toml, or $null if it is not a file. It reads it
# sharing it also to be deleted, so that meiga can always replace it.
function Read-Session {
    foreach ($try in 1..20) {
        if (-not [IO.File]::Exists($session)) { return $null }
        try {
            $stream = [IO.FileStream]::new($session, [IO.FileMode]::Open, [IO.FileAccess]::Read,
                [IO.FileShare]::ReadWrite -bor [IO.FileShare]::Delete)
        }
        catch {
            Start-Sleep -Milliseconds 10
            continue
        }
        try {
            $buffer = [IO.MemoryStream]::new()
            $stream.CopyTo($buffer)
            return , $buffer.ToArray()
        }
        finally {
            $stream.Dispose()
        }
    }
    throw "Could not read $session."
}

# $Bytes as text, for a message.
function Show-Bytes([byte[]]$Bytes) {
    if ($null -eq $Bytes) { return '(no file)' }
    try { $strictUtf8.GetString($Bytes) } catch { "(not UTF-8) $($utf8.GetString($Bytes))" }
}

# Whether $A and $B are the same bytes.
function Test-Same([byte[]]$A, [byte[]]$B) {
    $null -ne $A -and $null -ne $B -and
    [Collections.StructuralComparisons]::StructuralEqualityComparer.Equals($A, $B)
}

# Waits until session.toml says $Expected, after $What.
function Wait-Session([string]$Expected, [string]$What) {
    $bytes = $utf8.GetBytes($Expected)
    $deadline = [DateTime]::UtcNow.AddSeconds($quietSeconds + $TimeoutSeconds)
    while ($true) {
        $ended = $process.HasExited
        $found = Read-Session
        if (Test-Same $found $bytes) { return }
        if ($ended -or [DateTime]::UtcNow -gt $deadline) {
            throw "$What, session.toml says:`n$(Show-Bytes $found)`ninstead of:`n$Expected"
        }
        Start-Sleep -Milliseconds 20
    }
}

# Checks that session.toml still has the bytes $Expected, after $What.
function Assert-Kept([byte[]]$Expected, [string]$What) {
    $found = Read-Session
    if (-not (Test-Same $found $Expected)) {
        throw "$What, session.toml says:`n$(Show-Bytes $found)`ninstead of:`n$(Show-Bytes $Expected)"
    }
}

# The names of the copies that meiga kept next to session.toml, as it names
# them, in the order of their names.
function Get-Copies {
    @(Get-ChildItem -LiteralPath $meiga -File -Force | Where-Object {
            $_.Name -cmatch '^session\.broken-\d{8}-\d{6}(-\d+)?\.toml$'
        } | ForEach-Object Name | Sort-Object)
}

# The copy that meiga made after $What, of the copies $Before: it has to be
# one, whose name has a date and a time from $Start, truncated to the second,
# to $End, and the bytes $Bytes. Returns its name.
function Get-NewCopy([string[]]$Before, [byte[]]$Bytes, [DateTime]$Start, [DateTime]$End, [string]$What) {
    $new = @(Get-Copies | Where-Object { $_ -cnotin $Before })
    if ($new.Count -ne 1) {
        throw "$What, meiga made $($new.Count) copies of session.toml instead of one: $($new -join ', ')."
    }
    $copy = $new[0]
    $null = $copy -cmatch '^session\.broken-(\d{8}-\d{6})'
    $stamp = [DateTime]::ParseExact($Matches[1], 'yyyyMMdd-HHmmss', [Globalization.CultureInfo]::InvariantCulture)
    $from = $Start.AddTicks(-($Start.Ticks % [TimeSpan]::TicksPerSecond))
    if ($stamp -lt $from -or $stamp -gt $End) {
        throw "$What, the copy $copy has the time $($stamp.ToString('s')), which is not from $($from.ToString('s')) to $($End.ToString('s')), when meiga started."
    }
    $kept = [IO.File]::ReadAllBytes((Join-Path $meiga $copy))
    if (-not (Test-Same $kept $Bytes)) {
        throw "$What, the copy $copy has $($kept.Length) bytes that are not the $($Bytes.Length) of the file."
    }
    $copy
}

# Checks that the copies next to session.toml are $Expected, after $What.
function Assert-Copies([string[]]$Expected, [string]$What) {
    $found = (Get-Copies) -join ', '
    $wanted = (@($Expected) | Sort-Object) -join ', '
    if ($found -cne $wanted) {
        throw "$What, the copies next to session.toml are '$found', instead of '$wanted'."
    }
}

$process = $null
$window = [IntPtr]::Zero
$thread = [uint32]0
$dpi = 96
$processes = [Collections.Generic.List[Diagnostics.Process]]::new()
try {
    # 1. Over a file that is not UTF-8 text, next to files that meigas that
    # ended abruptly left, and to others: meiga deletes the ones that it left,
    # keeps the file as a copy, opens a new session, and says it once the
    # window is on the screen; and then it writes the new session.
    $leftovers = 'session.toml.4242.tmp', 'session.toml.17.tmp'
    $others = 'session.toml.tmp', 'session.toml.12a.tmp', 'notas.txt'
    foreach ($file in $leftovers + $others) {
        [IO.File]::WriteAllText((Join-Path $meiga $file), $file, $utf8)
    }
    $notText = [byte[]]($utf8.GetBytes("version = 2`n") + [byte[]](0xFF, 0x0A))
    [IO.File]::WriteAllBytes($session, $notText)
    $what = 'Over a file that is not UTF-8 text'
    $start = [DateTime]::Now
    Start-Meiga
    $dialog = Get-Dialog $what
    $first = Get-NewCopy @() $notText $start ([DateTime]::Now) $what
    Assert-Text $dialog "There is an error in $($session):`n`nLine 2, column 1: the file is not UTF-8 text`n`nmeiga kept the file as $first, next to it, and opened a new session." $what
    foreach ($file in $leftovers) {
        if ([IO.File]::Exists((Join-Path $meiga $file))) {
            throw "$what, meiga left $file, which a meiga that ended abruptly left next to session.toml."
        }
    }
    foreach ($file in $others) {
        if ([IO.File]::ReadAllText((Join-Path $meiga $file)) -cne $file) {
            throw "$what, $file, which meiga does not write, changed."
        }
    }
    Close-Dialog $dialog
    Wait-Session (Format-Session (Get-Placement) @(New-Tab)) "$what, once the message box closed"
    Stop-Meiga $what
    Write-Host "OK: over a file that is not UTF-8 text, meiga deletes the files that meigas that ended abruptly left next to it, and leaves the others; and, once the window is on the screen, a message box that it owns tells the problem, with its line and its column, and the copy of the file, with its bytes, $first; and meiga writes its new session in session.toml."

    # 2. Five more files with something wrong, of each kind, each one to its
    # copy: only the three newest copies stay, and the files of the user whose
    # names look like theirs stay as they were.
    $alike = 'session.broken-notas.toml', 'session.broken-20000101-000000-x.toml', 'session.broken-20000101-000000.toml.bak'
    foreach ($file in $alike) {
        [IO.File]::WriteAllText((Join-Path $meiga $file), $file, $utf8)
    }
    $copies = [Collections.Generic.List[string]]::new()
    $copies.Add($first)
    $cases = @(
        [pscustomobject]@{ What = 'Over an empty file'; Bytes = [byte[]]@(); Problem = '`version` is missing' }
        [pscustomobject]@{ What = 'Over a file of 1 MiB and a byte'; Bytes = [byte[]]::new(1MB + 1); Problem = 'the file has more than 1 MiB' }
        [pscustomobject]@{
            What = 'Over a file that is not TOML'
            Bytes = $utf8.GetBytes("version = 2`n[window`n")
            Problem = 'Line 2, column 8: unclosed table, expected `]`'
        }
        [pscustomobject]@{
            What = 'Over a file with a wrong value'
            Bytes = $utf8.GetBytes("version = 2`n`n[window]`nx = 0`ny = 0`nwidth = 0`nheight = 480`nmaximized = false`n")
            Problem = 'Line 6, column 9: `width` has to be from 1 to 4294967295, not 0'
        }
        [pscustomobject]@{
            What = 'Over a file with an unknown key'
            Bytes = $utf8.GetBytes("version = 2`ncolour = `"red`"`n")
            Problem = 'Line 2, column 1: unknown key `colour`'
        }
    )
    foreach ($case in $cases) {
        [IO.File]::WriteAllBytes($session, $case.Bytes)
        $start = [DateTime]::Now
        Start-Meiga
        $dialog = Get-Dialog $case.What
        $copy = Get-NewCopy $copies $case.Bytes $start ([DateTime]::Now) $case.What
        Assert-Text $dialog "There is an error in $($session):`n`n$($case.Problem)`n`nmeiga kept the file as $copy, next to it, and opened a new session." $case.What
        $copies.Add($copy)
        Close-Dialog $dialog
        Stop-Meiga $case.What
    }
    Assert-Copies $copies[3..5] 'After six files with something wrong'
    foreach ($file in $alike) {
        if ([IO.File]::ReadAllText((Join-Path $meiga $file)) -cne $file) {
            throw "After six files with something wrong, $file, which meiga did not make, changed."
        }
    }
    Write-Host "OK: an empty file, one of more than 1 MiB, one that is not TOML, one with a wrong value and one with an unknown key go each one to its copy, with its bytes, and the message box tells each problem, with its line and its column; only the three newest copies stay, $(($copies[3..5]) -join ', '), and the files of the user whose names look like theirs stay as they were."

    # 3. A file of a later version, of a newer meiga, with a key that this one
    # does not know: meiga neither restores it nor writes over it.
    $newer = $utf8.GetBytes("version = 3`n`n[window]`nx = 64`ny = 48`nwidth = 800`nheight = 600`nmaximized = false`nlayout = `"tiles`"`n")
    [IO.File]::WriteAllBytes($session, $newer)
    $what = 'Over a file of a newer meiga'
    Start-Meiga
    $dialog = Get-Dialog $what
    Assert-Text $dialog "$session is of version 3, of a newer meiga: this one reads up to version 2.`n`nmeiga $left" $what
    Close-Dialog $dialog
    Start-Sleep -Seconds $quietSeconds
    Assert-Kept $newer "$what, $quietSeconds s after the message box closed"
    Stop-Meiga $what
    Assert-Kept $newer "$what, once the window closed"
    Assert-Copies $copies[3..5] $what
    Write-Host 'OK: over a file of a later version, of a newer meiga, the message box tells it, and meiga neither restores it nor writes over it, also when its window closes.'

    # 4. A folder in the place of the file, which meiga cannot read: Windows
    # denies the access (error 5).
    Remove-Item -LiteralPath $session
    $null = New-Item -ItemType Directory -Path $session
    $what = 'Over a folder in the place of session.toml'
    Start-Meiga
    $dialog = Get-Dialog $what
    Assert-Around $dialog "meiga could not read $($session): " '(os error 5)' "`n`nIt $left" $what
    Close-Dialog $dialog
    Start-Sleep -Seconds $quietSeconds
    Stop-Meiga $what
    if (-not [IO.Directory]::Exists($session) -or @(Get-ChildItem -LiteralPath $session -Force).Count -ne 0) {
        throw "$what, meiga wrote something there."
    }
    Assert-Copies $copies[3..5] $what
    Remove-Item -LiteralPath $session
    Write-Host 'OK: over a folder in the place of session.toml, which meiga cannot read, the message box tells it, and meiga writes nothing.'

    # 5. A file with something wrong that another program keeps open, letting
    # it be read but not renamed: Windows refuses the copy (error 32).
    $unknown = $utf8.GetBytes("version = 2`ncolour = `"red`"`n")
    [IO.File]::WriteAllBytes($session, $unknown)
    $what = 'Over a file with something wrong that another program keeps open'
    $open = [IO.File]::Open($session, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    try {
        Start-Meiga
        $dialog = Get-Dialog $what
        Assert-Around $dialog "There is an error in $($session):`n`nLine 2, column 1: unknown key ``colour```n`nmeiga could not keep a copy of the file (" '(os error 32)' "), so it $left" $what
        Close-Dialog $dialog
    }
    finally {
        $open.Dispose()
    }
    Start-Sleep -Seconds $quietSeconds
    Stop-Meiga $what
    Assert-Kept $unknown "$what, once the window closed"
    Assert-Copies $copies[3..5] $what
    Write-Host 'OK: over a file with something wrong that another program keeps open without letting it be renamed, the message box tells it, and meiga writes nothing.'

    # 6. With errors in config.toml too, one message box tells both, the
    # ones of the configuration first.
    [IO.File]::WriteAllBytes($session, $notText)
    $what = 'With errors in config.toml, over a file that is not UTF-8 text'
    $start = [DateTime]::Now
    Start-Meiga $appdataWrong
    $dialog = Get-Dialog $what
    $copy = Get-NewCopy $copies $notText $start ([DateTime]::Now) $what
    Assert-Text $dialog "$configProblems`n`nThere is an error in $($session):`n`nLine 2, column 1: the file is not UTF-8 text`n`nmeiga kept the file as $copy, next to it, and opened a new session." $what
    $copies.Add($copy)
    Close-Dialog $dialog
    Wait-Session (Format-Session (Get-Placement) @(New-Tab)) "$what, once the message box closed"
    Stop-Meiga $what
    Assert-Copies $copies[4..6] $what
    Write-Host 'OK: with errors in config.toml too, one message box tells both, the ones of the configuration first.'

    # 7. A session of version 1, of meiga 7.1 and 7.2, without the dots per
    # inch of the window, restores, without a message box; and meiga saves it
    # as version 2, with them.
    $older = New-Window 72 56 900 520
    $tabs = @(New-Tab $work)
    [IO.File]::WriteAllText($session, (Format-Session $older $tabs -Version 1), $utf8)
    $what = 'Over a session of version 1'
    Start-Meiga
    Assert-NoDialog $what
    Assert-Placement $older $what
    $expected = Format-Session (Get-Placement) $tabs
    Stop-Meiga $what
    Wait-Session $expected "$what, once the window closed"
    Assert-Copies $copies[4..6] $what
    Write-Host 'OK: a session of version 1, of an older meiga, restores without a message box, and meiga saves it as version 2, with the dots per inch of the window.'

    # 8. A session saved at twice the dots per inch of the monitor opens with
    # the same corner, and the size that keeps its client area in
    # device-independent pixels. A tab with a folder of Linux, which waits,
    # keeps its home folder of Linux, which meiga saves again. The window is
    # 1800 pixels wide, about 900 at the dots per inch of the monitor.
    $other = 2 * $dpi
    $large = New-Window 64 48 1800 900 -Dpi $other
    $tabs = @((New-Tab $work), (New-Tab '/home/ana/web' '/home/ana'))
    [IO.File]::WriteAllText($session, (Format-Session $large $tabs), $utf8)
    $what = "Over a session saved at $other dots per inch"
    Start-Meiga
    Assert-NoDialog $what
    $width, $height = Get-ScaledSize $large.Width $large.Height $other $dpi
    Assert-Placement (New-Window $large.X $large.Y $width $height) "$what, on a monitor of $dpi"
    $expected = Format-Session (Get-Placement) $tabs
    Stop-Meiga $what
    Wait-Session $expected "$what, once the window closed"
    Write-Host "OK: a session saved at $other dots per inch opens, on a monitor of $dpi, with the same corner, and the size that keeps its client area in device-independent pixels, $($large.Width) x $($large.Height) to $width x $height; and a tab with a folder of Linux keeps its home folder of Linux, which meiga saves again."
}
finally {
    foreach ($meigaProcess in $processes) {
        if (-not $meigaProcess.HasExited) {
            # With the programs of its tabs, and their consoles.
            try { $meigaProcess.Kill($true) }
            catch { Write-Host "Could not end $exe and the programs of its tabs: $($_.Exception.Message)" }
        }
        $meigaProcess.Dispose()
    }
    $null = $api::SetThreadDpiAwarenessContext($previousDpi)
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
