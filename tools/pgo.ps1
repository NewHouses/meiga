<#
.SYNOPSIS
Builds meiga.exe with a profile of its own work (PGO).

.DESCRIPTION
Builds target\release\meiga.exe with profile-guided optimization (subphase
9.3, ADR 0061), in three steps:

1. builds meiga with the counters of -Cprofile-generate, in target\pgo\counting\;
2. trains that build: runs it with the load scenarios of the baseline that
   change the screen, the big output, the answers of an AI tool and the
   spinner (tools\perf\run-scenario.ps1), with --draw-unseen, so that it
   draws also while the session is locked or disconnected. It writes its
   counts to target\pgo\counts\ when it ends, and llvm-profdata merges them
   in target\pgo\meiga.profdata. The script fails if meiga read or drew too
   little: that profile would say that drawing matters little;
3. builds meiga again, with that profile (-Cprofile-use), in
   target\pgo\optimized\, moves meiga.exe and its symbols to target\release\,
   and removes the rest. The compiler knows now which functions and branches
   run most, and which never do.

It makes the profile anew each time, and keeps none in the repository: the
names of the functions in a profile change with the version of Rust and of
the dependencies, and the compiler says nothing when it does not find them.

cargo build --release makes a meiga.exe without a profile, and puts it back in
target\release\. tools\package.ps1 runs this script for the one that it
packages.

The training opens a maximized window of meiga three times, for less than a
minute in all: do not touch the mouse nor the keyboard meanwhile. And close
first any meiga that runs from target\release\, which the script replaces.

Requires PowerShell 7.4, as run-scenario.ps1 -Maximized, and llvm-profdata,
from the component llvm-tools of the toolchain:
    rustup component add llvm-tools
#>
[CmdletBinding()]
param()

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

if ([Environment]::Version.Major -lt 8) {
    throw 'The training needs PowerShell 7.4 or later, which runs on .NET 8.'
}

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path

# Builds meiga in release mode with one more flag for the compiler. As a
# setting of the target, cargo adds it to the ones of .cargo\config.toml,
# which RUSTFLAGS would replace; and with --target, the build scripts do not
# get it. Both builds are the same but for the flag: the packages, their
# features and whether there is a --target are part of the names of the
# functions, by which the compiler finds them in the profile.
function Invoke-Build([string]$Flag, [string]$Folder) {
    cargo build --release --locked --target $triple --target-dir $Folder --config "target.$triple.rustflags=[$(ConvertTo-Json $Flag)]"
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build failed with exit code $LASTEXITCODE"
    }
}

# How many times the block of a function that ran most did, in the profile.
function Get-BlockCount([string]$Function) {
    $most = [long]0
    & $profdata show --counts "--function=$Function" $merged |
        Select-String 'Block counts: \[(.+)\]' |
        ForEach-Object { $_.Matches[0].Groups[1].Value -split ', ' } |
        ForEach-Object { $most = [math]::Max($most, [long]$_) }
    $most
}

# Fails, after showing what the scenarios said: on CI nobody can open their
# logs.
function Stop-Training([string]$Message, [string]$Logs = '*.txt') {
    Get-ChildItem -LiteralPath $training -Filter $Logs | Get-Content | Out-Host
    throw $Message
}

Push-Location $root
try {
    $triple = "$(rustc -vV | Select-String '^host: ')" -replace '^host: ', ''
    $profdata = Join-Path (rustc --print sysroot) "lib\rustlib\$triple\bin\llvm-profdata.exe"
    if (-not (Test-Path -LiteralPath $profdata -PathType Leaf)) {
        throw 'The toolchain does not have llvm-profdata. Install it with: rustup component add llvm-tools'
    }
    $metadata = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) {
        throw "cargo metadata failed with exit code $LASTEXITCODE"
    }
    $folder = Join-Path $metadata.target_directory 'pgo'
    $counting = Join-Path $folder 'counting'
    $instrumented = Join-Path $counting "$triple\release"
    $counts = Join-Path $folder 'counts'
    $training = Join-Path $folder 'training'
    $merged = Join-Path $folder 'meiga.profdata'
    $optimized = Join-Path $folder 'optimized'
    $release = Join-Path $metadata.target_directory 'release'
    $exe = Join-Path $release 'meiga.exe'
    if (Get-Process -Name meiga -ErrorAction Ignore | Where-Object Path -EQ $exe) {
        throw "Close the meiga that runs from $exe first: Windows does not let the script replace it."
    }

    Write-Host 'Building meiga with counters...'
    Invoke-Build "-Cprofile-generate=$counts" $counting
    & (Join-Path $PSScriptRoot 'fetch-conpty.ps1') -Destination $instrumented

    # The counts of the last time would add to the new ones.
    foreach ($old in $counts, $training) {
        if (Test-Path -LiteralPath $old) {
            Remove-Item -LiteralPath $old -Recurse -Force
        }
    }
    New-Item -ItemType Directory -Force -Path $training | Out-Null
    $loads = @(
        @{ Name = 'bigfile'; Arguments = @() }
        @{ Name = 'ai-stream'; Arguments = '-Duration', '20' }
        @{ Name = 'spinner'; Arguments = '-Duration', '10' }
    )
    foreach ($load in $loads) {
        Write-Host "Training it with $($load.Name)..."
        $start = Get-Date
        $log = Join-Path $training "$($load.Name).txt"
        pwsh -NoProfile -File (Join-Path $PSScriptRoot 'perf\run-scenario.ps1') $load.Name @($load.Arguments) `
            -Start (Join-Path $instrumented 'meiga.exe') -Maximized -DrawUnseen `
            -Runs 1 -Warmup 1 -OutDir $training *> $log
        if ($LASTEXITCODE -ne 0) {
            Stop-Training "The scenario $($load.Name) failed: its log, above, is $log" "$($load.Name).txt"
        }
        # Each run adds its counts to the same file, when it ends by itself.
        $files = @(Get-ChildItem -LiteralPath $counts -Filter '*.profraw' -ErrorAction Ignore)
        if (-not ($files | Where-Object LastWriteTime -GE $start)) {
            Stop-Training "meiga did not write what it counted with $($load.Name): the log, above, is $log" "$($load.Name).txt"
        }
    }

    & $profdata merge -sparse -o $merged @($files.FullName)
    if ($LASTEXITCODE -ne 0) {
        throw "llvm-profdata failed with exit code $LASTEXITCODE"
    }
    # The reads of the output, at least 800 of them of the big one, which has
    # 50 MB and is read at most 64 KiB at a time: the other two add some
    # hundreds. And the frames that meiga presents, about 400.
    foreach ($check in @{ Function = 'Terminal4feed'; Least = 1000 }, @{ Function = 'Surface7present'; Least = 200 }) {
        $count = Get-BlockCount $check.Function
        if ($count -lt $check.Least) {
            Stop-Training "In the training, $($check.Function) ran $count times, and not $($check.Least) or more: the logs, above, are in $training."
        }
    }

    Write-Host 'Building meiga with its profile...'
    Invoke-Build "-Cprofile-use=$merged" $optimized
    New-Item -ItemType Directory -Force -Path $release | Out-Null
    foreach ($name in 'meiga.exe', 'meiga.pdb') {
        # The one there is a hard link to the one that cargo keeps: writing
        # over it would change both, and cargo build --release would take the
        # new one as its own, and not put back the one without a profile.
        $there = Join-Path $release $name
        if (Test-Path -LiteralPath $there) {
            Remove-Item -LiteralPath $there -Force
        }
        Move-Item -LiteralPath (Join-Path $optimized "$triple\release\$name") -Destination $there
    }
    Remove-Item -LiteralPath $optimized -Recurse -Force
}
finally {
    Pop-Location
}

Write-Host "Wrote $exe, of $((Get-Item -LiteralPath $exe).Length) bytes, with a profile of $((Get-Item -LiteralPath $merged).Length) bytes."
