<#
.SYNOPSIS
Downloads the ConPTY that meiga ships, checks it and extracts it.

.DESCRIPTION
Downloads the NuGet package Microsoft.Windows.Console.ConPTY at the version
pinned below, from the release of the Windows Terminal that brings it, and
checks its SHA-256. Then it extracts conpty.dll and OpenConsole.exe for x64 to
<target>\conpty\, where the tests of meiga-win and tools\package.ps1 look for
them, and checks that both are signed by Microsoft. The package stays in
<target>\conpty\, so it is downloaded only once.

To update the ConPTY, change $Version, $Release and $Sha256 below.
-CheckLatest tells when there is a newer version.

.PARAMETER Destination
Also copy conpty.dll and OpenConsole.exe to these folders.

.PARAMETER CheckLatest
Download nothing: only check that the releases of the Windows Terminal on
GitHub have no stable version newer than the pinned one, and fail if they
do. GitHub answers a few questions per hour to who does not say who it is:
if $env:GITHUB_TOKEN has a token, the check uses it.
#>
[CmdletBinding()]
param(
    [string[]]$Destination,
    [switch]$CheckLatest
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
$ProgressPreference = 'SilentlyContinue'

$Package = 'Microsoft.Windows.Console.ConPTY'
$Version = '1.25.261221001'
$Sha256 = '96FED34FB8BC8B48ECA8B092CA5A11EA39235938AD92827490A108877DCFF237'
# Each release of the Windows Terminal brings the package of its ConPTY, which
# gets to nuget.org later, or never.
$Repository = 'microsoft/terminal'
$Release = 'v1.25.3551.0'
# The files for x64, as they are in the package.
$Files = [ordered]@{
    'conpty.dll'      = 'runtimes/win-x64/native/conpty.dll'
    'OpenConsole.exe' = 'build/native/runtimes/x64/OpenConsole.exe'
}

if ($CheckLatest) {
    $headers = @{ Accept = 'application/vnd.github+json' }
    if ($env:GITHUB_TOKEN) { $headers.Authorization = "Bearer $env:GITHUB_TOKEN" }
    $releases = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repository/releases?per_page=50" -Headers $headers -TimeoutSec 60 -MaximumRetryCount 3 -RetryIntervalSec 5
    # Previews have a suffix, such as 1.26.261221002-preview.
    $name = "^$([regex]::Escape($Package))\.(\d+(?:\.\d+)+)\.nupkg$"
    $stable = @(foreach ($one in $releases | Where-Object { -not $_.prerelease }) {
            foreach ($asset in $one.assets | Where-Object name -Match $name) {
                [pscustomobject]@{ Version = [version]($asset.name -replace $name, '$1'); Release = $one.tag_name }
            }
        }) | Sort-Object Version
    if (-not $stable) {
        throw "The releases of $Repository bring no stable version of $Package."
    }
    $latest = @($stable)[-1]
    if ($latest.Version -gt [version]$Version) {
        throw "$Package $($latest.Version), of $($latest.Release), is newer than the pinned $Version. Update `$Version, `$Release and `$Sha256 in $(Split-Path $PSCommandPath -Leaf)."
    }
    Write-Host "OK: $Version is the latest stable version of $Package in the releases of $Repository."
    exit 0
}

$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
Push-Location $root
try {
    $metadata = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) {
        throw "cargo metadata failed with exit code $LASTEXITCODE"
    }
}
finally {
    Pop-Location
}
$folder = Join-Path $metadata.target_directory 'conpty'
New-Item -ItemType Directory -Force -Path $folder | Out-Null

$nupkg = Join-Path $folder "$Package.$Version.nupkg"
if ((Test-Path -LiteralPath $nupkg) -and (Get-FileHash -LiteralPath $nupkg -Algorithm SHA256).Hash -eq $Sha256) {
    Write-Host "$Package ${Version}: the package is already in $folder."
}
else {
    $partial = "$nupkg.partial"
    Invoke-WebRequest -Uri "https://github.com/$Repository/releases/download/$Release/$Package.$Version.nupkg" -OutFile $partial -TimeoutSec 120 -MaximumRetryCount 3 -RetryIntervalSec 5
    $hash = (Get-FileHash -LiteralPath $partial -Algorithm SHA256).Hash
    if ($hash -ne $Sha256) {
        Remove-Item -LiteralPath $partial
        throw "The SHA-256 of the downloaded package is $hash, and it should be $Sha256."
    }
    Move-Item -LiteralPath $partial -Destination $nupkg -Force
    Write-Host "$Package ${Version}: downloaded from $Repository $Release, $((Get-Item -LiteralPath $nupkg).Length) bytes, with the expected SHA-256."
}

Add-Type -AssemblyName System.IO.Compression.FileSystem
$zip = [System.IO.Compression.ZipFile]::OpenRead($nupkg)
try {
    foreach ($name in $Files.Keys) {
        $entry = $zip.GetEntry($Files[$name])
        if (-not $entry) {
            throw "The package has no $($Files[$name])."
        }
        $path = Join-Path $folder $name
        # Extract only what changed: a running session keeps its
        # OpenConsole.exe in use, and Windows does not let it be replaced.
        $stream = $entry.Open()
        try {
            $hash = [System.Convert]::ToHexString([System.Security.Cryptography.SHA256]::HashData($stream))
        }
        finally {
            $stream.Dispose()
        }
        if (-not (Test-Path -LiteralPath $path) -or (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $hash) {
            [System.IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $path, $true)
        }
    }
}
finally {
    $zip.Dispose()
}

foreach ($name in $Files.Keys) {
    $path = Join-Path $folder $name
    $signature = Get-AuthenticodeSignature -LiteralPath $path
    if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Subject -notmatch '(^|, )O=Microsoft Corporation(,|$)') {
        throw "$name is not signed by Microsoft: $($signature.Status), $($signature.StatusMessage)"
    }
    $file = Get-Item -LiteralPath $path
    Write-Host ("{0}: version {1}, {2} bytes, signed by Microsoft Corporation." -f $name, $file.VersionInfo.FileVersion, $file.Length)
}
Write-Host "conpty.dll and OpenConsole.exe are in $folder"

foreach ($target in $Destination) {
    # Resolve a relative path against the current PowerShell location, not
    # the working directory of the process.
    $target = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($target)
    New-Item -ItemType Directory -Force -Path $target | Out-Null
    foreach ($name in $Files.Keys) {
        $source = Join-Path $folder $name
        $copy = Join-Path $target $name
        # Copy only what changed, for the same reason: meiga may be running
        # from that folder.
        if (-not (Test-Path -LiteralPath $copy) -or
            (Get-FileHash -LiteralPath $copy -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash) {
            Copy-Item -LiteralPath $source -Destination $copy
        }
    }
    Write-Host "Copied to $target"
}
