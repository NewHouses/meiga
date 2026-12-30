<#
.SYNOPSIS
Summarizes the profiles that profile.ps1 recorded (subphase 9.1).

.DESCRIPTION
For each trace (.etl) of -Path, a file or a folder, with the .json that
profile.ps1 wrote next to it, writes <label>-report.md and
<label>-functions.csv next to the trace, with xperf of the Windows
Performance Toolkit, the symbols of meiga (meiga.pdb next to the meiga.exe
that the .json names, or in -Pdb) and those of Microsoft, from its symbol
server, kept in -Symbols:

- the CPU of the processes, in milliseconds and in % of one core over the
  recording: meiga.exe, the one of the .json; the processes below it, its
  consoles and the programs of its tabs, by name; DWM (dwm.exe); and the
  whole machine, which the trace takes whole;
- the CPU of meiga in user mode and in kernel mode, and by module;
- the functions of meiga with most CPU samples: exclusive, the ones that ran
  (xperf -a profile -detail), and inclusive, the ones on the stack (xperf -a
  stack -butterfly), with the system calls that cost CPU in the kernel;
- what the stack walks of ETW itself cost, which records the stacks.

A sample is a millisecond of CPU. It needs neither elevation nor meiga: only
the Windows Performance Toolkit, which comes with the Windows SDK. The first
time, xperf downloads about 1 GB of symbols of Windows.

.PARAMETER Path
A trace, or a folder with traces. Defaults to .perf\profiles.

.PARAMETER Pdb
Folder of meiga.pdb. Defaults to the folder of the meiga.exe of each trace.

.PARAMETER Symbols
Folder for the symbols of Microsoft. Defaults to .perf\symbols.

.PARAMETER Top
How many functions each table shows. Defaults to 25.

.EXAMPLE
pwsh -File .\tools\perf\profile-report.ps1

.EXAMPLE
pwsh -File .\tools\perf\profile-report.ps1 .perf\profiles\ai-stream.etl -Top 40
#>
[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [string]$Path,

    [string]$Pdb,

    [string]$Symbols,

    [ValidateRange(5, 500)]
    [int]$Top = 25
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
$invariant = [cultureinfo]::InvariantCulture
$utf8 = [Text.UTF8Encoding]::new($false)
if (-not $Path) {
    $Path = Join-Path $root '.perf\profiles'
}
if (-not $Symbols) {
    $Symbols = Join-Path $root '.perf\symbols'
}
$Path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path)
$Symbols = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Symbols)
$null = New-Item -ItemType Directory -Force -Path $Symbols
$xperf = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\Windows Performance Toolkit\xperf.exe'
if (-not (Test-Path -LiteralPath $xperf -PathType Leaf)) {
    throw "xperf.exe is not in $(Split-Path $xperf). Install the Windows Performance Toolkit, a feature of the Windows SDK."
}
$traces = @(if (Test-Path -LiteralPath $Path -PathType Container) {
        Get-ChildItem -LiteralPath $Path -Filter '*.etl' | Sort-Object Name
    } else {
        Get-Item -LiteralPath $Path
    })
if ($traces.Count -eq 0) {
    throw "There is no trace in $Path. Record one with profile.ps1."
}

# The kernel and its drivers: their samples are CPU in kernel mode.
$kernel = '(?i)^(ntoskrnl\.exe|ntkrnlmp\.exe|hal\.dll|cdd\.dll|.+\.sys)$'
# What ETW runs to record the stack of each event, which the profile would
# not have without it: the stack walks, and the rest of ETW in the kernel.
$etw = '(?i)^(ntoskrnl|ntkrnlmp)\.exe!(Rtlp?(Walk|xVirtualUnwind|VirtualUnwind|UnwindPrologue|LookupFunctionEntryForStackWalks|xLookupFunctionTable|LookupUserFunctionTableInverted|LookupFunctionTable|CaptureStackBackTrace)\w*|Etwp\w*|EtwTrace\w*)$'
# The stubs that enter the kernel, in ntdll.dll and win32u.dll.
$syscall = '(?i)^(ntdll|win32u)\.dll!(Nt|Zw)\w+$'

# The weight of some rows, 0 without any: Measure-Object gives nothing then.
function Get-Weight($Rows) {
    [long]$sum = 0
    foreach ($row in $Rows) { $sum += $row.Weight }
    $sum
}

function Format-Ms([double]$Microseconds) { ($Microseconds / 1000).ToString('0.0', $invariant) }
function Format-Pct([double]$Part, [double]$Whole) {
    if ($Whole -le 0) { return '0.0' }
    (100 * $Part / $Whole).ToString('0.0', $invariant)
}

# Runs xperf; with -tle again if the trace lost events, and says so.
function Invoke-Xperf([string]$Trace, [string]$Out, [string[]]$Action) {
    $output = & $xperf -i $Trace -symbols -o $Out @Action 2>&1 | Out-String
    if ($LASTEXITCODE -eq 0) { return $false }
    if ($output -notmatch '(?i)lost') {
        throw "xperf ended with exit code ${LASTEXITCODE}: $($output.Trim())"
    }
    $output = & $xperf -i $Trace -tle -tti -symbols -o $Out @Action 2>&1 | Out-String
    if ($LASTEXITCODE -ne 0) {
        throw "xperf ended with exit code ${LASTEXITCODE}: $($output.Trim())"
    }
    $true
}

foreach ($trace in $traces) {
    $label = [IO.Path]::GetFileNameWithoutExtension($trace.Name)
    $folder = $trace.DirectoryName
    $jsonPath = Join-Path $folder "$label.json"
    $info = if (Test-Path -LiteralPath $jsonPath) { Get-Content -LiteralPath $jsonPath -Raw | ConvertFrom-Json } else { $null }
    $pdbFolder = if ($Pdb) { $Pdb } elseif ($info) { Split-Path -Parent $info.meiga } else { Join-Path $root 'target\profiling' }
    $env:_NT_SYMBOL_PATH = "$pdbFolder;srv*$Symbols*https://msdl.microsoft.com/download/symbols"
    Write-Host "Reading $($trace.Name)..."

    # The samples of each process and function, exclusive: the function that
    # ran. Weight is in microseconds.
    $detail = Join-Path ([IO.Path]::GetTempPath()) "meiga-profile-$PID-detail.txt"
    $lost = Invoke-Xperf $trace.FullName $detail @('-target', 'machine', '-a', 'profile', '-detail')
    $rows = foreach ($text in [IO.File]::ReadLines($detail)) {
        if ($text -match '^\s*(.+?) \(\s*(\d+)\),\s*(\d+),\s*[\d.]+,\s*(.+?)\s*$') {
            $function = $Matches[4].Trim('"').Replace('"!"', '!')
            [pscustomobject]@{
                Process = $Matches[1].Trim()
                Pid = [int]$Matches[2]
                Weight = [long]$Matches[3]
                Function = $function
                Module = ($function -split '!', 2)[0]
            }
        }
    }
    Remove-Item -LiteralPath $detail -ErrorAction SilentlyContinue
    $busy = @($rows | Where-Object Process -ne 'Idle')
    $all = Get-Weight $busy
    $seconds = if ($info) { [double]$info.seconds } else { 0 }

    # The processes of the trace, each one with its parent, and when it
    # started and ended, in µs from the start of the trace: MIN and MAX if it
    # ran before and after the recording. The trace has the whole machine,
    # also other meiga.exe, consoles and PowerShells, as the one that runs
    # profile.ps1; and Windows reuses the PIDs.
    $tree = Join-Path ([IO.Path]::GetTempPath()) "meiga-profile-$PID-processes.txt"
    $null = Invoke-Xperf $trace.FullName $tree @('-a', 'process')
    $processes = @(foreach ($text in [IO.File]::ReadLines($tree)) {
            if ($text -match '^\s*(\d+|MIN),\s*(\d+|MAX),\s*Process,\s*\S+,\s*(.+?) \(\s*(\d+)\),\s*(\d+),') {
                [pscustomobject]@{
                    Start = if ($Matches[1] -eq 'MIN') { [long]::MinValue } else { [long]$Matches[1] }
                    End = if ($Matches[2] -eq 'MAX') { [long]::MaxValue } else { [long]$Matches[2] }
                    Name = $Matches[3].Trim()
                    Pid = [int]$Matches[4]
                    Parent = [int]$Matches[5]
                }
            }
        })
    Remove-Item -LiteralPath $tree -ErrorAction SilentlyContinue
    # The meiga of the profile: the one of the .json, by its PIDs.
    $pids = @(if ($info -and $info.pids) { $info.pids | ForEach-Object { [int]$_ } } else {
            $busy | Where-Object Process -eq 'meiga.exe' | ForEach-Object Pid | Sort-Object -Unique
        })
    # The processes below it, by name and PID: the ones that profile.ps1
    # listed while meiga ran; or, without that list, as in startup, the ones
    # of the trace whose parent was meiga, or a process below it, when they
    # started. A process keeps the PID of its parent after the parent ends,
    # and another one can take it: the ones that started before the
    # recording do not count then, because the trace does not say when.
    $below = [Collections.Generic.HashSet[string]]::new()
    $listed = $info -and $info.PSObject.Properties.Name -contains 'below' -and $info.below -is [array]
    if ($listed) {
        foreach ($entry in $info.below) {
            $null = $below.Add("$($entry.name)|$($entry.pid)")
        }
    }
    else {
        $queue = [Collections.Generic.Queue[object]]::new()
        foreach ($process in $processes) {
            if ($process.Name -eq 'meiga.exe' -and $process.Pid -in $pids) { $queue.Enqueue($process) }
        }
        while ($queue.Count -gt 0) {
            $parent = $queue.Dequeue()
            foreach ($process in $processes) {
                if ($process.Parent -eq $parent.Pid -and $process.Start -ne [long]::MinValue -and
                    $process.Start -ge $parent.Start -and $process.Start -le $parent.End -and
                    $below.Add("$($process.Name)|$($process.Pid)")) {
                    $queue.Enqueue($process)
                }
            }
        }
    }
    $partial = -not $listed -and @($processes | Where-Object { $_.Name -eq 'meiga.exe' -and $_.Pid -in $pids -and $_.Start -eq [long]::MinValue }).Count -gt 0
    # The PIDs of meiga that were also another process in the trace: the
    # stacks go by PID alone, so those stay out of the inclusive tables.
    $shared = @($pids | Where-Object { $id = $_; @($processes | Where-Object { $_.Pid -eq $id -and $_.Name -ne 'meiga.exe' }).Count -gt 0 })
    $stackPids = @($pids | Where-Object { $_ -notin $shared })
    $meigaRows = @($busy | Where-Object { $_.Process -eq 'meiga.exe' -and $_.Pid -in $pids })
    $meiga = Get-Weight $meigaRows
    $kernelPart = Get-Weight ($meigaRows | Where-Object { $_.Module -match $kernel })
    $etwPart = Get-Weight ($meigaRows | Where-Object { $_.Function -match $etw })

    # The samples of meiga with their stacks: the functions on the stack,
    # inclusive. Each hit is a sample.
    $inclusive = @{}
    if ($stackPids.Count -gt 0) {
        $html = Join-Path ([IO.Path]::GetTempPath()) "meiga-profile-$PID-butterfly.html"
        $arguments = @('-a', 'stack', '-butterfly', '1', '-event', 'Sample', '-pid') + @($stackPids | ForEach-Object { "$_" })
        $null = Invoke-Xperf $trace.FullName $html $arguments
        $text = [IO.File]::ReadAllText($html)
        Remove-Item -LiteralPath $html -ErrorAction SilentlyContinue
        $start = $text.IndexOf("id='TblSI'")
        $end = $text.IndexOf("id='TblSN'")
        if ($start -ge 0 -and $end -gt $start) {
            foreach ($row in [regex]::Matches($text.Substring($start, $end - $start), '<tr[^>]*>(.*?)</tr>', 'Singleline')) {
                # Only the links: the names keep their generic arguments,
                # which xperf writes with < and > as they are.
                $cells = @([regex]::Matches($row.Groups[1].Value, '<td[^>]*>(.*?)</td>', 'Singleline') | ForEach-Object {
                        [Net.WebUtility]::HtmlDecode([regex]::Replace($_.Groups[1].Value, '</?a(\s[^>]*)?>', '')).Trim()
                    })
                if ($cells.Count -ge 4) {
                    $name = $cells[0] -replace '\s*!\s*', '!' -replace '^ntkrnlmp\.exe!', 'ntoskrnl.exe!'
                    $inclusive[$name] = [long]$inclusive[$name] + [long]$cells[1]
                }
            }
        }
    }

    # The CSV: each function of meiga.exe, with its exclusive and inclusive
    # samples.
    $exclusive = @{}
    foreach ($row in $meigaRows) {
        $exclusive[$row.Function] = [long]$exclusive[$row.Function] + $row.Weight
    }
    $names = @($exclusive.Keys) + @($inclusive.Keys) | Sort-Object -Unique
    $csv = foreach ($name in $names) {
        [pscustomobject]@{
            module = ($name -split '!', 2)[0]
            function = $name
            exclusive_ms = Format-Ms $exclusive[$name]
            inclusive_samples = [long]$inclusive[$name]
        }
    }
    $csv | Sort-Object { [double]$_.exclusive_ms } -Descending | Export-Csv -LiteralPath (Join-Path $folder "$label-functions.csv") -NoTypeInformation -Encoding utf8NoBOM

    # The report.
    $lines = [Collections.Generic.List[string]]::new()
    $lines.Add("# Profile: $label")
    $lines.Add('')
    if ($info) {
        $what = "Scenario ``$($info.scenario)``, $($info.tabs) tab(s), $($seconds.ToString('0.0', $invariant)) s recorded after $($info.warmup_s) s of warm-up"
        if ($info.note) { $what += ", $($info.note)" }
        $lines.Add("$what; $($info.processors) logical processors, Windows $($info.windows).")
    }
    $lines.Add("Trace: $($trace.Name), $($trace.Length.ToString('N0', $invariant)) bytes.$(if ($lost) { ' It lost events: the numbers fall short.' } else { '' })")
    if ($partial) {
        $lines.Add('The .json does not list the processes below meiga: they come from the trace, without the ones that ran before the recording.')
    }
    if ($shared.Count -gt 0) {
        $lines.Add("Some PIDs of meiga were also another process in the trace ($($shared -join ', ')): their stacks are out of the inclusive tables.")
    }
    $lines.Add('')
    $lines.Add('## The CPU of the processes')
    $lines.Add('')
    $lines.Add('| Process | ms | % of one core |')
    $lines.Add('|---|---:|---:|')
    $lines.Add("| meiga.exe | $(Format-Ms $meiga) | $(Format-Pct ($meiga / 1000) ($seconds * 1000)) |")
    # Below meiga: its consoles and the programs of its tabs, by name.
    $busy | Where-Object { $below.Contains("$($_.Process)|$($_.Pid)") } | Group-Object Process | ForEach-Object { [pscustomobject]@{ Name = $_.Name; Weight = Get-Weight $_.Group } } |
        Sort-Object Weight -Descending | ForEach-Object {
            $lines.Add("| $($_.Name), below meiga | $(Format-Ms $_.Weight) | $(Format-Pct ($_.Weight / 1000) ($seconds * 1000)) |")
        }
    $dwm = Get-Weight ($busy | Where-Object Process -eq 'dwm.exe')
    $lines.Add("| dwm.exe | $(Format-Ms $dwm) | $(Format-Pct ($dwm / 1000) ($seconds * 1000)) |")
    $lines.Add("| The whole machine | $(Format-Ms $all) | $(Format-Pct ($all / 1000) ($seconds * 1000)) |")
    $lines.Add('')
    $lines.Add('## meiga: user mode and kernel mode')
    $lines.Add('')
    $lines.Add("meiga.exe: $(Format-Ms $meiga) ms, $(Format-Ms ($meiga - $kernelPart)) in user mode and $(Format-Ms $kernelPart) in kernel mode ($(Format-Pct $kernelPart $meiga) %), of which $(Format-Ms $etwPart) ms are the stack walks and the rest of ETW, which only the recording costs.")
    $lines.Add('')
    $lines.Add('| Module | ms | % |')
    $lines.Add('|---|---:|---:|')
    $meigaRows | Group-Object Module | ForEach-Object { [pscustomobject]@{ Name = $_.Name; Weight = Get-Weight $_.Group } } |
        Sort-Object Weight -Descending | Select-Object -First $Top | ForEach-Object {
            $lines.Add("| $($_.Name) | $(Format-Ms $_.Weight) | $(Format-Pct $_.Weight $meiga) |")
        }
    $lines.Add('')
    $lines.Add('## The functions that ran (exclusive)')
    $lines.Add('')
    $lines.Add('| Function | ms | % |')
    $lines.Add('|---|---:|---:|')
    $exclusive.GetEnumerator() | Sort-Object Value -Descending | Select-Object -First $Top | ForEach-Object {
        $lines.Add("| ``$($_.Key)`` | $(Format-Ms $_.Value) | $(Format-Pct $_.Value $meiga) |")
    }
    # Each sample is a millisecond of CPU: the samples of meiga are its
    # milliseconds.
    $samples = [Math]::Max(1, $meiga / 1000)
    foreach ($table in @(
            @{ Title = 'The functions of meiga on the stack (inclusive)'; Filter = '^meiga\.exe!' },
            @{ Title = 'The system calls that cost CPU (inclusive)'; Filter = $syscall })) {
        $lines.Add('')
        $lines.Add("## $($table.Title)")
        $lines.Add('')
        $lines.Add('| Function | samples | % |')
        $lines.Add('|---|---:|---:|')
        $inclusive.GetEnumerator() | Where-Object Key -Match $table.Filter | Sort-Object Value -Descending | Select-Object -First $Top | ForEach-Object {
            $lines.Add("| ``$($_.Key)`` | $($_.Value) | $(Format-Pct $_.Value $samples) |")
        }
    }
    $lines.Add('')
    $report = Join-Path $folder "$label-report.md"
    [IO.File]::WriteAllText($report, ($lines -join "`n"), $utf8)
    Write-Host ("{0,-20} meiga {1,8} ms, {2,5} % in kernel mode; {3}" -f $label, (Format-Ms $meiga), (Format-Pct $kernelPart $meiga), $report)
}
