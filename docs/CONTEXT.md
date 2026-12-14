# Developer Context 0.4

`context inspect [--path DIRECTORY] [--json]` checks up to 32 parent directories and up to 128 entries per directory for .NET project files. It recognizes markers for Rust, Node.js, Python, Go, Java, .NET, Docker, CMake, and Make. It reads Git HEAD (including local linked worktrees and detached HEAD) without launching Git. The nearest project marker and Git root are detected independently. This is heuristic discovery, not a build-system analyzer. Filesystem calls may block on slow disks; avoid network paths. Project files are not executed.

`context tools` lists known programs in absolute PATH directories (excluding the current directory). `--versions` explicitly runs fixed version commands with a 2-second timeout for each tool's immediate child process and a bounded amount of captured output. Use only trusted PATH entries: tools may execute their own code, and termination of their descendants is not guaranteed. The Docker version refers to the client, not the daemon state. Missing tools are reported, not installed.

`context git --trusted [--path DIRECTORY]` runs Git status with optional locks and fsmonitor disabled; it counts only tracked staged/unstaged changes, excludes untracked files, and may limit output to 32 KiB. It is not run automatically; repository configuration may have side effects, so use trusted repositories only. Git settings are not changed.

`system [--cpu] [--json]` reports available threads, physical RAM, battery/AC status, elevation, and an optional 120 ms CPU sample through native Windows APIs. Unknown/unavailable metrics are null; outside Windows, only platform, architecture, and threads are returned. CPU sampling is explicit, not automatic.

The PowerShell workbench theme shows branch, project, RAM, battery, elevation, the duration of the last history entry, and an approximate success indicator. Context cache expires after 3 seconds or when the directory changes; system cache expires after 10 seconds; `Update-ShelliumContext` clears both. Native processes are launched only on a cache miss for requested segments, not on every prompt. Numeric status is not guaranteed: `$?` may depend on the host, and history markers are not exact execution telemetry. `LASTEXITCODE` is preserved around queries. Unavailable segments are skipped. CPU is not sampled inside the prompt by default. CMD is limited to native path, date, and time.

`context profile --rules FILE [--path DIRECTORY]` returns the recommendation from the first matching project-kind rule or the configured default. See `examples/context-rules.toml`. Profiles must already exist. The command does not change the active profile; apply it explicitly with `profile switch`. Automatic selection was added later in the [productivity guide](PRODUCTIVITY.md).

The optional `native_exit` segment shows the last native process exit code (which may become stale after a PowerShell command). The optional `cpu` segment samples for 120 ms on a system-cache miss and is excluded from Workbench by default to avoid latency. The maximum is 14 unique segments.

## Unified Environment Setup

Run `installer/Setup-Workspace.ps1 -Action Plan -Shell PowerShell` (or `Cmd`). `Install` explicitly configures the adapter, a new Terminal fragment, the active theme, and a greeting if one is absent. It preserves an existing greeting and refuses an existing fragment or a mismatched installed binary. Operations are not transactional; inspect status if interrupted. The prompt theme and greeting are shared across shells. CMD uses integrated launch; PowerShell uses the ordinary installed profile. Reopen Windows Terminal after setup. There is no automatic update or default-profile switching.
