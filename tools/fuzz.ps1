<#
.SYNOPSIS
Runs the fuzz targets of meiga with cargo-fuzz and libFuzzer.

.DESCRIPTION
Builds the fuzz targets of fuzz\ (subphase 8.7, ADR 0058) with the nightly
toolchain, the AddressSanitizer of MSVC and the debug assertions, and runs
them for -Seconds each, all at the same time, with the dictionary
fuzz\vt.dict and each one with its corpus in fuzz\corpus\<target>, which
grows from run to run. The output of each one goes to fuzz\logs\<target>.log.
An input that breaks a target goes to fuzz\artifacts\<target>\; to run it
again:
    cargo +nightly fuzz run -a <target> fuzz\artifacts\<target>\<file>
It ends with exit code 1 if a target failed or left an input there. The
inputs that only took more than 10 s, slow-unit-*, which libFuzzer keeps
there too, are told, but they are not failures: a busy machine gives them.

Requires the nightly toolchain, cargo-fuzz, and the AddressSanitizer of the
MSVC build tools (the component "C++ AddressSanitizer"):
    rustup toolchain install nightly --profile minimal
    cargo install cargo-fuzz --locked

.PARAMETER Target
The targets to run, also separated by commas, as pwsh -File passes them.
Defaults to all of them: scanner, limit, terminal, paste and link.

.PARAMETER Seconds
How long each target runs. Defaults to 60.

.PARAMETER Workers
How many processes each target runs in, with -fork of libFuzzer. Defaults
to 1, a single process.
#>
[CmdletBinding()]
param(
    [string[]]$Target = @('scanner', 'limit', 'terminal', 'paste', 'link'),
    [ValidateRange(1, [int]::MaxValue)]
    [int]$Seconds = 60,
    [ValidateRange(1, 64)]
    [int]$Workers = 1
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

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$fuzz = Join-Path $root 'fuzz'

$Target = @($Target | ForEach-Object { $_ -split ',' } | ForEach-Object Trim | Where-Object { $_ })
$unknown = @($Target | Where-Object { $_ -notin 'scanner', 'limit', 'terminal', 'paste', 'link' })
if ($unknown.Count -gt 0 -or $Target.Count -eq 0) {
    throw "Unknown targets: $($unknown -join ', '). The targets are scanner, limit, terminal, paste and link."
}

cargo +nightly fuzz --version *> $null
if ($LASTEXITCODE -ne 0) {
    throw 'cargo-fuzz or the nightly toolchain is missing. Install them with: rustup toolchain install nightly --profile minimal; cargo install cargo-fuzz --locked'
}

# The targets link the AddressSanitizer of the MSVC build tools that link
# them, and need its DLL to run.
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (-not (Test-Path -LiteralPath $vswhere -PathType Leaf)) {
    throw 'vswhere.exe was not found. Install Visual Studio or the Build Tools.'
}
$vs = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if ($LASTEXITCODE -ne 0 -or -not $vs) {
    throw 'No Visual Studio installation with the MSVC build tools was found.'
}
$toolsVersion = (Get-Content -LiteralPath (Join-Path $vs 'VC\Auxiliary\Build\Microsoft.VCToolsVersion.default.txt') -Raw).Trim()
$asan = Join-Path $vs "VC\Tools\MSVC\$toolsVersion\bin\Hostx64\x64"
if (-not (Test-Path -LiteralPath (Join-Path $asan 'clang_rt.asan_dynamic-x86_64.dll') -PathType Leaf)) {
    throw "The AddressSanitizer is not in $asan. Install the component ""C++ AddressSanitizer"" of the MSVC build tools."
}
$env:PATH = "$asan;$env:PATH"

cargo +nightly fuzz build --fuzz-dir $fuzz -a
if ($LASTEXITCODE -ne 0) {
    throw "cargo fuzz build failed with exit code $LASTEXITCODE"
}

$logs = Join-Path $fuzz 'logs'
New-Item -ItemType Directory -Force -Path $logs | Out-Null
$start = Get-Date
# In a variable: PowerShell splits a bare argument that starts with - at its
# dot.
$arguments = @(
    "-max_total_time=$Seconds",
    "-dict=$(Join-Path $fuzz 'vt.dict')",
    # An input that takes longer is a hang.
    '-timeout=30',
    '-print_final_stats=1'
)
if ($Workers -gt 1) {
    $arguments += "-fork=$Workers"
}

Write-Host "Fuzzing $($Target -join ', ') for $Seconds s each, with $Workers process(es) each."
$results = $Target | ForEach-Object -ThrottleLimit $Target.Count -Parallel {
    $log = Join-Path $using:logs "$_.log"
    cargo +nightly fuzz run --fuzz-dir $using:fuzz -a $_ -- $using:arguments *> $log
    [pscustomobject]@{ Target = $_; ExitCode = $LASTEXITCODE; Log = $log }
}

$failed = $false
foreach ($result in $results | Sort-Object { $Target.IndexOf($_.Target) }) {
    $lines = Get-Content -LiteralPath $result.Log
    # The last progress line of libFuzzer: the inputs run, and the coverage.
    $progress = $lines | Where-Object { $_ -match '^#(\d+).*\bcov: (\d+) ft: (\d+)' } | Select-Object -Last 1
    $runs, $coverage = if ($progress -and $progress -match '^#(\d+).*\bcov: (\d+) ft: (\d+)') {
        [long]$Matches[1], "$($Matches[2]) edges, $($Matches[3]) features"
    } else {
        0, 'unknown'
    }
    $artifacts = Join-Path $fuzz "artifacts\$($result.Target)"
    $new = @(if (Test-Path -LiteralPath $artifacts) {
            Get-ChildItem -LiteralPath $artifacts -File | Where-Object LastWriteTime -GE $start
        })
    # libFuzzer also keeps the inputs that took more than 10 s, slow-unit-*:
    # a warning, which a busy machine gives too, and not a failure.
    $slow = @($new | Where-Object Name -Like 'slow-unit-*')
    $found = @($new | Where-Object Name -NotLike 'slow-unit-*')
    $state = if ($result.ExitCode -eq 0 -and $found.Count -eq 0) { 'OK' } else { 'FAILED' }
    Write-Host ("{0,-8} {1,-6} {2,12:N0} inputs, {3}" -f $result.Target, $state, $runs, $coverage)
    if ($slow.Count -gt 0) {
        Write-Host "  $($slow.Count) input(s) took more than 10 s, as $($slow[0].FullName)" -ForegroundColor Yellow
    }
    if ($state -ne 'OK') {
        $failed = $true
        Write-Host "  exit code $($result.ExitCode); log: $($result.Log)" -ForegroundColor Red
        foreach ($file in $found) {
            Write-Host "  cargo +nightly fuzz run -a $($result.Target) $($file.FullName)" -ForegroundColor Red
        }
    }
}
if ($failed) {
    exit 1
}
