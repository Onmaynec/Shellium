# Developer Context 0.4

context inspect [--path DIRECTORY] [--json] inspects at most 32 ancestors and at most 128 directory entries per ancestor for .NET project files. It recognizes Rust, Node.js, Python, Go, Java, .NET, Docker, CMake and Make markers. It reads Git HEAD (including local linked worktrees and detached HEAD) without invoking Git. Nearest project marker and nearest Git root are independent. This is heuristic discovery, not a build-system parser. Filesystem calls can block on slow drives; avoid network paths. No project file is executed.

context tools lists known executables in absolute PATH directories (excluding current directory). --versions explicitly runs fixed version commands with a 2s direct-child timeout per tool and bounded retained output. Only use trusted PATH entries; tools can execute their own code and descendants are not guaranteed terminated. Docker version identifies client, not daemon health. Missing tools are reported, not installed.

context git --trusted [--path DIRECTORY] executes Git status with optional locks and fsmonitor disabled; it counts tracked staged/unstaged changes only, excludes untracked files and can truncate output at 32 KiB. It does not run automatically; repository configuration may have side effects, so use only trusted repos. No changes to Git configuration.

system [--cpu] [--json] exposes local available threads, physical RAM, battery percentage/AC, elevation and optional CPU sample over 120ms via native Windows APIs. Unknown/unavailable metrics are null; non-Windows only returns platform/architecture/threads. CPU sampling is explicit, not automatic.

PowerShell workbench theme: branch, project, RAM, battery, elevation, last history duration and a best-effort success indicator. Context cache expires after 3s or directory change; system cache after 10s; Update-ShelliumContext clears both. Native processes run only on cache miss for requested segments, not every prompt. No numeric exit status guarantee: PowerShell's $? can be affected by host invocation and history timestamps are not precise execution telemetry. Native LASTEXITCODE is preserved around probes. Unavailable segments are omitted. CPU is not sampled inside prompt. CMD remains limited to native path/date/time.

context profile --rules FILE [--path DIRECTORY] returns the first matching project-kind profile recommendation, or a default if configured. See examples/context-rules.toml. Profiles must already exist. This command does not change the active profile; apply explicitly via profile switch. No automatic context switching yet.

Optional native_exit displays the most recent native process exit code (which can be stale after a PowerShell command). Optional cpu samples over 120ms on the system cache miss and is omitted from Workbench by default to avoid that delay. The maximum is 14 unique segments.

## Unified workspace setup

Run installer/Setup-Workspace.ps1 -Action Plan -Shell PowerShell (or Cmd). Install explicitly configures the adapter, a new Terminal fragment, the active prompt theme and startup if absent. It preserves existing startup configuration and refuses an existing fragment or mismatched installed binary. Operations are not transactional; inspect status if interrupted. The prompt theme and startup selection are shared across shells. Cmd uses the integrated launcher; PowerShell uses its normal installed profile. Reopen Windows Terminal after setup. No automatic upgrades or default-profile changes.
