# UTF-8 BOM source for Windows PowerShell 5.1.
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
    Update-ShelliumContext
}
function Disable-ShelliumContextProfile {
    $script:RulesPath = $null
    Update-ShelliumContext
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
    Disable-ShelliumPresentation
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

# Optional interactive presentation and editing layer. No arbitrary command interception.
$script:ExperienceKeys = @()
$script:ProgressEnabled = $true

function Enable-ShelliumKeys {
    [CmdletBinding()]
    param([ValidateSet('smart','complete','native')][string]$TabMode='smart')
    if ($script:ExperienceKeys.Count) { return }
    if (-not (Get-Module PSReadLine)) { Write-Warning 'PSReadLine is not loaded.'; return }
    $get = Get-Command PSReadLine\Get-PSReadLineKeyHandler -ErrorAction Stop
    if (-not $get.Parameters.ContainsKey('Chord')) { Write-Warning 'Update PSReadLine to configure Shellium keys.'; return }
    $mode = (PSReadLine\Get-PSReadLineOption).EditMode.ToString()
    if ($mode -eq 'Vi') { Write-Warning 'Shellium keys do not modify Vi mode.'; return }
    $available = @(PSReadLine\Get-PSReadLineKeyHandler -Bound -Unbound | ForEach-Object Function)
    $plans = @(
        @{Chord='Ctrl+a'; Target='SelectAll'; Allowed=@('BeginningOfLine','SelectAll')},
        @{Chord='Tab'; Target='AcceptSuggestion'; Allowed=@('TabCompleteNext','Complete','MenuComplete','AcceptSuggestion')},
        @{Chord='Ctrl+Spacebar'; Target='MenuComplete'; Allowed=@('MenuComplete','PossibleCompletions')},
        @{Chord='Ctrl+l'; Target='ClearScreen'; Allowed=@('ClearScreen')},
        @{Chord='Ctrl+r'; Target='ReverseSearchHistory'; Allowed=@('ReverseSearchHistory')}
    )
    foreach ($plan in $plans) {
        if ($plan.Chord -eq 'Tab') {
            if ($TabMode -eq 'native') { continue }
            if ($TabMode -eq 'complete') { $plan.Target='TabCompleteNext' }
        }
        if ($available -notcontains $plan.Target) { continue }
        $old = @(PSReadLine\Get-PSReadLineKeyHandler -Chord $plan.Chord -ErrorAction SilentlyContinue | Where-Object { $_.Function -and $_.Function -ne 'Unbound' })
        if ($old.Count -gt 1 -or ($old.Count -eq 1 -and $plan.Allowed -notcontains $old[0].Function)) {
            Write-Warning "Shellium preserved custom key $($plan.Chord)."; continue
        }
        $before = if ($old.Count) { [string]$old[0].Function } else { $null }
        if ($before -eq $plan.Target -and ($plan.Chord -ne 'Tab' -or $TabMode -ne 'smart')) { continue }
        $applied=$plan.Target
        if ($plan.Chord -eq 'Tab' -and $TabMode -eq 'smart') {
            $applied='ShelliumTab_'+[guid]::NewGuid().ToString('N')
            $handler={
                param($key,$arg)
                $line=''; $cursor=0
                [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$line,[ref]$cursor)
                [Microsoft.PowerShell.PSConsoleReadLine]::AcceptSuggestion($key,$arg)
                $after=''; $afterCursor=0
                [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$after,[ref]$afterCursor)
                if ($line -ceq $after -and $cursor -eq $afterCursor) {
                    [Microsoft.PowerShell.PSConsoleReadLine]::TabCompleteNext($key,$arg)
                }
            }
            PSReadLine\Set-PSReadLineKeyHandler -Chord Tab -ScriptBlock $handler -BriefDescription $applied -Description 'Accept prediction or complete normally' -ErrorAction Stop
        } else {
            PSReadLine\Set-PSReadLineKeyHandler -Chord $plan.Chord -Function $plan.Target -ErrorAction Stop
        }
        $script:ExperienceKeys += @{Chord=$plan.Chord;Before=$before;Applied=$applied;Mode=$mode}
    }
}
function Disable-ShelliumKeys {
    [CmdletBinding()]
    param()
    if (-not $script:ExperienceKeys.Count) { return }
    if (-not (Get-Module PSReadLine)) { $script:ExperienceKeys=@(); return }
    $mode = (PSReadLine\Get-PSReadLineOption).EditMode.ToString()
    if (@($script:ExperienceKeys | Where-Object Mode -ne $mode).Count) { throw 'Restore the original PSReadLine edit mode before disabling Shellium keys.' }
    foreach ($item in $script:ExperienceKeys) {
        $current = @(PSReadLine\Get-PSReadLineKeyHandler -Chord $item.Chord -ErrorAction SilentlyContinue | Where-Object { $_.Function -eq $item.Applied })
        if ($current.Count -ne 1) { Write-Warning "Key $($item.Chord) changed externally; preserved."; continue }
        if ($item.Before) { PSReadLine\Set-PSReadLineKeyHandler -Chord $item.Chord -Function $item.Before -ErrorAction Stop }
        else { PSReadLine\Remove-PSReadLineKeyHandler -Chord $item.Chord -ErrorAction Stop }
    }
    $script:ExperienceKeys=@()
}
function Get-ShelliumKeys {
    [CmdletBinding()]
    param()
    if (Get-Module PSReadLine) { PSReadLine\Get-PSReadLineKeyHandler | Where-Object { $_.Key -in @('Ctrl+a','Tab','Ctrl+Spacebar','Ctrl+l','Ctrl+r','RightArrow','Shift+Tab') } }
}
function Write-ShelliumLabel {
    param([string]$Name,[object]$Value)
    $safe=ConvertTo-ShelliumSafeText ([string]$Value) $false
    Write-ShelliumPaint ('  {0,-18}' -f $Name) DarkCyan -NoNewline
    Write-Host " $safe"
}
function Write-ShelliumSection {
    param([string]$Name)
    Write-Host ""
    Write-ShelliumPaint ("  [ {0} ]" -f $Name) Magenta
}
function Show-ShelliumSystemInfo {
    [CmdletBinding()]
    param([switch]$NoAnimation,[switch]$AsObject)
    $oldProgress=$ProgressPreference
    $animate=(-not $NoAnimation -and -not $AsObject -and $script:ProgressEnabled -and $script:PresentationStyle -ne 'mono' -and -not [Console]::IsOutputRedirected)
    if (-not $animate) { $ProgressPreference='SilentlyContinue' }
    try {
        Write-Progress -Id 451 -Activity 'Shellium | Системная информация' -Status 'Операционная система' -PercentComplete 10
        $os=Get-CimInstance -ClassName Win32_OperatingSystem -OperationTimeoutSec 8 -ErrorAction Stop
        Write-Progress -Id 451 -Activity 'Shellium | Системная информация' -Status 'Оборудование' -PercentComplete 40
        $cs=Get-CimInstance -ClassName Win32_ComputerSystem -OperationTimeoutSec 8 -ErrorAction Stop
        $cpu=Get-CimInstance -ClassName Win32_Processor -OperationTimeoutSec 8 -ErrorAction Stop | Select-Object -First 1
        $bios=Get-CimInstance -ClassName Win32_BIOS -OperationTimeoutSec 8 -ErrorAction Stop | Select-Object -First 1
        Write-Progress -Id 451 -Activity 'Shellium | Системная информация' -Status 'Обновления Windows' -PercentComplete 75
        $fixes=@()
        $updatesKnown=$true
        try { $fixes=@(Get-CimInstance -ClassName Win32_QuickFixEngineering -OperationTimeoutSec 8 -ErrorAction Stop | Select-Object -ExpandProperty HotFixID | Sort-Object -Unique) } catch { $updatesKnown=$false }
        $up=(Get-Date)-$os.LastBootUpTime
        $total=[double]$os.TotalVisibleMemorySize
        $free=[double]$os.FreePhysicalMemory
        $percent=if ($total -gt 0) { [int][Math]::Round([Math]::Min(100,[Math]::Max(0,100*($total-$free)/$total))) } else { 0 }
        $data=[pscustomobject]@{ OS=$os.Caption; Version=$os.Version; Build=$os.BuildNumber; Installed=$os.InstallDate; Boot=$os.LastBootUpTime; Uptime=$up; TimeZone=(Get-TimeZone).DisplayName; Manufacturer=$cs.Manufacturer; Model=$cs.Model; CPU=$cpu.Name; ClockMHz=$cpu.MaxClockSpeed; BIOS=$bios.SMBIOSBIOSVersion; BIOSDate=$bios.ReleaseDate; TotalMiB=[Math]::Round($total/1024); FreeMiB=[Math]::Round($free/1024); UsedPercent=$percent; HotFixes=$fixes; UpdatesKnown=$updatesKnown }
    } finally { Write-Progress -Id 451 -Activity 'Shellium' -Completed; $ProgressPreference=$oldProgress }
    if ($AsObject) { return $data }
    Write-ShelliumTitle "СИСТЕМНАЯ ИНФОРМАЦИЯ"
    Write-ShelliumSection 'ОПЕРАЦИОННАЯ СИСТЕМА'
    Write-ShelliumLabel 'ОС' $data.OS
    Write-ShelliumLabel 'Версия' "$($data.Version) / $($data.Build)"
    Write-ShelliumLabel 'Установлена' $data.Installed
    Write-ShelliumLabel 'Загрузка' $data.Boot
    Write-ShelliumLabel 'Аптайм' ('{0}д {1}ч {2}м' -f $up.Days,$up.Hours,$up.Minutes)
    Write-ShelliumLabel 'Часовой пояс' $data.TimeZone
    Write-ShelliumSection 'ОБОРУДОВАНИЕ'
    Write-ShelliumLabel 'Производитель' $data.Manufacturer
    Write-ShelliumLabel 'Модель' $data.Model
    Write-ShelliumLabel 'Процессор' "$($data.CPU) / $($data.ClockMHz) MHz"
    Write-ShelliumLabel 'BIOS' "$($data.BIOS) / $($data.BIOSDate)"
    Write-ShelliumLabel 'Память' "$($data.TotalMiB) MiB, свободно $($data.FreeMiB) MiB"
    Write-ShelliumGauge RAM $percent
    Write-ShelliumSection 'ОБНОВЛЕНИЯ WINDOWS'
    if ($updatesKnown) { Write-ShelliumPaint ('  ' + (ConvertTo-ShelliumSafeText ($fixes -join ' | ') $false)) Yellow }
    else { Write-ShelliumPaint '  Данные недоступны.' DarkGray }
    Write-ShelliumPaint '  Полный оригинальный отчёт: systeminfo.exe' DarkGray
    Write-Host ""
}
function Show-ShelliumDirectory {
    [CmdletBinding()]
    param([string]$Path='.',[switch]$Force)
    $items=@(Get-ChildItem -LiteralPath $Path -Force:$Force -ErrorAction Stop)
    Write-ShelliumTitle ('ФАЙЛЫ / ' + (ConvertTo-ShelliumSafeText $Path $false))
    foreach ($item in $items) {
        $type=if ($item.PSIsContainer) {'DIR '} else {'FILE'}
        $color=if ($item.PSIsContainer) {'Cyan'} else {'White'}
        $name=ConvertTo-ShelliumSafeText $item.Name $false
        $size=if ($item.PSIsContainer) {'-'} else { '{0:N0} B' -f $item.Length }
        Write-ShelliumPaint ('  {0}  {1,14}  {2}' -f $type,$size,$name) $color
    }
    Write-ShelliumPaint ('  Всего: {0}' -f $items.Count) DarkGray
}
function Invoke-ShelliumCmd {
    [CmdletBinding()]
    param([Parameter(Mandatory)][string]$Command)
    # Explicit user-provided command only. No automatic fallback or retry.
    $native=Join-Path ([Environment]::SystemDirectory) 'cmd.exe'
    & $native /d /c $Command
}
function Open-ShelliumStudio {
    [CmdletBinding()]
    param()
    if ($null -eq $script:Session) { throw 'Enable-Shellium first.' }
    $cliArgs=@()
    if ($script:Session.ConfigPath) { $cliArgs+=@('--config',$script:Session.ConfigPath) }
    $cliArgs+='studio'
    & $script:Session.Binary @cliArgs
}

# Shared presentation primitives. Explicit reports use objects, not localized
# native command output. No delays are inserted to imitate progress.
$script:PresentationStyle='modern'
function Set-ShelliumPresentationStyle {
    [CmdletBinding()]
    param([ValidateSet('modern','minimal','mono')][string]$Style='modern',[switch]$NoAnimation)
    $script:PresentationStyle=$Style
    $script:ProgressEnabled=-not $NoAnimation
}
function Get-ShelliumPresentationStatus {
    [CmdletBinding()]
    param()
    [pscustomobject]@{ Style=$script:PresentationStyle; Animation=$script:ProgressEnabled; Active=$script:PresentationActive; Routing=[bool]$script:RoutingBinding; Commands=@('systeminfo','ipconfig','tasklist','dir'); Version='1.0.0-rc.4' }
}
function Write-ShelliumPaint {
    param([string]$Text,[ConsoleColor]$Color='White',[switch]$NoNewline)
    if ($script:PresentationStyle -eq 'mono' -or ($null -ne $script:Session -and -not $script:Session.UseColor)) {
        Write-Host $Text -NoNewline:$NoNewline
    } else { Write-Host $Text -ForegroundColor $Color -NoNewline:$NoNewline }
}
function Write-ShelliumTitle {
    param([string]$Title)
    Write-Host ''
    Write-ShelliumPaint "  SHELLIUM / $Title" Cyan
    if ($script:PresentationStyle -eq 'modern') { Write-ShelliumPaint ('  '+('─'*48)) DarkGray }
}
function Write-ShelliumProgress {
    param([int]$Id,[string]$Activity,[string]$Status,[int]$Percent,[switch]$Completed)
    if ($script:ProgressEnabled -and $script:PresentationStyle -ne 'mono' -and -not [Console]::IsOutputRedirected) {
        if ($Completed) { Write-Progress -Id $Id -Activity $Activity -Completed }
        else { Write-Progress -Id $Id -Activity $Activity -Status $Status -PercentComplete $Percent }
    }
}
function Write-ShelliumGauge {
    param([string]$Label,[double]$Percent)
    $p=[Math]::Min(100,[Math]::Max(0,$Percent))
    $count=[int][Math]::Round($p/5)
    $color=if ($p -ge 90) {'Red'} elseif ($p -ge 75) {'Yellow'} else {'Green'}
    if ($script:PresentationStyle -eq 'modern') {
        Write-ShelliumPaint ('  {0,-8} [{1}{2}] {3:N1}%' -f $Label,('█'*$count),('░'*(20-$count)),$p) $color
    } else { Write-ShelliumPaint ('  {0,-8} {1:N1}%' -f $Label,$p) $color }
}
function Show-ShelliumNetwork {
    [CmdletBinding()]
    param([switch]$AsObject)
    $id=452
    try {
        if (-not $AsObject) { Write-ShelliumProgress $id 'Shellium | Сеть' 'Чтение адаптеров' 30 }
        $items=@(Get-CimInstance Win32_NetworkAdapterConfiguration -Filter 'IPEnabled = TRUE' -OperationTimeoutSec 8 -ErrorAction Stop | ForEach-Object {
            [pscustomobject]@{ Name=$_.Description; Index=$_.InterfaceIndex; Addresses=@($_.IPAddress); Gateway=@($_.DefaultIPGateway); DHCP=$_.DHCPEnabled }
        })
    } finally { if (-not $AsObject) { Write-ShelliumProgress $id 'Shellium | Сеть' '' 100 -Completed } }
    if ($AsObject) { return $items }
    Write-ShelliumTitle 'СЕТЕВЫЕ ПОДКЛЮЧЕНИЯ'
    foreach ($item in $items) {
        Write-ShelliumSection (ConvertTo-ShelliumSafeText $item.Name $false)
        Write-ShelliumLabel 'IP' ($item.Addresses -join ', ')
        Write-ShelliumLabel 'Шлюз' ($item.Gateway -join ', ')
        Write-ShelliumLabel 'DHCP' $(if ($item.DHCP) {'Да'} else {'Нет'})
    }
    Write-ShelliumPaint ('  Активных конфигураций: '+$items.Count) DarkGray
}
function Show-ShelliumProcesses {
    [CmdletBinding()]
    param([ValidateRange(1,500)][int]$Top=20,[switch]$AsObject)
    $items=@(Get-Process -ErrorAction SilentlyContinue | Sort-Object WorkingSet64 -Descending | Select-Object -First $Top | ForEach-Object {
        [pscustomobject]@{ Id=$_.Id; Name=$_.ProcessName; MemoryMiB=[Math]::Round($_.WorkingSet64/1MB,1); CpuSeconds=$_.CPU }
    })
    if ($AsObject) { return $items }
    Write-ShelliumTitle "ПРОЦЕССЫ / TOP $Top ПО ПАМЯТИ"
    Write-ShelliumPaint ('  {0,7}  {1,12}  {2}' -f 'PID','RAM MiB','Имя') DarkCyan
    foreach ($item in $items) {
        Write-ShelliumPaint ('  {0,7}  {1,12:N1}  {2}' -f $item.Id,$item.MemoryMiB,(ConvertTo-ShelliumSafeText $item.Name $false)) $(if ($item.MemoryMiB -ge 512) {'Yellow'} else {'White'})
    }
    Write-ShelliumPaint '  Полный список: tasklist.exe' DarkGray
}

# Animate only while an actual operation is pending. Use the host progress
# channel; never emit cursor escapes or sleep just for visual effects.
function Write-ShelliumActivity {
    param([int]$Id,[string]$Activity,[int]$Frame,[double]$Seconds,[switch]$Completed)
    if (-not $script:ProgressEnabled -or $script:PresentationStyle -eq 'mono' -or [Console]::IsOutputRedirected) { return }
    if ($Completed) { Write-Progress -Id $Id -Activity $Activity -Completed; return }
    $frames=@('|','/','-','\')
    Write-Progress -Id $Id -Activity $Activity -Status ('{0}  {1:N1} s' -f $frames[$Frame%4],$Seconds)
}
function Show-ShelliumTree {
    [CmdletBinding()]
    param([string]$Path='.',[ValidateRange(0,8)][int]$Depth=2,[ValidateRange(1,2000)][int]$Limit=200,[switch]$Force,[switch]$AsObject)
    $root=Get-Item -LiteralPath $Path -ErrorAction Stop
    if (-not $root.PSIsContainer -or $root.PSProvider.Name -ne 'FileSystem') { throw 'Filesystem directory required.' }
    if ($root.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Tree root cannot be a reparse point.' }
    $state=@{Remaining=$Limit;Truncated=$false}
    function Read-Tree($Directory,[int]$Level) {
        if ($Level -gt $Depth) { return }
        try {
            Get-ChildItem -LiteralPath $Directory -Force:$Force -ErrorAction Stop | ForEach-Object {
                if ($state.Remaining -le 0) { $state.Truncated=$true; return }
                $state.Remaining--
                $link=[bool]($_.Attributes -band [IO.FileAttributes]::ReparsePoint)
                [pscustomobject]@{Name=$_.Name;Depth=$Level;Directory=$_.PSIsContainer;Link=$link;Length=$(if ($_.PSIsContainer) {$null} else {$_.Length})}
                if ($_.PSIsContainer -and -not $link -and $Level -lt $Depth -and $state.Remaining -gt 0) { Read-Tree $_.FullName ($Level+1) }
                elseif ($_.PSIsContainer -and -not $link -and $Level -lt $Depth -and $state.Remaining -le 0) { $state.Truncated=$true }
            }
        } catch { Write-Warning 'A directory could not be enumerated.' }
    }
    $items=@(Read-Tree $root.FullName 0)
    if ($AsObject) { return $items }
    Write-ShelliumTitle ('ДЕРЕВО / '+(ConvertTo-ShelliumSafeText $root.Name $false))
    foreach ($item in $items) {
        $kind=if ($item.Link) {'LINK'} elseif ($item.Directory) {'DIR '} else {'FILE'}
        $color=if ($item.Link) {'Yellow'} elseif ($item.Directory) {'Cyan'} else {'White'}
        Write-ShelliumPaint ('  '+('  '*$item.Depth)+$kind+'  '+(ConvertTo-ShelliumSafeText $item.Name $false)) $color
    }
    Write-ShelliumPaint ('  Показано: '+$items.Count) DarkGray
    if ($state.Truncated) { Write-ShelliumPaint '  Достигнут предел элементов.' Yellow }
}
function Invoke-ShelliumBuild {
    [CmdletBinding()]
    param([switch]$Release)
    # A fixed Cargo build, explicitly requested. Native stdout/stderr stream
    # directly to the host; no shell evaluation, no output buffering.
    $cargo=Get-Command cargo.exe -CommandType Application -ErrorAction Stop | Select-Object -First 1
    $location=Get-Location
    if ($location.Provider.Name -ne 'FileSystem') { throw 'Filesystem project required.' }
    $argsForCargo=@('build')
    if ($Release) { $argsForCargo+='--release' }
    Write-ShelliumTitle ('CARGO / '+($argsForCargo -join ' '))
    $watch=[Diagnostics.Stopwatch]::StartNew()
    try {
        & $cargo.Source @argsForCargo
        $code=$LASTEXITCODE
    } finally { $watch.Stop() }
    if ($code -eq 0) { Write-ShelliumPaint ('  OK / {0:N2} s' -f $watch.Elapsed.TotalSeconds) Green }
    else { Write-ShelliumPaint ('  ERROR / exit {0} / {1:N2} s' -f $code,$watch.Elapsed.TotalSeconds) Red }
    $global:LASTEXITCODE=$code
}

function Show-ShelliumPing {
    [CmdletBinding()]
    param([Parameter(Mandatory)][ValidatePattern('^[a-zA-Z0-9][a-zA-Z0-9.:%_-]{0,252}$')][string]$ComputerName,
        [ValidateRange(1,10)][int]$Count=4,[switch]$AsObject)
    $client=New-Object System.Net.NetworkInformation.Ping
    $samples=@()
    try {
        if (-not $AsObject) { Write-ShelliumTitle ('PING / '+$ComputerName) }
        for ($i=1;$i -le $Count;$i++) {
            if (-not $AsObject) { Write-ShelliumProgress 453 'Shellium | Ping' "$i / $Count" ([int](100*($i-1)/$Count)) }
            try {
                $task=$client.SendPingAsync($ComputerName,1500)
                $watch=[Diagnostics.Stopwatch]::StartNew()
                $frame=0
                try {
                    while (-not $task.IsCompleted) {
                        if (-not $AsObject) { Write-ShelliumActivity 454 "Shellium | Ping $i / $Count" $frame $watch.Elapsed.TotalSeconds }
                        $frame++
                        $null=$task.Wait(120)
                    }
                    $reply=$task.GetAwaiter().GetResult()
                } finally {
                    $watch.Stop()
                    if (-not $AsObject) { Write-ShelliumActivity 454 'Shellium | Ping' 0 0 -Completed }
                }
                $ok=$reply.Status -eq [System.Net.NetworkInformation.IPStatus]::Success
                $item=[pscustomobject]@{ Sequence=$i; Success=$ok; Status=$reply.Status.ToString(); Milliseconds=$(if ($ok) {$reply.RoundtripTime} else {$null}) }
            } catch { $item=[pscustomobject]@{ Sequence=$i; Success=$false; Status='Error'; Milliseconds=$null } }
            $samples+=$item
            if (-not $AsObject) {
                if ($item.Success) { Write-ShelliumPaint ("  [$i/$Count] OK  $($item.Milliseconds) ms") Green }
                else { Write-ShelliumPaint ("  [$i/$Count] $($item.Status)") Yellow }
            }
        }
    } finally {
        $client.Dispose()
        if (-not $AsObject) { Write-ShelliumProgress 453 'Shellium | Ping' '' 100 -Completed }
    }
    if ($AsObject) { return $samples }
    $success=@($samples | Where-Object Success)
    Write-ShelliumGauge 'Потери' (100*($Count-$success.Count)/$Count)
    if ($success.Count) { Write-ShelliumLabel 'Среднее, мс' ([Math]::Round(($success | Measure-Object Milliseconds -Average).Average,1)) }
}
function Show-ShelliumGitStatus {
    [CmdletBinding()]
    param([string]$Path='.',[switch]$Trusted)
    if (-not $Trusted) { throw 'Use -Trusted only in a repository you trust.' }
    $git=Get-Command git.exe -CommandType Application -ErrorAction Stop | Select-Object -First 1
    $directory=(Get-Item -LiteralPath $Path -ErrorAction Stop).FullName
    $saved=Get-Variable LASTEXITCODE -Scope Global -ErrorAction SilentlyContinue
    if ($null -ne $saved) { $savedValue=$saved.Value }
    try {
        $lines=@(& $git.Source -C $directory -c core.fsmonitor=false -c core.hooksPath=/dev/null status --short --branch --untracked-files=normal)
        if ($LASTEXITCODE -ne 0) { throw 'Git status failed.' }
    } finally {
        if ($null -ne $saved) { Set-Variable LASTEXITCODE -Scope Global -Value $savedValue }
        else { Remove-Variable LASTEXITCODE -Scope Global -ErrorAction SilentlyContinue }
    }
    Write-ShelliumTitle 'GIT / СОСТОЯНИЕ'
    foreach ($line in $lines) {
        $safe=ConvertTo-ShelliumSafeText $line $false
        $color=if ($line.StartsWith('##')) {'Cyan'} elseif ($line.StartsWith('??')) {'Yellow'} elseif ($line.StartsWith(' D') -or $line.StartsWith('D ')) {'Red'} else {'Green'}
        Write-ShelliumPaint "  $safe" $color
    }
    Write-ShelliumPaint '  Оригинал: git status' DarkGray
}

# Interactive routing never shadows native commands. Exact known input lines
# are translated only when the user presses Enter in PSReadLine.
$script:RoutingBinding=$null
$script:CliPath=$null
$script:PresentationActive=$false
$script:RoutingRequested=$true
function Show-ShelliumVolumes {
    [CmdletBinding()]
    param([switch]$AsObject)
    $items=@(Get-CimInstance Win32_LogicalDisk -Filter 'DriveType = 3' -OperationTimeoutSec 8 -ErrorAction Stop | ForEach-Object {
        $total=[double]$_.Size
        $free=[double]$_.FreeSpace
        [pscustomobject]@{ Drive=$_.DeviceID; Label=$_.VolumeName; FileSystem=$_.FileSystem; TotalGiB=[Math]::Round($total/1GB,2); FreeGiB=[Math]::Round($free/1GB,2); UsedPercent=$(if ($total -gt 0) {100*($total-$free)/$total} else {0}) }
    })
    if ($AsObject) { return $items }
    Write-ShelliumTitle 'ЛОКАЛЬНЫЕ ДИСКИ'
    foreach ($item in $items) {
        Write-ShelliumSection (ConvertTo-ShelliumSafeText ("$($item.Drive) $($item.Label)") $false)
        Write-ShelliumLabel 'Файловая система' $item.FileSystem
        Write-ShelliumLabel 'Свободно' "$($item.FreeGiB) / $($item.TotalGiB) GiB"
        Write-ShelliumGauge 'Занято' $item.UsedPercent
    }
}
function Get-ShelliumKeyPreferences {
    [CmdletBinding()]
    param()
    $raw=Invoke-ShelliumData @('visual','show')
    $v=($raw -join [Environment]::NewLine)|ConvertFrom-Json -ErrorAction Stop
    [pscustomobject]@{ Enabled=$v.keys; Tab=$v.tab; Routing=$v.routing; EditorKeys=@($script:ExperienceKeys|ForEach-Object Chord); RoutingActive=[bool]$script:RoutingBinding }
}

function Get-ShelliumHealth {
    [CmdletBinding()]
    param()
    if (-not (Test-ShelliumOwnership)) { throw 'Enable-Shellium first.' }
    $raw=Invoke-ShelliumData @('health','--json')
    $report=($raw -join [Environment]::NewLine)|ConvertFrom-Json -ErrorAction Stop
    if ($report.schema_version -ne 1 -or $report.healthy -isnot [bool] -or $report.version -isnot [string]) { throw 'Invalid Shellium health report.' }
    $report
}
function Get-ShelliumExtensions {
    [CmdletBinding()]
    param()
    $raw=Invoke-ShelliumData @('plugin','list','--json')
    $entries=($raw -join [Environment]::NewLine)|ConvertFrom-Json -ErrorAction Stop
    foreach ($entry in $entries) { if ($null -ne $entry) { $entry } }
}
function Find-ShelliumCommand {
    [CmdletBinding()]
    param([string]$Query='')
    $arguments=@('palette','--json')
    if ($Query) { $arguments+=@('--',$Query) }
    $raw=Invoke-ShelliumData $arguments
    ($raw -join [Environment]::NewLine)|ConvertFrom-Json -ErrorAction Stop
}
function Get-ShelliumShellHint {
    [CmdletBinding()]
    param([Parameter(Mandatory)][string]$Line,[ValidateSet('powershell','cmd')][string]$Shell='powershell')
    # CLI input is data; do not invoke the inspected text.
    $raw=Invoke-ShelliumData @('route','inspect','--shell',$Shell,'--',$Line)
    ($raw -join [Environment]::NewLine)|ConvertFrom-Json -ErrorAction Stop
}
function Show-ShelliumError {
    [CmdletBinding()]
    param([System.Management.Automation.ErrorRecord]$Record)
    if (-not $Record) {
        if ($global:Error.Count -eq 0) { Write-ShelliumPaint '  Нет сохранённых ошибок.' DarkGray; return }
        $Record=$global:Error[0]
    }
    Write-ShelliumTitle 'ПОСЛЕДНЯЯ ОШИБКА'
    Write-ShelliumPaint ('  '+(ConvertTo-ShelliumSafeText $Record.Exception.Message $false)) Red
    Write-ShelliumLabel 'Категория' $Record.CategoryInfo.Category
    Write-ShelliumLabel 'Идентификатор' $Record.FullyQualifiedErrorId
    if ($Record.InvocationInfo.MyCommand) { Write-ShelliumLabel 'Команда' $Record.InvocationInfo.MyCommand.Name }
    Write-ShelliumPaint '  Исходная запись: $Error[0]' DarkGray
}

function Resolve-ShelliumPresentationCommand {
    [CmdletBinding()]
    param([AllowEmptyString()][string]$Line)
    switch -Regex ($Line) {
        '^\s*systeminfo\s*$' { return 'Show-ShelliumSystemInfo' }
        '^\s*ipconfig\s*$' { return 'Show-ShelliumNetwork' }
        '^\s*tasklist\s*$' { return 'Show-ShelliumProcesses' }
        '^\s*dir\s*$' { return 'Show-ShelliumDirectory' }
        default { return $Line }
    }
}
function Enable-ShelliumRouting {
    if ($script:RoutingBinding -or -not (Get-Module PSReadLine)) { return }
    $getter=Get-Command PSReadLine\Get-PSReadLineKeyHandler -ErrorAction Stop
    if (-not $getter.Parameters.ContainsKey('Chord')) { return }
    $mode=(PSReadLine\Get-PSReadLineOption).EditMode.ToString()
    if ($mode -eq 'Vi') { return }
    $old=@(PSReadLine\Get-PSReadLineKeyHandler -Chord Enter -ErrorAction SilentlyContinue)
    if ($old.Count -ne 1 -or $old[0].Function -ne 'AcceptLine') { Write-Warning 'Custom Enter binding preserved.'; return }
    $label='ShelliumRoute_'+[guid]::NewGuid().ToString('N')
    $handler={
        param($key,$arg)
        $line='';$cursor=0
        [Microsoft.PowerShell.PSConsoleReadLine]::GetBufferState([ref]$line,[ref]$cursor)
        $replacement=Shellium\Resolve-ShelliumPresentationCommand -Line $line
        if ($replacement -cne $line) {
            # Respect user commands that shadow these native names. dir is the
            # standard Get-ChildItem alias; custom dir aliases are preserved.
            $name=$line.Trim()
            $command=Get-Command $name -ErrorAction SilentlyContinue | Select-Object -First 1
            $safe=($command.CommandType -eq 'Application' -and $command.Name -ieq ($name+'.exe')) -or
                  ($name -ieq 'dir' -and $command.CommandType -eq 'Alias' -and $command.Definition -eq 'Get-ChildItem')
            if ($safe) { [Microsoft.PowerShell.PSConsoleReadLine]::Replace(0,$line.Length,('Shellium\'+$replacement)) }
        }
        [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($key,$arg)
    }
    PSReadLine\Set-PSReadLineKeyHandler -Chord Enter -ScriptBlock $handler -BriefDescription $label -Description 'Format known standalone reports' -ErrorAction Stop
    $script:RoutingBinding=@{Label=$label;Mode=$mode}
}
function Disable-ShelliumRouting {
    if (-not $script:RoutingBinding) { return }
    if (Get-Module PSReadLine) {
        if ((PSReadLine\Get-PSReadLineOption).EditMode.ToString() -ne $script:RoutingBinding.Mode) { throw 'Restore the original PSReadLine edit mode before disabling routing.' }
        $old=@(PSReadLine\Get-PSReadLineKeyHandler -Chord Enter -ErrorAction SilentlyContinue)
        if ($old.Count -eq 1 -and $old[0].Function -eq $script:RoutingBinding.Label) {
            PSReadLine\Set-PSReadLineKeyHandler -Chord Enter -Function AcceptLine -ErrorAction Stop
        }
    }
    $script:RoutingBinding=$null
}
function Enable-ShelliumPresentation {
    [CmdletBinding()]
    param([switch]$NoAnimation,[ValidateSet('modern','minimal','mono')][string]$Style,[switch]$NoRouting)
    if ($null -eq $script:Session) { throw 'Enable-Shellium first.' }
    $settings=$null
    try {
        $raw=Invoke-ShelliumData @('visual','show')
        $settings=($raw -join [Environment]::NewLine)|ConvertFrom-Json -ErrorAction Stop
        if ($settings.schema_version -ne 1 -or $settings.style -notin @('modern','minimal','mono') -or $settings.animation -isnot [bool] -or $settings.routing -isnot [bool]) { throw 'Invalid visual settings.' }
    } catch { Write-Warning 'Visual preferences unavailable; using defaults.'; $settings=$null }
    if (-not $Style) { $Style=if ($settings) {$settings.style} else {'modern'} }
    $disableAnimation=$NoAnimation -or ($settings -and -not $settings.animation)
    Set-ShelliumPresentationStyle -Style $Style -NoAnimation:$disableAnimation
    $script:RoutingRequested=-not ($NoRouting -or ($settings -and -not $settings.routing))
    if (-not (Get-Command shellium -ErrorAction SilentlyContinue) -and -not $script:CliPath) {
        $directory=Split-Path -Parent $script:Session.Binary
        if ($directory -and $directory -notmatch ';') {
            $before=$env:PATH
            $env:PATH=$directory+';'+$before
            $script:CliPath=@{Before=$before;Applied=$env:PATH}
        }
    }
    Disable-ShelliumKeys
    if (-not $settings -or $settings.keys -ne $false) {
        $tabMode=if ($settings -and $settings.tab -in @('smart','complete','native')) {$settings.tab} else {'smart'}
        Enable-ShelliumKeys -TabMode $tabMode
    }
    if ($script:RoutingRequested) { Enable-ShelliumRouting } else { Disable-ShelliumRouting }
    $script:PresentationActive=$true
}
function Disable-ShelliumPresentation {
    [CmdletBinding()]
    param()
    Disable-ShelliumRouting
    Disable-ShelliumKeys
    if ($script:CliPath) {
        if ($env:PATH -ceq $script:CliPath.Applied) { $env:PATH=$script:CliPath.Before }
        else { Write-Warning 'PATH changed externally; preserved.' }
        $script:CliPath=$null
    }
    $script:PresentationActive=$false
}
$ExecutionContext.SessionState.Module.OnRemove = { try { Disable-ShelliumPresentation } finally { try { Disable-ShelliumKeys } finally { try { Disable-ShelliumFavoriteKey } finally { try { Disable-ShelliumSmart } finally { Disable-Shellium } } } } }
Export-ModuleMember -Function Enable-Shellium, Disable-Shellium, Get-ShelliumSession, Update-ShelliumContext, Jump-Shellium, Save-ShelliumBookmark, Get-ShelliumFavorite, Invoke-ShelliumAlias, Enable-ShelliumSmart, Disable-ShelliumSmart, Get-ShelliumSmartStatus, Get-ShelliumHistoryStats, Measure-ShelliumPrompt, Enable-ShelliumContextProfile, Disable-ShelliumContextProfile, Get-ShelliumBookmark, Insert-ShelliumFavorite, Enable-ShelliumFavoriteKey, Disable-ShelliumFavoriteKey, Enable-ShelliumKeys, Disable-ShelliumKeys, Get-ShelliumKeys, Show-ShelliumSystemInfo, Show-ShelliumDirectory, Invoke-ShelliumCmd, Open-ShelliumStudio, Enable-ShelliumPresentation, Disable-ShelliumPresentation, Set-ShelliumPresentationStyle, Get-ShelliumPresentationStatus, Show-ShelliumNetwork, Show-ShelliumProcesses, Show-ShelliumPing, Show-ShelliumGitStatus, Resolve-ShelliumPresentationCommand, Show-ShelliumTree, Invoke-ShelliumBuild, Show-ShelliumVolumes, Get-ShelliumKeyPreferences, Find-ShelliumCommand, Get-ShelliumShellHint, Show-ShelliumError, Get-ShelliumExtensions, Get-ShelliumHealth
