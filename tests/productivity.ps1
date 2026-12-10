param([Parameter(Mandatory=$true)][string]$BinaryPath)
$ErrorActionPreference='Stop'
$binary=(Get-Item -LiteralPath $BinaryPath).FullName
$root=Join-Path ([IO.Path]::GetTempPath()) ('shellium-smart-'+[guid]::NewGuid())
$old=Get-Location
function Assert-True([bool]$Condition,[string]$Message) { if (-not $Condition) { throw $Message } }
try {
    [IO.Directory]::CreateDirectory($root) | Out-Null
    $cfg=Join-Path $root 'shellium.toml'
    [IO.File]::WriteAllLines($cfg,[string[]]@('schema_version=1',"theme='obsidian'"))
    Import-Module (Join-Path $PSScriptRoot '..\integrations\powershell\Shellium.psd1')
    Enable-Shellium -BinaryPath $binary -ConfigPath $cfg -Theme obsidian -Color Never
    Set-Location -LiteralPath $root
    Save-ShelliumBookmark work | Out-Null
    Set-Location -LiteralPath $old.Path
    Jump-Shellium work
    Assert-True ((Get-Location).Path -eq $root) 'Bookmark jump failed.'
    & $binary --config $cfg favorite add build 'cargo build --release' | Out-Null
    Assert-True ($LASTEXITCODE -eq 0) 'Favorite creation failed.'
    Assert-True ((Get-ShelliumFavorite build) -eq 'cargo build --release') 'Favorite read failed.'
    & $binary --config $cfg alias add echo-test Write-Output | Out-Null
    Assert-True ($LASTEXITCODE -eq 0) 'Alias creation failed.'
    Assert-True ((Invoke-ShelliumAlias echo-test hello) -eq 'hello') 'Alias invocation failed.'
    $stats=Get-ShelliumHistoryStats
    Assert-True ($stats.Commands -ge 0) 'History stats failed.'
    $bench=Measure-ShelliumPrompt -Samples 3
    Assert-True ($bench.Samples -eq 3 -and $bench.P95Ms -ge 0) 'Benchmark failed.'
    & $binary --config $cfg profile create rust-work --theme workbench | Out-Null
    Assert-True ($LASTEXITCODE -eq 0) 'Profile creation failed.'
    [IO.File]::WriteAllText((Join-Path $root 'Cargo.toml'),'[package]')
    $rules=Join-Path $root 'rules.toml'
    [IO.File]::WriteAllLines($rules,[string[]]@('schema_version=1','[[rules]]',"kind='rust'","profile='rust-work'"))
    Enable-ShelliumContextProfile -RulesPath $rules
    $contextPrompt = prompt
    Assert-True ($contextPrompt.Contains(' | rust')) "Context profile failed: $contextPrompt"
    Disable-ShelliumContextProfile
    Assert-True (-not (prompt).Contains(' | rust')) 'Base theme was not restored.'
    Disable-Shellium
    Write-Output 'Productivity checks passed.'
} finally {
    if (Get-Module Shellium) { Remove-Module Shellium -ErrorAction SilentlyContinue }
    Set-Location -LiteralPath $old.Path
    if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
}
