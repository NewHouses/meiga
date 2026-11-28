# The shell integration of meiga for PowerShell 7 and Windows PowerShell 5.1
# (ADR 0033). meiga writes this file to %LOCALAPPDATA%\meiga, and a tab of
# PowerShell loads it after the profiles:
#
#   pwsh -NoExit -Command "try { . '<this file>' } catch {}"
#
# It wraps the prompt that the profiles left, and PSConsoleHostReadLine, the
# function through which PSReadLine reads each command, to tell the terminal
# what the shell does:
#
#   ESC ] 133 ; D ; <code> ESC \   the last command ended, with this exit code
#   ESC ] 133 ; A ESC \            the prompt starts
#   ESC ] 9 ; 9 ; "<folder>" ESC \ the folder, as Windows Terminal reads it
#   ESC ] 133 ; B ESC \            the prompt ends, and the command is typed
#   ESC ] 133 ; C ESC \            the command runs, and its output starts
#
# The prompt of the profiles and PSReadLine still see the real $? and
# $LASTEXITCODE. It uses no cmdlet that loads a module, which would make the
# first prompt come later.

& {
    # Its own scope, without the strict mode that a profile can set, in which
    # reading a variable that was never set fails. Dot-sourced, this would
    # change the strict mode of the session.
    Set-StrictMode -Off
    if ($Global:__meiga) {
        return
    }
    $Global:__meiga = @{
        # What the profiles left.
        Prompt = $function:prompt
        ReadLine = $function:PSConsoleHostReadLine
        # A command runs, since its mark C, and the last error before it.
        Running = $false
        Error = $null
    }

    # Writes an error that nobody sees: afterwards, $? is false, as it was.
    function Global:__meiga-Fail {
        [CmdletBinding()]
        param()
        $PSCmdlet.WriteError([System.Management.Automation.ErrorRecord]::new(
                [Exception]::new('meiga'), 'meiga', 'NotSpecified', $null))
    }

    function Global:prompt {
        $success = $?
        Set-StrictMode -Off
        $state = $Global:__meiga
        $exitCode = $ExecutionContext.SessionState.PSVariable.Get('LASTEXITCODE')
        $exit = if ($exitCode) { $exitCode.Value } else { $null }
        $esc = [char]0x1b
        $marks = ''
        if ($state.Running) {
            $state.Running = $false
            $last = if ($Error.Count -gt 0) { $Error[0] } else { $null }
            $code = if ($success) {
                0
            } elseif ($last -and -not [object]::ReferenceEquals($last, $state.Error) -and
                $last.Exception.GetType().Name -ne 'NativeCommandExitException') {
                # An error of PowerShell, and not the exit code of a program
                # that PowerShell turns into an error.
                -1
            } elseif ($exitCode) {
                $exit
            } else {
                -1
            }
            $marks += "$esc]133;D;$code$esc\"
        }
        $marks += "$esc]133;A$esc\"
        $location = $ExecutionContext.SessionState.Path.CurrentLocation
        if ($location.Provider.Name -eq 'FileSystem') {
            $marks += "$esc]9;9;`"$($location.ProviderPath)`"$esc\"
        }
        # Before the prompt of the profiles, which can write with Write-Host.
        $Host.UI.Write($marks)
        if (-not $success) {
            __meiga-Fail -ErrorAction Ignore
        }
        $text = $state.Prompt.Invoke()
        if ($exitCode) {
            $Global:LASTEXITCODE = $exit
        }
        "$text$esc]133;B$esc\"
    }

    if ($Global:__meiga.ReadLine) {
        function Global:PSConsoleHostReadLine {
            $success = $?
            Set-StrictMode -Off
            $state = $Global:__meiga
            # PSReadLine reads $? too.
            if (-not $success) {
                __meiga-Fail -ErrorAction Ignore
            }
            $line = $state.ReadLine.Invoke()
            # An empty line, or Ctrl+C, runs nothing.
            if (-not [string]::IsNullOrWhiteSpace("$line")) {
                $state.Running = $true
                $state.Error = if ($Error.Count -gt 0) { $Error[0] } else { $null }
                $Host.UI.Write("$([char]0x1b)]133;C$([char]0x1b)\")
            }
            $line
        }
    }
}
