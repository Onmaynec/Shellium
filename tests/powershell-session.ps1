param([Parameter(Mandatory=$true)][string]$BinaryPath)
$ErrorActionPreference = 'Stop'
$binary = (Get-Item -LiteralPath $BinaryPath).FullName
$module = Join-Path $PSScriptRoot '..\integrations\powershell\Shellium.psd1'
function Assert-True([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}
$old = (Get-Item Function:global:prompt).ScriptBlock
$oldLocation = Get-Location
$original = { 'ORIGINAL> ' }
$temp = Join-Path ([IO.Path]::GetTempPath()) ('shellium-' + [guid]::NewGuid())
New-Item -ItemType Directory -Path $temp | Out-Null
try {
    Set-Item Function:global:prompt -Value $original
    Import-Module $module -ErrorAction Stop
    Assert-True ((prompt) -eq 'ORIGINAL> ') 'Import changed the prompt.'
    $global:LASTEXITCODE = 73
    Enable-Shellium -BinaryPath $binary -Theme matrix -Color Never -Ascii
    Assert-True ($global:LASTEXITCODE -eq 73) 'Activation changed LASTEXITCODE.'
    Assert-True ((Get-ShelliumSession).Active) 'Prompt ownership not detected.'
    $path = Join-Path $temp 'work space'
    New-Item -ItemType Directory -Path $path | Out-Null
    Set-Location -LiteralPath $path
    $output = prompt
    Assert-True ($output.Contains('work space')) 'Prompt does not reflect the current location.'
    $expectedUser = [Environment]::UserName -replace '[^\x20-\x7e]', '?'
    Assert-True ($output.Contains($expectedUser)) 'Prompt does not reflect the user.'
    Assert-True (-not $output.Contains([char]27)) 'Plain prompt includes ANSI.'
    Assert-True ($output.EndsWith('> ')) 'ASCII prompt marker is wrong.'
    Assert-True ($global:LASTEXITCODE -eq 73) 'Prompt changed LASTEXITCODE.'
    Enable-Shellium -BinaryPath $binary -Theme arctic -Color Always
    Assert-True ((Get-ShelliumSession).Theme -eq 'arctic') 'Theme switch failed.'
    Assert-True ((prompt).Contains(([string][char]27 + '[96m'))) 'Color palette not applied.'
    $cfg = Join-Path $temp 'shellium.toml'
    [IO.File]::WriteAllLines($cfg, [string[]]@('schema_version = 1',"theme = 'minimal'",'ascii = true'))
    Enable-Shellium -BinaryPath $binary -ConfigPath $cfg -Color Never
    Assert-True ((Get-ShelliumSession).Theme -eq 'minimal') 'Config theme ignored.'
    Assert-True ((Get-ShelliumSession).Ascii) 'Config ASCII ignored.'
    [IO.File]::WriteAllText($cfg, 'invalid')
    $failed = $false
    try { Enable-Shellium -BinaryPath $binary -ConfigPath $cfg -Color Never } catch { $failed = $true }
    Assert-True $failed 'Invalid configuration accepted.'
    Assert-True ((Get-ShelliumSession).Theme -eq 'minimal') 'Failed activation mutated state.'
    [IO.File]::WriteAllLines($cfg, [string[]]@('schema_version = 1',"theme = 'obsidian'"))
    $themeFile = Join-Path $PSScriptRoot '..\examples\developer.theme.toml'
    & $binary --config $cfg theme import $themeFile | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'Theme import failed.' }
    & $binary --config $cfg profile create work --theme developer | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'Profile creation failed.' }
    Enable-Shellium -BinaryPath $binary -ConfigPath $cfg -Profile work -Color Always
    $rendered = prompt
    Assert-True ($rendered.Contains(([string][char]27 + '[38;2;'))) 'Custom RGB color missing.'
    Assert-True ($rendered.Contains([Environment]::MachineName)) 'Host segment missing.'
    Assert-True (-not $rendered.Contains([Environment]::NewLine)) 'Single-line layout failed.'
    $project = Join-Path $temp 'project'
    [IO.Directory]::CreateDirectory((Join-Path $project '.git')) | Out-Null
    [IO.File]::WriteAllText((Join-Path $project 'Cargo.toml'),'[package]')
    [IO.File]::WriteAllText((Join-Path $project '.git\HEAD'),'ref: refs/heads/demo')
    Set-Location -LiteralPath $project
    Enable-Shellium -BinaryPath $binary -Theme workbench -ConfigPath $cfg -Color Never
    $global:LASTEXITCODE = 87
    $contextPrompt = prompt
    Assert-True ($contextPrompt.Contains('git:demo')) 'Live Git branch missing.'
    Assert-True ($contextPrompt.Contains('rust')) 'Project type missing.'
    Assert-True ($global:LASTEXITCODE -eq 87) 'Context provider changed LASTEXITCODE.'
    [IO.File]::WriteAllText((Join-Path $project '.git\HEAD'),'ref: refs/heads/next')
    Update-ShelliumContext
    Assert-True ((prompt).Contains('git:next')) 'Context refresh failed.'
    Disable-Shellium
    Disable-Shellium
    Assert-True ((prompt) -eq 'ORIGINAL> ') 'Original prompt not restored.'
    Enable-Shellium -BinaryPath $binary -Color Never
    Set-Item Function:global:prompt -Value { 'EXTERNAL> ' }
    Disable-Shellium
    Assert-True ((prompt) -eq 'EXTERNAL> ') 'External prompt overwritten.'
    Set-Item Function:global:prompt -Value $original
    Enable-Shellium -BinaryPath $binary -Color Never
    Remove-Module Shellium
    Assert-True ((prompt) -eq 'ORIGINAL> ') 'Module unload failed to restore prompt.'
    $global:LASTEXITCODE = 0
    Write-Output 'Shellium PowerShell session checks passed.'
} finally {
    Set-Location -LiteralPath $oldLocation.Path
    if (Get-Module Shellium) { Remove-Module Shellium -ErrorAction SilentlyContinue }
    Set-Item Function:global:prompt -Value $old
    Remove-Item -LiteralPath $temp -Recurse -Force
}
