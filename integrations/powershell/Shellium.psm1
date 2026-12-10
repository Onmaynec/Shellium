# ASCII source for Windows PowerShell 5.1.
$script:Session = $null
$script:Module = $ExecutionContext.SessionState.Module
$script:ContextCache = $null
$script:SystemCache = $null
$script:SmartState = $null
$script:RulesPath = $null
$script:RuleCache = $null

function Invoke-ShelliumData {
    param([string[]]$Arguments)
    if ($null -eq $script:Session) { throw 'Enable-Shellium first.' }
    $saved = Get-Variable -Name LASTEXITCODE -Scope Global -ErrorAction SilentlyContinue
    if ($null -ne $saved) { $savedValue = $saved.Value }
    try {
        $argsForCli = @()
        if ($script:Session.ConfigPath) { $argsForCli += @('--config',$script:Session.ConfigPath) }
        $argsForCli += $Arguments
        $raw = & $script:Session.Binary @argsForCli
        if ($LASTEXITCODE -ne 0) { throw 'Shellium CLI operation failed.' }
        $raw
    } finally {
        if ($null -ne $saved) { Set-Variable -Name LASTEXITCODE -Scope Global -Value $savedValue }
        else { Remove-Variable -Name LASTEXITCODE -Scope Global -ErrorAction SilentlyContinue }
    }
}
function Get-ShelliumEntry {
    param([string]$Kind,[string]$Name)
    $raw = Invoke-ShelliumData @($Kind,'show',$Name,'--json')
    $entry = ($raw -join [Environment]::NewLine) | ConvertFrom-Json -ErrorAction Stop
    if ($entry.schema_version -ne 1 -or $entry.kind -cne $Kind -or $entry.name -cne $Name -or
        $entry.value -isnot [string] -or $entry.value.Length -gt 4096 -or
        $entry.value -match '[\p{Cc}\u061c\u200e\u200f\u2028\u2029\u202a-\u202e\u2066-\u2069]') {
        throw 'Invalid Shellium catalog entry.'
    }
    $entry
}
function Jump-Shellium {
    [CmdletBinding()]
    param([ArgumentCompleter({
        param($commandName,$parameterName,$wordToComplete,$commandAst,$fakeBoundParameters)
        try {
            foreach ($entry in @(Get-ShelliumBookmark)) {
                if ($entry.name -like "$wordToComplete*" -and $entry.name -cmatch '^[a-z][a-z0-9-]{0,47}$') {
                    [System.Management.Automation.CompletionResult]::new($entry.name,$entry.name,'ParameterValue',$entry.name)
                }
            }
        } catch {}
    })][Parameter(Mandatory)][ValidatePattern('^[a-z][a-z0-9-]{0,47}$')][string]$Name)
    $entry = Get-ShelliumEntry bookmark $Name
    Set-Location -LiteralPath $entry.value -ErrorAction Stop
}
function Save-ShelliumBookmark {
    [CmdletBinding()]
    param([Parameter(Mandatory)][ValidatePattern('^[a-z][a-z0-9-]{0,47}$')][string]$Name)
    $location = Get-Location
    if ($location.Provider.Name -ne 'FileSystem') { throw 'Filesystem location required.' }
    Invoke-ShelliumData @('bookmark','add',$Name,$location.ProviderPath)
}
function Get-ShelliumFavorite {
    [CmdletBinding()]
    param([Parameter(Mandatory)][ValidatePattern('^[a-z][a-z0-9-]{0,47}$')][string]$Name)
    (Get-ShelliumEntry favorite $Name).value
}
function Insert-ShelliumFavorite {
    [CmdletBinding()]
    param([Parameter(Mandatory)][ValidatePattern('^[a-z][a-z0-9-]{0,47}$')][string]$Name)
    # This command returns text for review. Inserting into an active editor
    # buffer is supported by the optional key binding, not from a running command.
    Get-ShelliumFavorite $Name
}
function Get-ShelliumBookmark {
    [CmdletBinding()]
    param()
    $raw = Invoke-ShelliumData @('bookmark','list','--json')
    ($raw -join [Environment]::NewLine) | ConvertFrom-Json -ErrorAction Stop
}
function Invoke-ShelliumAlias {
    [CmdletBinding()]
    param([Parameter(Mandatory)][ValidatePattern('^[a-z][a-z0-9-]{0,47}$')][string]$Name,
          [Parameter(ValueFromRemainingArguments)][string[]]$ArgumentList)
    $entry = Get-ShelliumEntry alias $Name
    if ($entry.value -cnotmatch '^[A-Za-z0-9_.-]+$') { throw 'Invalid alias target.' }
    $command = Get-Command -Name $entry.value -CommandType Application,Cmdlet,Function,Alias -ErrorAction Stop | Select-Object -First 1
    & $command @ArgumentList
}
function Get-ShelliumSmartStatus {
    [CmdletBinding()]
    param()
    $module = Get-Module PSReadLine | Select-Object -First 1
    $available = Get-Module -ListAvailable PSReadLine | Sort-Object Version -Descending | Select-Object -First 1
    [pscustomobject]@{
        Active=($null -ne $script:SmartState)
        LoadedVersion=if ($module) { $module.Version.ToString() } else { $null }
        AvailableVersion=if ($available) { $available.Version.ToString() } else { $null }
        ContextRules=$script:RulesPath
        ClinkAvailable=($null -ne (Get-Command clink.exe -CommandType Application -ErrorAction SilentlyContinue))
    }
}
function Enable-ShelliumSmart {
    [CmdletBinding()]
    param([ValidateSet('History','None')][string]$Prediction = 'History')
    if ($null -ne $script:SmartState) { throw 'Disable-ShelliumSmart before changing settings.' }
    # Use a loaded editor only; importing PSReadLine into a noninteractive
    # host is not safe and Shellium must not install or upgrade modules.
    $module = Get-Module PSReadLine | Select-Object -First 1
    if (-not $module) { throw 'PSReadLine is not loaded in this interactive host.' }
    $setter = Get-Command PSReadLine\Set-PSReadLineOption -ErrorAction Stop
    if (-not $setter.Parameters.ContainsKey('PredictionSource')) { throw 'This PSReadLine version does not support prediction.' }
    $before = (PSReadLine\Get-PSReadLineOption).PredictionSource.ToString()
    PSReadLine\Set-PSReadLineOption -PredictionSource $Prediction -ErrorAction Stop
    $script:SmartState = @{ Before=$before; Applied=$Prediction }
}
function Disable-ShelliumSmart {
    [CmdletBinding()]
    param()
    if ($null -eq $script:SmartState) { return }
    if (Get-Module PSReadLine) {
        $current = (PSReadLine\Get-PSReadLineOption).PredictionSource.ToString()
        if ($current -eq $script:SmartState.Applied) {
            PSReadLine\Set-PSReadLineOption -PredictionSource $script:SmartState.Before -ErrorAction Stop
        } else { Write-Warning 'Prediction setting changed externally; preserved.' }
    }
    $script:SmartState = $null
}
$script:FavoriteBinding = $null
function Enable-ShelliumFavoriteKey {
    [CmdletBinding()]
    param([Parameter(Mandatory)][ValidatePattern('^[a-z][a-z0-9-]{0,47}$')][string]$Name,
          [ValidateSet('Ctrl+Alt+F','Ctrl+Alt+J')][string]$Chord='Ctrl+Alt+F')
    if ($null -ne $script:FavoriteBinding) { throw 'Disable the existing Shellium binding first.' }
    if (-not (Get-Module PSReadLine)) { throw 'PSReadLine is not loaded.' }
    $getter = Get-Command PSReadLine\Get-PSReadLineKeyHandler -ErrorAction Stop
    if (-not $getter.Parameters.ContainsKey('Chord')) { throw 'This PSReadLine version does not support chord inspection.' }
    $existing = @(PSReadLine\Get-PSReadLineKeyHandler -Chord $Chord -ErrorAction SilentlyContinue)
    if (@($existing | Where-Object { $_.Function -and $_.Function -ne 'Unbound' }).Count -gt 0) { throw 'Chord is already bound.' }
    $text = Get-ShelliumFavorite $Name
    $label = 'ShelliumFavorite_' + [guid]::NewGuid().ToString('N')
    $handler = { param($key,$arg) [Microsoft.PowerShell.PSConsoleReadLine]::Insert($text) }.GetNewClosure()
    $mode = (PSReadLine\Get-PSReadLineOption).EditMode.ToString()
    if ($mode -eq 'Vi') { throw 'Vi mode bindings are not supported yet.' }
    PSReadLine\Set-PSReadLineKeyHandler -Chord $Chord -ScriptBlock $handler -BriefDescription $label -Description 'Insert saved command text for review' -ErrorAction Stop
    $script:FavoriteBinding = @{Chord=$Chord;Label=$label;Mode=$mode}
}
function Disable-ShelliumFavoriteKey {
    [CmdletBinding()]
    param()
    if ($null -eq $script:FavoriteBinding) { return }
    if (Get-Module PSReadLine) {
        $binding = $script:FavoriteBinding
        if ((PSReadLine\Get-PSReadLineOption).EditMode.ToString() -ne $binding.Mode) {
            throw 'Restore the original PSReadLine edit mode before removing the binding.'
        }
        $existing = @(PSReadLine\Get-PSReadLineKeyHandler -Chord $binding.Chord -ErrorAction SilentlyContinue)
        if (@($existing | Where-Object { $_.Function -eq $binding.Label }).Count -eq 1) {
            PSReadLine\Remove-PSReadLineKeyHandler -Chord $binding.Chord -ErrorAction Stop
        } else { Write-Warning 'Key changed externally; preserved.' }
    }
    $script:FavoriteBinding = $null
}
function Get-ShelliumHistoryStats {
    [CmdletBinding()]
    param()
    $items = @(Get-History -Count 1000)
    $total = 0.0
    foreach ($item in $items) { $total += [Math]::Max(0,($item.EndExecutionTime-$item.StartExecutionTime).TotalMilliseconds) }
    [pscustomobject]@{ Commands=$items.Count; TotalMilliseconds=[Math]::Round($total,2); AverageMilliseconds=if ($items.Count) {[Math]::Round($total/$items.Count,2)} else {0}; Scope='Current session, last 1000 history entries' }
}
function Measure-ShelliumPrompt {
    [CmdletBinding()]
    param([ValidateRange(1,50)][int]$Samples=10)
    if (-not (Test-ShelliumOwnership)) { throw 'Enable-Shellium first.' }
    $values = @()
    for ($i=0; $i -lt $Samples; $i++) {
        $watch = [Diagnostics.Stopwatch]::StartNew()
        $null = & $script:Session.PromptHook
        $watch.Stop()
        $values += $watch.Elapsed.TotalMilliseconds
    }
    $ordered = @($values | Sort-Object)
    $p95 = [Math]::Max(0,[int][Math]::Ceiling($Samples*0.95)-1)
    [pscustomobject]@{ Samples=$Samples; FirstMs=[Math]::Round($values[0],2); P95Ms=[Math]::Round($ordered[$p95],2); MaxMs=[Math]::Round($ordered[-1],2) }
}
function Enable-ShelliumContextProfile {
    [CmdletBinding()]
    param([Parameter(Mandatory)][string]$RulesPath)
    if (-not (Test-ShelliumOwnership)) { throw 'Enable-Shellium first.' }
    $file = Get-Item -LiteralPath $RulesPath -ErrorAction Stop
    if ($file.PSIsContainer) { throw 'RulesPath must be a file.' }
    $script:RulesPath = $file.FullName
    $script:RuleCache = $null
}
function Disable-ShelliumContextProfile {
    $script:RulesPath = $null
    $script:RuleCache = $null
}
function Resolve-ShelliumContextSpec {
    param($State,[string]$Directory)
    if (-not $script:RulesPath -or $Directory.StartsWith('\\') -or $ExecutionContext.SessionState.Path.CurrentLocation.Provider.Name -ne 'FileSystem') { return $State.Spec }
    $now = [DateTime]::UtcNow
    if ($null -ne $script:RuleCache -and $script:RuleCache.Directory -eq $Directory -and ($now-$script:RuleCache.At).TotalSeconds -lt 3) { return $script:RuleCache.Spec }
    $spec = $State.Spec
    try {
        $argsForCli = @()
        if ($State.BaseProfile) { $argsForCli += @('--profile',$State.BaseProfile) }
        $argsForCli += @('theme','resolve',$State.Theme,'--context-rules',$script:RulesPath,'--directory',$Directory)
        if ($State.Ascii) { $argsForCli += '--ascii' }
        $raw = Invoke-ShelliumData $argsForCli 2>$null
        $candidate = ($raw -join [Environment]::NewLine) | ConvertFrom-Json -ErrorAction Stop
        Assert-ShelliumSpec $candidate
        $spec = $candidate
    } catch { $spec = $State.Spec }
    $script:RuleCache = @{Directory=$Directory;At=$now;Spec=$spec}
    $spec
}

function Get-ShelliumCachedData {
    param($State, [string]$Kind, [string]$Directory, [bool]$SampleCpu = $false)
    $now = [DateTime]::UtcNow
    $cache = if ($Kind -eq 'context') { $script:ContextCache } else { $script:SystemCache }
    $ttl = if ($Kind -eq 'context') { 3 } else { 10 }
    if ($null -ne $cache -and $cache.Binary -eq $State.Binary -and
        ($Kind -ne 'context' -or $cache.Directory -eq $Directory) -and ($Kind -ne 'system' -or $cache.SampleCpu -eq $SampleCpu) -and
        ($now - $cache.At).TotalSeconds -lt $ttl) { return $cache.Value }
    $value = $null
    $saved = Get-Variable -Name LASTEXITCODE -Scope Global -ErrorAction SilentlyContinue
    if ($null -ne $saved) { $exitValue = $saved.Value }
    try {
        if ($Kind -eq 'context') {
            # Skip non-filesystem paths and obvious network paths.
            if ($ExecutionContext.SessionState.Path.CurrentLocation.Provider.Name -ne 'FileSystem' -or $Directory.StartsWith('\\')) { return }
            $raw = & $State.Binary context inspect --path $Directory --json 2>$null
        } else {
            if ($SampleCpu) { $raw = & $State.Binary system --cpu --json 2>$null }
            else { $raw = & $State.Binary system --json 2>$null }
        }
        if ($LASTEXITCODE -eq 0) { $value = ($raw -join [Environment]::NewLine) | ConvertFrom-Json -ErrorAction Stop }
    } catch {
        $value = $null
    } finally {
        if ($null -ne $saved) { Set-Variable -Name LASTEXITCODE -Scope Global -Value $exitValue }
        else { Remove-Variable -Name LASTEXITCODE -Scope Global -ErrorAction SilentlyContinue }
    }
    $entry = @{ Binary=$State.Binary; Directory=$Directory; At=$now; Value=$value; SampleCpu=$SampleCpu }
    if ($Kind -eq 'context') { $script:ContextCache = $entry } else { $script:SystemCache = $entry }
    return $value
}

function Get-ShelliumGlobalPrompt {
    Get-Command -Name prompt -CommandType Function -ErrorAction SilentlyContinue | Select-Object -First 1
}
function ConvertTo-ShelliumSafeText {
    param([string]$Text, [bool]$Ascii)
    $Text = $Text -replace '[\p{Cc}\u061c\u200e\u200f\u2028\u2029\u202a-\u202e\u2066-\u2069]', '?'
    if ($Ascii) { $Text = $Text -replace '[^\x20-\x7e]', '?' }
    if ($Text.Length -gt 256) {
        $length = 256
        if ([char]::IsHighSurrogate($Text[$length - 1])) { $length-- }
        $Text = $Text.Substring(0, $length)
    }
    $Text
}
function Format-ShelliumSegment {
    param([string]$Text, [string]$Color, [bool]$UseColor)
    if ($UseColor) {
        $esc = [char]27
        return "$esc[$($Color)m$Text$esc[0m"
    }
    $Text
}
function Test-ShelliumColor {
    param([string]$Color)
    if ($Color -eq 'Always') { return $true }
    if ($Color -eq 'Never') { return $false }
    if (Test-Path Env:NO_COLOR) { return $false }
    if ($env:TERM -eq 'dumb') { return $false }
    $property = $Host.UI.PSObject.Properties['SupportsVirtualTerminal']
    if ($null -ne $property) { return [bool]$property.Value }
    return $false
}
function Test-ShelliumOwnership {
    if ($null -eq $script:Session) { return $false }
    $current = Get-ShelliumGlobalPrompt
    return ($null -ne $current -and $current.ScriptBlock.ToString() -ceq $script:Session.Hook)
}
$script:PromptBody = {
    $previousSuccess = $?
    $previousNative = $global:LASTEXITCODE
    try {
        $state = $script:Session
        if ($null -eq $state) { return 'PS > ' }
        $parts = @()
        $directory = $ExecutionContext.SessionState.Path.CurrentLocation.Path
        $spec = Resolve-ShelliumContextSpec $state $directory
        $context = $null
        $system = $null
        if ($spec.segments -contains 'branch' -or $spec.segments -contains 'project') {
            $context = Get-ShelliumCachedData $state 'context' $directory
        }
        if ($spec.segments -contains 'ram' -or $spec.segments -contains 'battery' -or $spec.segments -contains 'admin' -or $spec.segments -contains 'cpu') {
            $system = Get-ShelliumCachedData $state 'system' $directory ($spec.segments -contains 'cpu')
        }
        foreach ($segment in $spec.segments) {
            $value = $null
            $index = 2
            switch ($segment) {
                'user' { $value = [Environment]::UserName; $index = 0 }
                'directory' { $value = $ExecutionContext.SessionState.Path.CurrentLocation.Path; $index = 1 }
                'host' { $value = [Environment]::MachineName }
                'time' { $value = [DateTime]::Now.ToString('HH:mm') }
                'date' { $value = [DateTime]::Now.ToString('yyyy-MM-dd') }
                'branch' { if ($context.branch) { $value = 'git:' + $context.branch } }
                'project' { if ($context.kinds) { $value = $context.kinds -join '+' } }
                'ram' {
                    if ($system.ram_total_bytes -gt 0 -and $null -ne $system.ram_available_bytes) {
                        $value = 'RAM {0:N1}/{1:N1} GiB' -f (($system.ram_total_bytes - $system.ram_available_bytes)/1GB),($system.ram_total_bytes/1GB)
                    }
                }
                'battery' { if ($null -ne $system.battery_percent) { $value = 'BAT ' + $system.battery_percent + '%' } }
                'admin' { if ($system.elevated -eq $true) { $value = 'ADMIN' } }
                'duration' {
                    $last = Get-History -Count 1 -ErrorAction SilentlyContinue
                    if ($null -ne $last) {
                        $ms = ($last.EndExecutionTime - $last.StartExecutionTime).TotalMilliseconds
                        if ($ms -ge 0) { $value = '{0:N0} ms' -f $ms }
                    }
                }
                'exit_code' { $value = if ($previousSuccess) { 'ok' } else { 'failed' } }
                'native_exit' { if ($null -ne $previousNative) { $value = 'native ' + $previousNative } }
                'cpu' { if ($null -ne $system.cpu_percent) { $value = 'CPU {0:N0}%' -f $system.cpu_percent } }
            }
            if ($null -eq $value -or $value -eq '') { continue }
            $safe = ConvertTo-ShelliumSafeText -Text $value -Ascii $spec.ascii
            $parts += Format-ShelliumSegment $safe $spec.codes[$index] $state.UseColor
        }
        $end = Format-ShelliumSegment $spec.marker $spec.codes[2] $state.UseColor
        $nested = '>' * [int]$NestedPromptLevel
        $boundary = if ($spec.layout -eq 'multi_line') { [Environment]::NewLine } else { ' ' }
        return ($parts -join $spec.separator) + $boundary + "$end$nested "
    } catch {
        return 'PS > '
    }
}
function Assert-ShelliumSpec {
    param($resolved)
        if ($resolved.schema_version -ne 1 -or
            $resolved.theme -cnotmatch '^[a-z][a-z0-9-]{0,47}$' -or
            $resolved.ascii -isnot [bool] -or
            $resolved.layout -cnotin @('single_line','multi_line') -or
            @($resolved.codes).Count -ne 3 -or
            @($resolved.segments).Count -lt 1 -or
            @($resolved.segments).Count -gt 14 -or
            $resolved.marker -isnot [string] -or $resolved.separator -isnot [string]) {
            throw 'Incompatible Shellium CLI response.'
        }
        foreach ($code in $resolved.codes) {
            if ($code -cnotmatch '^(?:3[0-79]|9[0-7]|38;2;[0-9]{1,3};[0-9]{1,3};[0-9]{1,3})$') {
                throw 'Invalid Shellium color response.'
            }
        }
        foreach ($segment in $resolved.segments) {
            if ($segment -cnotin @('user','directory','time','date','host','branch','project','ram','battery','admin','duration','exit_code','native_exit','cpu')) { throw 'Invalid segment response.' }
        }
        foreach ($literal in @($resolved.marker,$resolved.separator)) {
            if ($literal.Length -gt 32 -or $literal -match '[\p{Cc}\u061c\u200e\u200f\u2028\u2029\u202a-\u202e\u2066-\u2069]') {
                throw 'Invalid literal response.'
            }
        }
}
function Enable-Shellium {
    [CmdletBinding()]
    param(
        [ValidatePattern('^[a-z][a-z0-9-]{0,47}$')]
        [string]$Theme,
        [ValidateSet('Auto','Always','Never')]
        [string]$Color = 'Auto',
        [switch]$Ascii,
        [string]$ConfigPath,
        [ValidatePattern('^[a-z][a-z0-9-]{0,47}$')]
        [string]$Profile,
        [string]$BinaryPath
    )
    if ($null -ne $script:Session -and -not (Test-ShelliumOwnership)) {
        throw 'Shellium no longer owns the prompt. Disable-Shellium before enabling again.'
    }
    if ($BinaryPath) {
        $binary = Get-Item -LiteralPath $BinaryPath -ErrorAction Stop
        if ($binary.PSIsContainer -or $binary.Extension -ne '.exe') {
            throw 'BinaryPath must point to shellium.exe.'
        }
        $executable = $binary.FullName
    } else {
        $executable = (Get-Command shellium.exe -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
    }
    $arguments = @()
    $absoluteConfig = $null
    if ($ConfigPath) {
        $configuration = Get-Item -LiteralPath $ConfigPath -ErrorAction Stop
        if ($configuration.PSIsContainer) { throw 'ConfigPath must point to a file.' }
        $absoluteConfig = $configuration.FullName
        $arguments += @('--config', $absoluteConfig)
    }
    if ($Profile) { $arguments += @('--profile', $Profile) }
    $arguments += @('theme', 'resolve')
    if ($Theme) { $arguments += $Theme.ToLowerInvariant() }
    if ($Ascii) { $arguments += '--ascii' }

    $savedExit = Get-Variable -Name LASTEXITCODE -Scope Global -ErrorAction SilentlyContinue
    $hadExit = $null -ne $savedExit
    if ($hadExit) { $exitValue = $savedExit.Value }
    try {
        $raw = & $executable @arguments
        if ($LASTEXITCODE -ne 0) { throw 'Shellium could not resolve configuration.' }
        $resolved = ($raw -join [Environment]::NewLine) | ConvertFrom-Json -ErrorAction Stop
        Assert-ShelliumSpec $resolved
    } finally {
        if ($hadExit) { Set-Variable -Name LASTEXITCODE -Scope Global -Value $exitValue }
        else { Remove-Variable -Name LASTEXITCODE -Scope Global -ErrorAction SilentlyContinue }
    }
    $useColor = Test-ShelliumColor $Color
    if ($null -ne $script:Session) {
        $script:ContextCache = $null
        $script:SystemCache = $null
        $script:RuleCache = $null
        $script:Session.ConfigPath = $absoluteConfig
        $script:Session.BaseProfile = $Profile
        $script:Session.Binary = $executable
        $script:Session.Spec = $resolved
        $script:Session.Theme = [string]$resolved.theme
        $script:Session.Ascii = [bool]$resolved.ascii
        $script:Session.UseColor = $useColor
        return
    }
    $original = Get-ShelliumGlobalPrompt
    if ($null -ne $original -and $original.Options -ne [System.Management.Automation.ScopedItemOptions]::None) {
        throw 'The existing prompt has special scope or protection flags; Shellium will not replace it.'
    }
    $state = @{
        Original = $null
        HadOriginal = ($null -ne $original)
        Binary = $executable
        ConfigPath = $absoluteConfig
        BaseProfile = $Profile
        PromptHook = $null
        Spec = $resolved
        Theme = [string]$resolved.theme
        Ascii = [bool]$resolved.ascii
        UseColor = $useColor
        Hook = $null
    }
    if ($state.HadOriginal) { $state.Original = $original.ScriptBlock }
    # PowerShell 5.1 can return different ScriptBlock instances for the same function.
    # Bind a unique textual marker to this module's session state instead.
    $marker = [guid]::NewGuid().ToString('N')
    $body = "# Shellium session $marker" + [Environment]::NewLine + $script:PromptBody.ToString()
    $hook = $script:Module.NewBoundScriptBlock([scriptblock]::Create($body))
    Set-Item -LiteralPath 'Function:global:prompt' -Value $hook -ErrorAction Stop
    $state.Hook = $hook.ToString()
    $state.PromptHook = $hook
    $script:RuleCache = $null
    $script:ContextCache = $null
    $script:SystemCache = $null
    $script:Session = $state
}
function Disable-Shellium {
    [CmdletBinding()]
    param()
    Disable-ShelliumContextProfile
    if ($null -eq $script:Session) { return }
    if (-not (Test-ShelliumOwnership)) {
        $script:Session = $null
        Write-Warning 'Prompt was changed externally; the current prompt was preserved.'
        return
    }
    if ($script:Session.HadOriginal) {
        Set-Item -LiteralPath 'Function:global:prompt' -Value $script:Session.Original -ErrorAction Stop
    } else {
        Remove-Item -LiteralPath 'Function:global:prompt' -ErrorAction Stop
    }
    $script:Session = $null
}
function Update-ShelliumContext {
    [CmdletBinding()]
    param()
    $script:RuleCache = $null
    $script:ContextCache = $null
    $script:SystemCache = $null
}
function Get-ShelliumSession {
    [CmdletBinding()]
    param()
    $active = Test-ShelliumOwnership
    $theme = $null
    $ascii = $false
    $color = $false
    if ($active) {
        $theme = $script:Session.Theme
        $ascii = $script:Session.Ascii
        $color = $script:Session.UseColor
    }
    [pscustomobject]@{ Active = $active; Theme = $theme; Ascii = $ascii; Color = $color }
}
$ExecutionContext.SessionState.Module.OnRemove = { try { Disable-ShelliumFavoriteKey } finally { try { Disable-ShelliumSmart } finally { Disable-Shellium } } }
Export-ModuleMember -Function Enable-Shellium, Disable-Shellium, Get-ShelliumSession, Update-ShelliumContext, Jump-Shellium, Save-ShelliumBookmark, Get-ShelliumFavorite, Invoke-ShelliumAlias, Enable-ShelliumSmart, Disable-ShelliumSmart, Get-ShelliumSmartStatus, Get-ShelliumHistoryStats, Measure-ShelliumPrompt, Enable-ShelliumContextProfile, Disable-ShelliumContextProfile, Get-ShelliumBookmark, Insert-ShelliumFavorite, Enable-ShelliumFavoriteKey, Disable-ShelliumFavoriteKey
