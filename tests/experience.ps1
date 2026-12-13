param([Parameter(Mandatory=$true)][string]$BinaryPath)
$ErrorActionPreference='Stop'
$binary=(Get-Item -LiteralPath $BinaryPath).FullName
$root=Join-Path ([IO.Path]::GetTempPath()) ('shellium-experience-'+[guid]::NewGuid())
function Assert-True([bool]$Condition,[string]$Message) { if (-not $Condition) { throw $Message } }
try {
    [IO.Directory]::CreateDirectory($root) | Out-Null
    $cfg=Join-Path $root 'shellium.toml'
    [IO.File]::WriteAllLines($cfg,[string[]]@('schema_version=1',"theme='obsidian'"))
    & $binary --config $cfg visual set --style minimal --animation false --routing false --keys false --tab native | Out-Null
    Assert-True ($LASTEXITCODE -eq 0) 'Visual settings write failed.'
    Import-Module (Join-Path $PSScriptRoot '..\integrations\powershell\Shellium.psd1') -DisableNameChecking
    Enable-Shellium -BinaryPath $binary -ConfigPath $cfg -Color Never
    $before=$env:PATH
    Enable-ShelliumPresentation
    $status=Get-ShelliumPresentationStatus
    Assert-True ($status.Active -and $status.Style -eq 'minimal' -and -not $status.Animation -and -not $status.Routing) 'Persisted visual settings not loaded.'
    foreach ($name in @('systeminfo','ipconfig','tasklist')) {
        Assert-True ((Get-Command $name).CommandType -eq 'Application') 'Native command was shadowed.'
    }
    $keys=Get-ShelliumKeyPreferences
    Assert-True (-not $keys.Enabled -and -not $keys.Routing -and $keys.Tab -eq 'native') 'Keyboard preferences failed.'
    $version=shellium --version
    Assert-True ($version -eq 'shellium 1.0.0-rc.4') 'CLI discovery failed.'
    $recipe=shellium bridge plan date | ConvertFrom-Json
    Assert-True ($recipe.shell -eq 'powershell') 'Bridge plan failed.'
    $hint=Get-ShelliumShellHint -Shell cmd -Line 'Get-Date'
    Assert-True ($hint.verdict -eq 'other_shell' -and $hint.recipe -eq 'date') 'Shell hint failed.'
    $health=Get-ShelliumHealth
    Assert-True ($health.version -eq '1.0.0-rc.4' -and $health.healthy) 'Session health report failed.'
    Assert-True (@($health.checks|Where-Object component -eq 'favorites').Count -eq 1) 'Productivity health missing.'
    $extensions=@(Get-ShelliumExtensions)
    Assert-True ($extensions.Count -eq 0) 'New configuration unexpectedly has extensions.'
    $catalog=@(Find-ShelliumCommand 'systeminfo')
    Assert-True ($catalog.Count -gt 0) 'Palette query failed.'
    $bridge=Invoke-ShelliumCmd 'echo ShelliumBridge'
    Assert-True ($bridge -eq 'ShelliumBridge') 'CMD bridge failed.'
    Assert-True ((Resolve-ShelliumPresentationCommand 'systeminfo') -eq 'Show-ShelliumSystemInfo') 'Router mapping failed.'
    Assert-True ((Resolve-ShelliumPresentationCommand 'dir') -eq 'Show-ShelliumDirectory') 'Directory mapping failed.'
    foreach ($line in @('systeminfo.exe','tasklist /FO CSV','ipconfig | Out-String','dir > a.txt','systeminfo; dir','& systeminfo','git status')) {
        Assert-True ((Resolve-ShelliumPresentationCommand $line) -ceq $line) "Router modified compound command: $line"
    }
    $processes=@(Show-ShelliumProcesses -Top 3 -AsObject)
    Assert-True ($processes.Count -gt 0 -and $processes.Count -le 3) 'Process report failed.'
    $native=@(tasklist /FO CSV /NH)
    Assert-True ($native.Count -gt 0 -and $native[0].StartsWith('"')) 'Native CSV failed.'
    [IO.Directory]::CreateDirectory((Join-Path $root 'nested'))|Out-Null
    [IO.File]::WriteAllText((Join-Path $root 'nested\sample.txt'),'sample')
    $tree=@(Show-ShelliumTree -Path $root -Depth 2 -Limit 100 -AsObject)
    Assert-True (@($tree|Where-Object Name -eq 'sample.txt').Count -eq 1) 'Tree recursion failed.'
    Assert-True (@(Show-ShelliumTree -Path $root -Limit 1 -AsObject).Count -eq 1) 'Tree limit failed.'
    Disable-ShelliumPresentation
    Assert-True ($env:PATH -ceq $before) 'PATH restoration failed.'
    Assert-True (-not (Get-ShelliumPresentationStatus).Active) 'Presentation remains active.'
    Disable-Shellium
    Write-Output 'Experience checks passed.'
} finally {
    if (Get-Module Shellium) { Remove-Module Shellium -ErrorAction SilentlyContinue }
    if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
}
