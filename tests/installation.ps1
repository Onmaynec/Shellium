$ErrorActionPreference = 'Stop'
$root = Join-Path ([IO.Path]::GetTempPath()) ('shellium-install-' + [guid]::NewGuid().ToString('N'))
$installer = Join-Path $PSScriptRoot '..\installer\Manage-Shellium.ps1'
function Assert-True([bool]$Condition,[string]$Message) { if (-not $Condition) { throw $Message } }
try {
    $plan = & $installer -Action Plan -Shell PowerShell -SandboxRoot $root
    Assert-True ($plan.Status -eq 'not-installed') 'Initial status incorrect.'
    Assert-True (-not (Test-Path $root)) 'Plan modified filesystem.'
    $profilePath = $plan.Destination
    [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($profilePath)) | Out-Null
    [IO.File]::WriteAllText($profilePath,'# Existing profile')
    $before = (Get-FileHash $profilePath).Hash
    & $installer -Action Install -Shell PowerShell -SandboxRoot $root
    $after = (Get-FileHash $profilePath).Hash
    $verification=& $installer -Action Verify -Shell PowerShell -SandboxRoot $root
    Assert-True ($verification.Healthy -and $verification.PayloadIntact -and $verification.OriginalBackupIntact) 'Install verification failed.'
    $payloadPath=Join-Path $plan.ManagedDirectory 'integrations\powershell\Shellium.psm1'
    $payloadBytes=[IO.File]::ReadAllBytes($payloadPath)
    try {
        [IO.File]::AppendAllText($payloadPath,'# external change')
        $damaged=& $installer -Action Verify -Shell PowerShell -SandboxRoot $root
        Assert-True (-not $damaged.Healthy -and -not $damaged.PayloadIntact -and $damaged.ActivationIntact) 'Modified payload not detected.'
    } finally { [IO.File]::WriteAllBytes($payloadPath,$payloadBytes) }
    Assert-True ($before -ne $after) 'Profile not modified.'
    & $installer -Action Install -Shell PowerShell -SandboxRoot $root
    Assert-True ((Get-FileHash $profilePath).Hash -eq $after) 'Repeated install changed profile.'
    & $installer -Action Upgrade -Shell PowerShell -SandboxRoot $root
    Assert-True ((Get-FileHash $profilePath).Hash -eq $after) 'No-op upgrade changed profile.'
    $generated = [IO.File]::ReadAllText($profilePath)
    $tokens=$null; $errors=$null
    $null=[System.Management.Automation.Language.Parser]::ParseInput($generated,[ref]$tokens,[ref]$errors)
    Assert-True ($errors.Count -eq 0) 'Generated profile syntax invalid.'
    Assert-True ($generated.Contains('startup welcome')) 'Welcome hook missing.'
    Assert-True ($generated.Contains('Enable-ShelliumPresentation')) 'Presentation hook missing.'
    $installedBytes = [IO.File]::ReadAllBytes($profilePath)
    Add-Content -LiteralPath $profilePath -Value '# External modification'
    $conflictHash = (Get-FileHash $profilePath).Hash
    $failed = $false
    try { & $installer -Action Uninstall -Shell PowerShell -SandboxRoot $root } catch { $failed = $true }
    Assert-True $failed 'External profile edit not detected.'
    $failed=$false
    try { & $installer -Action Upgrade -Shell PowerShell -SandboxRoot $root } catch { $failed=$true }
    Assert-True $failed 'Upgrade allowed a conflicting profile.'
    Assert-True ((Get-FileHash $profilePath).Hash -eq $conflictHash) 'External change overwritten.'
    [IO.File]::WriteAllBytes($profilePath,$installedBytes)
    & $installer -Action Uninstall -Shell PowerShell -SandboxRoot $root
    Assert-True ((Get-FileHash $profilePath).Hash -eq $before) 'Original profile not restored byte-for-byte.'
    & $installer -Action Uninstall -Shell PowerShell -SandboxRoot $root
    $cmd = & $installer -Action Plan -Shell Cmd -SandboxRoot $root
    & $installer -Action Install -Shell Cmd -SandboxRoot $root
    Assert-True (Test-Path -LiteralPath $cmd.Destination) 'CMD shortcut not created.'
    & $installer -Action Uninstall -Shell Cmd -SandboxRoot $root
    Assert-True (-not (Test-Path -LiteralPath $cmd.Destination)) 'CMD shortcut not removed.'
    Write-Output 'Safe installation checks passed.'
} finally {
    if (Test-Path $root) { Remove-Item -LiteralPath $root -Recurse -Force }
}
