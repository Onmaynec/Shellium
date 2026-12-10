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
    Assert-True ($version -eq 'shellium 0.6.2') 'CLI shortcut failed.'
    $bridge=Invoke-ShelliumCmd 'echo ShelliumBridge'
    Assert-True ($bridge -eq 'ShelliumBridge') 'Explicit CMD bridge failed.'
    Assert-True ((Get-Command ipconfig).CommandType -eq 'Function') 'Network hook missing.'
    Assert-True ((Get-Command tasklist).CommandType -eq 'Function') 'Process hook missing.'
    $status=Get-ShelliumPresentationStatus
    Assert-True ($status.Commands.Count -eq 4) 'Presentation status incorrect.'
    Set-ShelliumPresentationStyle -Style mono -NoAnimation
    Assert-True ((Get-ShelliumPresentationStatus).Style -eq 'mono') 'Style selection failed.'
    $processes=@(Show-ShelliumProcesses -Top 3 -AsObject)
    Assert-True ($processes.Count -gt 0 -and $processes.Count -le 3) 'Process report failed.'
    Assert-True ($processes[0].PSObject.Properties.Name -contains 'MemoryMiB') 'Structured report missing fields.'
    $native=@(tasklist /FO CSV /NH)
    Assert-True ($native.Count -gt 0 -and $native[0].StartsWith('"')) 'Native arguments not forwarded.'
    Disable-ShelliumPresentation
    $restored=Get-Command systeminfo
    Assert-True ($restored.CommandType -eq $before.CommandType) "Systeminfo ownership restoration failed: $($restored.CommandType)"
    Assert-True (-not (Get-Command shellium -CommandType Function -ErrorAction SilentlyContinue)) 'CLI shortcut not removed.'
    Assert-True ((Get-Command ipconfig).CommandType -eq 'Application') 'Network hook not removed.'
    Assert-True ((Get-Command tasklist).CommandType -eq 'Application') 'Process hook not removed.'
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
