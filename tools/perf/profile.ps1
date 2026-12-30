<#
.SYNOPSIS
Records a profile with WPR while meiga runs a load scenario (subphase 9.1).

.DESCRIPTION
Starts meiga.exe, by default the build with symbols of the Cargo profile
"profiling" (cargo build --profile profiling), with an APPDATA and a
LOCALAPPDATA of its own, and a load scenario of tools\perf\scenarios in its
tabs, as in the baseline of subphase 0.8: 5 tabs of PowerShell 7, without
their profiles, the first one in the foreground. Once the scenario runs, and
-Warmup seconds more, it records -Seconds with WPR and meiga.wprp, next to
this script: the CPU samples, the context switches and the threads made
ready, all with their stacks, and the processes, the threads and the images.
Then it stops the scenario, ends meiga with its tabs, and writes the trace to
-OutDir\<label>.etl, and what it recorded to <label>.json, which
profile-report.ps1 reads.

The scenarios:

- idle: the 5 tabs do nothing.
- spinner: a spinner at 10 Hz in the first tab, and 4 tabs that do nothing.
- spinner-background: the first tab does nothing, and 5 more run a spinner at
  10 Hz each, behind it.
- ai-stream: the AI assistant in the first tab, and 4 tabs that do nothing.
- bigfile: the first tab prints .perf\bigfile.txt once, which gen-bigfile.ps1
  creates, and 4 tabs do nothing: the recording starts with the printing and
  ends 1 s after it, -Seconds at most.
- startup: meiga starts -Runs times, each one with a tab that does nothing,
  up to its window, and closes; the recording takes all of them.

WPR records only from an elevated PowerShell, as the runners of GitHub
Actions are; and only one recording at a time: it fails if WPR is already
recording.

.PARAMETER Scenario
idle, spinner, spinner-background, ai-stream, bigfile or startup.

.PARAMETER Path
meiga.exe. Defaults to target\profiling\meiga.exe.

.PARAMETER Seconds
How long the recording lasts, after the warm-up. Defaults to 20.

.PARAMETER Warmup
Seconds between the start of the scenario and the recording. Defaults to 5.

.PARAMETER Runs
For startup, how many times meiga starts. Defaults to 5.

.PARAMETER Label
Name of the files. Defaults to the scenario.

.PARAMETER OutDir
Folder of the trace. Defaults to .perf\profiles in the repository.

.PARAMETER DrawUnseen
Starts meiga with --draw-unseen, so that it draws although the session is
locked or disconnected (subphase 8.6).

.PARAMETER TimeoutSeconds
How long to wait for the window, for the scenario, and for each start-up.

.EXAMPLE
pwsh -File .\tools\perf\profile.ps1 ai-stream

.EXAMPLE
pwsh -File .\tools\perf\profile.ps1 startup -Runs 10
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory, Position = 0)]
    [ValidateSet('idle', 'spinner', 'spinner-background', 'ai-stream', 'bigfile', 'startup')]
    [string]$Scenario,

    [string]$Path,

    [ValidateRange(1, 600)]
    [int]$Seconds = 20,

    [ValidateRange(0, 600)]
    [int]$Warmup = 5,

    [ValidateRange(1, 50)]
    [int]$Runs = 5,

    [ValidatePattern('^[\w.-]+$')]
    [string]$Label,

    [string]$OutDir,

    [switch]$DrawUnseen,

    [ValidateRange(1, 600)]
    [int]$TimeoutSeconds = 60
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

$root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
if (-not $Path) {
    $Path = Join-Path $root 'target\profiling\meiga.exe'
}
$Path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path)
if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
    throw "$Path does not exist. Build it with: cargo build --profile profiling"
}
if (-not $OutDir) {
    $OutDir = Join-Path $root '.perf\profiles'
}
$OutDir = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutDir)
$null = New-Item -ItemType Directory -Force -Path $OutDir
if (-not $Label) {
    $Label = $Scenario
}
$etl = Join-Path $OutDir "$Label.etl"
$wprp = Join-Path $PSScriptRoot 'meiga.wprp'
$wpr = Join-Path $env:SystemRoot 'System32\wpr.exe'
$bigfile = Join-Path $root '.perf\bigfile.txt'
if ($Scenario -eq 'bigfile' -and -not (Test-Path -LiteralPath $bigfile -PathType Leaf)) {
    throw "$bigfile does not exist. Create it with: pwsh -File $(Join-Path $PSScriptRoot 'gen-bigfile.ps1')"
}
$principal = [Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'WPR records only from an elevated PowerShell: run this one as administrator.'
}
# Since .NET 8, ProcessStartInfo passes the window style to a process that it
# starts without the shell, as run-scenario.ps1 says.
if ([Environment]::Version.Major -lt 8) {
    throw 'profile.ps1 needs PowerShell 7.4 or later, which runs on .NET 8, to start meiga maximized.'
}

# The programs of the tabs: the PowerShell 7 that runs this script, without
# its profile, doing nothing or running a scenario.
$pwsh = (Get-Process -Id $PID).Path
$scenarios = Join-Path $PSScriptRoot 'scenarios'
function Get-Program([string]$Script) {
    $program = @($pwsh, '-NoLogo', '-NoProfile')
    if ($Script) {
        $program += '-File', (Join-Path $scenarios $Script)
    }
    , $program
}
# What the first tab runs; the default profile, what the tabs of the group
# run; and how many tabs the group has.
$first, $default, $group = switch ($Scenario) {
    'idle' { (Get-Program), (Get-Program), 4 }
    'spinner' { (Get-Program 'spinner.ps1'), (Get-Program), 4 }
    'spinner-background' { (Get-Program), (Get-Program 'spinner.ps1'), 5 }
    'ai-stream' { (Get-Program 'ai-stream.ps1'), (Get-Program), 4 }
    'bigfile' { (Get-Program 'bigfile.ps1'), (Get-Program), 4 }
    'startup' { (Get-Program), (Get-Program), 0 }
}
# How many copies of a scenario say that they started.
$expected = switch ($Scenario) {
    'spinner-background' { 5 }
    { $_ -in 'spinner', 'ai-stream', 'bigfile' } { 1 }
    default { 0 }
}

# A folder of its own: the configuration, the session and the run folder of
# the scenarios, whose file "controller" makes them say that they started and
# wait for "stop" (Scenario.psm1).
$work = Join-Path ([IO.Path]::GetTempPath()) "meiga-profile-$PID"
$appdata = Join-Path $work 'appdata'
$localappdata = Join-Path $work 'local'
$run = Join-Path $work 'run'
$null = New-Item -ItemType Directory -Force -Path (Join-Path $appdata 'meiga'), $localappdata, $run
$null = New-Item -ItemType File -Path (Join-Path $run 'controller')
# The default profile, with the command line that ProcessStartInfo would
# give, and without saving the session. A basic string of TOML, with its
# escapes: a literal one cannot hold an apostrophe of a path, and meiga
# ignores a config.toml that is not valid.
$line = ($default | ForEach-Object { if ($_ -match '\s') { "`"$_`"" } else { $_ } }) -join ' '
$toml = $line.Replace('\', '\\').Replace('"', '\"')
[IO.File]::WriteAllText((Join-Path $appdata 'meiga\config.toml'), @"
session = false
default_profile = "Profile"

[[profiles]]
name = "Profile"
command = "$toml"
"@, [Text.UTF8Encoding]::new($false))

# Starts meiga, maximized, with the first tab and the group.
function Start-Meiga {
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.WindowStyle = [Diagnostics.ProcessWindowStyle]::Maximized
    $info.Environment['APPDATA'] = $appdata
    $info.Environment['LOCALAPPDATA'] = $localappdata
    $info.Environment['MEIGA_PERF_RUN'] = $run
    if ($DrawUnseen) {
        $info.ArgumentList.Add('--draw-unseen')
    }
    if ($group -gt 0) {
        foreach ($argument in '--group', 'profile', 'blue', "$group") {
            $info.ArgumentList.Add($argument)
        }
    }
    $info.ArgumentList.Add('--')
    foreach ($argument in $first) {
        $info.ArgumentList.Add($argument)
    }
    $process = [Diagnostics.Process]::Start($info)
    $opened = $false
    try {
        $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
        while ($true) {
            $process.Refresh()
            if ($process.MainWindowHandle -ne [IntPtr]::Zero) { break }
            if ($process.HasExited) { throw "meiga.exe ended with exit code $($process.ExitCode) before it opened its window." }
            if ([DateTime]::UtcNow -gt $deadline) { throw "meiga.exe did not open its window within $TimeoutSeconds s." }
            Start-Sleep -Milliseconds 20
        }
        $opened = $true
    }
    finally {
        # Without its window, nothing else would end it. In finally, and not
        # in catch, which Ctrl+C skips.
        if (-not $opened) {
            Stop-Meiga $process
            $process.Dispose()
        }
    }
    $process
}

# Ends meiga with the programs of its tabs and their consoles: with several
# tabs, its window would ask before it closes.
function Stop-Meiga($Process) {
    if ($Process -and -not $Process.HasExited) {
        try { $Process.Kill($true) } catch { Write-Host "Could not end meiga.exe: $($_.Exception.Message)" }
        $null = $Process.WaitForExit(10000)
    }
}

function Invoke-Wpr([string[]]$Arguments) {
    $output = & $wpr @Arguments 2>&1
    if ($LASTEXITCODE -ne 0) {
        throw "wpr $($Arguments -join ' ') ended with exit code ${LASTEXITCODE}: $(($output | Out-String).Trim())"
    }
    # WPR says it when the trace lost events: then the profile falls short.
    foreach ($line in $output) {
        if ("$line" -match '(?i)dropped \d+ events') {
            Write-Warning ("$line".Trim())
            $script:dropped = "$line".Trim()
        }
    }
}

# The processes below meiga, while it runs: the consoles of its tabs, their
# programs and what they started. Each one has to have started after its
# parent, as Kill(entireProcessTree) checks: a process keeps the PID of its
# parent after the parent ends, and another process can take that PID.
function Get-Below([int]$Root) {
    $all = @(Get-CimInstance -ClassName Win32_Process -Property ProcessId, ParentProcessId, CreationDate, Name)
    $created = @{}
    foreach ($process in $all) {
        $created[[int]$process.ProcessId] = $process.CreationDate
    }
    $known = [Collections.Generic.HashSet[int]]::new()
    $null = $known.Add($Root)
    $below = [Collections.Generic.List[object]]::new()
    do {
        $more = @($all | Where-Object {
                $known.Contains([int]$_.ParentProcessId) -and -not $known.Contains([int]$_.ProcessId) -and
                $_.CreationDate -ge $created[[int]$_.ParentProcessId]
            })
        foreach ($process in $more) {
            $null = $known.Add([int]$process.ProcessId)
            $below.Add([ordered]@{ pid = [int]$process.ProcessId; name = $process.Name })
        }
    } while ($more.Count -gt 0)
    , $below.ToArray()
}

$meiga = $null
$current = $null
$below = $null
$recording = $false
$dropped = ''
$pids = [Collections.Generic.List[int]]::new()
$started = $null
$stopped = $null
$note = ''
try {
    if ($Scenario -ne 'startup') {
        $meiga = Start-Meiga
        $pids.Add($meiga.Id)
        $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
        while (@(Get-ChildItem -LiteralPath $run -Filter 'started-*').Count -lt $expected) {
            if ($meiga.HasExited) { throw "meiga.exe ended with exit code $($meiga.ExitCode) before the scenario started." }
            if ([DateTime]::UtcNow -gt $deadline) { throw "The scenario did not start in its $expected tab(s) within $TimeoutSeconds s." }
            Start-Sleep -Milliseconds 100
        }
        Write-Host "meiga.exe (process $($meiga.Id)) runs $Scenario; recording in $Warmup s."
        Start-Sleep -Seconds $Warmup
    }

    Invoke-Wpr '-start', "$wprp!meiga", '-filemode'
    $recording = $true
    $started = Get-Date
    switch ($Scenario) {
        'bigfile' {
            # The scenario prints the file once go-1 appears, and writes how
            # long it took into finished-1, 1 s after it.
            $null = New-Item -ItemType File -Path (Join-Path $run 'go-1')
            $deadline = [DateTime]::UtcNow.AddSeconds($Seconds)
            $finished = Join-Path $run 'finished-1'
            while (-not (Test-Path -LiteralPath $finished) -and [DateTime]::UtcNow -lt $deadline) {
                Start-Sleep -Milliseconds 100
            }
            $note = if (Test-Path -LiteralPath $finished) {
                "printed in $((Get-Content -LiteralPath $finished -Raw).Trim()) s"
            } else {
                "not printed within $Seconds s"
            }
        }
        'startup' {
            for ($i = 1; $i -le $Runs; $i++) {
                # In $current, so that the finally below also ends it.
                $current = Start-Meiga
                $pids.Add($current.Id)
                # Its first frame, a moment after the window.
                Start-Sleep -Milliseconds 500
                $null = $current.CloseMainWindow()
                if (-not $current.WaitForExit($TimeoutSeconds * 1000)) {
                    throw "meiga.exe was still running $TimeoutSeconds s after its window closed, in the start $i."
                }
                $current.Dispose()
                $current = $null
            }
            $note = "$Runs starts"
        }
        default {
            Start-Sleep -Seconds $Seconds
        }
    }
    $stopped = Get-Date
    Invoke-Wpr '-stop', $etl
    $recording = $false
    if ($meiga) {
        $below = Get-Below $meiga.Id
    }
}
finally {
    if ($recording) {
        & $wpr -cancel 2>&1 | Out-Null
    }
    $null = New-Item -ItemType File -Force -Path (Join-Path $run 'stop')
    $deadline = [DateTime]::UtcNow.AddSeconds(5)
    while (@(Get-ChildItem -LiteralPath $run -Filter 'started-*').Count -gt 0 -and [DateTime]::UtcNow -lt $deadline) {
        Start-Sleep -Milliseconds 250
    }
    foreach ($process in $meiga, $current) {
        Stop-Meiga $process
        if ($process) { $process.Dispose() }
    }
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
}

$record = [ordered]@{
    scenario = $Scenario
    label = $Label
    meiga = $Path
    pids = @($pids)
    # Without it, as in startup, profile-report.ps1 finds them in the trace.
    below = $below
    tabs = 1 + $group
    # The start-ups record from the first one, without a warm-up.
    warmup_s = if ($Scenario -eq 'startup') { 0 } else { $Warmup }
    seconds = [Math]::Round(($stopped - $started).TotalSeconds, 3)
    started = $started.ToUniversalTime().ToString('o')
    note = $note
    dropped = $dropped
    draw_unseen = [bool]$DrawUnseen
    processors = [Environment]::ProcessorCount
    windows = [Environment]::OSVersion.Version.ToString()
}
$json = Join-Path $OutDir "$Label.json"
[IO.File]::WriteAllText($json, ($record | ConvertTo-Json -Depth 4), [Text.UTF8Encoding]::new($false))
$size = (Get-Item -LiteralPath $etl).Length
Write-Host ("Recorded {0} in {1:0.0} s{2}: {3}, {4:N0} bytes." -f $Scenario, $record.seconds, $(if ($note) { ", $note" } else { '' }), $etl, $size)
