# Safe per-user installation. Run in Windows PowerShell or PowerShell 7.
[CmdletBinding()]
param(
    [ValidateSet('Plan','Install','Uninstall','Status')]
    [string]$Action = 'Plan',
    [ValidateSet('PowerShell','Cmd')]
    [string]$Shell = 'PowerShell',
    # Explicit isolated directory for integration tests; never touches real profiles/shortcuts.
    [string]$SandboxRoot
)
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Windows is required.' }
if ($Shell -eq 'PowerShell' -and $Host.Name -ne 'ConsoleHost' -and -not $SandboxRoot) {
    throw 'Run the installer in the standard PowerShell console.'
}
$source = Split-Path -Parent $PSScriptRoot
$edition = if ($PSVersionTable.PSEdition -eq 'Core') { 'core' } else { 'desktop' }
$target = if ($Shell -eq 'Cmd') { 'cmd' } else { "powershell-$edition" }
if ($SandboxRoot) {
    $base = [IO.Path]::GetFullPath($SandboxRoot)
    $profilePath = Join-Path $base "profiles\$target.ps1"
    $programs = Join-Path $base 'programs'
    $data = Join-Path $base 'data'
} else {
    $data = Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'Shellium'
    $profilePath = $PROFILE.CurrentUserCurrentHost
    $programs = [Environment]::GetFolderPath('Programs')
}
$root = Join-Path $data "managed-v1\$target"
$manifestPath = Join-Path $root 'manifest.json'
$backupDir = Join-Path $data 'installation-backups'
$shortcutPath = Join-Path $programs 'Shellium CMD.lnk'
$destination = if ($Shell -eq 'Cmd') { $shortcutPath } else { $profilePath }
$payload = @('target\release\shellium.exe')
if ($Shell -eq 'Cmd') {
    $payload += @('integrations\cmd\enable.cmd','integrations\cmd\disable.cmd','integrations\cmd\launch.cmd')
} else {
    $payload += @('integrations\powershell\Shellium.psm1','integrations\powershell\Shellium.psd1')
}
function Assert-SafePath([string]$Path) {
    $cursor = [IO.Path]::GetFullPath($Path)
    while ($cursor) {
        $item = Get-Item -LiteralPath $cursor -Force -ErrorAction SilentlyContinue
        if ($null -ne $item -and ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw "Reparse points are not supported for installation: $cursor"
        }
        $parent = [IO.Path]::GetDirectoryName($cursor)
        if (-not $parent -or $parent -eq $cursor) { break }
        $cursor = $parent
    }
}
function Get-Hash([string]$Path) {
    Assert-SafePath $Path
    if (-not [IO.File]::Exists($Path)) { return $null }
    (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
}
function Get-ByteHash([byte[]]$Bytes) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try { [BitConverter]::ToString($sha.ComputeHash($Bytes)).Replace('-','') }
    finally { $sha.Dispose() }
}
function Ensure-Parent([string]$Path) {
    Assert-SafePath $Path
    [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($Path)) | Out-Null
}
function Write-Atomic([string]$Path, [byte[]]$Bytes, [string]$ExpectedHash) {
    Ensure-Parent $Path
    $temp = Join-Path ([IO.Path]::GetDirectoryName($Path)) ('.shellium-' + [guid]::NewGuid().ToString('N') + '.tmp')
    try {
        [IO.File]::WriteAllBytes($temp,$Bytes)
        $actual = Get-Hash $Path
        if ($actual -ne $ExpectedHash -and -not ($null -eq $actual -and -not $ExpectedHash)) {
            throw "File changed during installation: $Path"
        }
        if ($null -eq $actual) { [IO.File]::Move($temp,$Path) }
        else {
            # Windows PowerShell may coerce a null string argument to an empty
            # path. Use an explicit adjacent rollback file instead.
            $rollback = $temp + '.rollback'
            [IO.File]::Replace($temp,$Path,$rollback)
            [IO.File]::Delete($rollback)
        }
    } finally {
        if ([IO.File]::Exists($temp)) { [IO.File]::Delete($temp) }
    }
}
function Assert-Parse([string]$Text) {
    $tokens = $null; $errors = $null
    [System.Management.Automation.Language.Parser]::ParseInput($Text,[ref]$tokens,[ref]$errors) | Out-Null
    if ($errors.Count -gt 0) { throw 'Profile has syntax errors; no changes made.' }
}
function New-ProfileBytes([byte[]]$Original) {
    # Preserve original bytes; only append a block in the original encoding.
    $encoding = [Text.Encoding]::ASCII
    $offset = 0
    if ($Original.Length -ge 3 -and $Original[0] -eq 239 -and $Original[1] -eq 187 -and $Original[2] -eq 191) {
        $encoding = New-Object Text.UTF8Encoding($false,$true); $offset = 3
    } elseif ($Original.Length -ge 2 -and $Original[0] -eq 255 -and $Original[1] -eq 254) {
        $encoding = New-Object Text.UnicodeEncoding($false,$false,$true); $offset = 2
    } elseif ($Original.Length -ge 2 -and $Original[0] -eq 254 -and $Original[1] -eq 255) {
        $encoding = New-Object Text.UnicodeEncoding($true,$false,$true); $offset = 2
    } elseif (@($Original | Where-Object { $_ -gt 127 -or $_ -eq 0 }).Count -gt 0) {
        throw 'Non-ASCII profile without a supported BOM; refusing ambiguous encoding.'
    }
    $text = $encoding.GetString($Original,$offset,$Original.Length-$offset)
    if ($text -match '(?im)^\s*#\s*SIG\s*#' -or $text.Contains('# >>> Shellium managed v1 >>>')) {
        throw 'Signed profile or existing Shellium marker; refusing to edit.'
    }
    Assert-Parse $text
    $relative = "Shellium\managed-v1\$target"
    # Runtime path is derived from LocalApplicationData; no username interpolation in profile.
    $block = @'
# >>> Shellium managed v1 >>>
try {
    $shelliumRoot = Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) '__ROOT__'
    $shelliumModule = Join-Path $shelliumRoot 'integrations\powershell\Shellium.psd1'
    $shelliumBinary = Join-Path $shelliumRoot 'target\release\shellium.exe'
    if ((Test-Path -LiteralPath $shelliumModule) -and (Test-Path -LiteralPath $shelliumBinary)) {
        Import-Module $shelliumModule -DisableNameChecking -ErrorAction Stop
        Enable-Shellium -BinaryPath $shelliumBinary -ErrorAction Stop
        $shelliumSavedExit = Get-Variable -Name LASTEXITCODE -Scope Global -ErrorAction SilentlyContinue
        if ($null -ne $shelliumSavedExit) { $shelliumSavedExitValue = $shelliumSavedExit.Value }
        try {
            if ($Host.Name -eq 'ConsoleHost' -and -not [Console]::IsInputRedirected -and -not [Console]::IsOutputRedirected -and
                -not ([Environment]::GetCommandLineArgs() | Where-Object { $_ -match '^[-/](?:noninteractive|noni|command|c|encodedcommand|enc|file|f)
        } finally {
            if ($null -ne $shelliumSavedExit) { Set-Variable -Name LASTEXITCODE -Scope Global -Value $shelliumSavedExitValue }
            else { Remove-Variable -Name LASTEXITCODE -Scope Global -ErrorAction SilentlyContinue }
        }
    }
} catch {
    Write-Warning 'Shellium could not start; the existing shell remains available.'
}
# <<< Shellium managed v1 <<<
'@
    $block = $block.Replace('__ROOT__',$relative)
    $append = [Environment]::NewLine + [Environment]::NewLine + $block + [Environment]::NewLine
    Assert-Parse ($text + $append)
    return ,([byte[]]($Original + $encoding.GetBytes($append)))
}
function Read-State {
    Assert-SafePath $manifestPath
    if (-not [IO.File]::Exists($manifestPath)) { return $null }
    $state = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
    if ($state.schema -ne 1 -or $state.target -cne $target -or
        $state.destination -cne $destination -or
        $state.applied_hash -notmatch '^[0-9A-F]{64}$' -or
        ($state.original_exists -isnot [bool]) -or
        ($state.original_exists -and $state.original_hash -notmatch '^[0-9A-F]{64}$') -or
        (-not $state.original_exists -and $null -ne $state.original_hash) -or
        $state.backup_id -notmatch '^[0-9a-f]{32}$' -or
        $null -eq $state.files -or @($state.files.PSObject.Properties).Count -ne $payload.Count) {
        throw 'Invalid installation manifest. No changes made.'
    }
    foreach ($relative in $payload) {
        $entry = $state.files.PSObject.Properties[$relative]
        if ($null -eq $entry -or $entry.Value -notmatch '^[0-9A-F]{64}$') { throw 'Invalid payload manifest.' }
    }
    $state
}
function Assert-Payload($State, [bool]$AllowMissing) {
    foreach ($relative in $payload) {
        $path = Join-Path $root $relative
        $hash = Get-Hash $path
        if ($null -eq $hash -and $AllowMissing) { continue }
        if ($hash -ne $State.files.PSObject.Properties[$relative].Value) {
            throw "Managed file changed or missing: $relative"
        }
    }
}
foreach ($path in @($root,$destination,$backupDir)) { Assert-SafePath $path }
$state = Read-State
$current = Get-Hash $destination
$status = if ($null -eq $state) {
    if ([IO.Directory]::Exists($root)) { 'unmanaged-directory' } else { 'not-installed' }
} elseif ($current -eq $state.applied_hash) { 'installed' }
elseif ($current -eq $state.original_hash) { 'restored-or-incomplete' }
else { 'conflict' }

if ($Action -eq 'Plan' -or $Action -eq 'Status') {
    [pscustomobject]@{
        Target = $target; Status = $status; Destination = $destination; ManagedDirectory = $root
        BackupDirectory = $backupDir; RegistryChanges = $false
        Activation = if ($Shell -eq 'Cmd') { 'Start menu Shellium CMD shortcut' } else { 'Current-user console profile' }
    }
    return
}
if ($Action -eq 'Install') {
    if ($null -ne $state) {
        if ($status -ne 'installed') { throw 'Existing installation is incomplete or conflicted; uninstall or recover first.' }
        Assert-Payload $state $false
        Write-Output 'Already installed; no changes made.'
        return
    }
    if ([IO.Directory]::Exists($root)) { throw 'Unmanaged installation directory exists; refusing to overwrite.' }
    foreach ($relative in $payload) {
        if (-not [IO.File]::Exists((Join-Path $source $relative))) { throw "Missing source payload: $relative. Build cargo build --release first." }
    }
    if ($Shell -eq 'Cmd') {
        if ($null -ne $current -or (Test-Path -LiteralPath $destination)) { throw 'A shortcut with the same name already exists.' }
        if ($root -match '[%!\^&|<>"]') { throw 'CMD installation path contains unsupported metacharacters.' }
        $original = [byte[]]@()
        $staging = Join-Path ([IO.Path]::GetTempPath()) ('shellium-' + [guid]::NewGuid().ToString('N') + '.lnk')
        try {
            $wsh = New-Object -ComObject WScript.Shell
            $link = $wsh.CreateShortcut($staging)
            $link.TargetPath = Join-Path ([Environment]::SystemDirectory) 'cmd.exe'
            $launch = Join-Path $root 'integrations\cmd\launch.cmd'
            $link.Arguments = '/d /k ""' + $launch + '""'
            $link.WorkingDirectory = [Environment]::GetFolderPath('UserProfile')
            $link.Description = 'Shellium personalized command prompt'
            $link.Save()
            $applied = [IO.File]::ReadAllBytes($staging)
        } finally {
            if ([IO.File]::Exists($staging)) { [IO.File]::Delete($staging) }
        }
    } else {
        if ($null -ne $current -and (Get-Item -LiteralPath $destination).Length -gt 1048576) { throw 'Profile exceeds 1 MiB.' }
        $original = [byte[]]@()
        if ($null -ne $current) { $original = [IO.File]::ReadAllBytes($destination) }
        if ($null -ne $current -and (Get-ByteHash $original) -ne $current) { throw 'Profile changed while reading.' }
        $applied = New-ProfileBytes $original
    }
    $backupId = [guid]::NewGuid().ToString('N')
    $backup = Join-Path $backupDir "$backupId.bin"
    $hashes = [ordered]@{}
    foreach ($relative in $payload) { $hashes[$relative] = Get-Hash (Join-Path $source $relative) }
    $state = [ordered]@{
        schema=1; target=$target; destination=$destination
        original_exists=($null -ne $current); original_hash=$current
        applied_hash=(Get-ByteHash $applied); backup_id=$backupId; files=$hashes
    }
    # Persist the recovery record before changing any external destination.
    if ($state.original_exists) { Write-Atomic $backup $original $null }
    $manifestBytes = [Text.Encoding]::UTF8.GetBytes(($state | ConvertTo-Json -Depth 5))
    Write-Atomic $manifestPath $manifestBytes $null
    try {
        foreach ($relative in $payload) {
            $from = Join-Path $source $relative; $to = Join-Path $root $relative
            Ensure-Parent $to
            [IO.File]::Copy($from,$to,$false)
            if ((Get-Hash $to) -ne $hashes[$relative]) { throw "Source changed while copying: $relative" }
        }
        Write-Atomic $destination $applied $current
        Write-Output "Installed $target. Open a new shell."
    } catch {
        Write-Warning "Installation interrupted. Recovery manifest retained at $manifestPath. Use Uninstall after resolving any conflicts."
        throw
    }
    return
}
if ($null -eq $state) {
    if ($status -eq 'unmanaged-directory') { throw 'Unmanaged directory exists; no files removed.' }
    Write-Output 'Not installed; no changes made.'
    return
}
if ($status -eq 'conflict') { throw 'Profile or shortcut changed externally; refusing to overwrite or remove it.' }
Assert-Payload $state $true
if ($state.original_exists) {
    $backup = Join-Path $backupDir ($state.backup_id + '.bin')
    if ((Get-Hash $backup) -ne $state.original_hash) { throw 'Original backup is missing or damaged.' }
}
if ($status -eq 'installed') {
    if ($state.original_exists) {
        Write-Atomic $destination ([IO.File]::ReadAllBytes($backup)) $state.applied_hash
    } else {
        if ((Get-Hash $destination) -ne $state.applied_hash) { throw 'Destination changed during removal.' }
        [IO.File]::Delete($destination)
    }
}
foreach ($relative in $payload) {
    $path = Join-Path $root $relative
    if ([IO.File]::Exists($path)) {
        if ((Get-Hash $path) -ne $state.files.PSObject.Properties[$relative].Value) { throw "Managed file changed: $relative" }
        [IO.File]::Delete($path)
    }
}
[IO.File]::Delete($manifestPath)
# Remove only empty known directories, never recurse into arbitrary user content.
foreach ($relative in @('integrations\powershell','integrations\cmd','integrations','target\release','target','')) {
    $path = if ($relative) { Join-Path $root $relative } else { $root }
    if ([IO.Directory]::Exists($path) -and @([IO.Directory]::EnumerateFileSystemEntries($path)).Count -eq 0) {
        [IO.Directory]::Delete($path)
    }
}
Write-Output 'Uninstalled. Original backup retained when one existed. Close active shells to clear session state.'
 })) {
                try { Enable-ShelliumSmart -ErrorAction Stop } catch { Write-Verbose 'Prediction unavailable.' }
                try { Enable-ShelliumKeys -ErrorAction Stop } catch { Write-Warning 'Shellium keys unavailable.' }
                try { Enable-ShelliumPresentation -ErrorAction Stop } catch { Write-Warning 'Shellium presentation unavailable.' }
                & $shelliumBinary startup welcome
            }
        } finally {
            if ($null -ne $shelliumSavedExit) { Set-Variable -Name LASTEXITCODE -Scope Global -Value $shelliumSavedExitValue }
            else { Remove-Variable -Name LASTEXITCODE -Scope Global -ErrorAction SilentlyContinue }
        }
    }
} catch {
    Write-Warning 'Shellium could not start; the existing shell remains available.'
}
# <<< Shellium managed v1 <<<
'@
    $block = $block.Replace('__ROOT__',$relative)
    $append = [Environment]::NewLine + [Environment]::NewLine + $block + [Environment]::NewLine
    Assert-Parse ($text + $append)
    return ,([byte[]]($Original + $encoding.GetBytes($append)))
}
function Read-State {
    Assert-SafePath $manifestPath
    if (-not [IO.File]::Exists($manifestPath)) { return $null }
    $state = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
    if ($state.schema -ne 1 -or $state.target -cne $target -or
        $state.destination -cne $destination -or
        $state.applied_hash -notmatch '^[0-9A-F]{64}$' -or
        ($state.original_exists -isnot [bool]) -or
        ($state.original_exists -and $state.original_hash -notmatch '^[0-9A-F]{64}$') -or
        (-not $state.original_exists -and $null -ne $state.original_hash) -or
        $state.backup_id -notmatch '^[0-9a-f]{32}$' -or
        $null -eq $state.files -or @($state.files.PSObject.Properties).Count -ne $payload.Count) {
        throw 'Invalid installation manifest. No changes made.'
    }
    foreach ($relative in $payload) {
        $entry = $state.files.PSObject.Properties[$relative]
        if ($null -eq $entry -or $entry.Value -notmatch '^[0-9A-F]{64}$') { throw 'Invalid payload manifest.' }
    }
    $state
}
function Assert-Payload($State, [bool]$AllowMissing) {
    foreach ($relative in $payload) {
        $path = Join-Path $root $relative
        $hash = Get-Hash $path
        if ($null -eq $hash -and $AllowMissing) { continue }
        if ($hash -ne $State.files.PSObject.Properties[$relative].Value) {
            throw "Managed file changed or missing: $relative"
        }
    }
}
foreach ($path in @($root,$destination,$backupDir)) { Assert-SafePath $path }
$state = Read-State
$current = Get-Hash $destination
$status = if ($null -eq $state) {
    if ([IO.Directory]::Exists($root)) { 'unmanaged-directory' } else { 'not-installed' }
} elseif ($current -eq $state.applied_hash) { 'installed' }
elseif ($current -eq $state.original_hash) { 'restored-or-incomplete' }
else { 'conflict' }

if ($Action -eq 'Plan' -or $Action -eq 'Status') {
    [pscustomobject]@{
        Target = $target; Status = $status; Destination = $destination; ManagedDirectory = $root
        BackupDirectory = $backupDir; RegistryChanges = $false
        Activation = if ($Shell -eq 'Cmd') { 'Start menu Shellium CMD shortcut' } else { 'Current-user console profile' }
    }
    return
}
if ($Action -eq 'Install') {
    if ($null -ne $state) {
        if ($status -ne 'installed') { throw 'Existing installation is incomplete or conflicted; uninstall or recover first.' }
        Assert-Payload $state $false
        Write-Output 'Already installed; no changes made.'
        return
    }
    if ([IO.Directory]::Exists($root)) { throw 'Unmanaged installation directory exists; refusing to overwrite.' }
    foreach ($relative in $payload) {
        if (-not [IO.File]::Exists((Join-Path $source $relative))) { throw "Missing source payload: $relative. Build cargo build --release first." }
    }
    if ($Shell -eq 'Cmd') {
        if ($null -ne $current -or (Test-Path -LiteralPath $destination)) { throw 'A shortcut with the same name already exists.' }
        if ($root -match '[%!\^&|<>"]') { throw 'CMD installation path contains unsupported metacharacters.' }
        $original = [byte[]]@()
        $staging = Join-Path ([IO.Path]::GetTempPath()) ('shellium-' + [guid]::NewGuid().ToString('N') + '.lnk')
        try {
            $wsh = New-Object -ComObject WScript.Shell
            $link = $wsh.CreateShortcut($staging)
            $link.TargetPath = Join-Path ([Environment]::SystemDirectory) 'cmd.exe'
            $launch = Join-Path $root 'integrations\cmd\launch.cmd'
            $link.Arguments = '/d /k ""' + $launch + '""'
            $link.WorkingDirectory = [Environment]::GetFolderPath('UserProfile')
            $link.Description = 'Shellium personalized command prompt'
            $link.Save()
            $applied = [IO.File]::ReadAllBytes($staging)
        } finally {
            if ([IO.File]::Exists($staging)) { [IO.File]::Delete($staging) }
        }
    } else {
        if ($null -ne $current -and (Get-Item -LiteralPath $destination).Length -gt 1048576) { throw 'Profile exceeds 1 MiB.' }
        $original = [byte[]]@()
        if ($null -ne $current) { $original = [IO.File]::ReadAllBytes($destination) }
        if ($null -ne $current -and (Get-ByteHash $original) -ne $current) { throw 'Profile changed while reading.' }
        $applied = New-ProfileBytes $original
    }
    $backupId = [guid]::NewGuid().ToString('N')
    $backup = Join-Path $backupDir "$backupId.bin"
    $hashes = [ordered]@{}
    foreach ($relative in $payload) { $hashes[$relative] = Get-Hash (Join-Path $source $relative) }
    $state = [ordered]@{
        schema=1; target=$target; destination=$destination
        original_exists=($null -ne $current); original_hash=$current
        applied_hash=(Get-ByteHash $applied); backup_id=$backupId; files=$hashes
    }
    # Persist the recovery record before changing any external destination.
    if ($state.original_exists) { Write-Atomic $backup $original $null }
    $manifestBytes = [Text.Encoding]::UTF8.GetBytes(($state | ConvertTo-Json -Depth 5))
    Write-Atomic $manifestPath $manifestBytes $null
    try {
        foreach ($relative in $payload) {
            $from = Join-Path $source $relative; $to = Join-Path $root $relative
            Ensure-Parent $to
            [IO.File]::Copy($from,$to,$false)
            if ((Get-Hash $to) -ne $hashes[$relative]) { throw "Source changed while copying: $relative" }
        }
        Write-Atomic $destination $applied $current
        Write-Output "Installed $target. Open a new shell."
    } catch {
        Write-Warning "Installation interrupted. Recovery manifest retained at $manifestPath. Use Uninstall after resolving any conflicts."
        throw
    }
    return
}
if ($null -eq $state) {
    if ($status -eq 'unmanaged-directory') { throw 'Unmanaged directory exists; no files removed.' }
    Write-Output 'Not installed; no changes made.'
    return
}
if ($status -eq 'conflict') { throw 'Profile or shortcut changed externally; refusing to overwrite or remove it.' }
Assert-Payload $state $true
if ($state.original_exists) {
    $backup = Join-Path $backupDir ($state.backup_id + '.bin')
    if ((Get-Hash $backup) -ne $state.original_hash) { throw 'Original backup is missing or damaged.' }
}
if ($status -eq 'installed') {
    if ($state.original_exists) {
        Write-Atomic $destination ([IO.File]::ReadAllBytes($backup)) $state.applied_hash
    } else {
        if ((Get-Hash $destination) -ne $state.applied_hash) { throw 'Destination changed during removal.' }
        [IO.File]::Delete($destination)
    }
}
foreach ($relative in $payload) {
    $path = Join-Path $root $relative
    if ([IO.File]::Exists($path)) {
        if ((Get-Hash $path) -ne $state.files.PSObject.Properties[$relative].Value) { throw "Managed file changed: $relative" }
        [IO.File]::Delete($path)
    }
}
[IO.File]::Delete($manifestPath)
# Remove only empty known directories, never recurse into arbitrary user content.
foreach ($relative in @('integrations\powershell','integrations\cmd','integrations','target\release','target','')) {
    $path = if ($relative) { Join-Path $root $relative } else { $root }
    if ([IO.Directory]::Exists($path) -and @([IO.Directory]::EnumerateFileSystemEntries($path)).Count -eq 0) {
        [IO.Directory]::Delete($path)
    }
}
Write-Output 'Uninstalled. Original backup retained when one existed. Close active shells to clear session state.'
