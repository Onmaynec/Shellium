# Explicit, non-transactional workspace setup; Plan is read-only.
[CmdletBinding()]
param(
    [ValidateSet('Plan','Install')]
    [string]$Action = 'Plan',
    [ValidateSet('PowerShell','Cmd')]
    [string]$Shell = 'PowerShell',
    [ValidatePattern('^[a-z][a-z0-9-]{0,47}$')]
    [string]$Theme = 'workbench',
    [ValidateSet('obsidian','ocean','cyberpunk','matrix','ember','arctic','paper','violet')]
    [string]$Appearance = 'ocean',
    [ValidateSet('developer','compact','minimal','none')]
    [string]$Startup = 'compact'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$binary = Join-Path $root 'target\release\shellium.exe'
$manager = Join-Path $PSScriptRoot 'Manage-Shellium.ps1'
if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) { throw 'Build cargo build --release first.' }
function Invoke-ShelliumCli {
    param([string[]]$Arguments)
    $result = & $binary @Arguments
    if ($LASTEXITCODE -ne 0) { throw "Shellium command failed: $($Arguments[0]) $($Arguments[1])" }
    $result
}
$terminalShell = if ($Shell -eq 'Cmd') { 'cmd' } elseif ($PSVersionTable.PSEdition -eq 'Core') { 'pwsh' } else { 'powershell' }
$adapter = & $manager -Action Plan -Shell $Shell
$fragment = Invoke-ShelliumCli @('terminal','status',$Appearance,'--shell',$terminalShell) | ConvertFrom-Json
$startupState = Invoke-ShelliumCli @('startup','status') | ConvertFrom-Json
Invoke-ShelliumCli @('theme','resolve',$Theme) | Out-Null
[pscustomobject]@{
    Action=$Action; Shell=$Shell; AdapterStatus=$adapter.Status
    Theme=$Theme; Appearance=$Appearance; FragmentStatus=$fragment.status
    Startup=$Startup; ExistingStartup=$startupState.enabled
    Changes='Adapter, separate terminal profile, global active prompt theme, optional startup configuration'
}
if ($Action -eq 'Plan') { return }
if ($adapter.Status -notin @('not-installed','installed')) { throw 'Adapter state requires manual recovery.' }
if ($fragment.status -ne 'not-installed') { throw 'A fragment with this name already exists. Review/remove it explicitly before setup.' }
if ($adapter.Status -eq 'installed') {
    $installed = Join-Path $adapter.ManagedDirectory 'target\release\shellium.exe'
    if (-not (Test-Path -LiteralPath $installed -PathType Leaf)) { throw 'Installed binary missing.' }
    if ((Get-FileHash -LiteralPath $installed).Hash -ne (Get-FileHash -LiteralPath $binary).Hash) {
        throw 'An older or different payload is installed. Uninstall and install the current version first.'
    }
}
# Each operation has its own ownership protections. No automatic rollback of
# user data: if a later operation fails, report partial state and use Status.
try {
    & $manager -Action Install -Shell $Shell
    $argsForTerminal = @('terminal','install',$Appearance,'--shell',$terminalShell)
    if ($Shell -eq 'Cmd') { $argsForTerminal += '--integrated' }
    Invoke-ShelliumCli $argsForTerminal
    Invoke-ShelliumCli @('theme','apply',$Theme)
    if ($Startup -ne 'none' -and -not $startupState.enabled) { Invoke-ShelliumCli @('startup','enable',$Startup) }
    elseif ($startupState.enabled) { Write-Output 'Existing startup configuration preserved.' }
    Write-Output 'Workspace configured. Reopen Windows Terminal and select the Shellium profile.'
} catch {
    Write-Warning 'Setup may be partially applied. Inspect adapter, terminal and startup status; no automatic destructive rollback.'
    throw
}
