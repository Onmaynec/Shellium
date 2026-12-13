@{
    RootModule = 'Shellium.psm1'
    ModuleVersion = '1.0.0'
    PrivateData = @{ PSData = @{ Prerelease = 'rc3' } }
    GUID = 'b22ff257-0564-4e4d-bb14-5110e513a24e'
    Author = 'Onmaynec'
    Description = 'Shellium session-only prompt customization'
    PowerShellVersion = '5.1'
    FunctionsToExport = @('Enable-Shellium','Disable-Shellium','Get-ShelliumSession','Update-ShelliumContext','Jump-Shellium','Save-ShelliumBookmark','Get-ShelliumFavorite','Invoke-ShelliumAlias','Enable-ShelliumSmart','Disable-ShelliumSmart','Get-ShelliumSmartStatus','Get-ShelliumHistoryStats','Measure-ShelliumPrompt','Enable-ShelliumContextProfile','Disable-ShelliumContextProfile','Get-ShelliumBookmark','Insert-ShelliumFavorite','Enable-ShelliumFavoriteKey','Disable-ShelliumFavoriteKey','Enable-ShelliumKeys','Disable-ShelliumKeys','Get-ShelliumKeys','Show-ShelliumSystemInfo','Show-ShelliumDirectory','Invoke-ShelliumCmd','Open-ShelliumStudio','Enable-ShelliumPresentation','Disable-ShelliumPresentation','Set-ShelliumPresentationStyle','Get-ShelliumPresentationStatus','Show-ShelliumNetwork','Show-ShelliumProcesses','Show-ShelliumPing','Show-ShelliumGitStatus','Resolve-ShelliumPresentationCommand','Show-ShelliumTree','Invoke-ShelliumBuild','Show-ShelliumVolumes','Get-ShelliumKeyPreferences','Find-ShelliumCommand','Get-ShelliumShellHint','Show-ShelliumError','Get-ShelliumExtensions','Get-ShelliumHealth')
    CmdletsToExport = @()
    VariablesToExport = @()
    AliasesToExport = @()
}
