<#
.SYNOPSIS
Checks the shell integration of PowerShell and of cmd in meiga.exe: the
script that it writes, the command line of its PowerShell tabs, that the
script loads in them, and the PROMPT that its tabs of cmd get.

.DESCRIPTION
Starts meiga.exe seven times, each with an APPDATA of its own, for its
config.toml, a LOCALAPPDATA of its own, whose name has quotes, spaces and an
accent, as the folder of a user can have, and without a PROMPT, unless the
start says one:

- with an empty configuration, its first tab runs PowerShell 7, the default
  profile. meiga writes the script of shell-integration\meiga.ps1, as it is,
  to %LOCALAPPDATA%\meiga\meiga.ps1, and the tab runs the command line of
  the profile with -NoExit -Command "try { . '<the script>' } catch {}",
  with each single quote of the path twice;
- with default_profile = "Windows PowerShell", its first tab runs Windows
  PowerShell, with the same arguments, and meiga does not write the script
  again;
- with shell_integration = false, meiga writes no script, and the tab of
  PowerShell 7 runs the command line of the profile alone;
- with pwsh -NoLogo as its program, its first tab runs that command line,
  with the same arguments;
- with default_profile = "Command Prompt", its first tab runs cmd, with the
  command line of the profile alone;
- the same with shell_integration = false;
- with cmd as its program, and $P$_$G as its PROMPT, as a PROMPT of the
  user, its first tab runs cmd.

In each tab of PowerShell, the check types a command that writes to a file
of the check whether the shell integration is loaded, and the PROMPT of the
tab, which only cmd gets: True, True, False and True, without a PROMPT. In
each tab of cmd, it types one that writes its PROMPT: the one of the shell
integration, $E]133;A$E\$E]9;9;"$P"$E\$P$G$E]133;B$E\, the one that cmd
sets without one, $P$G, and the one of the user between the same marks. An
AutoRun of cmd in the registry that sets another prompt would change it. The
check types the characters of the command as an IME gives them, without
their keys, so that the keyboard layout does not matter, and then Enter.
The tabs load the profiles of the user, as meiga runs them. PSReadLine keeps
out of its history file the lines that look like they have a secret, and
the command has one in the name of its file: the check also checks that
the history file of the user gets no line. At the end of each start,
meiga.exe has to end with exit code 0 when its window closes.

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

if (-not ('Meiga.Tools.ShellCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name ShellCheck -MemberDefinition @'
[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool PostMessageW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);
'@
}
$api = [Meiga.Tools.ShellCheck]

$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_CHAR = 0x0102
$VK_RETURN = 0x0D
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
# writes it (see crates/meiga-core/src/shell.rs): between the marks A and
# OSC 9;9, with the folder, and B.
function Get-CmdPrompt([string]$Prompt) {
    '$E]133;A$E\$E]9;9;"$P"$E\' + $Prompt + '$E]133;B$E\'
}

# What the check asks a tab, with the file where it writes its answer: a
# PowerShell, whether the shell integration is loaded, without failing in
# the strict mode of a profile, and its PROMPT, which only cmd gets; cmd,
# its PROMPT: only the line of PROMPT, which findstr keeps out of the ones of
# set PROMPT, all the variables whose names start with it.
$askPowerShell = {
    param([string]$File)
    "'{0} [{1}]' -f [bool](Get-Variable __meiga -Scope Global -ValueOnly -ErrorAction Ignore), `$env:PROMPT > $(Get-SingleQuoted $File)"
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
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.WorkingDirectory = $work
    $info.Environment['APPDATA'] = $appdata
    $info.Environment['LOCALAPPDATA'] = $Local
    if ($Prompt) { $info.Environment['PROMPT'] = $Prompt } else { $null = $info.Environment.Remove('PROMPT') }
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
        # CloseMainWindow sends WM_CLOSE, as the X button does.
        if (-not $process.CloseMainWindow()) {
            throw "Could not ask the window of $exe to close."
        }
        if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
            throw "$exe was still running $TimeoutSeconds s after its window was asked to close."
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
try {
    $expected = [IO.File]::ReadAllBytes($scriptSource)
    $local = Join-Path $work "local O'Brien $([char]0x2019)$([char]0x00E1)$([char]0x2019)"
    $null = New-Item -ItemType Directory -Force -Path $local
    $installed = Join-Path $local 'meiga\meiga.ps1'
    $ending = Get-Integration $installed

    # 1. PowerShell 7, with the default configuration.
    $line = Test-Start '7' @('# Written by tools/check-shell.ps1.') $local 'pwsh.exe' $ending $askPowerShell 'True []'
    if (-not (Test-Path -LiteralPath $installed -PathType Leaf)) {
        throw "$exe did not write $installed."
    }
    $written = [IO.File]::ReadAllBytes($installed)
    if ([Convert]::ToBase64String($written) -cne [Convert]::ToBase64String($expected)) {
        throw "$installed is not the same as shell-integration\meiga.ps1."
    }
    Write-Host "OK: $exe writes shell-integration\meiga.ps1, as it is, to %LOCALAPPDATA%\meiga\meiga.ps1, in a folder with quotes, spaces and an accent."
    Write-Host "OK: its first tab, of PowerShell 7, runs $line, and the shell integration is loaded, without the PROMPT of cmd; $exe ends with exit code 0 when its window closes."
    $writtenAt = (Get-Item -LiteralPath $installed).LastWriteTimeUtc

    # 2. Windows PowerShell, with the script already there.
    $config = @('# Written by tools/check-shell.ps1.', 'default_profile = "Windows PowerShell"')
    $line = Test-Start '5' $config $local 'powershell.exe' $ending $askPowerShell 'True []'
    if ((Get-Item -LiteralPath $installed).LastWriteTimeUtc -ne $writtenAt) {
        throw "$exe wrote $installed again, though it was the same."
    }
    Write-Host "OK: a tab of Windows PowerShell runs $line, and the shell integration is loaded; $exe does not write the script again, and ends with exit code 0 when its window closes."

    # 3. Without the shell integration.
    $off = Join-Path $work 'local off'
    $null = New-Item -ItemType Directory -Force -Path $off
    $config = @('# Written by tools/check-shell.ps1.', 'shell_integration = false')
    $line = Test-Start 'off' $config $off 'pwsh.exe' '' $askPowerShell 'False []'
    if (Test-Path -LiteralPath (Join-Path $off 'meiga')) {
        throw "With shell_integration = false, $exe wrote $(Join-Path $off 'meiga')."
    }
    Write-Host "OK: with shell_integration = false, $exe writes no script, and the tab of PowerShell 7 runs $line alone, without the shell integration; $exe ends with exit code 0 when its window closes."

    # 4. The program of the command line of meiga.
    $line = Test-Start 'line' @('# Written by tools/check-shell.ps1.') $local 'pwsh.exe' "pwsh -NoLogo$ending" $askPowerShell 'True []' @('pwsh', '-NoLogo')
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

    $historyAfter = Get-HistoryState
    if ($historyAfter -ne $historyBefore) {
        throw "The history file of PSReadLine of the user changed: $historyBefore before the check, $historyAfter after it."
    }
    Write-Host 'OK: the history file of PSReadLine of the user did not change.'
    $passed = $true
}
finally {
    if ($passed) {
        Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    }
    else {
        Write-Host "The files of the check are in $work"
    }
}
