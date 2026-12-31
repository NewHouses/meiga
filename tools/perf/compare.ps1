<#
.SYNOPSIS
Compares what meiga and the Windows Terminal spend with the load scenarios
(subphase 9.5).

.DESCRIPTION
Opens each terminal maximized, as in the baseline of subphase 0.8, with 5
tabs of PowerShell 7 without its profile, the first one in front; runs a
scenario of tools\perf\scenarios in them; and measures it with
run-scenario.ps1. It does so -Rounds times, one terminal after the other,
each round in the opposite order of the one before:

- idle: the 5 tabs do nothing.
- spinner: a spinner at 10 Hz in the first tab.
- spinner-5: one in each tab.
- ai-stream: the AI assistant in the first tab.
- bigfile: the first tab prints .perf\bigfile.txt, 3 times in each round.

meiga runs with an APPDATA and a LOCALAPPDATA of its own. The Windows
Terminal has to be portable: the zip file of its releases, with an empty file
.portable next to WindowsTerminal.exe. Then its settings are the ones in its
folder: this script writes its own there, and gives back at the end the ones
that it had.

It opens windows and closes them: leave the computer alone meanwhile, about 45
minutes with the default values. The measurements go to -OutDir\<label>.csv,
and what compare-report.ps1 makes of them, to the console.

.PARAMETER WindowsTerminal
WindowsTerminal.exe of a portable Windows Terminal.

.PARAMETER Meiga
meiga.exe. Defaults to target\release\meiga.exe.

.PARAMETER Scenarios
The scenarios. Defaults to all.

.PARAMETER Rounds
How many times each terminal runs each scenario. Defaults to 4.

.PARAMETER Seconds
How long each measurement lasts; in bigfile, what printing takes. Defaults
to 40.

.PARAMETER Label
Name of the files. Defaults to compare.

.PARAMETER OutDir
Folder of the files. Defaults to .perf\compare in the repository.

.EXAMPLE
pwsh -File .\tools\perf\compare.ps1 C:\Tools\terminal-1.25.3551.0\WindowsTerminal.exe

.EXAMPLE
.\tools\perf\compare.ps1 $wt -Scenarios idle, spinner -Rounds 2
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory, Position = 0)]
    [string]$WindowsTerminal,

    [string]$Meiga,

    [ValidateSet('idle', 'spinner', 'spinner-5', 'ai-stream', 'bigfile')]
    [string[]]$Scenarios = @('idle', 'spinner', 'spinner-5', 'ai-stream', 'bigfile'),

    [ValidateRange(1, 50)]
    [int]$Rounds = 4,

    [ValidateRange(5, 600)]
    [int]$Seconds = 40,

    [ValidatePattern('^[\w.-]+$')]
    [string]$Label = 'compare',

    [string]$OutDir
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
if (-not $Meiga) { $Meiga = Join-Path $root 'target\release\meiga.exe' }
if (-not $OutDir) { $OutDir = Join-Path $root '.perf\compare' }
$paths = $ExecutionContext.SessionState.Path
$Meiga = $paths.GetUnresolvedProviderPathFromPSPath($Meiga)
$WindowsTerminal = $paths.GetUnresolvedProviderPathFromPSPath($WindowsTerminal)
$OutDir = $paths.GetUnresolvedProviderPathFromPSPath($OutDir)
foreach ($file in $Meiga, $WindowsTerminal) {
    if (-not (Test-Path -LiteralPath $file -PathType Leaf)) { throw "$file does not exist." }
}
$portable = Split-Path $WindowsTerminal
if (-not (Test-Path -LiteralPath (Join-Path $portable '.portable'))) {
    throw "$portable has no file .portable: without it, the Windows Terminal would use your settings, and not the ones of this script."
}
$null = New-Item -ItemType Directory -Force -Path $OutDir

$invariant = [cultureinfo]::InvariantCulture
$runFolder = Join-Path $root '.perf\run'
$controller = Join-Path $runFolder 'controller'
$pwsh = (Get-Process -Id $PID).Path
$shell = "`"$pwsh`" -NoLogo -NoProfile"

# The command line of a tab that runs a scenario, once run-scenario.ps1 has
# prepared its folder: the terminal opens before.
function Get-ScenarioCommand([string]$Name) {
    $script = Join-Path $PSScriptRoot "scenarios\$Name.ps1"
    $code = "while (-not (Test-Path -LiteralPath '$($controller.Replace("'", "''"))')) { Start-Sleep -Milliseconds 200 }; & '$($script.Replace("'", "''"))'"
    "$shell -EncodedCommand $([Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($code)))"
}

$work = Join-Path ([IO.Path]::GetTempPath()) "meiga-compare-$PID"
function Start-Meiga([string]$First, [string]$Others) {
    $appdata = Join-Path $work 'appdata'
    $local = Join-Path $work 'local'
    Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction Ignore
    $null = New-Item -ItemType Directory -Force -Path (Join-Path $appdata 'meiga'), $local
    @"
default_profile = "others"
[[profiles]]
name = "others"
command = '$Others'
"@ | Set-Content -LiteralPath (Join-Path $appdata 'meiga\config.toml')
    $start = [Diagnostics.ProcessStartInfo]::new($Meiga)
    $start.UseShellExecute = $false
    $start.WindowStyle = 'Maximized'
    $start.Environment['APPDATA'] = $appdata
    $start.Environment['LOCALAPPDATA'] = $local
    # As it is: meiga gives the program its command line, with its quotes.
    $start.Arguments = "--group others blue 4 $First"
    [Diagnostics.Process]::Start($start)
}

# The settings that the portable one had go aside, and come back at the end.
$settings = Join-Path $portable 'settings'
$aside = Join-Path $portable 'settings-before-compare'
if ((Test-Path -LiteralPath $settings) -and -not (Test-Path -LiteralPath $aside)) {
    Move-Item -LiteralPath $settings $aside
}
function Start-WindowsTerminal([string]$First, [string]$Others) {
    $null = New-Item -ItemType Directory -Force -Path $settings
    # Without the tabs of the last time.
    Remove-Item -LiteralPath (Join-Path $settings 'state.json') -ErrorAction Ignore
    @{
        launchMode              = 'maximized'
        confirmCloseAllTabs     = $false
        firstWindowPreference   = 'defaultProfile'
        startupActions          = 'new-tab -p first' + ' ; new-tab -p others' * 4 + ' ; focus-tab -t 0'
        defaultProfile          = '{11111111-1111-1111-1111-111111111111}'
        profiles                = @{
            list = @(
                @{ guid = '{11111111-1111-1111-1111-111111111111}'; name = 'first'; commandline = $First }
                @{ guid = '{22222222-2222-2222-2222-222222222222}'; name = 'others'; commandline = $Others }
            )
        }
    } | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $settings 'settings.json')
    [Diagnostics.Process]::Start($WindowsTerminal)
}

# One round of a scenario in a terminal: a row for each measurement, with the
# CPU and the cycles of the terminal, of its consoles, of the Desktop Window
# Manager and of the service of the Remote Desktop.
function Measure-Terminal([string]$Terminal, [string]$Scenario, [int]$Round) {
    $name = $Scenario -replace '-5$'
    $command = if ($name -eq 'idle') { $shell } else { Get-ScenarioCommand $name }
    $others = if ($Scenario -eq 'spinner-5') { $command } else { $shell }
    $folder = Join-Path $OutDir "$Label-$Scenario-$Round-$Terminal"
    Remove-Item -LiteralPath $folder -Recurse -Force -ErrorAction Ignore
    $null = New-Item -ItemType Directory -Force -Path $folder
    $parameters = @{ Label = "$Terminal-$Scenario"; OutDir = $folder; Runs = 1; Warmup = 10 }
    switch ($name) {
        'idle' { $parameters.Delay = 15 }
        'spinner' { $parameters.Instances = if ($Scenario -eq 'spinner-5') { 5 } else { 1 } }
        'bigfile' { $parameters.Runs = 3 }
    }
    if ($name -ne 'bigfile') { $parameters.Duration = $Seconds }

    Remove-Item -LiteralPath $controller -ErrorAction Ignore
    $process = if ($Terminal -eq 'meiga') { Start-Meiga $command $others } else { Start-WindowsTerminal $command $others }
    try {
        # Up to its five tabs.
        Start-Sleep -Seconds 4
        & (Join-Path $PSScriptRoot 'run-scenario.ps1') $name @parameters -Id $process.Id *> (Join-Path $folder 'log.txt')
    }
    finally {
        $null = $process.CloseMainWindow()
        if (-not $process.WaitForExit(15000)) { $process.Kill($true) }
    }

    $run = 0
    foreach ($file in Get-ChildItem -LiteralPath $folder -Filter 'measure-*.csv' | Sort-Object Name) {
        $run++
        $groups = Import-Csv -LiteralPath $file.FullName | Where-Object kind -EQ 'group'
        # run-scenario.ps1 cannot tell: it did not start the terminal.
        if ([int]($groups | Where-Object group -EQ 'terminal').exited) { throw "$Terminal ended in the middle of $Scenario." }
        $tabs = [int]($groups | Where-Object group -EQ 'console').processes
        if ($tabs -ne 5) { throw "$Terminal has $tabs tabs in $Scenario, and not 5." }
        $row = [ordered]@{ scenario = $Scenario; round = $Round; run = $run; terminal = $Terminal }
        foreach ($group in 'terminal', 'console', 'dwm', 'termservice') {
            $values = $groups | Where-Object group -EQ $group
            if ($group -eq 'terminal') {
                $row.seconds = $values.seconds
                # What printing took, which bigfile leaves in the run folder:
                # the measurement lasts 1 s more.
                $row.print_s = if ($name -eq 'bigfile') { (Get-Content -LiteralPath (Join-Path $runFolder "finished-$run") -Raw).Trim() }
                $row.private_mb = $values.private_mb_max
            }
            $row["${group}_pct"] = $values.cpu_pct
            $row["${group}_mcycles_per_s"] = $values.mcycles_per_s
        }
        [pscustomobject]$row
    }
    if ($run -eq 0) { throw "No measurement of $Scenario in ${Terminal}: see $(Join-Path $folder 'log.txt')." }
}

$csv = Join-Path $OutDir "$Label.csv"
$rows = [Collections.Generic.List[object]]::new()
try {
    foreach ($scenario in $Scenarios) {
        for ($round = 1; $round -le $Rounds; $round++) {
            $terminals = @('meiga', 'WindowsTerminal')
            if ($round % 2 -eq 0) { [array]::Reverse($terminals) }
            foreach ($terminal in $terminals) {
                foreach ($row in Measure-Terminal $terminal $scenario $round) {
                    $rows.Add($row)
                    $printed = if ($row.print_s) { ", printed in $($row.print_s) s" }
                    Write-Host ([string]::Format($invariant, '{0:HH:mm:ss} {1,-9} {2} {3,-15} {4,7} % of a core, {5,6} MB{6}', (Get-Date), $scenario, $round, $terminal, $row.terminal_pct, $row.private_mb, $printed))
                }
            }
        }
    }
}
finally {
    $rows | Export-Csv -LiteralPath $csv
    Remove-Item -LiteralPath $work, $settings -Recurse -Force -ErrorAction Ignore
    if (Test-Path -LiteralPath $aside) { Move-Item -LiteralPath $aside $settings }
}
Write-Host "Saved to $csv."
& (Join-Path $PSScriptRoot 'compare-report.ps1') $csv
