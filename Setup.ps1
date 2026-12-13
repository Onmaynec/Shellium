# Local package setup wizard. Run in the PowerShell edition you want to install.
[CmdletBinding()]
param([ValidateSet('Menu','Verify','Status','Install','Upgrade','Uninstall','Backups','VerifyInstallation')][string]$Action='Menu',
      [ValidateSet('PowerShell','Cmd')][string]$Shell='PowerShell')
$ErrorActionPreference='Stop'
$root=$PSScriptRoot
$verify=Join-Path $root 'installer\Verify-Package.ps1'
$manager=Join-Path $root 'installer\Manage-Shellium.ps1'
$binary=Join-Path $root 'target\release\shellium.exe'
$package=& $verify -Root $root
if ($Action -eq 'Verify') { $package; return }
if ($Action -eq 'VerifyInstallation') { & $manager -Action Verify -Shell $Shell; return }
if ($Action -ne 'Menu') { & $manager -Action $Action -Shell $Shell; return }
while ($true) {
    Write-Host ''
    Write-Host "  SHELLIUM $($package.Version) / Setup" -ForegroundColor Cyan
    Write-Host '  1. Открыть Studio (portable)'
    Write-Host '  2. Проверить установку PowerShell'
    Write-Host '  3. Установить / обновить PowerShell'
    Write-Host '  4. Установить / обновить CMD'
    Write-Host '  5. Удалить управляемый PowerShell'
    Write-Host '  6. Удалить управляемый CMD'
    Write-Host '  7. Проверить установку CMD'
    Write-Host '  0. Выход'
    $choice=Read-Host 'Введите номер'
    try {
        if ($choice -eq '0' -or -not $choice) { return }
        if ($choice -eq '1') { & $binary studio; continue }
        if ($choice -notin @('2','3','4','5','6','7')) { continue }
        $target=if ($choice -in @('4','6','7')) {'Cmd'} else {'PowerShell'}
        $status=& $manager -Action Status -Shell $target
        $status|Format-List|Out-Host
        if ($choice -in @('2','7')) { continue }
        if ($choice -in @('3','4')) {
            if ($status.Status -notin @('installed','not-installed')) { throw 'Installation requires recovery; no changes made.' }
            $operation=if ($status.Status -eq 'installed') {'Upgrade'} else {'Install'}
        } else { $operation='Uninstall' }
        if ((Read-Host "$operation $target? Введите yes для подтверждения") -ceq 'yes') {
            & $verify -Root $root|Out-Null
            & $manager -Action $operation -Shell $target
        }
    } catch { Write-Warning $_.Exception.Message }
}
