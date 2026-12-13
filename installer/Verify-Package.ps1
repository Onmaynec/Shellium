# Verify an extracted, locally trusted Shellium package. No code is downloaded.
[CmdletBinding()]
param([string]$Root = (Split-Path -Parent $PSScriptRoot))
$ErrorActionPreference='Stop'
$rootPath=[IO.Path]::GetFullPath($Root)
function Assert-Regular([string]$Path) {
    $cursor=[IO.Path]::GetFullPath($Path)
    while ($cursor) {
        $item=Get-Item -LiteralPath $cursor -Force -ErrorAction Stop
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Reparse point in package path.' }
        $parent=[IO.Path]::GetDirectoryName($cursor)
        if (-not $parent -or $parent -eq $cursor) { break }
        $cursor=$parent
    }
    if (-not [IO.File]::Exists($Path)) { throw "Missing package file: $Path" }
}
$manifestPath=Join-Path $rootPath 'package.json'
Assert-Regular $manifestPath
if ((Get-Item -LiteralPath $manifestPath).Length -gt 65536) { throw 'Package manifest too large.' }
$m=Get-Content -LiteralPath $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
if ($m.schema -ne 1 -or $m.product -cne 'Shellium' -or $m.platform -cne 'windows-x64' -or $m.version -notmatch '^\d+\.\d+\.\d+(?:-rc\.[1-9][0-9]*)?$') { throw 'Unsupported package manifest.' }
$required=@('target/release/shellium.exe','integrations/powershell/Shellium.psd1','integrations/powershell/Shellium.psm1','integrations/cmd/enable.cmd','integrations/cmd/disable.cmd','integrations/cmd/launch.cmd','installer/Manage-Shellium.ps1','installer/Verify-Package.ps1','Setup.ps1')
$seen=@{}
$entries=@($m.files)
if ($entries.Count -lt $required.Count -or $entries.Count -gt 256) { throw 'Invalid package file count.' }
foreach ($entry in $entries) {
    $name=[string]$entry.path
    if ($name -notmatch '^[a-zA-Z0-9_-]+(?:[./][a-zA-Z0-9_-]+)*$' -or $name -eq 'package.json' -or $seen.ContainsKey($name) -or $entry.sha256 -notmatch '^[0-9A-Fa-f]{64}$') { throw 'Invalid package file entry.' }
    $seen[$name]=$true
    $path=Join-Path $rootPath ($name.Replace('/','\'))
    Assert-Regular $path
    $size=(Get-Item -LiteralPath $path).Length
    if ($entry.bytes -isnot [ValueType] -or $entry.bytes -ne $size -or $size -gt 100MB) { throw "Package size mismatch: $name" }
    if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ine $entry.sha256) { throw "Package checksum mismatch: $name" }
}
foreach ($name in $required) { if (-not $seen.ContainsKey($name)) { throw "Required package file not listed: $name" } }
# Enumerate without following reparse points, and reject unlisted files.
$pending=New-Object 'System.Collections.Generic.Stack[string]'
$pending.Push($rootPath)
$count=0
while ($pending.Count) {
    foreach ($item in Get-ChildItem -LiteralPath ($pending.Pop()) -Force) {
        $count++
        if ($count -gt 1024 -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Unexpected directory layout or reparse point.' }
        if ($item.PSIsContainer) { $pending.Push($item.FullName); continue }
        $relative=$item.FullName.Substring($rootPath.TrimEnd('\','/').Length+1).Replace('\','/')
        if ($relative -ne 'package.json' -and -not $seen.ContainsKey($relative)) { throw "Unlisted package file: $relative" }
    }
}
[pscustomobject]@{ Product=$m.product; Version=$m.version; Platform=$m.platform; Files=$entries.Count; Verified=$true }
