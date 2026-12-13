# Read-only local acceptance evidence. No automatic install, key changes or network calls.
[CmdletBinding()]
param([ValidateRange(1,50)][int]$Samples=20)
$ErrorActionPreference='Stop'
$module=Get-Module Shellium
if (-not $module -or -not (Get-ShelliumSession).Active) { throw 'Open an active Shellium PowerShell session first.' }
$binary=Get-Command shellium.exe -CommandType Application -ErrorAction Stop | Select-Object -First 1
$version=& $binary.Source --version
$health=& $binary.Source health --json | ConvertFrom-Json
$os=Get-CimInstance -ClassName Win32_OperatingSystem -OperationTimeoutSec 8 -ErrorAction Stop
$sample=Measure-ShelliumPrompt -Samples $Samples
$terminal=if ($env:WT_SESSION) {'Windows Terminal'} else {'Console or other host'}
[pscustomobject]@{
    Version=$version
    WindowsBuild=$os.BuildNumber
    WindowsVersion=$os.Version
    PowerShell=$PSVersionTable.PSVersion.ToString()
    Edition=$PSVersionTable.PSEdition
    PSReadLine=$(if (Get-Module PSReadLine) {(Get-Module PSReadLine).Version.ToString()} else {$null})
    HostType=$terminal
    ConfigurationHealthy=$health.healthy
    PromptSamples=$sample.Samples
    FirstMs=$sample.FirstMs
    P95Ms=$sample.P95Ms
    MaxMs=$sample.MaxMs
    ManualAcceptance='Not recorded; use checklist in docs/PRODUCTION.md'
} | ConvertTo-Json
