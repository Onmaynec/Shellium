@{
    RootModule = 'Shellium.psm1'
    ModuleVersion = '0.1.0'
    GUID = 'b22ff257-0564-4e4d-bb14-5110e513a24e'
    Author = 'Onmaynec'
    Description = 'Shellium session-only prompt customization'
    PowerShellVersion = '5.1'
    FunctionsToExport = @('Enable-Shellium','Disable-Shellium','Get-ShelliumSession')
    CmdletsToExport = @()
    VariablesToExport = @()
    AliasesToExport = @()
    PrivateData = @{ PSData = @{ Prerelease = 'alpha.4' } }
}
