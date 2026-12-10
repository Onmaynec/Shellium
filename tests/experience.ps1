param([Parameter(Mandatory=$true)][string]$BinaryPath)
$ErrorActionPreference='Stop'
$binary=(Get-Item -LiteralPath $BinaryPath).FullName
$root=Join-Path ([IO.Path]::GetTempPath()) ('shellium-experience-'+[guid]::NewGuid())
function Assert-True([bool]$Condition,[string]$Message) { if (-not $Condition) { throw $Message } }
try {
    [IO.Directory]::CreateDirectory($root) | Out-Null
    $cfg=Join-Path $root 'shellium.toml'
    [IO.File]::WriteAllLines($cfg,[string[]]@('schema_version=1',"theme='obsidian'"))
    Import-Module (Join-Path $PSScriptRoot '..\integrations\powershell\Shellium.psd1') -DisableNameChecking
    Enable-Shellium -BinaryPath $binary -ConfigPath $cfg -Color Never
    $before=Get-Command systeminfo -ErrorAction Stop
    Enable-ShelliumPresentation -NoAnimation
    Assert-True ((Get-Command systeminfo).CommandType -eq 'Function') 'Systeminfo hook missing.'
    $version=shellium --version
    Assert-True ($version -eq 'shellium 0.6.1') 'CLI shortcut failed.'
    $bridge=Invoke-ShelliumCmd 'echo ShelliumBridge'
    Assert-True ($bridge -eq 'ShelliumBridge') 'Explicit CMD bridge failed.'
    Disable-ShelliumPresentation
    $restored=Get-Command systeminfo
    Assert-True ($restored.CommandType -eq $before.CommandType) "Systeminfo ownership restoration failed: $($restored.CommandType)"
    Assert-True (-not (Get-Command shellium -CommandType Function -ErrorAction SilentlyContinue)) 'CLI shortcut not removed.'
    Enable-ShelliumPresentation -NoAnimation
    Set-Item -LiteralPath 'Function:\global:systeminfo' -Value { 'external hook' } -ErrorAction Stop
    Disable-ShelliumPresentation
    Assert-True ((systeminfo) -eq 'external hook') 'External hook overwritten.'
    Remove-Item -LiteralPath 'Function:\global:systeminfo' -ErrorAction Stop
    Disable-Shellium
    Write-Output 'Experience checks passed.'
} finally {
    if (Get-Module Shellium) { Remove-Module Shellium -ErrorAction SilentlyContinue }
    if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
}
