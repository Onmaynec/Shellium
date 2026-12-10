# PowerShell session integration

Alpha.2 targets explicit current-session activation in Windows PowerShell 5.1 and PowerShell 7. Import Shellium.psd1, run Enable-Shellium with a trusted matching shellium.exe path or a trusted PATH entry, and run Disable-Shellium to restore. The module never edits profiles, execution policy or registry. Follow the normal execution policy of your environment.

The Rust CLI resolves configuration once per enable; PowerShell renders live user/location locally using matching built-in palettes. Theme changes are explicit re-enables, not automatic file reloads. No external process runs during prompt rendering. Config and theme values are data, never evaluated. User and path control characters are replaced. Auto ANSI uses host capability hints and respects NO_COLOR and TERM=dumb; classic console may use plain output.

The previous ordinary global prompt scriptblock is retained, special protected/scoped prompt functions are refused, external prompt replacement is preserved, and removal of the module attempts restoration. A render error falls back to a simple PS prompt. The native LASTEXITCODE is restored after configuration resolution and not modified by prompt rendering; PowerShell's $? is not guaranteed to survive arbitrary prompt evaluation. Nested prompt depth is indicated. Custom local-scope prompts, unusual hosts, remoting and constrained language mode are not supported targets. No live Git or PSReadLine modifications yet.

CI checks both PowerShell editions with an existing custom prompt, repeated enables, config failures, external replacement, restore, unload and native exit status. Interactive Windows 10/11 host rendering and performance remain manual acceptance tasks.
