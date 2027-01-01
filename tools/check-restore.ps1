<#
.SYNOPSIS
Checks that meiga.exe restores the session that it saved in
%LOCALAPPDATA%\meiga\session.toml (ADR 0050): the window where it was, the
tabs, with their names, folders and groups, which start only when they are
shown; and when it does not restore it.

.DESCRIPTION
Starts meiga.exe eleven times, with folders of its own for its configuration
and for its local data, where the check writes session.toml before most
starts. The configuration makes its default profile, "Proba ñ", run a
PowerShell script that tells the check, in a file of its own, that it
started, and in which folder; and turns off the shell integration of meiga,
so that the tabs never tell their folders. A tab of the session runs the
same script as its command line, which it tells too.

First, with a session of six tabs, the second one active, with a name; three
groups, the third one collapsed; a tab of a profile that is not there any
more; and a tab of a command line, it checks that:

- the window opens where the file says, with the name of the active tab as
  its title, and only the program of that tab starts, in its folder: nothing
  else starts in 3 s; and meiga saves the same session, with the dots per
  inch of the window, and the default profile for the tab whose profile is
  gone;
- "Duplicate tab", in the menu that the right button opens on the first tab,
  which waits, opens its copy right after it, which starts at once in its
  folder, while the first tab still waits;
- Ctrl+4, Ctrl+5 and Ctrl+6 show the next tabs, each of which starts then
  in its folder: the tab of the profile that is gone runs the default
  profile, and the one of the command line runs it;
- the window closes without asking, and the file keeps all the tabs: the
  ones that never started as they came, and the copy.

Then, it checks that:

- while a meiga that restored the session is open, another one neither
  restores it, and opens the default profile in the home folder, nor saves
  it, also when it closes;
- a program and a group on the command line go after the restored tabs:
  the tab of the program is the active one, and starts in the folder of
  meiga, as the tab of the group does in the home folder, as always, while
  the restored tabs wait;
- a window that was maximized opens maximized, and keeps its rectangle for
  when it is restored; minimized, if the program that starts meiga asks for
  it, it is restored maximized; and maximized, if that program asks for it,
  over a window that was not;
- a window against the left side of the leftmost monitor, with the invisible
  part of its frame off it, stays there; and one whose top-left corner is on
  no monitor, on the left of all of them, opens at the top-left corner of the
  work area of the nearest one, with its size;
- a session with only the window, as when the last tab closed it, opens the
  window there, with a tab of the default profile;
- with session = false in config.toml, meiga neither restores the session
  nor writes over it.

A session of version 1, and one saved at other dots per inch, are for
check-recovery.ps1 (ADR 0051).

It needs PowerShell 7 (pwsh) in the PATH, for the script in the terminal,
and nobody using the mouse or the keyboard on the window meanwhile. The
right button goes 90 pixels at a scale of 100 % from the left side of the
window, on the first tab, while the bar scrolls nothing: the first window is
960 pixels wide at a scale of 100 %, wider at a larger scale, so that the six
tabs fit, if the work area of the monitor is wide enough.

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

if (-not ('Meiga.Tools.RestoreCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name RestoreCheck -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct RECT { public int Left, Top, Right, Bottom; }

[StructLayout(LayoutKind.Sequential)]
public struct POINT { public int X, Y; }

[StructLayout(LayoutKind.Sequential)]
public struct MSG { public IntPtr hwnd; public uint message; public UIntPtr wParam; public IntPtr lParam; public uint time; public int x, y; }

[StructLayout(LayoutKind.Sequential)]
public struct WINDOWPLACEMENT { public uint length, flags, showCmd; public POINT ptMinPosition, ptMaxPosition; public RECT rcNormalPosition; }

[StructLayout(LayoutKind.Sequential)]
public struct MONITORINFO { public uint cbSize; public RECT rcMonitor, rcWork; public uint dwFlags; }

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

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetWindowPlacement(IntPtr window, ref WINDOWPLACEMENT placement);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool ShowWindow(IntPtr window, int command);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsZoomed(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsIconic(IntPtr window);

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

[DllImport("user32.dll")]
public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);

[DllImport("user32.dll")]
public static extern uint GetDpiForWindow(IntPtr window);

[DllImport("user32.dll")]
public static extern int GetSystemMetricsForDpi(int index, uint dpi);

[DllImport("user32.dll")]
public static extern int GetSystemMetrics(int index);

[DllImport("user32.dll")]
public static extern IntPtr MonitorFromPoint(POINT point, uint flags);

[DllImport("user32.dll")]
public static extern IntPtr MonitorFromWindow(IntPtr window, uint flags);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool GetMonitorInfoW(IntPtr monitor, ref MONITORINFO info);

[DllImport("shcore.dll")]
public static extern int GetDpiForMonitor(IntPtr monitor, int type, out uint x, out uint y);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool PostMessageW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);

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
'@
}
$api = [Meiga.Tools.RestoreCheck]

$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_MOUSEMOVE = 0x0200
$WM_RBUTTONDOWN = 0x0204
$WM_RBUTTONUP = 0x0205
$MK_RBUTTON = 0x0002
$MAPVK_VK_TO_VSC = 0
$SM_XVIRTUALSCREEN = 76
$MONITOR_DEFAULTTONULL = 0
$MONITOR_DEFAULTTONEAREST = 2
$SW_SHOWMINIMIZED = 2
$SW_SHOWMAXIMIZED = 3
$SW_RESTORE = 9
$WPF_RESTORETOMAXIMIZED = 0x0002
$VK_RETURN = 0x0D
$VK_CONTROL = 0x11
$VK_DOWN = 0x28
$VK_LCONTROL = 0xA2
# The keys that Ctrl sets down: Ctrl and the left one.
$ctrlKeys = $VK_CONTROL, $VK_LCONTROL
# The 2 s that meiga waits after a change before it saves it, and 1 s more:
# then a change that meiga had to write is written.
$quietSeconds = 3

# The script of the tabs: once it starts, it hides its cursor, so that it
# never blinks, and writes its tag and its folder in a file of its own, named
# after its process, in the folder $Started. Then it waits until its console
# closes.
$source = @'
param([Parameter(Mandatory)][string]$Started, [Parameter(Mandatory)][string]$Tag)
$ErrorActionPreference = 'Stop'
[Console]::Out.Write("$([char]27)[?25l")
$file = Join-Path $Started "$PID.txt"
[IO.File]::WriteAllText("$file.tmp", "$Tag`n$((Get-Location).ProviderPath)", [Text.UTF8Encoding]::new($false))
[IO.File]::Move("$file.tmp", $file)
while ($true) { Start-Sleep -Seconds 600 }
'@

$name = "meiga-check-restore-$PID"
$work = Join-Path ([IO.Path]::GetTempPath()) $name
$script = Join-Path $work 'tab.ps1'
$started = Join-Path $work 'started'
# meiga reads its configuration from %APPDATA%\meiga\config.toml, and saves
# its session in %LOCALAPPDATA%\meiga\session.toml (ADR 0049), and restores
# it (ADR 0050): folders of its own keep the ones of the user as they are,
# and meiga does not restore the session of the user. The second
# configuration turns the session off.
$appdata = Join-Path $work 'appdata'
$appdataOff = Join-Path $work 'appdata-off'
$localappdata = Join-Path $work 'local'
$meiga = Join-Path $localappdata 'meiga'
$session = Join-Path $meiga 'session.toml'
# The folders of the tabs of the session: the second one, with a single quote
# and a letter outside ASCII, goes in the file between double quotes, with its
# escapes.
$folders = @(foreach ($folder in 'un', "dous O'Brien $([char]0x00F1)", 'tres', 'catro', 'cinco', 'seis') {
        Join-Path $work $folder
    })
foreach ($folder in @((Join-Path $appdata 'meiga'), (Join-Path $appdataOff 'meiga'), $meiga, $started) + $folders) {
    $null = New-Item -ItemType Directory -Force -Path $folder
}
$utf8 = [Text.UTF8Encoding]::new($false)
[IO.File]::WriteAllText($script, $source, $utf8)
# Where the default profile starts.
$userHome = $env:USERPROFILE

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

# true or false, as TOML writes them.
function Format-Boolean([bool]$Value) {
    if ($Value) { 'true' } else { 'false' }
}

# The command line of $Arguments, a program and its arguments, as meiga makes
# it (see `command_line` in crates/meiga-core/src/shell.rs): each one with a
# space or a tab between double quotes. The check gives meiga none with a
# quote, nor one with a space that ends with a backslash, which meiga
# escapes.
function Join-CommandLine([string[]]$Arguments) {
    @(foreach ($argument in $Arguments) {
            if ($argument.Contains('"') -or $argument.Length -eq 0) {
                throw "The check cannot give meiga the argument '$argument'."
            }
            if ($argument.IndexOfAny([char[]]" `t") -lt 0) {
                $argument
            }
            elseif ($argument.EndsWith('\')) {
                throw "The check cannot give meiga the argument '$argument'."
            }
            else {
                "`"$argument`""
            }
        }) -join ' '
}

# The program of the script, which tells $Tag, and its arguments.
function Get-Program([string]$Tag) {
    'pwsh', '-NoLogo', '-NoProfile', '-NonInteractive', '-ExecutionPolicy', 'Bypass', '-File', $script,
    '-Started', $started, '-Tag', $Tag
}

# The default profile runs the script, without the shell integration of
# meiga: its tabs never tell their folders.
$profileName = "Proba $([char]0x00F1)"
$config = @"
default_profile = $(ConvertTo-TomlString $profileName)
shell_integration = false

[[profiles]]
name = $(ConvertTo-TomlString $profileName)
command = $(ConvertTo-TomlString (Join-CommandLine (Get-Program 'profile')))
"@
[IO.File]::WriteAllText((Join-Path $appdata 'meiga\config.toml'), $config, $utf8)
[IO.File]::WriteAllText((Join-Path $appdataOff 'meiga\config.toml'), "session = false`n$config", $utf8)
$commandLine = Join-CommandLine (Get-Program 'command')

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

# What the programs of the tabs told since the last Clear-Reports: their tags
# and their folders, in the order in which they started.
function Get-Reports {
    @(Get-ChildItem -LiteralPath $started -Filter '*.txt' -File | Sort-Object LastWriteTimeUtc | ForEach-Object {
            $tag, $folder = [IO.File]::ReadAllText($_.FullName) -split "`n", 2
            [pscustomobject]@{ Tag = $tag; Folder = $folder }
        })
}

function Clear-Reports {
    Remove-Item -Path (Join-Path $started '*') -Force -ErrorAction SilentlyContinue
}

# Waits until the programs of $Count tabs told that they started, after $What,
# and returns the last one, which has to say $Tag and $Folder.
function Wait-Report([int]$Count, [string]$Tag, [string]$Folder, [string]$What) {
    Wait-For { @(Get-Reports).Count -ge $Count } {
        "$What, the programs of $(@(Get-Reports).Count) tabs started, instead of $Count."
    }
    $reports = @(Get-Reports)
    if ($reports.Count -ne $Count) {
        throw "$What, the programs of $($reports.Count) tabs started, instead of $Count."
    }
    $last = $reports[-1]
    if ($last.Tag -cne $Tag -or $last.Folder -ne $Folder) {
        throw "$What, the program that started is the one of '$($last.Tag)', in $($last.Folder), instead of the one of '$Tag', in $Folder."
    }
}

# Checks that no other program of a tab started, after $What, in $Seconds.
function Assert-NoMore([int]$Count, [int]$Seconds, [string]$What) {
    Start-Sleep -Seconds $Seconds
    $reports = @(Get-Reports)
    if ($reports.Count -ne $Count) {
        $more = ($reports | Select-Object -Skip $Count | ForEach-Object { "'$($_.Tag)' in $($_.Folder)" }) -join ', '
        throw "$What, more programs started: $more."
    }
}

# A window of the session: its rectangle, while it is not maximized, whether
# it is maximized, and the dots per inch of its monitor, if the session has
# them (subphase 7.3). The windows of this check are at least 900 pixels wide
# at the dots per inch of the monitor: wider than the narrowest window of
# meiga up to a scale of 175 %, of 827, so that Windows keeps their size; and,
# from their corners, they fit in the screen of the CI, of 1024 × 768. The
# first one is wider at a larger scale (Get-FirstWidth).
function New-Window([int]$X, [int]$Y, [int]$Width, [int]$Height, [bool]$Maximized = $false, [int]$Dpi = 0) {
    [pscustomobject]@{ X = $X; Y = $Y; Width = $Width; Height = $Height; Maximized = $Maximized; Dpi = $Dpi }
}

# How wide the first window is: 960 pixels at a scale of 100 %, at the scale
# of the monitor of its corner, $X and $Y, where the six tabs of its session
# fit in the bar (see Send-RightClickOnFirstTab), and at least 900; but no
# wider than the work area of that monitor, from $X, so that Windows keeps
# its size.
function Get-FirstWidth([int]$X, [int]$Y) {
    $corner = [Meiga.Tools.RestoreCheck+POINT]::new()
    $corner.X = $X
    $corner.Y = $Y
    $monitor = $api::MonitorFromPoint($corner, $MONITOR_DEFAULTTONEAREST)
    $info = [Meiga.Tools.RestoreCheck+MONITORINFO]::new()
    $info.cbSize = [uint32][Runtime.InteropServices.Marshal]::SizeOf($info)
    $monitorDpi = [uint32]0
    $unused = [uint32]0
    # MDT_EFFECTIVE_DPI.
    if (-not $api::GetMonitorInfoW($monitor, [ref]$info) -or $api::GetDpiForMonitor($monitor, 0, [ref]$monitorDpi, [ref]$unused) -ne 0) {
        throw 'Could not read the monitor of the first window.'
    }
    $wide = [int][Math]::Ceiling(960 * $monitorDpi / 96)
    [Math]::Max(900, [Math]::Min($wide, $info.rcWork.Right - $X))
}

# A group of the session.
function New-Group([string]$Name, [string]$Color, [bool]$Collapsed = $false) {
    [pscustomobject]@{ Name = $Name; Color = $Color; Collapsed = $Collapsed }
}

# A tab of the session, of the profile $Profile or, with $Command, of that
# command line; with $Name, $Folder and $Group, from 1, if it has them.
function New-Tab([string]$Profile, [string]$Command, [string]$Name, [string]$Folder, [int]$Group) {
    [pscustomobject]@{ Profile = $Profile; Command = $Command; Name = $Name; Folder = $Folder; Group = $Group }
}

# The text of session.toml for the window $Window and, without $WindowOnly,
# the groups, the tabs and the active tab, from 1, of $State, as
# crates/meiga-core/src/saved.rs writes it.
function Format-Session($Window, $State, [switch]$WindowOnly) {
    $lines = [Collections.Generic.List[string]]::new()
    $lines.AddRange([string[]]@(
            'version = 2'
            ''
            '[window]'
            "x = $($Window.X)"
            "y = $($Window.Y)"
            "width = $($Window.Width)"
            "height = $($Window.Height)"
        ))
    if ($Window.Dpi -gt 0) { $lines.Add("dpi = $($Window.Dpi)") }
    $lines.Add("maximized = $(Format-Boolean $Window.Maximized)")
    if (-not $WindowOnly) {
        $lines.Add("active = $($State.Active)")
        foreach ($group in $State.Groups) {
            $lines.AddRange([string[]]@('', '[[group]]'))
            if ($group.Name) { $lines.Add("name = $(ConvertTo-TomlString $group.Name)") }
            $lines.Add("color = $(ConvertTo-TomlString $group.Color)")
            $lines.Add("collapsed = $(Format-Boolean $group.Collapsed)")
        }
        foreach ($tab in $State.Tabs) {
            $lines.AddRange([string[]]@('', '[[tab]]'))
            if ($tab.Profile) { $lines.Add("profile = $(ConvertTo-TomlString $tab.Profile)") }
            else { $lines.Add("command = $(ConvertTo-TomlString $tab.Command)") }
            if ($tab.Name) { $lines.Add("name = $(ConvertTo-TomlString $tab.Name)") }
            if ($tab.Folder) { $lines.Add("folder = $(ConvertTo-TomlString $tab.Folder)") }
            if ($tab.Group) { $lines.Add("group = $($tab.Group)") }
        }
    }
    ($lines -join "`n") + "`n"
}

# Writes $Text as session.toml, for the next start.
function Write-Session([string]$Text) {
    [IO.File]::WriteAllText($session, $Text, $utf8)
}

# session.toml, if it is there, as text. It reads it sharing it also to be
# deleted, so that meiga can always replace it.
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
            $reader = [IO.StreamReader]::new($stream, $utf8)
            return $reader.ReadToEnd()
        }
        finally {
            $stream.Dispose()
        }
    }
    throw "Could not read $session."
}

# Waits until session.toml says $Expected, after $What.
function Wait-Session([string]$Expected, [string]$What) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while ($true) {
        $ended = $process.HasExited
        $text = Read-Session
        if ($text -ceq $Expected) { return }
        if ($ended -or [DateTime]::UtcNow -gt $deadline) {
            throw "$What, session.toml says:`n$text`ninstead of:`n$Expected"
        }
        Start-Sleep -Milliseconds 20
    }
}

# Checks that session.toml still says $Expected, after $What.
function Assert-Session([string]$Expected, [string]$What) {
    $text = Read-Session
    if ($text -cne $Expected) {
        throw "$What, session.toml says:`n$text`ninstead of:`n$Expected"
    }
}

# Checks that meiga left no file of its own next to session.toml.
function Assert-NoTemporary([string]$What) {
    $left = @(Get-ChildItem -LiteralPath $meiga -Filter 'session.toml.*.tmp' -Force -ErrorAction SilentlyContinue)
    if ($left.Count -gt 0) {
        throw "$What, meiga left $(($left | ForEach-Object Name) -join ', ') next to session.toml."
    }
}

# Starts meiga.exe with $AppData as its APPDATA, $Arguments on its command
# line, as the program that starts it asks for $Style, and waits until it
# shows its window. Returns the process, which is also $process, and its
# window, $window, and the thread of its window, $thread.
function Start-Meiga([string]$AppData = $appdata, [string[]]$Arguments = @(),
    [Diagnostics.ProcessWindowStyle]$Style = 'Normal') {
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.WorkingDirectory = $work
    $info.WindowStyle = $Style
    $info.Environment['APPDATA'] = $AppData
    $info.Environment['LOCALAPPDATA'] = $localappdata
    foreach ($argument in $Arguments) {
        $info.ArgumentList.Add($argument)
    }
    $script:process = [Diagnostics.Process]::Start($info)
    $script:processes.Add($process)
    # WaitForInputIdle returns when meiga has painted its window and waits for
    # messages. It fails if the process has already ended.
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
    $process
}

# Asks the window of $Process to close, and waits until meiga.exe ends, with
# exit code 0, after $What: without asking, since no command runs.
function Stop-Meiga([Diagnostics.Process]$Process, [string]$What) {
    if (-not $Process.CloseMainWindow()) {
        throw "Could not ask the window of $exe to close, after $What."
    }
    # meiga waits for the sessions of its tabs, whose programs end when their
    # consoles close (ADR 0026).
    if (-not $Process.WaitForExit(($TimeoutSeconds + 10) * 1000)) {
        throw "$exe was still running $($TimeoutSeconds + 10) s after its window was asked to close, after ${What}: did it ask something?"
    }
    if ($Process.ExitCode -ne 0) {
        throw "$exe ended with exit code $($Process.ExitCode) instead of 0, after $What."
    }
}

# Where Windows says that the window is, as meiga writes it (see
# `placement_of` in crates/meiga-win/src/window.rs): the rectangle of the
# window while it is neither maximized nor minimized, and whether it is
# maximized, also while it is minimized after being maximized; and the dots
# per inch of its monitor.
function Get-Placement {
    $placement = [Meiga.Tools.RestoreCheck+WINDOWPLACEMENT]::new()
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

# Whether the window is minimized, maximized, or neither.
function Get-Shown {
    if ($api::IsIconic($window)) { 'minimized' }
    elseif ($api::IsZoomed($window)) { 'maximized' }
    else { 'normal' }
}

# Waits until the window is $Shown, after $What.
function Wait-Shown([string]$Shown, [string]$What) {
    Wait-For { (Get-Shown) -eq $Shown } { "$What, the window is $(Get-Shown), instead of $Shown." }
}

# Waits until the title of the window is $Title, after $What.
function Wait-Title([string]$Title, [string]$What) {
    Wait-For { $process.Refresh(); $process.MainWindowTitle -ceq $Title } {
        "$What, the title of the window is '$($process.MainWindowTitle)', instead of '$Title'."
    }
}

# If the pointer of the system is over the window, moves it out, above the
# window, and keeps where it first was, to put it back at the end: the
# moves that Windows makes at its place would reach the bar or a menu.
function Move-Pointer {
    $point = [Meiga.Tools.RestoreCheck+POINT]::new()
    if (-not $api::GetCursorPos([ref]$point)) { return }
    $inside = [Meiga.Tools.RestoreCheck+POINT]::new()
    $inside.X = $point.X
    $inside.Y = $point.Y
    $rect = [Meiga.Tools.RestoreCheck+RECT]::new()
    if (-not $api::ScreenToClient($window, [ref]$inside) -or -not $api::GetClientRect($window, [ref]$rect) -or
        $inside.X -lt 0 -or $inside.Y -lt 0 -or $inside.X -ge $rect.Right -or $inside.Y -ge $rect.Bottom) {
        return
    }
    if ($null -eq $script:pointer) { $script:pointer = $point }
    $above = [Meiga.Tools.RestoreCheck+POINT]::new()
    $above.X = [int][Math]::Floor($rect.Right / 2)
    $above.Y = -8
    if (-not $api::ClientToScreen($window, [ref]$above) -or -not $api::SetCursorPos($above.X, $above.Y)) {
        throw "Could not move the pointer out of the window: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
}

# Shares the input of this thread with the one of the window, whose key
# state Send-Keys sets: SetKeyboardState sets the key state of the thread
# that calls it. This thread needs a message queue, which PeekMessageW
# creates.
function Join-Input {
    $message = [Meiga.Tools.RestoreCheck+MSG]::new()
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
# lParam.
function Get-Key([int]$Code, [bool]$Down) {
    $scan = $api::MapVirtualKeyExW($Code, $MAPVK_VK_TO_VSC, $api::GetKeyboardLayout($thread))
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

# Posts key messages at once, with the keys of $Down down and no other one
# (see PostAll). The input has to be shared with the thread of the window:
# see Join-Input.
function Send-Keys([long[]]$Messages, [int[]]$Down = @()) {
    $state = [byte[]]::new(256)
    foreach ($key in $Down) { $state[$key] = 0x80 }
    $api::PostAll($window, $thread, $Messages, $state)
}

# Types $Code: it goes down and up.
function Send-Press([int]$Code) {
    Send-Keys @((Get-Key $Code $true) + (Get-Key $Code $false))
}

# Ctrl and the digit $Digit, which shows the tab of that number in the bar.
function Send-CtrlDigit([int]$Digit) {
    $code = 0x30 + $Digit
    Send-Keys @(
        Get-Key $VK_CONTROL $true
        Get-Key $code $true
        Get-Key $code $false
        Get-Key $VK_CONTROL $false
    ) $ctrlKeys
}

# `$Pixels` at a scale of 100 %, at the scale of the window, as meiga does:
# rounded, and at least one.
function Get-Scaled([int]$Pixels) {
    [int][Math]::Max(1, [Math]::Floor(($Pixels * $dpi + 48) / 96))
}

# A mouse message at the point $X, $Y of the client area: the message, its
# wParam and its lParam.
function Get-Mouse([int]$Message, [int]$Keys, [int]$X, [int]$Y) {
    $Message, $Keys, (($X -band 0xFFFF) -bor (($Y -band 0xFFFF) -shl 16))
}

# A click of the right button on the first tab: the pointer moves there, and
# the button goes down and up. Its point is 90 pixels at a scale of 100 %
# from the left side of the client area, as meiga makes the bar (see
# crates/meiga-core/src/ui/tabbar.rs): past the button of the explorer, of 28
# with a gap of 4 on each side, and past the button that scrolls the tabs, of
# 24, if they do not fit, 30 into the first tab, which is at least 100 wide;
# and halfway down the row of tabs, of 32, below the band where the pointer
# resizes the window, as high as the frame of a window, while it is not
# maximized.
function Send-RightClickOnFirstTab {
    # SM_CXPADDEDBORDER and SM_CYSIZEFRAME.
    $band = if ($api::IsZoomed($window)) { 0 } else {
        $api::GetSystemMetricsForDpi(92, $dpi) + $api::GetSystemMetricsForDpi(33, $dpi)
    }
    $x = Get-Scaled 90
    $y = $band + (Get-Scaled 16)
    $api::PostAll($window, $thread, [long[]]@(
            Get-Mouse $WM_MOUSEMOVE 0 $x $y
            Get-Mouse $WM_RBUTTONDOWN $MK_RBUTTON $x $y
            Get-Mouse $WM_RBUTTONUP 0 $x $y
        ), $null)
}

$process = $null
$window = [IntPtr]::Zero
$thread = [uint32]0
$dpi = 96
$attached = $false
$pointer = $null
$processes = [Collections.Generic.List[Diagnostics.Process]]::new()
try {
    # 1. The first meiga restores a session of six tabs, the second one active,
    # with a name, and three groups, the third one collapsed.
    $first = New-Window 48 40 (Get-FirstWidth 48 40) 600
    $groups = @(
        New-Group 'web' 'blue'
        New-Group '' 'red'
        New-Group 'despois' 'green' $true
    )
    $restored = [pscustomobject]@{
        Active = 2
        Groups = $groups
        Tabs = @(
            New-Tab $profileName '' '' $folders[0] 0
            New-Tab $profileName '' "Ana's $([char]0x00F1)" $folders[1] 1
            New-Tab $profileName '' '' $folders[2] 1
            New-Tab 'Perfil que xa non está' '' '' $folders[3] 2
            New-Tab '' $commandLine '' $folders[4] 0
            New-Tab $profileName '' '' $folders[5] 3
        )
    }
    Write-Session (Format-Session $first $restored)
    $null = Start-Meiga
    Move-Pointer
    Wait-Report 1 'profile' $folders[1] 'Once the session was restored'
    Assert-Placement $first 'Once the session was restored'
    Wait-Title "Ana's $([char]0x00F1)" 'Once the session was restored'
    Assert-NoMore 1 $quietSeconds 'Once the session was restored'
    # The tab of the profile that is gone runs the default one, and keeps it;
    # the window, with the dots per inch of its monitor.
    $restored.Tabs[3].Profile = $profileName
    Wait-Session (Format-Session (Get-Placement) $restored) 'Once the session was restored'
    Write-Host "OK: the window opens where session.toml says, with the name of the active tab as its title; only the program of the active tab starts, in its folder, and nothing else in $quietSeconds s; and meiga saves the same session, with the dots per inch of the window, and the default profile for the tab whose profile is gone."

    # 2. "Duplicate tab", in the menu of the first tab, which waits: Down
    # highlights "Rename tab", the first item, and Down again "Duplicate tab".
    Join-Input
    Send-RightClickOnFirstTab
    Start-Sleep -Milliseconds 300
    Send-Press $VK_DOWN
    Send-Press $VK_DOWN
    Send-Press $VK_RETURN
    Wait-Report 2 'profile' $folders[0] 'After "Duplicate tab" on the first tab, which waits'
    Wait-Title (Split-Path -Leaf $folders[0]) 'After "Duplicate tab" on the first tab, which waits'
    Assert-NoMore 2 1 'After "Duplicate tab" on the first tab, which waits'
    Write-Host 'OK: "Duplicate tab" on the first tab, which waits, opens its copy, which starts at once in its folder, and the first tab still waits.'

    # 3. Ctrl+4, Ctrl+5 and Ctrl+6 show the next tabs of the bar, after the
    # copy, which is the second one: each one starts then, in its folder.
    Send-CtrlDigit 4
    Wait-Report 3 'profile' $folders[2] 'After Ctrl+4'
    Wait-Title (Split-Path -Leaf $folders[2]) 'After Ctrl+4'
    Send-CtrlDigit 5
    Wait-Report 4 'profile' $folders[3] 'After Ctrl+5, on the tab of the profile that is gone'
    Send-CtrlDigit 6
    Wait-Report 5 'command' $folders[4] 'After Ctrl+6, on the tab of the command line'
    Wait-Title (Split-Path -Leaf $folders[4]) 'After Ctrl+6'
    Split-Input
    Write-Host 'OK: Ctrl+4, Ctrl+5 and Ctrl+6 show the next tabs, which start then, each one in its folder: the tab of the profile that is gone runs the default profile, and the one of the command line runs it.'

    # 4. The window closes without asking: the file keeps all the tabs, the
    # copy right after the first one, and the ones that never started as
    # they came.
    $closed = [pscustomobject]@{
        Active = 6
        Groups = $groups
        Tabs = @($restored.Tabs[0], (New-Tab $profileName '' '' $folders[0] 0)) + $restored.Tabs[1..5]
    }
    $expected = Format-Session (Get-Placement) $closed
    Stop-Meiga $process 'the tabs started'
    Wait-Session $expected 'Once the window closed'
    Assert-NoTemporary 'Once the window closed'
    if (@(Get-Reports).Count -ne 5) {
        throw "Once the window closed, the programs of $(@(Get-Reports).Count) tabs had started, instead of 5."
    }
    Write-Host 'OK: the window closes without asking, and session.toml keeps all the tabs: the copy right after the first one, and the ones that never started as they came.'

    # 5. While the meiga that restored the session is open, another one
    # neither restores it, nor saves it.
    Clear-Reports
    $keeper = Start-Meiga
    Wait-Report 1 'command' $folders[4] 'Once the session was restored again'
    $other = Start-Meiga
    Wait-Report 2 'profile' $userHome 'Once another meiga started'
    Stop-Meiga $other 'another meiga started'
    Start-Sleep -Seconds $quietSeconds
    Assert-Session $expected 'Once another meiga closed'
    $process = $keeper
    $window = $keeper.MainWindowHandle
    Stop-Meiga $keeper 'the session was restored again'
    Assert-Session $expected 'Once the meiga that restored the session closed'
    Write-Host 'OK: while a meiga that restored the session is open, another one does not restore it, and opens the default profile in the home folder, nor saves it, also when it closes.'

    # 6. A program and a group on the command line go after the restored
    # tabs: the tab of the program is the active one, and starts in the
    # folder of meiga, as the tab of the group does, in the home folder, as
    # always; the restored tabs wait.
    Clear-Reports
    $line = Get-Program 'line'
    $null = Start-Meiga -Arguments (@('--group', 'extra', 'green', '1') + $line)
    $what = 'Once the session was restored with a program and a group on the command line'
    Wait-For { @(Get-Reports).Count -ge 2 } { "$what, the programs of $(@(Get-Reports).Count) tabs started, instead of 2." }
    Assert-NoMore 2 1 $what
    $told = (Get-Reports | Sort-Object Tag | ForEach-Object { "'$($_.Tag)' in $($_.Folder)" }) -join ', '
    $wanted = "'line' in $work, 'profile' in $userHome"
    if ($told -ne $wanted) {
        throw "$what, the programs of $told started, instead of $wanted."
    }
    $appended = [pscustomobject]@{
        Active = 8
        Groups = $groups + @(New-Group 'extra' 'green')
        Tabs = $closed.Tabs + @(
            New-Tab '' (Join-CommandLine $line) '' '' 0
            New-Tab $profileName '' '' '' 4
        )
    }
    $expected = Format-Session (Get-Placement) $appended
    Stop-Meiga $process 'the session was restored with a program on the command line'
    Wait-Session $expected 'Once the window with the program of the command line closed'
    Write-Host 'OK: a program and a group on the command line go after the restored tabs: the tab of the program is the active one, and starts in the folder of meiga, as the tab of the group does in the home folder; the restored tabs wait.'

    # 7. A window that was maximized opens maximized, with its rectangle for
    # when it is restored; minimized, if the program that starts meiga asks
    # for it, and then restored maximized; and maximized, if it asks for it,
    # over a window that was not.
    $single = [pscustomobject]@{ Active = 1; Groups = @(); Tabs = @(New-Tab $profileName '' '' $folders[0] 0) }
    $maximized = New-Window 64 48 900 560 $true
    Write-Session (Format-Session $maximized $single)
    $null = Start-Meiga
    Wait-Shown 'maximized' 'Over a session whose window was maximized'
    Assert-Placement $maximized 'Over a session whose window was maximized'
    Stop-Meiga $process 'the window opened maximized'
    Write-Session (Format-Session $maximized $single)
    $null = Start-Meiga -Style Minimized
    Wait-Shown 'minimized' 'Over a session whose window was maximized, when the program that starts meiga asks for it minimized'
    Assert-Placement $maximized 'Minimized, over a session whose window was maximized'
    $null = $api::ShowWindow($window, $SW_RESTORE)
    Wait-Shown 'maximized' 'Once the minimized window was restored'
    Stop-Meiga $process 'the window was restored maximized'
    $normal = New-Window 64 48 900 560
    Write-Session (Format-Session $normal $single)
    $null = Start-Meiga -Style Maximized
    Wait-Shown 'maximized' 'When the program that starts meiga asks for it maximized'
    Assert-Placement (New-Window 64 48 900 560 $true) 'Maximized, as the program that starts meiga asks'
    Stop-Meiga $process 'the window opened maximized, as the program that starts meiga asks'
    Write-Host 'OK: a window that was maximized opens maximized, with its rectangle for when it is restored; minimized, if the program that starts meiga asks for it, and then restored maximized; and maximized, if that program asks for it, over a window that was not.'

    # 8. A window against the left side of the leftmost monitor stays there:
    # its rectangle starts 4 pixels on the left of all the monitors, in the
    # invisible part of its frame, which GetWindowRect counts. And a window
    # whose top-left corner is on no monitor opens at the top-left corner of
    # the work area of the nearest one, with its size: one 200 pixels on the
    # left of all the monitors, which a part of the window still reaches.
    # SetWindowPlacement moves only a window that is off all of them.
    $edge = New-Window ($api::GetSystemMetrics($SM_XVIRTUALSCREEN) - 4) 100 960 480
    Write-Session (Format-Session $edge $single)
    $null = Start-Meiga
    Assert-Placement $edge 'Over a session whose window is against the left side of the monitors'
    Stop-Meiga $process 'the window opened against the left side of the monitors'
    $far = New-Window ($api::GetSystemMetrics($SM_XVIRTUALSCREEN) - 200) 100 960 480
    Write-Session (Format-Session $far $single)
    $null = Start-Meiga
    $corner = [Meiga.Tools.RestoreCheck+POINT]::new()
    $corner.X = $far.X
    $corner.Y = $far.Y
    $info = [Meiga.Tools.RestoreCheck+MONITORINFO]::new()
    $info.cbSize = [uint32][Runtime.InteropServices.Marshal]::SizeOf($info)
    if (-not $api::GetMonitorInfoW($api::MonitorFromPoint($corner, $MONITOR_DEFAULTTONEAREST), [ref]$info)) {
        throw 'Could not read the monitor nearest to the corner of the window.'
    }
    $rect = [Meiga.Tools.RestoreCheck+RECT]::new()
    if (-not $api::GetWindowRect($window, [ref]$rect)) {
        throw "Could not read where the window of $exe is."
    }
    $got = "$($rect.Left), $($rect.Top), $($rect.Right - $rect.Left) x $($rect.Bottom - $rect.Top)"
    $wanted = "$($info.rcWork.Left), $($info.rcWork.Top), $($far.Width) x $($far.Height)"
    if ($got -cne $wanted -or $api::MonitorFromWindow($window, $MONITOR_DEFAULTTONULL) -eq [IntPtr]::Zero) {
        throw "Over a session whose window has its corner on no monitor, the window is at $got, instead of $wanted."
    }
    Stop-Meiga $process 'the window opened on the nearest monitor'
    Write-Host 'OK: a window against the left side of the monitors, with the invisible part of its frame off them, stays there; and a window whose top-left corner is on no monitor opens at the top-left corner of the work area of the nearest one, with its size.'

    # 9. A session with only the window opens the window there, with a tab of
    # the default profile.
    Clear-Reports
    $only = New-Window 80 60 900 500
    Write-Session (Format-Session $only $null -WindowOnly)
    $null = Start-Meiga
    Wait-Report 1 'profile' $userHome 'Over a session with only the window'
    Assert-Placement $only 'Over a session with only the window'
    $fresh = [pscustomobject]@{ Active = 1; Groups = @(); Tabs = @(New-Tab $profileName '' '' '' 0) }
    $expected = Format-Session (Get-Placement) $fresh
    Stop-Meiga $process 'the window opened over a session with only the window'
    Wait-Session $expected 'Once the window opened over a session with only the window closed'
    Write-Host 'OK: a session with only the window opens the window there, with a tab of the default profile.'

    # 10. With session = false, meiga neither restores the session nor writes
    # over it.
    Clear-Reports
    $text = Format-Session $first $restored
    Write-Session $text
    $null = Start-Meiga -AppData $appdataOff
    Wait-Report 1 'profile' $userHome 'With session = false'
    Start-Sleep -Seconds $quietSeconds
    Stop-Meiga $process 'meiga started with session = false'
    Assert-Session $text 'With session = false, once the window closed'
    if (@(Get-Reports).Count -ne 1) {
        throw "With session = false, the programs of $(@(Get-Reports).Count) tabs started, instead of 1."
    }
    Write-Host 'OK: with session = false in config.toml, meiga neither restores the session, and opens the default profile in the home folder, nor writes over it.'
}
finally {
    Split-Input
    foreach ($meigaProcess in $processes) {
        if (-not $meigaProcess.HasExited) {
            # With the programs of its tabs, and their consoles.
            try { $meigaProcess.Kill($true) }
            catch { Write-Host "Could not end $exe and the programs of its tabs: $($_.Exception.Message)" }
        }
        $meigaProcess.Dispose()
    }
    if ($null -ne $pointer) {
        $null = $api::SetCursorPos($pointer.X, $pointer.Y)
    }
    $null = $api::SetThreadDpiAwarenessContext($previousDpi)
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
