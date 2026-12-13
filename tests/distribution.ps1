$ErrorActionPreference='Stop'
$repo=Split-Path -Parent $PSScriptRoot
$root=Join-Path ([IO.Path]::GetTempPath()) ('shellium-dist-'+[guid]::NewGuid().ToString('N'))
function Assert-True([bool]$Condition,[string]$Message) { if (-not $Condition) { throw $Message } }
function Assert-Fails([scriptblock]$Block,[string]$Message) {
    $failed=$false
    try { & $Block | Out-Null } catch { $failed=$true }
    Assert-True $failed $Message
}
try {
    [IO.Directory]::CreateDirectory($root)|Out-Null
    $archives=@(Get-ChildItem -LiteralPath (Join-Path $repo 'dist') -Filter 'shellium-*-windows-x64.zip')
    Assert-True ($archives.Count -eq 1) 'Expected exactly one portable ZIP.'
    $zip=$archives[0].FullName
    $hash=(Get-Content -LiteralPath ($zip+'.sha256') -Raw).Trim().Split(' ')[0]
    Assert-True ((Get-FileHash -LiteralPath $zip).Hash -ieq $hash) 'Archive checksum mismatch.'
    $package=Join-Path $root 'package'
    Expand-Archive -LiteralPath $zip -DestinationPath $package
    $verify=Join-Path $package 'installer\Verify-Package.ps1'
    $setup=Join-Path $package 'Setup.ps1'
    $checked=& $setup -Action Verify
    Assert-True ($checked.Verified -and $checked.Version -eq '1.0.0-rc.2') 'Extracted package did not verify.'
    Assert-True (Test-Path -LiteralPath (Join-Path $package 'tests\acceptance.ps1') -PathType Leaf) 'Acceptance helper missing from portable package.'
    $bin=Join-Path $package 'target\release\shellium.exe'
    Assert-True ((& $bin --version) -eq 'shellium 1.0.0-rc.2') 'Portable executable version mismatch.'
    $tamper=Join-Path $package 'README.md'
    $original=[IO.File]::ReadAllBytes($tamper)
    Add-Content -LiteralPath $tamper -Value 'tampered'
    Assert-Fails { & $verify -Root $package } 'Tampered file was accepted.'
    [IO.File]::WriteAllBytes($tamper,$original)
    $extra=Join-Path $package 'unexpected.txt'
    [IO.File]::WriteAllText($extra,'extra')
    Assert-Fails { & $verify -Root $package } 'Unexpected file accepted.'
    Remove-Item -LiteralPath $extra
    & $verify -Root $package | Out-Null
    # Simulate an older source distribution without editing the actual checkout.
    $old=Join-Path $root 'old'
    Copy-Item -LiteralPath $package -Destination $old -Recurse
    Remove-Item -LiteralPath (Join-Path $old 'package.json')
    $relative='integrations\powershell\Shellium.psm1'
    $oldModule=Join-Path $old $relative
    Add-Content -LiteralPath $oldModule -Value '# simulated older payload' -Encoding UTF8
    $oldHash=(Get-FileHash -LiteralPath $oldModule).Hash
    $sandbox=Join-Path $root 'sandbox'
    $oldManager=Join-Path $old 'installer\Manage-Shellium.ps1'
    $manager=Join-Path $package 'installer\Manage-Shellium.ps1'
    & $oldManager -Action Install -Shell PowerShell -SandboxRoot $sandbox
    $status=& $manager -Action Status -Shell PowerShell -SandboxRoot $sandbox
    $profileHash=(Get-FileHash -LiteralPath $status.Destination).Hash
    $installed=Join-Path $status.ManagedDirectory $relative
    Assert-True ((Get-FileHash -LiteralPath $installed).Hash -eq $oldHash) 'Old payload not installed.'
    & $manager -Action Upgrade -Shell PowerShell -SandboxRoot $sandbox
    Assert-True ((Get-FileHash -LiteralPath $installed).Hash -eq (Get-FileHash -LiteralPath (Join-Path $package $relative)).Hash) 'Upgrade did not replace payload.'
    $backup=@(Get-ChildItem -LiteralPath $status.BackupDirectory -Directory -Filter 'upgrade-*')
    Assert-True ($backup.Count -eq 1) 'Upgrade backup missing.'
    $backupId=$backup[0].Name.Substring(8)
    $listed=@(& $manager -Action Backups -Shell PowerShell -SandboxRoot $sandbox)
    Assert-True ($listed.Count -eq 1 -and $listed[0].Restorable -and $listed[0].BackupId -eq $backupId) 'Backup discovery failed.'
    & $manager -Action Rollback -Shell PowerShell -BackupId $backupId -SandboxRoot $sandbox
    Assert-True ((Get-FileHash -LiteralPath $installed).Hash -eq $oldHash) 'Rollback did not restore payload.'
    Assert-True ((Get-FileHash -LiteralPath $status.Destination).Hash -eq $profileHash) 'Profile changed during upgrade/rollback.'
    & $manager -Action Uninstall -Shell PowerShell -SandboxRoot $sandbox
    Assert-True (-not (Test-Path -LiteralPath $status.Destination)) 'Uninstall did not restore absent profile.'
    Write-Output 'Distribution checks passed.'
} finally {
    if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
}
