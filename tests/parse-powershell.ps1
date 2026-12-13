# Parse every tracked PowerShell source without executing it.
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$paths=@(git -C $root ls-files -- '*.ps1' '*.psm1' '*.psd1')
if ($LASTEXITCODE -ne 0 -or -not $paths.Count) { throw 'Unable to enumerate PowerShell sources.' }
$failed=@()
foreach ($relative in $paths) {
    $tokens=$null; $errors=$null
    $null=[System.Management.Automation.Language.Parser]::ParseFile((Join-Path $root $relative),[ref]$tokens,[ref]$errors)
    foreach ($errorItem in $errors) { $failed+=@("$relative line $($errorItem.Extent.StartLineNumber): $($errorItem.Message)") }
}
if ($failed.Count) { throw ($failed -join [Environment]::NewLine) }
Write-Output "Parsed $($paths.Count) PowerShell sources."
