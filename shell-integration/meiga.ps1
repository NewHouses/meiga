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
#   ESC [ = 0 u                    the keys go as PowerShell reads them, if a
#                                  program left the kitty keyboard protocol on
#                                  (ADR 0065)
#   ESC ] 133 ; D ; <code> ESC \   the last command ended, with this exit code
#   ESC ] 133 ; A ESC \            the prompt starts
#   ESC ] 9 ; 9 ; "<folder>" ESC \ the folder, as Windows Terminal reads it
#   ESC ] 133 ; B ; meiga=powershell ESC \
#                                  the prompt ends, and the command is typed:
#                                  PowerShell reads it, as the explorer of
#                                  meiga writes to it (ADR 0041)
#   ESC ] 133 ; C ESC \            the command runs, and its output starts
#
# The prompt of the profiles and PSReadLine still see the real $? and
# $LASTEXITCODE. It uses no cmdlet that loads a module, which would make the
# first prompt come later. It needs the full language of PowerShell, for the
# methods that it calls: in constrained language, it does nothing.

& {
    # Its own scope, without the strict mode that a profile can set, in which
    # reading a variable that was never set fails. Dot-sourced, this would
    # change the strict mode of the session.
    Set-StrictMode -Off
    if ($Global:__meiga -or $ExecutionContext.SessionState.LanguageMode -ne 'FullLanguage') {
        return
    }
    $Global:__meiga = @{
        # What the profiles left.
        Prompt = $function:prompt
        ReadLine = $function:PSConsoleHostReadLine
        # Whether that prompt is the one of PowerShell, which the debugger
        # marks with [DBG]:, once the debugger stops; and whether PSReadLine
        # is about to read its first line.
        Default = $null
        First = $true
        # A command runs, since its mark C; whether its line parsed; and the
        # last error before it.
        Running = $false
        Parsed = $true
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
        $marks = "$esc[=0u"
        if ($state.Running) {
            $state.Running = $false
            $last = if ($Error.Count -gt 0) { $Error[0] } else { $null }
            $new = $null -ne $last -and -not [object]::ReferenceEquals($last, $state.Error)
            # An error that stops a command is in $Error as an exception, with
            # the record of the error.
            $record = if ($last -is [System.Management.Automation.ErrorRecord]) {
                $last
            } elseif ($last -is [System.Management.Automation.IContainsErrorRecord]) {
                $last.ErrorRecord
            }
            $exception = if ($record) { $record.Exception } else { $last }
            $code = if (-not $state.Parsed) {
                # The line did not parse, and nothing ran: $? is as it was.
                -1
            } elseif ($success) {
                0
            } elseif ($new -and $exception -and
                $exception.GetType().Name -ne 'NativeCommandExitException') {
                # An error of PowerShell, and not the exit code of a program
                # that PowerShell turns into an error.
                -1
            } elseif ($exitCode -and $exit -ne 0) {
                # The exit code of the last program. One that ends with 0
                # does not make $? false: then it was something else, as an
                # error that the command ignores.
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
        if ($PSDebugContext) {
            # The prompt of PowerShell, as PowerShell knows it. Only now, as
            # it would make the first prompt come later.
            if ($null -eq $state.Default) {
                $default = [System.Management.Automation.Runspaces.InitialSessionState].GetField(
                    'DefaultPromptFunctionText', [System.Reflection.BindingFlags]'NonPublic, Static')
                $state.Default = $default -and
                    $state.Prompt.ToString() -eq $default.GetValue($null)
            }
            if ($state.Default) {
                $text = "[DBG]: $text"
            }
        }
        if ($exitCode) {
            $Global:LASTEXITCODE = $exit
        }
        "$text$esc]133;B;meiga=powershell$esc\"
    }

    if ($Global:__meiga.ReadLine) {
        function Global:PSConsoleHostReadLine {
            $success = $?
            Set-StrictMode -Off
            $state = $Global:__meiga
            # PSReadLine turns red the end of a prompt without commands, as
            # the one of PowerShell, while the line has an error. It takes it
            # the first time that it reads a line, from the prompt, which is
            # the one of the script: take it before, from the prompt of the
            # profiles, as it would. Not when the script loads, as it would
            # make the first prompt come later.
            if ($state.First) {
                $state.First = $false
                $readLine = 'Microsoft.PowerShell.PSConsoleReadLine' -as [type]
                if ($readLine -and $state.Prompt) {
                    $options = $readLine::GetOptions()
                    $pure = $null -eq $state.Prompt.Ast.Find({
                            param($ast)
                            $ast -is [System.Management.Automation.Language.CommandAst] -or
                            $ast -is [System.Management.Automation.Language.InvokeMemberExpressionAst]
                        }, $true)
                    if ($null -eq $options.PromptText -and $pure) {
                        try {
                            $text = $state.Prompt.InvokeReturnAsIs()
                            if ($text -is [string] -and $text.TrimEnd()) {
                                $options.PromptText = $text.Substring($text.TrimEnd().Length - 1)
                            }
                        } catch {
                            # A prompt that fails has no end to take.
                        }
                    }
                }
            }
            # PSReadLine reads $? too.
            if (-not $success) {
                __meiga-Fail -ErrorAction Ignore
            }
            $line = $state.ReadLine.Invoke()
            # If PSReadLine fails, the console reads the line itself when
            # this gives nothing, as without the script: Invoke gives a list,
            # also an empty one, unless it fails.
            if ($null -eq $line) {
                return
            }
            # An empty line, or Ctrl+C, runs nothing.
            if (-not [string]::IsNullOrWhiteSpace("$line")) {
                $tokens = $null
                $errors = $null
                $null = [System.Management.Automation.Language.Parser]::ParseInput(
                    "$line", [ref]$tokens, [ref]$errors)
                $state.Running = $true
                $state.Parsed = $errors.Count -eq 0
                $state.Error = if ($Error.Count -gt 0) { $Error[0] } else { $null }
                $Host.UI.Write("$([char]0x1b)]133;C$([char]0x1b)\")
            }
            $line
        }
    }
}
