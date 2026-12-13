# Run after cargo build --release on Windows x64. Builds an immutable ZIP and SHA256 sidecar.
[CmdletBinding()]
param([string]$OutputDirectory=(Join-Path (Split-Path -Parent $PSScriptRoot) 'dist'))
$ErrorActionPreference='Stop'
if ($env:OS -ne 'Windows_NT' -or -not [Environment]::Is64BitProcess -or $env:PROCESSOR_ARCHITECTURE -ne 'AMD64') { throw 'Use Windows x64 PowerShell to package.' }
$source=Split-Path -Parent $PSScriptRoot
$binary=Join-Path $source 'target\release\shellium.exe'
$versionLine=& $binary --version
if ($LASTEXITCODE -ne 0 -or $versionLine -notmatch '^shellium (\d+\.\d+\.\d+(?:-rc\.[1-9][0-9]*)?)$') { throw 'Build a release binary first.' }
$version=$Matches[1]
$cargo=Get-Content -LiteralPath (Join-Path $source 'Cargo.toml') -Raw
if ($cargo -notmatch ('(?m)^version\s*=\s*"'+[regex]::Escape($version)+'"\s*$')) { throw 'Binary and source versions differ.' }
$base="shellium-$version-windows-x64"
$out=[IO.Path]::GetFullPath($OutputDirectory)
[IO.Directory]::CreateDirectory($out)|Out-Null
$zip=Join-Path $out ($base+'.zip')
$sha=$zip+'.sha256'
if ((Test-Path -LiteralPath $zip) -or (Test-Path -LiteralPath $sha)) { throw 'Release output already exists; choose an empty output directory.' }
$stage=Join-Path ([IO.Path]::GetTempPath()) ('shellium-package-'+[guid]::NewGuid().ToString('N'))
$temporaryZip=Join-Path $out ('.shellium-'+[guid]::NewGuid().ToString('N')+'.zip')
$temporaryHash=$temporaryZip+'.sha256'
$publishedZip=$false
try {
    [IO.Directory]::CreateDirectory($stage)|Out-Null
    $files=@('target/release/shellium.exe','README.md','CHANGELOG.md','Setup.ps1','installer/Manage-Shellium.ps1','installer/Setup-Workspace.ps1','installer/Verify-Package.ps1','tests/acceptance.ps1','integrations/powershell/Shellium.psd1','integrations/powershell/Shellium.psm1','integrations/cmd/enable.cmd','integrations/cmd/disable.cmd','integrations/cmd/launch.cmd','integrations/clink/shellium.lua')
    foreach ($folder in @('docs','examples','schemas','assets')) {
        foreach ($file in Get-ChildItem -LiteralPath (Join-Path $source $folder) -Recurse -File) {
            $files+=@($file.FullName.Substring($source.Length+1).Replace('\','/'))
        }
    }
    $entries=@()
    foreach ($name in ($files|Sort-Object -Unique)) {
        $src=Join-Path $source $name
        $dest=Join-Path $stage $name
        [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($dest))|Out-Null
        [IO.File]::Copy($src,$dest,$false)
        $entries+=@([ordered]@{path=$name;bytes=(Get-Item -LiteralPath $dest).Length;sha256=(Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash.ToLowerInvariant()})
    }
    $manifest=[ordered]@{schema=1;product='Shellium';version=$version;platform='windows-x64';files=$entries}
    [IO.File]::WriteAllText((Join-Path $stage 'package.json'),($manifest|ConvertTo-Json -Depth 6),[Text.UTF8Encoding]::new($false))
    & (Join-Path $stage 'installer\Verify-Package.ps1') -Root $stage | Out-Null
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [IO.Compression.ZipFile]::CreateFromDirectory($stage,$temporaryZip,[IO.Compression.CompressionLevel]::Optimal,$false)
    $digest=(Get-FileHash -LiteralPath $temporaryZip -Algorithm SHA256).Hash.ToLowerInvariant()
    [IO.File]::WriteAllText($temporaryHash,("$digest  $base.zip"+[char]10),[Text.Encoding]::ASCII)
    [IO.File]::Move($temporaryZip,$zip)
    $publishedZip=$true
    [IO.File]::Move($temporaryHash,$sha)
    [pscustomobject]@{Version=$version;Zip=$zip;SHA256=$digest;Checksum=$sha}
} catch {
    if ($publishedZip -and -not [IO.File]::Exists($sha)) { [IO.File]::Delete($zip) }
    throw
} finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
    foreach ($p in @($temporaryZip,$temporaryHash)) { if ([IO.File]::Exists($p)) { [IO.File]::Delete($p) } }
}
