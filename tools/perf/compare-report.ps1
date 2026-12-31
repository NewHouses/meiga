<#
.SYNOPSIS
Makes a table, in Markdown, of the measurements of compare.ps1 (subphase 9.5).

.DESCRIPTION
For each scenario:

- the CPU of each terminal, in % of a core, or, for bigfile, the time that
  printing takes: the median of all the measurements. The CPU comes from the
  cycles of the processor, because Windows counts the CPU time in ticks of
  15.6 ms, too coarse for what a terminal spends; the cycles that a core makes
  in a second come from bigfile, whose CPU time is long, and without it the
  table has the CPU of Windows.
- how many times less meiga works: the cycles of the Windows Terminal between
  the ones of meiga, for each pair of measurements of the same round, as their
  geometric mean and, in brackets, the lowest and the highest pair. First, of
  the terminal alone; and then of all that works to paint: the terminal, its
  consoles, the Desktop Window Manager and the service of the Remote Desktop.
- the private memory of each terminal, in MB, also the median.

.PARAMETER Path
One or more CSV files of compare.ps1, of the same place: the pairs are always
of the same file.

.EXAMPLE
pwsh -File .\tools\perf\compare-report.ps1 .\.perf\compare\compare.csv
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory, Position = 0, ValueFromRemainingArguments)]
    [string[]]$Path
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

$groups = 'terminal', 'console', 'dwm', 'termservice'
$invariant = [cultureinfo]::InvariantCulture
function Get-Median([double[]]$Values) {
    $sorted = @($Values | Sort-Object)
    $middle = [math]::Floor($sorted.Count / 2)
    if ($sorted.Count % 2) { $sorted[$middle] } else { ($sorted[$middle - 1] + $sorted[$middle]) / 2 }
}
function Format-Number([double]$Value) {
    # Three significant figures.
    $decimals = if ($Value -ge 100 -or $Value -eq 0) { 0 } else { [math]::Min(4, 2 - [math]::Floor([math]::Log10($Value))) }
    $Value.ToString("F$decimals", $invariant)
}
function Format-Ratio([double[]]$Ratios) {
    $mean = [math]::Exp(($Ratios | ForEach-Object { [math]::Log($_) } | Measure-Object -Average).Average)
    $range = $Ratios | Measure-Object -Minimum -Maximum
    "$(Format-Number $mean) ($(Format-Number $range.Minimum) to $(Format-Number $range.Maximum))"
}

$pairs = foreach ($file in $Path) {
    $rows = @(Import-Csv -LiteralPath $file | ForEach-Object {
            $row = @{ Scenario = $_.scenario; Key = "$($_.scenario) $($_.round) $($_.run)"; Terminal = $_.terminal }
            $row.Seconds = [double]::Parse($_.seconds, $invariant)
            $row.Print = if ($_.print_s) { [double]::Parse($_.print_s, $invariant) }
            $row.Memory = [double]::Parse($_.private_mb, $invariant)
            $row.Percent = [double]::Parse($_.terminal_pct, $invariant)
            # measure.ps1 writes them with two decimals: a terminal that does
            # nothing has 0, and counts as the least that it can write.
            $row.Cycles = [math]::Max(0.01, [double]::Parse($_.terminal_mcycles_per_s, $invariant))
            $row.AllCycles = 0.0
            foreach ($group in $groups) { $row.AllCycles += [double]::Parse($_."${group}_mcycles_per_s", $invariant) }
            $row
        })
    $bigfile = @($rows | Where-Object { $_.Scenario -eq 'bigfile' -and $_.Percent -gt 0 })
    if ($bigfile) {
        $core = Get-Median ($bigfile | ForEach-Object { $_.Cycles / $_.Percent })
        foreach ($row in $rows) { $row.Percent = $row.Cycles / $core }
    }
    foreach ($pair in $rows | Group-Object { $_.Key }) {
        $meiga = $pair.Group | Where-Object { $_.Terminal -eq 'meiga' }
        $other = $pair.Group | Where-Object { $_.Terminal -ne 'meiga' }
        if ($meiga -and $other) { [pscustomobject]@{ Scenario = $meiga.Scenario; Meiga = $meiga; Other = $other } }
    }
}
if (-not $pairs) { throw 'No pair of measurements of the two terminals.' }

'| Scenario | meiga | Windows Terminal | The terminal alone | All that paints | meiga, MB | Windows Terminal, MB | Pairs |'
'|---|---|---|---|---|---|---|---|'
foreach ($name in 'idle', 'spinner', 'spinner-5', 'ai-stream', 'bigfile') {
    $group = @($pairs | Where-Object Scenario -EQ $name)
    if (-not $group) { continue }
    $cells = @($name)
    foreach ($terminal in 'Meiga', 'Other') {
        $cells += if ($name -eq 'bigfile') { "$(Format-Number (Get-Median $group.$terminal.Print)) s" }
        else { "$(Format-Number (Get-Median $group.$terminal.Percent)) %" }
    }
    foreach ($cycles in 'Cycles', 'AllCycles') {
        # The work of bigfile is what printing takes, and not a rate.
        $cells += Format-Ratio @($group | ForEach-Object {
                if ($name -eq 'bigfile') { $_.Other.$cycles * $_.Other.Seconds / ($_.Meiga.$cycles * $_.Meiga.Seconds) }
                else { $_.Other.$cycles / $_.Meiga.$cycles }
            })
    }
    foreach ($terminal in 'Meiga', 'Other') { $cells += Format-Number (Get-Median $group.$terminal.Memory) }
    "| $(($cells + $group.Count) -join ' | ') |"
}
