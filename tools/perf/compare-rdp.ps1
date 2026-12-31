<#
.SYNOPSIS
Runs compare.ps1 in a session of the Remote Desktop, on a runner of GitHub
Actions (subphase 9.5).

.DESCRIPTION
The runner opens a session of the Remote Desktop to itself, 1920 x 1080, with
a user that only exists there, and compare.ps1 runs in it. For that it
changes the settings of the machine, which is thrown away afterwards: it
refuses to run anywhere else.

.PARAMETER WindowsTerminal
As in compare.ps1.

.PARAMETER Meiga
As in compare.ps1.

.PARAMETER Label
As in compare.ps1.

.PARAMETER OutDir
As in compare.ps1.

.PARAMETER TimeoutMinutes
How long to wait for compare.ps1. Defaults to 75.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory, Position = 0)]
    [string]$WindowsTerminal,

    [Parameter(Mandatory)]
    [string]$Meiga,

    [ValidatePattern('^[\w.-]+$')]
    [string]$Label = 'compare-rdp',

    [string]$OutDir,

    [ValidateRange(1, 300)]
    [int]$TimeoutMinutes = 75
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
if ($env:RUNNER_ENVIRONMENT -ne 'github-hosted') { throw 'It only runs on a runner of GitHub, which is thrown away afterwards: it changes the settings of the machine.' }

$root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
if (-not $OutDir) { $OutDir = Join-Path $root '.perf\compare' }
$null = New-Item -ItemType Directory -Force -Path $OutDir
$OutDir = (Resolve-Path -LiteralPath $OutDir).Path
$Meiga = (Resolve-Path -LiteralPath $Meiga).Path
$WindowsTerminal = (Resolve-Path -LiteralPath $WindowsTerminal).Path

function Set-RegistryValue([string]$Key, [string]$Name, $Value, [string]$Type = 'DWord') {
    if (-not (Test-Path -LiteralPath $Key)) { $null = New-Item -Path $Key -Force }
    Set-ItemProperty -LiteralPath $Key -Name $Name -Value $Value -Type $Type
}

# An administrator, so that measure.ps1 sees the processes of Windows.
$user = 'meigardp'
$password = -join (1..32 | ForEach-Object { [char](Get-Random -InputObject ((48..57) + (65..90) + (97..122))) }) + '!aA1'
Write-Host "::add-mask::$password"
$null = New-LocalUser $user -Password (ConvertTo-SecureString $password -AsPlainText -Force) -PasswordNeverExpires
Add-LocalGroupMember Administrators $user
Add-LocalGroupMember 'Remote Desktop Users' $user

# Nothing of the first logon over the terminals.
Get-ScheduledTask ServerManager -ErrorAction Ignore | Disable-ScheduledTask | Out-Null
Set-RegistryValue 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\OOBE' DisablePrivacyExperience 1
Set-RegistryValue 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System' EnableFirstLogonAnimation 0

# The server, and a client that trusts it and gives it the password.
$address = '127.0.0.2'
Set-RegistryValue 'HKLM:\SYSTEM\CurrentControlSet\Control\Terminal Server' fDenyTSConnections 0
$delegation = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\CredentialsDelegation'
foreach ($name in 'AllowSavedCredentials', 'AllowSavedCredentialsWhenNTLMOnly') {
    Set-RegistryValue $delegation $name 1
    Set-RegistryValue "$delegation\$name" '1' "TERMSRV/$address" String
}
Set-RegistryValue 'HKCU:\Software\Microsoft\Terminal Server Client' AuthenticationLevelOverride 0
Restart-Service TermService -Force
cmdkey "/generic:TERMSRV/$address" "/user:$env:COMPUTERNAME\$user" "/pass:$password" | Out-Null
$client = Start-Process mstsc "/v:$address", '/w:1920', '/h:1080' -PassThru
$clock = [Diagnostics.Stopwatch]::StartNew()
while (-not (query session 2>$null | Where-Object { $_ -match "$user .*Active" })) {
    if ($clock.Elapsed.TotalMinutes -gt 3) { throw "No session of $user after 3 minutes." }
    Start-Sleep -Seconds 2
}
# Its desktop is still starting.
Start-Sleep -Seconds 25

# compare.ps1 in that session, with a scheduled task; its output comes back
# in a file.
$log = Join-Path $OutDir "$Label.log"
$done = Join-Path $OutDir "$Label.done"
Remove-Item -LiteralPath $log, $done -ErrorAction Ignore
$quoted = $Meiga, $WindowsTerminal, $OutDir, $log, $done, (Join-Path $PSScriptRoot 'compare.ps1') | ForEach-Object { "'$($_.Replace("'", "''"))'" }
$code = "try { & $($quoted[5]) $($quoted[1]) -Meiga $($quoted[0]) -Label '$Label' -OutDir $($quoted[2]) *>&1 | Out-File -LiteralPath $($quoted[3]) -Width 250; `$result = 'ok' } catch { `$result = `"`$_`" }; Set-Content -LiteralPath $($quoted[4]) `$result"
$action = New-ScheduledTaskAction -Execute (Get-Process -Id $PID).Path -WorkingDirectory $root -Argument "-NoProfile -WindowStyle Minimized -EncodedCommand $([Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($code)))"
$principal = New-ScheduledTaskPrincipal -UserId "$env:COMPUTERNAME\$user" -LogonType Interactive -RunLevel Highest
$null = Register-ScheduledTask -TaskName meiga-compare -Action $action -Principal $principal
Start-ScheduledTask -TaskName meiga-compare
$clock.Restart()
while (-not (Test-Path -LiteralPath $done) -and -not $client.HasExited -and $clock.Elapsed.TotalMinutes -lt $TimeoutMinutes) {
    Start-Sleep -Seconds 5
}
if (Test-Path -LiteralPath $log) { Get-Content -LiteralPath $log }
$result = if (Test-Path -LiteralPath $done) { Get-Content -LiteralPath $done -Raw } elseif ($client.HasExited) { 'the session closed' } else { "it did not finish in $TimeoutMinutes minutes" }
if ($result.Trim() -ne 'ok') { throw "compare.ps1 in the session: $result" }
# query session always ends with 1, which GitHub Actions would take for the
# exit code of the step.
exit 0
