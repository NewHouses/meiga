<#
.SYNOPSIS
Checks the shell integration of PowerShell, cmd and bash in meiga.exe: the
scripts that it writes, the command line of its PowerShell tabs, that the
script loads in them, the PROMPT that its tabs of cmd get, and the path of
the script of bash that all its tabs get, for WSL.

.DESCRIPTION
Starts meiga.exe seven times, and an eighth with WSL, each with an APPDATA of
its own, for its config.toml, a LOCALAPPDATA of its own, whose name has
quotes, spaces and an accent, as the folder of a user can have, without a
PROMPT, unless the start says one, and with the MEIGA_BASH and the WSLENV of
another meiga, whose tab started it: C:\old meiga\meiga.bash, which WSL
would not translate (MEIGA_BASH/u):

- with an empty configuration, its first tab runs PowerShell 7, the default
  profile. meiga writes the scripts of shell-integration\meiga.ps1 and
  meiga.bash, as they are, to %LOCALAPPDATA%\meiga; the tab runs the command
  line of the profile with -NoExit -Command "try { . '<the script>' }
  catch {}", with each single quote of the path twice, and has the path of
  meiga.bash in MEIGA_BASH, which WSL translates (MEIGA_BASH/p);
- with default_profile = "Windows PowerShell", its first tab runs Windows
  PowerShell, with the same arguments, and meiga does not write the scripts
  again;
- with shell_integration = false, meiga writes no script, and the tab of
  PowerShell 7 runs the command line of the profile alone, without
  MEIGA_BASH, neither in its environment nor in WSLENV;
- with pwsh -NoLogo as its program, its first tab runs that command line,
  with the same arguments;
- with default_profile = "Command Prompt", its first tab runs cmd, with the
  command line of the profile alone;
- the same with shell_integration = false;
- with cmd as its program, and $P$_$G as its PROMPT, as a PROMPT of the
  user, its first tab runs cmd;
- with WSL, with default_profile = a distribution of WSL that meiga finds,
  its first tab runs its command line, in the home folder of Linux, and the
  bash there loads the script from MEIGA_BASH, as a path of Linux. Without
  WSL, as in CI, or if the login shell of that distribution is not bash 5.1
  or newer, in which the script does nothing, the check says so and leaves
  it out.

In each tab of PowerShell, the check types a command that writes to a file
of the check whether the shell integration is loaded, the PROMPT of the
tab, which only cmd gets, MEIGA_BASH and WSLENV: True, True, False and True,
without a PROMPT, and with the path of meiga.bash, but for the third. In
each tab of cmd, it types one that writes its PROMPT: the one of the shell
integration, $E[=0u$E]133;A$E\$E]9;9;"$P"$E\$P$G$E]133;B;meiga=cmd$E\, the
one that cmd sets without one, $P$G, and the one of the user between the
same marks. An AutoRun of cmd in the registry that sets another prompt would
change it. The check types the characters of the command as an IME gives
them, without their keys, so that the keyboard layout does not matter, and
then Enter.
The tabs load the profiles of the user, as meiga runs them. PSReadLine keeps
out of its history file the lines that look like they have a secret, and
the command has one in the name of its file: the check also checks that
the history file of the user gets no line. In the tab of WSL, it types a
line that unsets HISTFILE before anything else, and checks that the
history of bash does not change. At the end of each start, meiga.exe has to
end with exit code 0 when its window closes. The check closes it once the
command has written its answer: if the shell has not shown its prompt
after it yet, meiga asks first whether to close the tab, and the check
answers OK, as the user would (ADR 0036).

Before each start, the check deletes the session that the last one saved
in its LOCALAPPDATA, which meiga would restore (ADR 0050).

It needs PowerShell 7 (pwsh), and Windows PowerShell, which every Windows
has.

.PARAMETER Path
The executable to check. Defaults to target\release\meiga.exe.

.PARAMETER TimeoutSeconds
How long to wait for the window, for each tab, and for the process to end.
#>
[CmdletBinding()]
param(
    [string]$Path,

    [ValidateRange(1, 600)]
    [int]$TimeoutSeconds = 30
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
$scriptSource = Join-Path $PSScriptRoot '..\shell-integration\meiga.ps1'
$bashSource = Join-Path $PSScriptRoot '..\shell-integration\meiga.bash'

# A distribution of WSL that meiga finds: installed (State 1), and not one of
# the engines of Docker Desktop or Rancher Desktop. The check makes it the
# default profile.
$distribution = Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Lxss' -ErrorAction Ignore |
    ForEach-Object { Get-ItemProperty -LiteralPath $_.PSPath } |
    Where-Object {
        $_.PSObject.Properties['DistributionName'] -and $_.PSObject.Properties['State'] -and
        $_.State -eq 1 -and $_.DistributionName -notmatch '^(docker|rancher)-desktop'
    } |
    Select-Object -First 1 -ExpandProperty DistributionName

if (-not ('Meiga.Tools.ShellCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name ShellCheck -MemberDefinition @'
[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool PostMessageW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);
'@
}
$api = [Meiga.Tools.ShellCheck]
# The message boxes of meiga, apart, so that a session that has the type
# above from an older check still gets them.
if (-not ('Meiga.Tools.ShellCheckDialogs' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name ShellCheckDialogs -MemberDefinition @'
public delegate bool EnumProc(IntPtr window, IntPtr parameter);

[DllImport("user32.dll")]
public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool IsWindowVisible(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool EnumThreadWindows(uint thread, EnumProc callback, IntPtr parameter);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern int GetClassNameW(IntPtr window, System.Text.StringBuilder name, int count);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern uint GetDlgItemTextW(IntPtr dialog, int id, System.Text.StringBuilder text, int count);

// The visible dialog boxes of the thread `thread`, as a message box.
public static IntPtr[] DialogsOf(uint thread)
{
    var dialogs = new System.Collections.Generic.List<IntPtr>();
    EnumThreadWindows(thread, (window, parameter) =>
    {
        var name = new System.Text.StringBuilder(256);
        GetClassNameW(window, name, name.Capacity);
        if (name.ToString() == "#32770" && IsWindowVisible(window)) dialogs.Add(window);
        return true;
    }, IntPtr.Zero);
    return dialogs.ToArray();
}

// The text of a message box: the one of its control 0xFFFF.
public static string MessageOf(IntPtr dialog)
{
    var text = new System.Text.StringBuilder(4096);
    GetDlgItemTextW(dialog, 0xFFFF, text, text.Capacity);
    return text.ToString();
}
'@
}
$dialogs = [Meiga.Tools.ShellCheckDialogs]

$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_CHAR = 0x0102
$VK_RETURN = 0x0D
$WM_COMMAND = 0x0111
$IDOK = 1
# The scan code of Enter.
$enterScan = 0x1C

$name = "meiga-check-shell-$PID"
$work = Join-Path ([IO.Path]::GetTempPath()) $name
Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
$null = New-Item -ItemType Directory -Force -Path $work

# The history file of PSReadLine, in both PowerShells: in the folder of the
# roaming data of the user, which they do not take from APPDATA.
$history = Join-Path ([Environment]::GetFolderPath('ApplicationData')) 'Microsoft\Windows\PowerShell\PSReadLine\ConsoleHost_history.txt'
function Get-HistoryState {
    $file = Get-Item -LiteralPath $history -Force -ErrorAction Ignore
    # PSReadLine can create it empty, where there was none: without lines,
    # as without the file.
    if ($file -and $file.Length) { "$($file.Length) bytes, written $($file.LastWriteTimeUtc.ToString('o'))" } else { 'empty' }
}
$historyBefore = Get-HistoryState

# $Text in single quotes for PowerShell: each of its single quotes twice,
# also the typographic ones, which PowerShell reads as single quotes.
function Get-SingleQuoted([string]$Text) {
    $quoted = [Text.StringBuilder]::new("'")
    foreach ($character in $Text.ToCharArray()) {
        if ("'$([char]0x2018)$([char]0x2019)$([char]0x201A)$([char]0x201B)".Contains($character)) {
            $null = $quoted.Append($character)
        }
        $null = $quoted.Append($character)
    }
    $null = $quoted.Append("'")
    $quoted.ToString()
}

# The arguments that make a PowerShell load the script at $Script, as meiga
# writes them (see crates/meiga-core/src/shell.rs).
function Get-Integration([string]$Script) {
    " -NoExit -Command `"try { . $(Get-SingleQuoted $Script) } catch {}`""
}

# The PROMPT that meiga gives cmd from $Prompt, the one of the user, as it
# writes it (see crates/meiga-core/src/shell.rs): after what turns the kitty
# keyboard protocol off, between the marks A and OSC 9;9, with the folder,
# and B, which says that cmd wrote it.
function Get-CmdPrompt([string]$Prompt) {
    '$E[=0u$E]133;A$E\$E]9;9;"$P"$E\' + $Prompt + '$E]133;B;meiga=cmd$E\'
}

# What the check asks a tab, with the file where it writes its answer: a
# PowerShell, whether the shell integration is loaded, without failing in
# the strict mode of a profile, its PROMPT, which only cmd gets, and its
# MEIGA_BASH and WSLENV; cmd, its PROMPT: only the line of PROMPT, which
# findstr keeps out of the ones of set PROMPT, all the variables whose names
# start with it.
$askPowerShell = {
    param([string]$File)
    "'{0} [{1}] [{2}] [{3}]' -f [bool](Get-Variable __meiga -Scope Global -ValueOnly -ErrorAction Ignore), `$env:PROMPT, `$env:MEIGA_BASH, `$env:WSLENV > $(Get-SingleQuoted $File)"
}
# bash: before anything, no history; then it loads the script, as the line
# of its installer does, and writes where it is, and whether it is loaded,
# to the file of the check, which WSL translates as it does MEIGA_BASH.
$askBash = {
    param([string]$File)
    ' unset HISTFILE; . "$MEIGA_BASH" && printf ''%s %s\n'' "$MEIGA_BASH" "$(declare -F __meiga_prompt)" >"$MEIGA_CHECK_FILE"'
}
$askCmd = {
    param([string]$File)
    "set PROMPT | findstr /b /c:`"PROMPT=`"> `"$File`""
}

# Types $Text in the window: each character as an IME gives it, with
# WM_CHAR and without its key, and then Enter, which goes down and up.
function Send-Line([IntPtr]$Window, [string]$Text) {
    foreach ($character in $Text.ToCharArray()) {
        if (-not $api::PostMessageW($Window, $WM_CHAR, [UIntPtr]::new([uint32]$character), [IntPtr]::new(1))) {
            throw "PostMessageW failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
        }
    }
    [long]$bits = 1 -bor ($enterScan -shl 16)
    $null = $api::PostMessageW($Window, $WM_KEYDOWN, [UIntPtr]::new($VK_RETURN), [IntPtr]::new($bits))
    $null = $api::PostMessageW($Window, $WM_KEYUP, [UIntPtr]::new($VK_RETURN), [IntPtr]::new($bits -bor 0xC0000000L))
}

# Waits until $Condition is true, or throws what $Failure says.
function Wait-For([scriptblock]$Condition, [scriptblock]$Failure) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while (-not (& $Condition)) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode): $(& $Failure)"
        }
        if ([DateTime]::UtcNow -gt $deadline) { throw (& $Failure) }
        Start-Sleep -Milliseconds 50
    }
}

# Starts meiga.exe with $Config as its config.toml, $Local as its
# LOCALAPPDATA and $Prompt as its PROMPT, or without one if it is empty, and
# checks its first tab: that it runs $Program, a file name, with the command
# line that ends in $Ending, or that is the one of the profile alone if
# $Ending is empty; and what the tab writes when the check types what $Ask
# gives, $Answer. Then it closes the window, and meiga.exe has to end with
# exit code 0.
function Test-Start([string]$Run, [string[]]$Config, [string]$Local, [string]$Program, [string]$Ending, [scriptblock]$Ask, [string]$Answer, [string[]]$Arguments = @(), [string]$Prompt) {
    $appdata = Join-Path $work "appdata-$Run"
    $null = New-Item -ItemType Directory -Force -Path (Join-Path $appdata 'meiga')
    [IO.File]::WriteAllText((Join-Path $appdata 'meiga\config.toml'), ($Config -join "`n") + "`n", [Text.UTF8Encoding]::new($false))
    $file = Join-Path $work "secret-$Run.txt"
    # Without the session that the last start saved, which meiga would
    # restore (ADR 0050).
    Remove-Item -LiteralPath (Join-Path $Local 'meiga\session.toml') -ErrorAction SilentlyContinue
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.WorkingDirectory = $work
    $info.Environment['APPDATA'] = $appdata
    $info.Environment['LOCALAPPDATA'] = $Local
    if ($Prompt) { $info.Environment['PROMPT'] = $Prompt } else { $null = $info.Environment.Remove('PROMPT') }
    # As from a tab of another meiga, but for the file of the check.
    $info.Environment['MEIGA_BASH'] = 'C:\old meiga\meiga.bash'
    $info.Environment['MEIGA_CHECK_FILE'] = $file
    $info.Environment['WSLENV'] = 'USERPROFILE/p:MEIGA_BASH/u:MEIGA_CHECK_FILE/p'
    foreach ($argument in $Arguments) { $info.ArgumentList.Add($argument) }
    $script:process = [Diagnostics.Process]::Start($info)
    try {
        $idle = try { $process.WaitForInputIdle($TimeoutSeconds * 1000) } catch { $false }
        if (-not $idle) {
            if ($process.HasExited) {
                throw "$exe ended with exit code $($process.ExitCode) before it opened its window."
            }
            throw "$exe did not open its window within $TimeoutSeconds s."
        }
        $process.Refresh()
        $window = $process.MainWindowHandle
        # The program of the tab: a process that meiga started, but for the
        # console.
        $shell = $null
        Wait-For {
            $script:shell = Get-CimInstance Win32_Process -Filter "ParentProcessId = $($process.Id) AND Name = '$Program'" |
                Select-Object -First 1
            $null -ne $script:shell
        } { "The first tab of $exe did not run $Program within $TimeoutSeconds s." }
        $line = $script:shell.CommandLine
        if ($Ending) {
            if (-not $line.EndsWith($Ending, [StringComparison]::Ordinal)) {
                throw "The tab of $Program runs '$line', which does not end with '$Ending'."
            }
        }
        elseif ($line -match '-NoExit|-Command') {
            throw "The tab of $Program runs '$line', with the shell integration."
        }
        Send-Line $window (& $Ask $file)
        Wait-For { Test-Path -LiteralPath $file -PathType Leaf } {
            "The tab of $Program did not run the command that the check typed within $TimeoutSeconds s."
        }
        $said = $null
        Wait-For {
            $script:said = (Get-Content -LiteralPath $file -Raw -ErrorAction Ignore)
            $null -ne $script:said -and $script:said.Trim()
        } { "The tab of $Program did not write its answer within $TimeoutSeconds s." }
        if ($script:said.Trim() -cne $Answer) {
            throw "The tab of $Program answers $($script:said.Trim()), instead of $Answer."
        }
        # The thread of the window, for its message boxes, while the window is
        # there: afterwards it would be 0, for which Windows gives the boxes of
        # other programs too.
        $owner = [uint32]0
        $thread = $dialogs::GetWindowThreadProcessId($window, [ref]$owner)
        # CloseMainWindow sends WM_CLOSE, as the X button does. If the shell
        # has not shown its prompt after the command yet, which the check
        # does not wait for, meiga asks first whether to close the tab (ADR
        # 0036): OK, as the user would.
        if (-not $process.CloseMainWindow()) {
            throw "Could not ask the window of $exe to close."
        }
        $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
        while (-not $process.WaitForExit(100)) {
            foreach ($dialog in @($dialogs::DialogsOf($thread))) {
                $text = $dialogs::MessageOf($dialog)
                if ($text -cne 'A command is running in this tab. Close it?') {
                    throw "Closing the window of $exe opened a message box that says '$text'."
                }
                $null = $api::PostMessageW($dialog, $WM_COMMAND, [UIntPtr]::new([uint32]$IDOK), [IntPtr]::Zero)
            }
            if ([DateTime]::UtcNow -gt $deadline) {
                throw "$exe was still running $TimeoutSeconds s after its window was asked to close."
            }
        }
        if ($process.ExitCode -ne 0) {
            throw "$exe ended with exit code $($process.ExitCode) instead of 0."
        }
        $line
    }
    finally {
        if (-not $process.HasExited) { $process.Kill() }
        $process.Dispose()
    }
}

$passed = $false
$process = $null
# Step 8 changes them for wsl.exe: they come back at the end.
$savedWslUtf8 = $env:WSL_UTF8
$savedOutputEncoding = [Console]::OutputEncoding
$changedForWsl = $false
try {
    $local = Join-Path $work "local O'Brien $([char]0x2019)$([char]0x00E1)$([char]0x2019)"
    $null = New-Item -ItemType Directory -Force -Path $local
    $installed = Join-Path $local 'meiga\meiga.ps1'
    $bash = Join-Path $local 'meiga\meiga.bash'
    $ending = Get-Integration $installed
    # What a tab of PowerShell says, with and without the shell integration:
    # MEIGA_BASH, which WSL translates as a path, replaces the one of the
    # other meiga, and WSLENV keeps the rest.
    $wslenv = 'USERPROFILE/p:MEIGA_CHECK_FILE/p:TERM_PROGRAM:TERM_PROGRAM_VERSION:COLORTERM'
    $on = "True [] [$bash] [$wslenv`:MEIGA_BASH/p]"

    # 1. PowerShell 7, with the default configuration.
    $line = Test-Start '7' @('# Written by tools/check-shell.ps1.') $local 'pwsh.exe' $ending $askPowerShell $on
    foreach ($script in @(@($installed, $scriptSource), @($bash, $bashSource))) {
        if (-not (Test-Path -LiteralPath $script[0] -PathType Leaf)) {
            throw "$exe did not write $($script[0])."
        }
        $written = [Convert]::ToBase64String([IO.File]::ReadAllBytes($script[0]))
        if ($written -cne [Convert]::ToBase64String([IO.File]::ReadAllBytes($script[1]))) {
            throw "$($script[0]) is not the same as $($script[1])."
        }
    }
    Write-Host "OK: $exe writes shell-integration\meiga.ps1 and meiga.bash, as they are, to %LOCALAPPDATA%\meiga, in a folder with quotes, spaces and an accent."
    Write-Host "OK: its first tab, of PowerShell 7, runs $line, and the shell integration is loaded, without the PROMPT of cmd, and with MEIGA_BASH=$bash and $wslenv`:MEIGA_BASH/p as its WSLENV, instead of the ones of another meiga; $exe ends with exit code 0 when its window closes."
    $writtenAt = (Get-Item -LiteralPath $installed).LastWriteTimeUtc, (Get-Item -LiteralPath $bash).LastWriteTimeUtc

    # 2. Windows PowerShell, with the scripts already there.
    $config = @('# Written by tools/check-shell.ps1.', 'default_profile = "Windows PowerShell"')
    $line = Test-Start '5' $config $local 'powershell.exe' $ending $askPowerShell $on
    if (((Get-Item -LiteralPath $installed).LastWriteTimeUtc, (Get-Item -LiteralPath $bash).LastWriteTimeUtc -join ' ') -ne ($writtenAt -join ' ')) {
        throw "$exe wrote $installed or $bash again, though they were the same."
    }
    Write-Host "OK: a tab of Windows PowerShell runs $line, and the shell integration is loaded, with the same MEIGA_BASH; $exe does not write the scripts again, and ends with exit code 0 when its window closes."

    # 3. Without the shell integration.
    $off = Join-Path $work 'local off'
    $null = New-Item -ItemType Directory -Force -Path $off
    $config = @('# Written by tools/check-shell.ps1.', 'shell_integration = false')
    $line = Test-Start 'off' $config $off 'pwsh.exe' '' $askPowerShell "False [] [] [$wslenv]"
    # meiga saves its session there (ADR 0049), but writes no script of the
    # shell integration.
    $written = @(Get-ChildItem -LiteralPath (Join-Path $off 'meiga') -Force -ErrorAction Ignore |
            Where-Object Name -NE 'session.toml')
    if ($written.Count -gt 0) {
        throw "With shell_integration = false, $exe wrote $(($written | ForEach-Object FullName) -join ', ')."
    }
    Write-Host "OK: with shell_integration = false, $exe writes no script, and the tab of PowerShell 7 runs $line alone, without the shell integration, and without MEIGA_BASH, neither the one of another meiga nor in its WSLENV, $wslenv; $exe ends with exit code 0 when its window closes."

    # 4. The program of the command line of meiga.
    $line = Test-Start 'line' @('# Written by tools/check-shell.ps1.') $local 'pwsh.exe' "pwsh -NoLogo$ending" $askPowerShell $on @('pwsh', '-NoLogo')
    if ($line -cne "pwsh -NoLogo$ending") {
        throw "With pwsh -NoLogo as its program, the first tab runs '$line' instead of 'pwsh -NoLogo$ending'."
    }
    Write-Host "OK: with pwsh -NoLogo as its program, its first tab runs $line, and the shell integration is loaded; $exe ends with exit code 0 when its window closes."

    # 5. cmd, with the default configuration: the command line of its profile,
    # as meiga finds it, in the folder of the system.
    $cmdLine = Join-Path ([Environment]::SystemDirectory) 'cmd.exe'
    $config = @('# Written by tools/check-shell.ps1.', 'default_profile = "Command Prompt"')
    $answer = 'PROMPT=' + (Get-CmdPrompt '$P$G')
    $line = Test-Start 'cmd' $config $local 'cmd.exe' '' $askCmd $answer
    if ($line -cne $cmdLine) {
        throw "The tab of cmd runs '$line' instead of '$cmdLine', the command line of its profile."
    }
    Write-Host "OK: a tab of cmd runs $line, alone, with $answer in its environment; $exe ends with exit code 0 when its window closes."

    # 6. cmd, without the shell integration: the PROMPT that cmd sets.
    $config = @('# Written by tools/check-shell.ps1.', 'default_profile = "Command Prompt"', 'shell_integration = false')
    $line = Test-Start 'cmd-off' $config $off 'cmd.exe' '' $askCmd 'PROMPT=$P$G'
    if ($line -cne $cmdLine) {
        throw "The tab of cmd runs '$line' instead of '$cmdLine', the command line of its profile."
    }
    Write-Host "OK: with shell_integration = false, the tab of cmd runs $line, and has the PROMPT that cmd sets, PROMPT=`$P`$G; $exe ends with exit code 0 when its window closes."

    # 7. cmd as the program of the command line of meiga, with a PROMPT of
    # the user.
    $answer = 'PROMPT=' + (Get-CmdPrompt '$P$_$G')
    $line = Test-Start 'cmd-line' @('# Written by tools/check-shell.ps1.') $local 'cmd.exe' 'cmd' $askCmd $answer @('cmd') '$P$_$G'
    if ($line -cne 'cmd') {
        throw "With cmd as its program, the first tab runs '$line' instead of 'cmd'."
    }
    Write-Host "OK: with cmd as its program and PROMPT=`$P`$_`$G, its first tab runs $line, with $answer in its environment; $exe ends with exit code 0 when its window closes."

    # 8. WSL, with that distribution as the default profile, if the shell
    # that its tabs start, the login shell of its user, is bash 5.1 or newer:
    # in an older bash, or in another shell, the script does nothing.
    $loginShell = $null
    if ($distribution) {
        # wsl.exe and Linux write UTF-8: the path has an accent.
        $env:WSL_UTF8 = '1'
        [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
        $changedForWsl = $true
        $loginShell = "$(& wsl.exe -d $distribution -e sh -c 'getent passwd $(id -un) | cut -d: -f7' 2>$null)".Trim()
        $bashVersion = "$(& wsl.exe -d $distribution -e bash -c 'echo $((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1]))' 2>$null)".Trim()
        if ($loginShell -notlike '*/bash' -or $bashVersion -notmatch '^\d+$' -or [int]$bashVersion -lt 501) {
            Write-Host "The login shell of $distribution is not bash 5.1 or newer ($loginShell, $bashVersion): the check leaves out its tab."
            $distribution = $null
        }
    }
    if ($distribution) {
        $bashHistory = { & wsl.exe -d $distribution -e sh -c 'sha256sum "$HOME/.bash_history" 2>/dev/null || echo none' }
        $bashHistoryBefore = & $bashHistory
        $wslLine = "`"$(Join-Path ([Environment]::SystemDirectory) 'wsl.exe')`" --cd `"~`" -d $distribution"
        $translated = "$(& wsl.exe -d $distribution -e wslpath -a $bash)".Trim()
        $config = @('# Written by tools/check-shell.ps1.', "default_profile = `"$distribution`"")
        $line = Test-Start 'wsl' $config $local 'wsl.exe' '' $askBash "$translated __meiga_prompt"
        if ($line -cne $wslLine) {
            throw "The tab of $distribution runs '$line' instead of '$wslLine', the command line of its profile."
        }
        $bashHistoryAfter = & $bashHistory
        if ("$bashHistoryAfter" -cne "$bashHistoryBefore") {
            throw "The history of bash in $distribution changed: $bashHistoryBefore before the check, $bashHistoryAfter after it."
        }
        Write-Host "OK: a tab of $distribution runs $line, and its bash loads the script from MEIGA_BASH, $translated; its history does not change; $exe ends with exit code 0 when its window closes."
    }
    elseif ($null -eq $loginShell) {
        Write-Host 'Without a distribution of WSL, the check leaves out its tab.'
    }

    $historyAfter = Get-HistoryState
    if ($historyAfter -ne $historyBefore) {
        throw "The history file of PSReadLine of the user changed: $historyBefore before the check, $historyAfter after it."
    }
    Write-Host 'OK: the history file of PSReadLine of the user did not change.'
    $passed = $true
}
finally {
    if ($changedForWsl) {
        $env:WSL_UTF8 = $savedWslUtf8
        [Console]::OutputEncoding = $savedOutputEncoding
    }
    if ($passed) {
        Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    }
    else {
        Write-Host "The files of the check are in $work"
    }
}
