# ASCII source for Windows PowerShell 5.1.
$script:Session = $null
$script:Module = $ExecutionContext.SessionState.Module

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
function Get-ShelliumPalette {
    param([string]$Theme)
    switch ($Theme) {
        'obsidian'  { '97', '36', '32' }
        'arctic'    { '96', '94', '97' }
        'cyberpunk' { '95', '96', '93' }
        'matrix'    { '32', '92', '32' }
        'minimal'   { '39', '39', '39' }
        default     { throw 'Unsupported Shellium theme.' }
    }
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
    try {
        $state = $script:Session
        if ($null -eq $state) { return 'PS > ' }
        $user = ConvertTo-ShelliumSafeText -Text ([Environment]::UserName) -Ascii $state.Ascii
        $directory = ConvertTo-ShelliumSafeText -Text $ExecutionContext.SessionState.Path.CurrentLocation.Path -Ascii $state.Ascii
        $colors = @(Get-ShelliumPalette -Theme $state.Theme)
        $left = Format-ShelliumSegment $user $colors[0] $state.UseColor
        $right = Format-ShelliumSegment $directory $colors[1] $state.UseColor
        $arrow = '>'
        if (-not $state.Ascii) { $arrow = [string][char]0x276f }
        $end = Format-ShelliumSegment $arrow $colors[2] $state.UseColor
        $nested = '>' * [int]$NestedPromptLevel
        return "$left | $right" + [Environment]::NewLine + "$end$nested "
    } catch {
        return 'PS > '
    }
}
function Enable-Shellium {
    [CmdletBinding()]
    param(
        [ValidateSet('obsidian','arctic','cyberpunk','matrix','minimal')]
        [string]$Theme,
        [ValidateSet('Auto','Always','Never')]
        [string]$Color = 'Auto',
        [switch]$Ascii,
        [string]$ConfigPath,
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
    if ($ConfigPath) {
        $configuration = Get-Item -LiteralPath $ConfigPath -ErrorAction Stop
        if ($configuration.PSIsContainer) { throw 'ConfigPath must point to a file.' }
        $arguments += @('--config', $configuration.FullName)
    }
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
        if ($resolved.schema_version -ne 1 -or
            $resolved.theme -cnotin @('obsidian','arctic','cyberpunk','matrix','minimal') -or
            $resolved.ascii -isnot [bool]) {
            throw 'Incompatible Shellium CLI response.'
        }
    } finally {
        if ($hadExit) { Set-Variable -Name LASTEXITCODE -Scope Global -Value $exitValue }
        else { Remove-Variable -Name LASTEXITCODE -Scope Global -ErrorAction SilentlyContinue }
    }
    $useColor = Test-ShelliumColor $Color
    if ($null -ne $script:Session) {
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
    $script:Session = $state
}
function Disable-Shellium {
    [CmdletBinding()]
    param()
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
$ExecutionContext.SessionState.Module.OnRemove = { Disable-Shellium }
Export-ModuleMember -Function Enable-Shellium, Disable-Shellium, Get-ShelliumSession
