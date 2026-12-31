<#
.SYNOPSIS
Checks the shell integration of bash, shell-integration/meiga.bash, in a real
bash.

.DESCRIPTION
Starts interactive bash shells that load meiga.bash, as the line of ~/.bashrc
does in the tabs of meiga, types their commands through a pipe, and checks
the sequences that they write (ADR 0035):

- the folder with OSC 7, percent-encoded, at each prompt, also with spaces,
  accents, percent signs and control characters; A and B around the prompt,
  with the shell in B, meiga=bash (ADR 0041); C before each command that
  runs, and D with its exit code after it, but neither after an empty line,
  a comment or a syntax error; and D when bash ends; and, before all of them,
  at each prompt, what turns the kitty keyboard protocol off (ADR 0065);
- the prompt commands of the user, as text or as an array, still see the
  real $?, PIPESTATUS and $_, and the one of meiga goes last; and the trap
  of EXIT of the user still runs after the D of the end, with the real $?,
  also when set -e ends the shell, and a trap of ERR runs once for each
  command that fails;
- a theme that rewrites PS1 at each prompt, a prompt that already writes A
  and B, and a PS0 of the user: one A and one B per prompt, and C after PS0;
  and, without line editing, a folder whose name looks like a command, which
  the prompt shows and does not run;
- set -u, shopt -u promptvars, the script loaded twice, and a bash inside
  another one;
- where it does nothing: a bash that is not interactive, Git Bash, and sh,
  unless sh is bash itself, as in Fedora or Arch; and a bash -ic, which
  shows no prompt, writes no D at its end;
- the line of the installer, which loads the script only with MEIGA_BASH;
- the installer: it asks, adds the line once, on a line of its own, and
  warns when ~/.bash_profile does not read ~/.bashrc;
- WSL (ADR 0042): where it mounts the drives, from mounts as WSL 2 and
  WSL 1 write them, also with their escapes and an IFS of the user; the
  distribution of WSL_DISTRO_NAME in B, with where it mounts the drives, as
  WSL does by default, in /mnt/: another folder in /etc/wsl.conf, or none,
  fails the check; and, below a link of Linux, the folder without it in
  OSC 7, as pwd -P gives it, but not below the letter of a drive, where
  Windows follows the links itself.

On Windows the shells run in WSL, which gets the path of the script in
MEIGA_BASH, translated as from meiga (MEIGA_BASH/p in WSLENV); elsewhere, the
bash of the system. They need bash 5.1: without it, the checks are skipped
with a message. The shells never read the files of the user, nor write their
history. CI runs the checks on Linux.

.PARAMETER Script
The script to check. Defaults to shell-integration\meiga.bash.

.EXAMPLE
pwsh -File .\tools\check-bash.ps1
#>
[CmdletBinding()]
param(
    [string]$Script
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

$utf8 = [Text.UTF8Encoding]::new($false)
# Not in param(): there, Windows PowerShell 5.1 leaves $PSScriptRoot empty and
# fails before the check above.
if (-not $Script) {
    $Script = Join-Path $PSScriptRoot '..\shell-integration\meiga.bash'
}
$Script = (Resolve-Path -LiteralPath $Script).Path
# The files of the check. Not in /tmp/meiga-check-bash-<PID>, the folder that
# the shells make and then delete, which on Linux would be this one.
$work = Join-Path ([IO.Path]::GetTempPath()) "meiga-check-bash-files-$PID"

# Finds bash 5.1: in WSL on Windows, and in the path elsewhere. Returns an
# empty string, or why it cannot run.
function Find-Bash {
    if ($IsWindows) {
        if (-not (Get-Command wsl.exe -ErrorAction Ignore)) {
            return 'WSL is not installed'
        }
        # Without this, wsl.exe writes its own messages in UTF-16. Only here:
        # Invoke-Bash gives it to its own wsl.exe.
        $saved = $env:WSL_UTF8
        $env:WSL_UTF8 = '1'
        try {
            $distributions = & wsl.exe --list --quiet 2>$null
        }
        finally {
            $env:WSL_UTF8 = $saved
        }
        if ($LASTEXITCODE -ne 0 -or -not ($distributions | Where-Object { $_.Trim() })) {
            return 'WSL has no Linux distribution'
        }
    }
    elseif (-not (Get-Command bash -ErrorAction Ignore)) {
        return 'bash is not installed'
    }
    $version = (Invoke-Bash 'echo $((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1]))').Output.Trim()
    if ($version -notmatch '^\d+$' -or [int]$version -lt 501) {
        return "bash is older than 5.1 ($version)"
    }
    ''
}

# Runs $Code with bash -c, without its startup files, with $InputText on its
# standard input, and with the error output in the same pipe as the standard
# one, as a terminal shows them both. MEIGA_BASH is the script and
# MEIGA_CHECK the work folder: in WSL, both as paths of Linux. Returns the
# output, as text, and the exit code.
function Invoke-Bash([string]$Code, [string]$InputText = '', [int]$Seconds = 30) {
    $info = [Diagnostics.ProcessStartInfo]::new()
    $arguments = @('--noprofile', '--norc', '-c', "exec 2>&1`n$Code")
    if ($IsWindows) {
        $info.FileName = 'wsl.exe'
        $arguments = @('-e', 'bash') + $arguments
        $info.Environment['WSL_UTF8'] = '1'
        $info.Environment['WSLENV'] = (@($env:WSLENV, 'MEIGA_BASH/p', 'MEIGA_CHECK/p') |
                Where-Object { $_ }) -join ':'
    }
    else {
        $info.FileName = 'bash'
    }
    foreach ($argument in $arguments) {
        $info.ArgumentList.Add($argument)
    }
    $info.Environment['MEIGA_BASH'] = $Script
    $info.Environment['MEIGA_CHECK'] = $work
    $info.RedirectStandardInput = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    $info.StandardInputEncoding = $utf8
    $info.StandardOutputEncoding = $utf8
    $info.StandardErrorEncoding = $utf8
    $info.UseShellExecute = $false
    $process = [Diagnostics.Process]::Start($info)
    $output = $process.StandardOutput.ReadToEndAsync()
    $errors = $process.StandardError.ReadToEndAsync()
    $process.StandardInput.Write($InputText.Replace("`r`n", "`n"))
    $process.StandardInput.Close()
    if (-not $process.WaitForExit($Seconds * 1000)) {
        $process.Kill($true)
        throw "bash did not end in $Seconds s: $Code"
    }
    $process.WaitForExit()
    [pscustomobject]@{
        # WSL may add its own notices.
        Output   = $output.Result + (($errors.Result -split "`n" | Where-Object { $_ -notmatch '^wsl: ' }) -join "`n")
        ExitCode = $process.ExitCode
    }
}

# Writes $Text to the file $Name of the work folder, with the line ends of
# Linux.
function Set-WorkFile([string]$Name, [string]$Text) {
    [IO.File]::WriteAllText((Join-Path $work $Name), $Text.Replace("`r`n", "`n"), $utf8)
}

# Starts an interactive bash that reads the file $Rc of the work folder
# instead of ~/.bashrc, in a home folder of its own, without history, and
# types $Lines. Returns its output and its exit code.
function Invoke-Interactive([string]$Rc, [string[]]$Lines) {
    $code = 'HOME=$(mktemp -d) || exit 99; trap ''rm -rf "$HOME"'' EXIT' +
    "`nHISTFILE= bash --noprofile --rcfile `"`$MEIGA_CHECK/$Rc`" -i"
    Invoke-Bash $code (($Lines | ForEach-Object { "$_`n" }) -join '')
}

# The sequences OSC 7 and OSC 133 of $Text, without their ESC ] and their
# end, ESC \ or BEL.
function Get-Sequences([string]$Text) {
    @([regex]::Matches($Text, "\e\]((?:7|133);[^\a\e]*)(?:\a|\e\\)") | ForEach-Object { $_.Groups[1].Value })
}

# $Text with its escapes and its control characters visible.
function Show([string]$Text) {
    $Text.Replace("`e", '\e').Replace("`a", '\a').Replace("`r", '\r')
}

function Assert-Sequences([string]$What, [string]$Text, [string[]]$Expected) {
    $actual = Get-Sequences $Text
    if (($actual -join "`n") -cne ($Expected -join "`n")) {
        throw "$What wrote the sequences:`n  $($actual -join "`n  ")`ninstead of:`n  $($Expected -join "`n  ")`nIts output:`n$(Show $Text)"
    }
}

function Assert-Text([string]$What, [string]$Text, [string]$Expected) {
    if (-not $Text.Contains($Expected)) {
        throw "$What did not write '$(Show $Expected)'. Its output:`n$(Show $Text)"
    }
}

function Assert-NoText([string]$What, [string]$Text, [string]$Unexpected) {
    if ($Text.Contains($Unexpected)) {
        throw "$What wrote '$(Show $Unexpected)'. Its output:`n$(Show $Text)"
    }
}

function Assert-Exit([string]$What, $Result, [int]$Expected) {
    if ($Result.ExitCode -ne $Expected) {
        throw "$What ended with $($Result.ExitCode) instead of $Expected. Its output:`n$(Show $Result.Output)"
    }
}

# $Text percent-encoded as meiga.bash does it, byte by byte: all but the
# letters and digits of ASCII and / . _ ~ -.
function ConvertTo-Url([string]$Text) {
    $builder = [Text.StringBuilder]::new()
    foreach ($byte in $utf8.GetBytes($Text)) {
        $c = [char]$byte
        if ($byte -lt 0x80 -and ([char]::IsAsciiLetterOrDigit($c) -or '/._~-'.Contains($c))) {
            [void]$builder.Append($c)
        }
        else {
            [void]$builder.Append('%{0:X2}' -f $byte)
        }
    }
    $builder.ToString()
}

$missing = Find-Bash
if ($missing) {
    Write-Warning "Skipping the checks of the shell integration of bash: $missing."
    exit 0
}
New-Item -ItemType Directory -Force -Path $work | Out-Null
try {
    $hostname = (Invoke-Bash 'printf %s "$HOSTNAME"').Output
    $url = "7;file://$(ConvertTo-Url $hostname)"
    # The mark B of meiga says that bash wrote it (ADR 0041) and, in WSL,
    # its distribution and where it mounts the drives, where WSL mounts them
    # by default (ADR 0042): a distribution whose /etc/wsl.conf mounts them
    # in another folder, or none, fails the check.
    $distribution = (Invoke-Bash 'printf %s "${WSL_DISTRO_NAME-}"').Output
    $b = '133;B;meiga=bash'
    if ($distribution) {
        $b += ";wsl=$(ConvertTo-Url $distribution);mnt=/mnt/"
    }
    $prompt = @("$url/tmp", '133;A', $b)
    $ran = { param([int]$Code, [string]$Folder = '/tmp') @('133;C', "133;D;$Code", "$url$Folder", '133;A', $b) }
    $idle = @("$url/tmp", '133;A', $b)
    # exit runs as a command, and bash says that it ended (ADR 0041).
    $end = @('133;C', '133;D')

    # 1. The folder and the marks.
    Set-WorkFile 'plain.bash' @'
cd /tmp
PS1='\$ '
. "$MEIGA_BASH"
'@
    $folder = "/tmp/meiga-check-bash-$PID/á b%c#?" + "`e" + "x`ay"
    $result = Invoke-Interactive 'plain.bash' @(
        'mkdir -p "$(printf ''/tmp/meiga-check-bash-%s/á b%%c#?\033x\ay'' "' + $PID + '")" && cd "$_"'
        'false'
        ''
        '# a comment'
        'echo ('
        '(exit 3)'
        "cd /tmp && rm -rf /tmp/meiga-check-bash-$PID"
        'exit 4'
    )
    Assert-Exit 'A shell with meiga.bash' $result 4
    Assert-Sequences 'A shell with meiga.bash' $result.Output @(
        $prompt
        & $ran 0 (ConvertTo-Url $folder)
        & $ran 1 (ConvertTo-Url $folder)
        "$url$(ConvertTo-Url $folder)", '133;A', $b
        "$url$(ConvertTo-Url $folder)", '133;A', $b
        "$url$(ConvertTo-Url $folder)", '133;A', $b
        & $ran 3 (ConvertTo-Url $folder)
        & $ran 0
        $end
    )
    # What turns the kitty keyboard protocol off, once at each of its eight
    # prompts, before their marks.
    $first = [regex]::Matches($result.Output, '\e\[=0u(?:\e\]133;D;\d+\e\\)?\e\]7;').Count
    $all = [regex]::Matches($result.Output, '\e\[=0u').Count
    if ($first -ne 8 -or $all -ne 8) {
        throw "A shell with meiga.bash wrote \e[=0u $all times, $first of them before the marks of a prompt, instead of once at each of its 8 prompts. Its output:`n$(Show $result.Output)"
    }
    # The same folder where printf "'c" gives the bytes from 0x80 as on
    # musl, as in Alpine: 0xDF80 to 0xDFFF.
    Set-WorkFile 'musl.bash' @'
printf() {
    local arguments=() argument code
    for argument in "$@"; do
        if [[ $argument == [\'\"]?* ]]; then
            LC_ALL=C builtin printf -v code %d "$argument"
            if ((code >= 128)); then
                argument=$((0xDF00 | code))
            fi
        fi
        arguments+=("$argument")
    done
    builtin printf "${arguments[@]}"
}
cd /tmp
PS1='\$ '
. "$MEIGA_BASH"
'@
    $result = Invoke-Interactive 'musl.bash' @(
        'mkdir -p "$(printf ''/tmp/meiga-check-bash-%s/á b%%c#?\033x\ay'' "' + $PID + '")" && cd "$_"'
        "cd /tmp && rm -rf /tmp/meiga-check-bash-$PID"
        'exit'
    )
    Assert-Sequences 'A shell with the printf of musl' $result.Output @($prompt; & $ran 0 (ConvertTo-Url $folder); & $ran 0; $end)
    Write-Host "OK: bash tells its folder with OSC 7 at each prompt, percent-encoded, also with an accent, a space, % # ? and control characters ($(ConvertTo-Url $folder)), also where printf gives the bytes from 0x80 as musl does, and the prompt between A and B; C and D with the exit code after each command, 0, 1 and 3, and neither after an empty line, a comment or a syntax error; and before them, at each prompt, what turns the kitty keyboard protocol off; exit 4 ends it with 4."

    # 2. The prompt commands of the user.
    Set-WorkFile 'text.bash' @'
cd /tmp
PS1='\$ '
show() { printf '[%s: ?=%s pipe=%s _=%s]\n' "$@"; }
PROMPT_COMMAND='show text "$?" "${PIPESTATUS[*]}" "$_"'
. "$MEIGA_BASH"
'@
    Set-WorkFile 'array.bash' @'
cd /tmp
PS1='\$ '
show() { printf '[%s: ?=%s pipe=%s _=%s]\n' "$@"; }
PROMPT_COMMAND=('show first "$?" "${PIPESTATUS[*]}" "$_"' 'false' 'show third "$?" "${PIPESTATUS[*]}" "$_"')
. "$MEIGA_BASH"
'@
    $lines = @('true a b', 'false | (exit 3)', 'declare -p PROMPT_COMMAND', 'exit')
    $result = Invoke-Interactive 'text.bash' $lines
    Assert-Text 'A PROMPT_COMMAND as text' $result.Output '[text: ?=0 pipe=0 _=b]'
    Assert-Text 'A PROMPT_COMMAND as text' $result.Output '[text: ?=3 pipe=1 3 _=b]'
    Assert-Text 'A PROMPT_COMMAND as text' $result.Output 'declare -a PROMPT_COMMAND=([0]="show text '
    Assert-Text 'A PROMPT_COMMAND as text' $result.Output ' [1]="__meiga_prompt")'
    Assert-Sequences 'A PROMPT_COMMAND as text' $result.Output @($prompt; & $ran 0; & $ran 3; & $ran 0; $end)
    $result = Invoke-Interactive 'array.bash' $lines
    Assert-Text 'A PROMPT_COMMAND as an array' $result.Output '[third: ?=3 pipe=1 3 _=b]'
    Assert-Text 'A PROMPT_COMMAND as an array' $result.Output '[2]="show third'
    Assert-Text 'A PROMPT_COMMAND as an array' $result.Output '[3]="__meiga_prompt")'
    Assert-Sequences 'A PROMPT_COMMAND as an array' $result.Output @($prompt; & $ran 0; & $ran 3; & $ran 0; $end)
    # A trap of EXIT of the user, with an apostrophe, still runs after D,
    # with the real $?, also when set -e ends the shell; and a trap of ERR
    # runs once for each command that fails, and not again at the end.
    Set-WorkFile 'trap.bash' @'
cd /tmp
PS1='\$ '
trap 'echo "[user exit $?] it'\''s"' EXIT
trap 'echo "[err $?]"' ERR
. "$MEIGA_BASH"
'@
    $result = Invoke-Interactive 'trap.bash' @('(exit 7)', 'set -e', 'false')
    Assert-Exit 'A trap of EXIT of the user' $result 1
    Assert-Text 'A trap of EXIT of the user' $result.Output "`e]133;D`e\[user exit 1] it's"
    foreach ($err in '[err 7]', '[err 1]') {
        $count = ([regex]::Matches($result.Output, [regex]::Escape($err))).Count
        if ($count -ne 1) {
            throw "A trap of ERR wrote $err $count times instead of once. Its output:`n$(Show $result.Output)"
        }
    }
    Assert-Sequences 'A trap of EXIT of the user' $result.Output @($prompt; & $ran 7; & $ran 0; $end)
    Write-Host 'OK: the prompt commands of the user, as text or as an array, still see the real $?, PIPESTATUS and $_ (3, 1 3 and b after false | (exit 3)), and meiga adds its own at their end, which tells the real exit code, also after one that fails; and the trap of EXIT of the user still runs after the D of the end, with the real $?, 1, also when set -e ends the shell, and a trap of ERR runs once for each command that fails.'

    # 3. The prompts of the user.
    Set-WorkFile 'theme.bash' @'
cd /tmp
PS1='\$ '
PS0='[ps0]'
theme() { PS1="[\#]\\$ "; }
PROMPT_COMMAND=theme
. "$MEIGA_BASH"
'@
    Set-WorkFile 'marked.bash' @'
cd /tmp
PS1='\[\e]133;A\a\]\$ \[\e]133;B\a\]'
. "$MEIGA_BASH"
'@
    # Without line editing, as with bash --noediting or in the shell of
    # Emacs, bash drops \[ and \], and expands what is left.
    Set-WorkFile 'noediting.bash' @'
cd /tmp
set +o emacs
PS1='\W> '
. "$MEIGA_BASH"
'@
    $result = Invoke-Interactive 'theme.bash' @(
        'true'
        'echo "PS0=$PS0"'
        # Another tool adds to PS0 after meiga, as bash-preexec does.
        'PS0+=''$(echo "[late ps0]" >&2)'''
        'true'
        'exit'
    )
    Assert-Sequences 'A theme' $result.Output @($prompt; & $ran 0; & $ran 0; & $ran 0; & $ran 0; $end)
    Assert-Text 'A theme' $result.Output "[ps0]`e]133;C`a"
    Assert-Text 'A theme' $result.Output 'PS0=[ps0]\e]133;C\a'
    Assert-Text 'What another tool adds to PS0' $result.Output "[late ps0]`n[ps0]`e]133;C`a"
    $result = Invoke-Interactive 'marked.bash' @('true', 'exit')
    # Its own B, which says no shell.
    $own = @("$url/tmp", '133;A', '133;B')
    Assert-Sequences 'A prompt with its own A and B' $result.Output @($own; '133;C', '133;D;0'; $own; $end)
    # A folder whose name looks like a command, as in a cloned repository,
    # which \W quotes; and what the user adds to the prompt later.
    $folder = "/tmp/meiga-check-bash-$PID/`$(echo ran)"
    $result = Invoke-Interactive 'noediting.bash' @(
        "mkdir -p '$folder' && cd `"`$_`""
        'PS1+=''$(echo late)> '''
        "cd /tmp && rm -rf /tmp/meiga-check-bash-$PID"
        'exit'
    )
    Assert-Sequences 'A shell without line editing' $result.Output @($prompt; & $ran 0 (ConvertTo-Url $folder); & $ran 0 (ConvertTo-Url $folder); & $ran 0; $end)
    Assert-Text 'A shell without line editing' $result.Output "`e]133;A`a`$(echo ran)> `e]$b`a"
    Assert-Text 'A shell without line editing' $result.Output "`e]$b`alate> "
    Write-Host 'OK: a theme that rewrites PS1 at each prompt gets A and B again, once each, and C goes after its PS0, and does not stop what another tool adds after it; a prompt that already writes A and B gets neither, and its B says no shell; and without line editing, the prompt shows a folder named $(echo ran) as it is, without running it, and runs what the user adds after B.'

    # 4. Strict and plain shells, twice and inside another one.
    Set-WorkFile 'strict.bash' @'
cd /tmp
set -u
shopt -u promptvars
PS1='$ '
. "$MEIGA_BASH"
. "$MEIGA_BASH"
'@
    $result = Invoke-Interactive 'strict.bash' @(
        'false'
        'declare -p PROMPT_COMMAND'
        'bash --noprofile --rcfile "$MEIGA_CHECK/strict.bash" -i'
        '(exit 5)'
        'exit'
        'exit'
    )
    Assert-NoText 'A shell with set -u' $result.Output 'unbound variable'
    Assert-Text 'The script loaded twice' $result.Output 'declare -a PROMPT_COMMAND=([0]="__meiga_prompt")'
    Assert-Sequences 'A shell with set -u and promptvars off, and another one inside it' $result.Output @(
        $prompt; & $ran 1; & $ran 0
        '133;C'; $idle
        & $ran 5; $end
        @('133;D;5', "$url/tmp", '133;A', $b)
        $end
    )
    Write-Host 'OK: with set -u and promptvars off, the same; loaded twice, it adds itself once; and a bash started inside it gets its own prompts and marks, and the first one gets the exit code of the second, 5.'

    # 5. Where it does nothing.
    $result = Invoke-Bash '. "$MEIGA_BASH"; declare -p PROMPT_COMMAND; echo "[${__meiga_loaded-none}]"'
    Assert-Text 'A bash that is not interactive' $result.Output '[none]'
    Assert-NoText 'A bash that is not interactive' $result.Output '__meiga_prompt'
    # An interactive bash that runs a command and ends, as bash -ic, loads
    # it, but shows no prompt: it writes no D at its end, in an output that
    # may be captured.
    $result = Invoke-Bash 'home=$(mktemp -d) || exit 99; out=$(HOME=$home HISTFILE= bash --noprofile --rcfile "$MEIGA_CHECK/plain.bash" -i -c ''echo inner''); rm -rf "$home"; if [[ $out == inner ]]; then echo "[clean]"; else printf "[dirty %q]\n" "$out"; fi'
    Assert-Text 'bash -ic' $result.Output '[clean]'
    Set-WorkFile 'gitbash.bash' @'
cd /tmp
OSTYPE=msys
. "$MEIGA_BASH"
'@
    $result = Invoke-Interactive 'gitbash.bash' @('true', 'exit')
    Assert-Sequences 'Git Bash' $result.Output @()
    # Where sh is bash, as in Fedora or Arch, it runs the installer instead.
    $shIsBash = (Invoke-Bash 'sh -c ''echo "[${BASH_VERSION-}]"''').Output.Trim() -match '^\[\d'
    if (-not $shIsBash) {
        $result = Invoke-Bash 'sh -c ''. "$MEIGA_BASH"; echo "[sourced $?]"'''
        Assert-Exit 'sh, sourcing it' $result 0
        if ($result.Output.Trim() -cne '[sourced 0]') {
            throw "sh, sourcing it, wrote: $(Show $result.Output)"
        }
        $result = Invoke-Bash 'sh "$MEIGA_BASH"'
        Assert-Exit 'sh, running it' $result 1
        Assert-Text 'sh, running it' $result.Output 'Run it with bash: bash "$MEIGA_BASH"'
        Write-Host 'OK: it does nothing in a bash that is not interactive, nor in Git Bash, and a bash -ic, which shows no prompt, writes no D at its end; sh that loads it goes on, and sh that runs it says to run it with bash.'
    }
    else {
        Write-Host 'OK: it does nothing in a bash that is not interactive, nor in Git Bash, and a bash -ic, which shows no prompt, writes no D at its end; sh is bash here, so the check leaves out the cases of sh.'
    }

    # 6. The installer.
    $install = @'
home=$(mktemp -d) || exit 99
trap 'rm -rf "$home"' EXIT
answer() { HOME=$home bash "$MEIGA_BASH" <<<"$1"; echo "[exit $?]"; }
show() { echo "[bashrc:$(od -An -tx1 -v "$home/.bashrc" | tr -d ' \n')]"; }

'@
    $result = Invoke-Bash ($install + @'
answer y; show; answer yes; show
rm "$home/.bashrc"
answer n; [ -e "$home/.bashrc" ] || echo '[none after n]'
HOME=$home bash "$MEIGA_BASH" </dev/null; echo "[exit $?]"; [ -e "$home/.bashrc" ] || echo '[none after nothing]'
printf 'alias x=y' >"$home/.bashrc"; answer Yes; show
'@)
    $line = 'if [ -r "${MEIGA_BASH-}" ]; then . "$MEIGA_BASH"; fi # meiga'
    Assert-Text 'The installer' $result.Output "  $line`n"
    Assert-Text 'The installer' $result.Output "Add it? [y/N] Added: the new tabs of meiga load it. To undo it, delete that line.`n[exit 0]"
    Assert-Text 'The installer, again' $result.Output "Your ~/.bashrc already loads the shell integration of meiga.`n[exit 0]"
    Assert-Text 'The installer, refused' $result.Output "Add it? [y/N] Nothing changed.`n[exit 1]`n[none after n]"
    Assert-Text 'The installer, without an answer' $result.Output "Add it? [y/N] Nothing changed.`n[exit 1]`n[none after nothing]"
    $hex = { param([string]$Text) ($utf8.GetBytes($Text) | ForEach-Object { '{0:x2}' -f $_ }) -join '' }
    if (([regex]::Matches($result.Output, [regex]::Escape("[bashrc:$(& $hex "$line`n")]"))).Count -ne 2) {
        throw "The installer did not leave ~/.bashrc with the line once. Its output:`n$(Show $result.Output)"
    }
    Assert-Text 'The installer, after a line without its end' $result.Output "[bashrc:$(& $hex "alias x=y`n$line`n")]"
    $result = Invoke-Bash ($install + @'
echo 'echo profile' >"$home/.bash_profile"; answer n
echo '. ~/.bashrc' >"$home/.bash_profile"; answer n
rm "$home/.bash_profile"; echo 'echo login' >"$home/.bash_login"; answer n
OSTYPE=msys; BASH_ARGV0=$MEIGA_BASH; . "$MEIGA_BASH"
'@)
    $warning = "The tabs of WSL start with ~/{0}, which does not read ~/.bashrc:`nthe line does nothing there until it does."
    if (([regex]::Matches($result.Output, 'does not read ~/\.bashrc')).Count -ne 2) {
        throw "The installer did not warn exactly twice. Its output:`n$(Show $result.Output)"
    }
    Assert-Text 'The installer, with ~/.bash_profile' $result.Output ($warning -f '.bash_profile')
    Assert-Text 'The installer, with ~/.bash_login' $result.Output ($warning -f '.bash_login')
    Assert-Text 'The installer, in Git Bash' $result.Output 'meiga does not integrate Git Bash yet: nothing changed.'
    Write-Host 'OK: the installer shows the line, and adds it only with yes, once, on a line of its own; it warns when ~/.bash_profile or ~/.bash_login does not read ~/.bashrc; and in Git Bash it changes nothing.'

    # 7. The line of the installer.
    Set-WorkFile 'line.bash' (@'
cd /tmp
PS1='\$ '
{0}
'@ -f $line)
    $code = 'HOME=$(mktemp -d) || exit 99; trap ''rm -rf "$HOME"'' EXIT' + "`n" +
    'HISTFILE= bash --noprofile --rcfile "$MEIGA_CHECK/line.bash" -i; echo "[with $?]"' + "`n" +
    'MEIGA_BASH= HISTFILE= bash --noprofile --rcfile "$MEIGA_CHECK/line.bash" -i; echo "[empty $?]"' + "`n" +
    'MEIGA_BASH=/missing/meiga.bash HISTFILE= bash --noprofile --rcfile "$MEIGA_CHECK/line.bash" -i; echo "[missing $?]"' + "`n" +
    'unset MEIGA_BASH; HISTFILE= bash --noprofile --rcfile "$MEIGA_CHECK/line.bash" -i; echo "[unset $?]"'
    $result = Invoke-Bash $code ("exit 6`n" * 4)
    Assert-Sequences 'The line' $result.Output @($prompt; $end)
    foreach ($case in 'with', 'empty', 'missing', 'unset') {
        Assert-Text 'The line' $result.Output "[$case 6]"
    }
    Assert-NoText 'The line' $result.Output 'No such file'
    Write-Host 'OK: the line of the installer loads the script with MEIGA_BASH, and does nothing, silently, with it empty, with a missing file or without it.'

    # 8. WSL: the distribution, where it mounts the drives, and the links.
    # Where it mounts the drives, from mounts as WSL 2 and WSL 1 write them.
    $mounts = [ordered]@{
        'wsl2'     = "none / ext4 rw 0 0`ndrivers /usr/lib/wsl/drivers 9p ro,aname=drivers;fmask=222 0 0`nC:\134 /mnt/c 9p rw,noatime,aname=drvfs;path=C:\;uid=0 0 0`n"
        'wsl1'     = "rootfs / lxfs rw 0 0`nC: /mnt/c drvfs rw,noatime,case=off 0 0`n"
        'top'      = "C:\134 /c 9p rw,aname=drvfs;path=C:\ 0 0`n"
        'spaces'   = "D:\134 /win\040drives/d 9p rw,aname=drvfs;path=D:\ 0 0`n"
        'by hand'  = "C:\134 /data 9p rw,aname=drvfs;path=C:\ 0 0`nE:\134 /mnt/e 9p rw,aname=drvfs;path=E:\ 0 0`n"
        'none'     = "none / ext4 rw 0 0`ntmpfs /mnt/c tmpfs rw 0 0`n"
    }
    foreach ($name in $mounts.Keys) {
        Set-WorkFile "mounts-$name" $mounts[$name]
    }
    $expected = [ordered]@{ 'wsl2' = '/mnt/'; 'wsl1' = '/mnt/'; 'top' = '/'; 'spaces' = '/win drives/'; 'by hand' = '/mnt/'; 'none' = ''; 'missing' = '' }
    $lines = foreach ($name in $expected.Keys) {
        "__meiga_find_drives `"`$MEIGA_CHECK/mounts-$name`"; printf '[%s=%s]\n' '$name' `"`$__meiga_drives`""
    }
    $result = Invoke-Interactive 'plain.bash' @($lines; 'exit')
    foreach ($name in $expected.Keys) {
        Assert-Text "The mounts $name" $result.Output "[$name=$($expected[$name])]"
    }
    # A folder with a tab, a new line and a backslash, which the mounts give
    # in octal; and the mounts read with an IFS of the user that does not
    # split their lines.
    Set-WorkFile 'mounts-escapes' "C:\134 /a\011b\012c\134d/c 9p rw,aname=drvfs;path=C:\ 0 0`n"
    $result = Invoke-Interactive 'plain.bash' @(
        '__meiga_find_drives "$MEIGA_CHECK/mounts-escapes"; printf ''[escapes=%q]\n'' "$__meiga_drives"'
        'IFS=$''\n'' __meiga_find_drives "$MEIGA_CHECK/mounts-wsl2"; printf ''[ifs=%s]\n'' "$__meiga_drives"'
        'exit'
    )
    Assert-Text 'The mounts with escapes' $result.Output '[escapes=$''/a\tb\nc\\d/'']'
    Assert-Text 'The mounts with the IFS of the user' $result.Output '[ifs=/mnt/]'
    # The distribution in B, percent-encoded, in any bash: with
    # WSL_DISTRO_NAME.
    $code = 'HOME=$(mktemp -d) || exit 99; trap ''rm -rf "$HOME"'' EXIT' + "`n" +
    'WSL_DISTRO_NAME=''Ubuntu x'' HISTFILE= bash --noprofile --rcfile "$MEIGA_CHECK/plain.bash" -i'
    $result = Invoke-Bash $code "exit`n"
    $named = '133;B;meiga=bash;wsl=Ubuntu%20x' + $(if ($distribution) { ';mnt=/mnt/' } else { '' })
    Assert-Sequences 'A bash of a distribution' $result.Output @("$url/tmp", '133;A', $named; $end)
    # Below a link, the folder without it, as pwd -P gives it.
    $real = "/tmp/meiga-check-bash-$PID/real"
    $result = Invoke-Interactive 'plain.bash' @(
        "mkdir -p '$real/sub' && ln -s real /tmp/meiga-check-bash-$PID/link && cd /tmp/meiga-check-bash-$PID/link/sub"
        'echo "[$PWD]"'
        "cd /tmp && rm -rf /tmp/meiga-check-bash-$PID"
        'exit'
    )
    Assert-Text 'A folder below a link' $result.Output "[/tmp/meiga-check-bash-$PID/link/sub]"
    Assert-Sequences 'A folder below a link' $result.Output @($prompt; & $ran 0 "$real/sub"; & $ran 0 "$real/sub"; & $ran 0; $end)
    # Below the folder of a drive, a letter in the folder of the drives,
    # Windows follows the links itself: the folder as it is; below another
    # one, as a digit, the folder without them.
    $drives = "/tmp/meiga-check-bash-$PID/drives"
    $result = Invoke-Interactive 'plain.bash' @(
        "mkdir -p '$drives/c/real/sub' '$drives/1/real/sub' && ln -s real '$drives/c/link' && ln -s real '$drives/1/link'"
        "__meiga_drives='$drives/'"
        "cd '$drives/c/link/sub'"
        "cd '$drives/1/link/sub'"
        "cd /tmp && rm -rf /tmp/meiga-check-bash-$PID"
        'exit'
    )
    Assert-Sequences 'The folders of the drives' $result.Output @($prompt; & $ran 0; & $ran 0; & $ran 0 "$drives/c/link/sub"; & $ran 0 "$drives/1/real/sub"; & $ran 0; $end)
    Write-Host 'OK: it finds where WSL mounts the drives in the mounts of WSL 2 and WSL 1, also in / and with spaces, tabs, new lines and backslashes, and with an IFS of the user, not by a mount made by hand elsewhere, nor without drives; B says the distribution of WSL_DISTRO_NAME, percent-encoded, and where it mounts the drives; and below a link, OSC 7 gives the folder without it, as pwd -P, while $PWD keeps the link, but not below the folder of a drive, where Windows follows the links itself.'
}
finally {
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}
