use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;
use shellium::{
    config::{self, Config, Theme},
    render::{self, Context},
};
use std::{
    env,
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process::ExitCode,
};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Use a specific configuration file instead of the default path.
    #[arg(long, global = true, value_name = "PATH")]
    config: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Internal CMD adapter planning and session status.
    Cmd {
        #[command(subcommand)]
        command: CmdCommand,
    },
    /// Report capabilities without changing settings.
    Doctor {
        #[arg(long)]
        json: bool,
    },
    /// Check configuration syntax and schema.
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
    /// Discover and preview built-in themes.
    Theme {
        #[command(subcommand)]
        command: ThemeCommand,
    },
}

#[derive(Subcommand)]
enum CmdCommand {
    PlanEnable,
    PlanDisable,
    Status,
}

#[derive(Subcommand)]
enum ConfigCommand {
    Validate {
        #[arg(long, value_name = "PATH")]
        file: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum ThemeCommand {
    List,
    /// Resolve effective theme settings as JSON for shell adapters.
    Resolve {
        #[arg(value_enum)]
        name: Option<ThemeName>,
        #[arg(long)]
        ascii: bool,
    },
    Preview {
        #[arg(value_enum)]
        name: Option<ThemeName>,
        #[arg(long, value_enum, default_value = "auto")]
        color: Color,
        #[arg(long)]
        ascii: bool,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum ThemeName {
    Obsidian,
    Arctic,
    Cyberpunk,
    Matrix,
    Minimal,
}

impl From<ThemeName> for Theme {
    fn from(value: ThemeName) -> Self {
        match value {
            ThemeName::Obsidian => Self::Obsidian,
            ThemeName::Arctic => Self::Arctic,
            ThemeName::Cyberpunk => Self::Cyberpunk,
            ThemeName::Matrix => Self::Matrix,
            ThemeName::Minimal => Self::Minimal,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum Color {
    Auto,
    Always,
    Never,
}

fn color_enabled(color: Color) -> bool {
    match color {
        Color::Always => true,
        Color::Never => false,
        Color::Auto => {
            io::stdout().is_terminal()
                && env::var_os("NO_COLOR").is_none()
                && env::var("TERM").ok().as_deref() != Some("dumb")
                // Conservative on Windows: do not enable VT or change host state.
                && (!cfg!(windows) || shellium::console::enabled() || env::var_os("WT_SESSION").is_some())
        }
    }
}

fn config_for(path: Option<PathBuf>) -> Result<Config, String> {
    match path {
        Some(path) => config::load(&path, false),
        None => match config::default_path() {
            Some(path) => config::load(&path, true),
            None => Ok(Config::default()),
        },
    }
}

#[derive(Serialize)]
struct Diagnostic {
    schema_version: u32,
    version: &'static str,
    os: &'static str,
    arch: &'static str,
    target_platform: bool,
    stdout_terminal: bool,
    windows_terminal_hint: bool,
    color_auto: bool,
    config_status: &'static str,
    integration: &'static str,
}

fn run(cli: Cli) -> Result<(String, bool), String> {
    match cli.command {
        Command::Cmd { command } => {
            let read = |name: &str| -> Result<Option<String>, String> {
                env::var_os(name)
                    .map(|value| value.into_string().map_err(|_| "invalid CMD environment encoding".into()))
                    .transpose()
            };
            let current = read("PROMPT")?;
            let original = read("SHELLIUM_CMD_ORIGINAL")?;
            let applied = read("SHELLIUM_CMD_APPLIED")?;
            let state = (current.as_deref(), original.as_deref(), applied.as_deref());
            match command {
                CmdCommand::PlanEnable => {
                    let config = config_for(cli.config)?;
                    let theme = match read("SHELLIUM_CMD_THEME")? {
                        None => config.theme,
                        Some(name) => Theme::ALL.into_iter()
                            .find(|theme| theme.name().eq_ignore_ascii_case(&name))
                            .ok_or("unknown SHELLIUM_CMD_THEME")?,
                    };
                    let color = match read("SHELLIUM_CMD_COLOR")?.as_deref() {
                        None | Some("auto") => (shellium::console::enabled() || env::var_os("WT_SESSION").is_some())
                            && env::var_os("NO_COLOR").is_none()
                            && env::var("TERM").ok().as_deref() != Some("dumb"),
                        Some("always") => true,
                        Some("never") => false,
                        _ => return Err("SHELLIUM_CMD_COLOR must be auto, always or never".into()),
                    };
                    let plan = shellium::cmd::enable(state.0, state.1, state.2, theme, color)?;
                    Ok((plan.encode(), true))
                }
                CmdCommand::PlanDisable => {
                    let saved = shellium::cmd::disable(state.0, state.1, state.2)?;
                    Ok((match saved {
                        Some(value) => format!("SHELLIUM3|{value}"),
                        None => "INACTIVE".into(),
                    }, true))
                }
                CmdCommand::Status => {
                    let status = match shellium::cmd::disable(state.0, state.1, state.2) {
                        Ok(Some(_)) => "active",
                        Ok(None) => "inactive",
                        Err(_) => "conflict",
                    };
                    Ok((serde_json::json!({"schema_version": 1, "status": status}).to_string(), status != "conflict"))
                }
            }
        }
        Command::Doctor { json } => {
            let valid = config_for(cli.config).is_ok();
            let report = Diagnostic {
                schema_version: 1,
                version: env!("CARGO_PKG_VERSION"),
                os: env::consts::OS,
                arch: env::consts::ARCH,
                target_platform: cfg!(all(windows, target_arch = "x86_64")),
                stdout_terminal: io::stdout().is_terminal(),
                windows_terminal_hint: env::var_os("WT_SESSION").is_some(),
                color_auto: color_enabled(Color::Auto),
                config_status: if valid { "ok" } else { "invalid_or_unreadable" },
                integration: "powershell_and_cmd_session_available",
            };
            let output = if json {
                serde_json::to_string_pretty(&report).map_err(|error| error.to_string())?
            } else {
                format!(
                    "Shellium {}\nOS: {} ({})\nWindows x64 target: {}\nTerminal output: {}\nWindows Terminal hint: {}\nAuto color: {}\nConfiguration: {}\nShell integration: {}",
                    report.version, report.os, report.arch, report.target_platform,
                    report.stdout_terminal, report.windows_terminal_hint, report.color_auto,
                    report.config_status, report.integration
                )
            };
            Ok((output, valid))
        }
        Command::Config {
            command: ConfigCommand::Validate { file },
        } => {
            if file.is_some() && cli.config.is_some() {
                return Err("use either --config or --file, not both".into());
            }
            let config = config_for(file.or(cli.config))?;
            Ok((
                format!("Valid configuration (schema {}, theme {})", config.schema_version, config.theme.name()),
                true,
            ))
        }
        Command::Theme {
            command: ThemeCommand::List,
        } => Ok((
            Theme::ALL.map(Theme::name).join("\n"),
            true,
        )),
        Command::Theme {
            command: ThemeCommand::Resolve { name, ascii },
        } => {
            let config = config_for(cli.config)?;
            let theme = name.map(Theme::from).unwrap_or(config.theme);
            Ok((serde_json::json!({
                "schema_version": 1,
                "theme": theme.name(),
                "ascii": ascii || config.ascii,
            }).to_string(), true))
        }
        Command::Theme {
            command: ThemeCommand::Preview { name, color, ascii },
        } => {
            let config = config_for(cli.config)?;
            let theme = name.map(Theme::from).unwrap_or(config.theme);
            let context = Context {
                user: "developer",
                directory: "C:/Projects/Shellium",
                branch: Some("main"),
            };
            Ok((
                render::prompt(theme, context, color_enabled(color), ascii || config.ascii),
                true,
            ))
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok((output, success)) => {
            if let Err(error) = writeln!(io::stdout().lock(), "{output}") {
                if error.kind() != io::ErrorKind::BrokenPipe {
                    eprintln!("shellium: output failed: {}", error.kind());
                    return ExitCode::FAILURE;
                }
            }
            if success {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            eprintln!("shellium: {error}");
            ExitCode::FAILURE
        }
    }
}
