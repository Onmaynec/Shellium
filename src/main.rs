use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;
use shellium::{
    config::{self, Config},
    render::Context,
    store::{Profile, Store},
    themes::{self, ThemeSpec},
    terminal::{self, Shell},
    startup, developer, system, productivity::{self, Catalog, Kind},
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
    /// Select a named profile for read-only rendering/activation.
    #[arg(long, global = true)]
    profile: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Inspect local configuration health without modifying files.
    Health { #[arg(long)] json: bool },
    /// Open the interactive terminal configuration studio.
    Studio { #[arg(long, value_enum, default_value = "auto")] color: Color, #[arg(long)] classic: bool },
    /// Manage local declarative extensions.
    Plugin { #[command(subcommand)] command: PluginCommand },
    /// Search the local command catalog.
    Palette { #[arg(default_value = "")] query: String, #[arg(long)] json: bool },
    /// Inspect a command's shell signature without executing it.
    Route { #[command(subcommand)] command: RouteCommand },
    /// Show a live local system dashboard.
    Monitor { #[arg(long, value_enum, default_value = "auto")] color: Color, #[arg(long)] once: bool },
    /// Explicit, fixed cross-shell recipes.
    Bridge { #[command(subcommand)] command: BridgeCommand },
    /// Manage persistent presentation preferences.
    Visual { #[command(subcommand)] command: VisualCommand },
    /// Manage directory bookmarks (local data only).
    Bookmark { #[command(subcommand)] command: EntryCommand },
    /// Manage explicitly saved command text; never execute it.
    Favorite { #[command(subcommand)] command: EntryCommand },
    /// Manage named command aliases.
    Alias { #[command(subcommand)] command: EntryCommand },
    /// Inspect local project and developer tools.
    Context { #[command(subcommand)] command: ContextCommand },
    /// Read local system metrics.
    System { #[arg(long)] cpu: bool, #[arg(long)] json: bool },
    /// Manage Windows Terminal appearance fragments.
    Terminal { #[command(subcommand)] command: TerminalCommand },
    /// Manage an optional startup banner.
    Startup { #[command(subcommand)] command: StartupCommand },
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
    /// Manage reusable personalization profiles.
    Profile {
        #[command(subcommand)]
        command: ProfileCommand,
    },
    /// Discover and manage themes.
    Theme {
        #[command(subcommand)]
        command: ThemeCommand,
    },
}

#[derive(Subcommand)]
enum PluginCommand {
    Validate { file: PathBuf },
    List { #[arg(long)] json: bool },
    Show { id: String },
    Install { file: PathBuf },
    Enable { id: String, #[arg(long)] approve: bool },
    Disable { id: String },
    Remove { id: String },
    ImportTheme { id: String, name: String },
    ApplyPresentation { id: String },
}
#[derive(Subcommand)]
enum RouteCommand {
    Inspect { #[arg(long,value_enum)] shell: shellium::routing::Shell, #[arg(last=true)] line: String },
}
#[derive(Subcommand)]
enum BridgeCommand {
    Plan { recipe: shellium::bridge::Recipe },
    Run { recipe: shellium::bridge::Recipe },
}
#[derive(Subcommand)]
enum VisualCommand {
    Show,
    Set {
        #[arg(long,value_enum)] style: Option<shellium::visual::Style>,
        #[arg(long)] animation: Option<bool>,
        #[arg(long)] routing: Option<bool>,
        #[arg(long)] keys: Option<bool>,
        #[arg(long,value_enum)] tab: Option<shellium::visual::TabMode>,
    },
    Reset,
}

#[derive(Subcommand)]
enum EntryCommand {
    Add { name: String, value: String },
    List { #[arg(long)] json: bool },
    Show { name: String, #[arg(long)] json: bool },
    Remove { name: String },
}

fn entries(config: Option<&std::path::Path>,kind: Kind,command:EntryCommand)->Result<(String,bool),String>{
    let catalog=Catalog::new(config)?;
    let result=match command {
        EntryCommand::Add{name,value}=>{catalog.add(kind,&name,&value)?;format!("Added {name}")},
        EntryCommand::List{json}=>{
            let entries=catalog.list(kind)?;
            if json {ascii_json(&serde_json::to_value(entries).map_err(|_|"cannot serialize catalog")?)}
            else {entries.iter().map(|e|format!("{}: {}",e.name,e.value)).collect::<Vec<_>>().join("\n")}
        },
        EntryCommand::Show{name,json}=>{
            let entry=catalog.get(kind,&name)?;
            if json {ascii_json(&serde_json::to_value(entry).map_err(|_|"cannot serialize entry")?)}
            else {entry.value}
        },
        EntryCommand::Remove{name}=>{catalog.remove(kind,&name)?;format!("Removed {name}")}
    };
    Ok((result,true))
}

#[derive(Subcommand)]
enum ContextCommand {
    Inspect { #[arg(long)] path: Option<PathBuf>, #[arg(long)] json: bool },
    Tools { #[arg(long)] versions: bool, #[arg(long)] json: bool },
    /// Execute Git status explicitly in a repository you trust.
    Git { #[arg(long)] path: Option<PathBuf>, #[arg(long)] trusted: bool },
    /// Resolve a profile recommendation from a local rules file.
    Profile { #[arg(long)] path: Option<PathBuf>, #[arg(long)] rules: PathBuf },
}

#[derive(Subcommand)]
enum TerminalCommand {
    List,
    Detect,
    Show { name: String, #[arg(long)] file: Option<PathBuf> },
    Validate { file: PathBuf },
    New { name: String, file: PathBuf, #[arg(long, default_value = "obsidian")] from: String },
    Preview { name: String, #[arg(long, value_enum, default_value = "cmd")] shell: Shell, #[arg(long)] file: Option<PathBuf>, #[arg(long)] integrated: bool },
    Export { name: String, output: PathBuf, #[arg(long, value_enum, default_value = "cmd")] shell: Shell, #[arg(long)] file: Option<PathBuf> },
    Install { name: String, #[arg(long, value_enum, default_value = "cmd")] shell: Shell, #[arg(long)] file: Option<PathBuf>, #[arg(long)] integrated: bool },
    Status { name: String, #[arg(long, value_enum, default_value = "cmd")] shell: Shell },
    Backup { name: String, output: PathBuf, #[arg(long, value_enum, default_value = "cmd")] shell: Shell },
    Remove { name: String, #[arg(long, value_enum, default_value = "cmd")] shell: Shell },
}

#[derive(Subcommand)]
enum StartupCommand {
    List,
    Preview { #[arg(default_value = "developer")] name: String, #[arg(long)] file: Option<PathBuf>, #[arg(long, value_enum, default_value = "auto")] color: Color },
    New { name: String, file: PathBuf },
    Validate { file: PathBuf },
    Enable { #[arg(default_value = "developer")] name: String, #[arg(long)] file: Option<PathBuf> },
    Status,
    Render { #[arg(long, value_enum, default_value = "auto")] color: Color },
    Welcome { #[arg(long, value_enum, default_value = "auto")] color: Color },
    Disable,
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
    Validate { file: PathBuf },
    Import { file: PathBuf },
    Export { name: String, file: PathBuf },
    Apply { name: String, #[arg(long)] ascii: bool },
    Reset,
    Show { name: String },
    /// Create a new editable theme file from a built-in or custom template.
    New { name: String, file: PathBuf, #[arg(long, default_value = "obsidian")] from: String },
    /// Report shell-specific support without applying a theme.
    Capabilities { name: String },
    /// Resolve effective theme settings as JSON for shell adapters.
    Resolve {
        name: Option<String>,
        #[arg(long)]
        ascii: bool,
        #[arg(long, requires = "directory")]
        context_rules: Option<PathBuf>,
        #[arg(long, requires = "context_rules")]
        directory: Option<PathBuf>,
    },
    Preview {
        name: Option<String>,
        #[arg(long, value_enum, default_value = "auto")]
        color: Color,
        #[arg(long)]
        ascii: bool,
    },
}

#[derive(Subcommand)]
enum ProfileCommand {
    List,
    Create { name: String, #[arg(long)] theme: String, #[arg(long)] ascii: bool },
    Show { name: String },
    Switch { name: String },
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

fn config_for(path: Option<&std::path::Path>) -> Result<Config, String> {
    match path {
        Some(path) => config::load(path, false),
        None => match config::default_path() {
            Some(path) => config::load(&path, true),
            None => Ok(Config::default()),
        },
    }
}

fn effective(store: &Store, config_path: Option<&std::path::Path>, profile: Option<&str>, name: Option<&str>, ascii: bool) -> Result<(ThemeSpec, bool), String> {
    let config = config_for(config_path)?;
    let selection = match profile {
        Some(name) => Some(store.profile(name)?),
        None => store.selection()?,
    };
    let chosen = name.unwrap_or_else(|| selection.as_ref().map_or(config.theme.as_str(), |p| p.theme.as_str()));
    let ascii = ascii || selection.as_ref().map_or(config.ascii, |p| p.ascii);
    Ok((store.theme(chosen)?, ascii))
}

// Windows PowerShell 5.1 can decode native UTF-8 stdout as a legacy code page.
// Emit JSON using ASCII-only escapes, including surrogate pairs.
fn ascii_json(value: &serde_json::Value) -> String {
    use std::fmt::Write as _;
    let mut output = String::new();
    for c in value.to_string().chars() {
        if c.is_ascii() { output.push(c); }
        else {
            let mut units = [0u16; 2];
            for unit in c.encode_utf16(&mut units) {
                let _ = write!(output, "\\u{unit:04x}");
            }
        }
    }
    output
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
    let store = Store::new(cli.config.as_deref());
    let path = cli.config.as_deref();
    let profile = cli.profile.as_deref();
    match cli.command {
        Command::Health {json}=>{
            let report=shellium::health::inspect(path);
            let output=if json{ascii_json(&serde_json::to_value(report).map_err(|_|"cannot serialize health report")?)}else{report.checks.iter().map(|c|format!("[{}] {}: {}",c.state,c.component,c.detail)).collect::<Vec<_>>().join("\n")};
            Ok((output,true))
        }
        Command::Studio { color, classic } => { if classic { shellium::studio::interactive(path,color_enabled(color))?; } else { shellium::tui::interactive(path,color_enabled(color))?; } Ok((String::new(),true)) }
        Command::Plugin {command}=>{
            use shellium::plugin::{Manifest,Registry};
            if let PluginCommand::Validate{file}=&command{
                let m=Manifest::read(file)?;
                return Ok((ascii_json(&serde_json::to_value(m).map_err(|_|"cannot serialize extension")?),true));
            }
            let reg=Registry::new(path)?;
            let result=match command{
                PluginCommand::Validate{..}=>unreachable!(),
                PluginCommand::List{json}=>{let entries=reg.list()?;if json{ascii_json(&serde_json::to_value(entries).map_err(|_|"cannot serialize extensions")?)}else{entries.iter().map(|e|format!("{} — {}",e.id,e.state)).collect::<Vec<_>>().join("\n")}},
                PluginCommand::Show{id}=>ascii_json(&serde_json::to_value(reg.status(&id)?).map_err(|_|"cannot serialize extension")?),
                PluginCommand::Install{file}=>format!("Installed {} (disabled)",reg.install(&file)?.id),
                PluginCommand::Enable{id,approve}=>{if !approve{return Err("review plugin show first; enable requires --approve".into());}reg.enable(&id)?;format!("Enabled {id}")},
                PluginCommand::Disable{id}=>{reg.disable(&id)?;format!("Disabled {id}")},
                PluginCommand::Remove{id}=>{reg.remove(&id)?;format!("Removed {id}")},
                PluginCommand::ImportTheme{id,name}=>{reg.import_theme(&id,&name)?;format!("Imported {name}")},
                PluginCommand::ApplyPresentation{id}=>{reg.apply_presentation(&id)?;format!("Applied presentation preset from {id}")},
            };
            Ok((result,true))
        }
        Command::Palette {query,json}=>{
            let entries=shellium::palette::search_local(&query,path);
            let result=if json{ascii_json(&serde_json::to_value(entries).map_err(|_|"cannot serialize palette")?)}else{entries.iter().map(|e|format!("[{}] {} — {}",e.source,e.title,e.command)).collect::<Vec<_>>().join("\n")};
            Ok((result,true))
        }
        Command::Route {command:RouteCommand::Inspect{shell,line}}=>{
            Ok((ascii_json(&serde_json::to_value(shellium::routing::inspect(&line,shell)).map_err(|_|"cannot serialize route hint")?),true))
        }
        Command::Monitor {color,once}=>{
            if once || !io::stdin().is_terminal() || !io::stdout().is_terminal(){
                Ok((ascii_json(&serde_json::to_value(system::snapshot(true)).map_err(|_|"cannot serialize snapshot")?),true))
            }else{shellium::tui::monitor(color_enabled(color))?;Ok((String::new(),true))}
        }
        Command::Bridge { command } => {
            match command {
                BridgeCommand::Plan {recipe}=>Ok((ascii_json(&serde_json::to_value(shellium::bridge::plan(recipe)).map_err(|_|"cannot serialize bridge plan")?),true)),
                BridgeCommand::Run {recipe}=>{shellium::bridge::run(recipe)?;Ok((String::new(),true))}
            }
        }
        Command::Visual { command } => {
            use shellium::visual::Visual;
            let result=match command {
                VisualCommand::Show=>Visual::load(path)?,
                VisualCommand::Set {style,animation,routing,keys,tab}=>{
                    let mut v=Visual::load(path)?;
                    if let Some(s)=style{v.style=s;}
                    if let Some(a)=animation{v.animation=a;}
                    if let Some(r)=routing{v.routing=r;}
                    if let Some(k)=keys{v.keys=k;}
                    if let Some(t)=tab{v.tab=t;}
                    v.save(path)?;
                    v
                },
                VisualCommand::Reset=>{Visual::reset(path)?;Visual::default()}
            };
            Ok((ascii_json(&serde_json::to_value(result).map_err(|_|"cannot serialize visual settings")?),true))
        }
        Command::Bookmark { command } => entries(path,Kind::Bookmark,command),
        Command::Favorite { command } => entries(path,Kind::Favorite,command),
        Command::Alias { command } => entries(path,Kind::Alias,command),
        Command::Context { command } => {
            let directory = |path: Option<PathBuf>| path.map(Ok).unwrap_or_else(|| env::current_dir().map_err(|e| format!("cannot get current directory: {}", e.kind())));
            let output = match command {
                ContextCommand::Inspect { path, json } => {
                    let report = developer::inspect(&directory(path)?)?;
                    if json { ascii_json(&serde_json::to_value(&report).map_err(|_| "cannot serialize project")?) }
                    else { format!("Project: {}\nKinds: {}\nGit: {}",
                        report.project_root.as_ref().map(|p| themes::sanitize(&productivity::display_path(p),false)).unwrap_or_else(||"none".into()),
                        if report.kinds.is_empty() {"none".into()} else {report.kinds.join(", ")},
                        report.branch.as_deref().map(|s|themes::sanitize(s,false)).unwrap_or_else(||"none".into())) }
                }
                ContextCommand::Tools { versions, json } => {
                    let reports = developer::tools(versions);
                    if json { ascii_json(&serde_json::to_value(&reports).map_err(|_| "cannot serialize tools")?) }
                    else { reports.iter().map(|t|format!("{}: {}",t.name,t.version.as_deref().or(t.error.as_deref()).unwrap_or(if t.found {"found"} else {"not found"}))).collect::<Vec<_>>().join("\n") }
                }
                ContextCommand::Git { path, trusted } => {
                    if !trusted { return Err("Git status runs external Git; pass --trusted only for a repository you trust".into()); }
                    let report = developer::git_status(&directory(path)?)?;
                    ascii_json(&serde_json::to_value(&report).map_err(|_| "cannot serialize Git status")?)
                }
                ContextCommand::Profile { path, rules } => {
                    let project = developer::inspect(&directory(path)?)?;
                    let rules = developer::Rules::parse(&shellium::store::read_text(&rules)?)?;
                    let selected = rules.select(&project.kinds);
                    if let Some(name) = selected { store.profile(name)?; }
                    ascii_json(&serde_json::json!({"profile":selected,"kinds":project.kinds}))
                }
            };
            Ok((output,true))
        }
        Command::System { cpu, json } => {
            let report = system::snapshot(cpu);
            let output = if json { ascii_json(&serde_json::to_value(&report).map_err(|_| "cannot serialize system")?) }
            else { serde_json::to_string_pretty(&report).map_err(|_| "cannot serialize system")? };
            Ok((output,true))
        }
        Command::Terminal { command } => {
            let output = match command {
                TerminalCommand::List => terminal::PRESETS.join("\n"),
                TerminalCommand::Detect => {
                    let local = terminal::local_root().ok();
                    let locations = local.as_ref().map(|root| {
                        [
                            root.join("Packages/Microsoft.WindowsTerminal_8wekyb3d8bbwe/LocalState/settings.json"),
                            root.join("Packages/Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe/LocalState/settings.json"),
                            root.join("Microsoft/Windows Terminal/settings.json"),
                        ].map(|path| serde_json::json!({"exists": path.is_file(), "path": path}))
                    });
                    serde_json::to_string_pretty(&serde_json::json!({
                        "windows": cfg!(windows), "windows_terminal_hint": env::var_os("WT_SESSION").is_some(),
                        "console_vt_enabled": shellium::console::enabled(), "known_settings": locations,
                        "fragment_root": local.map(|root| root.join("Microsoft/Windows Terminal/Fragments/Onmaynec.Shellium")),
                    })).map_err(|_| "cannot serialize detection")?
                }
                TerminalCommand::Show { name, file } => toml::to_string_pretty(&terminal::resolve(&name, file.as_deref())?).map_err(|_| "cannot serialize appearance")?,
                TerminalCommand::Validate { file } => {
                    let spec = terminal::Appearance::parse(&shellium::store::read_text(&file)?)?;
                    format!("Valid appearance: {}", spec.name)
                }
                TerminalCommand::New { name, file, from } => {
                    if !themes::valid_name(&name) || terminal::preset(&name).is_some() { return Err("custom appearance requires a non-reserved name".into()); }
                    let mut spec = terminal::resolve(&from, None)?;
                    spec.name = name.clone();
                    spec.validate()?;
                    shellium::store::write_new(&file, &toml::to_string_pretty(&spec).map_err(|_| "cannot serialize appearance")?)?;
                    format!("Created appearance {name}")
                }
                TerminalCommand::Preview { name, shell, file, integrated } => {
                    let spec = terminal::resolve(&name, file.as_deref())?;
                    terminal::render_fragment(&spec, shell, integrated, terminal::local_root().ok().as_deref())?
                }
                TerminalCommand::Export { name, output, shell, file } => {
                    let spec = terminal::resolve(&name, file.as_deref())?;
                    let fragment = terminal::render_fragment(&spec, shell, false, None)?;
                    shellium::store::write_new(&output, &fragment)?;
                    format!("Exported {name} fragment")
                }
                TerminalCommand::Install { name, shell, file, integrated } => {
                    let root = terminal::local_root()?;
                    let spec = terminal::resolve(&name, file.as_deref())?;
                    let fragment = terminal::render_fragment(&spec, shell, integrated, Some(&root))?;
                    let managed = terminal::Managed::new(&root, &name, shell)?;
                    managed.install(&fragment)?;
                    format!("Installed Shellium {name} ({}); reopen Windows Terminal and choose the new profile",shell.key())
                }
                TerminalCommand::Status { name, shell } => {
                    let managed = terminal::Managed::new(&terminal::local_root()?, &name, shell)?;
                    serde_json::to_string_pretty(&managed.report()?).map_err(|_| "cannot serialize status")?
                }
                TerminalCommand::Backup { name, output, shell } => {
                    terminal::Managed::new(&terminal::local_root()?, &name, shell)?.backup(&output)?;
                    format!("Backed up {name} fragment")
                }
                TerminalCommand::Remove { name, shell } => {
                    terminal::Managed::new(&terminal::local_root()?, &name, shell)?.remove()?;
                    format!("Removed owned {name} fragment; reopen Windows Terminal")
                }
            };
            Ok((output, true))
        }
        Command::Startup { command } => {
            let load = |name: &str, file: Option<&std::path::Path>| -> Result<startup::Startup,String> {
                if let Some(file) = file { startup::Startup::parse(&shellium::store::read_text(file)?) }
                else { startup::preset(name).ok_or_else(|| "unknown startup preset".into()) }
            };
            let output = match command {
                StartupCommand::List => "developer\ncompact\nminimal".into(),
                StartupCommand::Preview { name, file, color } => load(&name, file.as_deref())?.render(color_enabled(color))?,
                StartupCommand::New { name, file } => {
                    let spec = load(&name, None)?;
                    shellium::store::write_new(&file, &toml::to_string_pretty(&spec).map_err(|_| "cannot serialize startup")?)?;
                    "Created editable startup configuration".into()
                }
                StartupCommand::Validate { file } => {
                    load("", Some(&file))?;
                    "Valid startup configuration".into()
                }
                StartupCommand::Enable { name, file } => {
                    let spec = load(&name, file.as_deref())?;
                    shellium::store::write_new(&startup::path(path)?, &toml::to_string_pretty(&spec).map_err(|_| "cannot serialize startup")?)?;
                    "Startup enabled for newly installed Shellium launchers; existing file never overwritten".into()
                }
                StartupCommand::Status => {
                    let enabled = startup::load(path)?.is_some();
                    serde_json::json!({"enabled":enabled}).to_string()
                }
                StartupCommand::Welcome { color } => startup::welcome(path,color_enabled(color))?,
                StartupCommand::Render { color } => match startup::load(path)? {
                    Some(spec) => spec.render(color_enabled(color))?,
                    None => String::new(),
                },
                StartupCommand::Disable => {
                    let p = startup::path(path)?;
                    if startup::load(path)?.is_some() {
                        // Retain original settings so the user can re-enable them.
                        let backup = p.with_file_name("startup.disabled.toml");
                        shellium::store::write_new(&backup, &shellium::store::read_text(&p)?)?;
                        std::fs::remove_file(p).map_err(|e| format!("cannot disable startup: {}",e.kind()))?;
                        "Startup disabled; previous configuration saved as startup.disabled.toml".into()
                    } else { "Startup already disabled".into() }
                }
            };
            Ok((output,true))
        }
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
                    let name = read("SHELLIUM_CMD_THEME")?.map(|name| name.to_ascii_lowercase());
                    let env_profile = read("SHELLIUM_CMD_PROFILE")?;
                    let (theme, _) = effective(&store, path, profile.or(env_profile.as_deref()), name.as_deref(), true)?;
                    let color = match read("SHELLIUM_CMD_COLOR")?.as_deref() {
                        None | Some("auto") => (shellium::console::enabled() || env::var_os("WT_SESSION").is_some())
                            && env::var_os("NO_COLOR").is_none()
                            && env::var("TERM").ok().as_deref() != Some("dumb"),
                        Some("always") => true,
                        Some("never") => false,
                        _ => return Err("SHELLIUM_CMD_COLOR must be auto, always or never".into()),
                    };
                    let next = themes::cmd_prompt(&theme, color)?;
                    let plan = shellium::cmd::enable_with(state.0, state.1, state.2, next)?;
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
            let valid = effective(&store, path, profile, None, false).is_ok();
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
            let selected = file.as_deref().or(path);
            let config = config_for(selected)?;
            let validation_store = Store::new(selected);
            validation_store.theme(&config.theme)?;
            Ok((format!("Valid configuration (schema {}, theme {})", config.schema_version, config.theme), true))
        }
        Command::Theme { command } => {
            let output = match command {
                ThemeCommand::List => store.list("themes")?.join("\n"),
                ThemeCommand::Validate { file } => {
                    let spec = ThemeSpec::parse(&shellium::store::read_text(&file)?)?;
                    format!("Valid theme: {}", spec.name)
                }
                ThemeCommand::Import { file } => format!("Imported {}", store.import(&file)?),
                ThemeCommand::Export { name, file } => {
                    store.export(&name, &file)?;
                    format!("Exported {name}")
                }
                ThemeCommand::Show { name } => toml::to_string_pretty(&store.theme(&name)?).map_err(|_| "cannot serialize theme")?,
                ThemeCommand::New { name, file, from } => {
                    if !themes::valid_name(&name) || themes::builtin(&name).is_some() {
                        return Err("new theme needs a valid non-reserved name".into());
                    }
                    let mut spec = store.theme(&from)?;
                    spec.name = name.clone();
                    spec.validate()?;
                    shellium::store::write_new(&file, &toml::to_string_pretty(&spec).map_err(|_| "cannot serialize theme")?)?;
                    format!("Created {name}; edit and import the file")
                }
                ThemeCommand::Capabilities { name } => {
                    use themes::Segment;
                    let spec = store.theme(&name)?;
                    let cmd = themes::cmd_prompt(&spec, true)
                        .and_then(|next| shellium::cmd::enable_with(None, None, None, next));
                    let ps_skipped: Vec<Segment> = vec![];
                    let cmd_skipped: Vec<_> = spec.segments.iter()
                        .filter(|s| !matches!(s, Segment::Directory | Segment::Date | Segment::Time)).collect();
                    let (cmd_compatible, reason) = match cmd {
                        Ok(_) => (true, None),
                        Err(e) => (false, Some(e)),
                    };
                    ascii_json(&serde_json::json!({
                        "theme": spec.name,
                        "powershell": {"supported": true, "skipped_segments": ps_skipped},
                        "cmd": {"supported": cmd_compatible, "reason": reason, "skipped_segments": cmd_skipped, "ascii_marker_only": true},
                        "preview_only": [],
                        "powershell_dynamic": ["branch","project","ram","battery","admin","duration","exit_code","native_exit","cpu"],
                    }))
                }
                ThemeCommand::Apply { name, ascii } => {
                    store.select(&Profile { schema_version: 1, theme: name.clone(), ascii })?;
                    format!("Selected {name}; re-enable Shellium or open a new shell")
                }
                ThemeCommand::Reset => {
                    store.reset_selection()?;
                    "Selection reset; re-enable Shellium to use configuration".into()
                }
                ThemeCommand::Resolve { name, ascii, context_rules, directory } => {
                    let recommended = if let (Some(rules),Some(directory)) = (context_rules,directory) {
                        let rules = developer::Rules::parse(&shellium::store::read_text(&rules)?)?;
                        let project = developer::inspect(&directory)?;
                        rules.select(&project.kinds).map(str::to_owned)
                    } else { None };
                    let (spec, ascii) = effective(&store, path, recommended.as_deref().or(profile), if recommended.is_some() {None} else {name.as_deref()}, ascii)?;
                    let codes = spec.codes()?;
                    ascii_json(&serde_json::json!({
                        "schema_version": 1,
                        "theme": spec.name,
                        "ascii": ascii,
                        "layout": spec.layout,
                        "segments": spec.segments,
                        "separator": themes::sanitize(&spec.separator, ascii),
                        "marker": if ascii { &spec.ascii_marker } else { &spec.marker },
                        "codes": codes,
                    }))
                }
                ThemeCommand::Preview { name, color, ascii } => {
                    let (spec, ascii) = effective(&store, path, profile, name.as_deref(), ascii)?;
                    let context = Context { user: "developer", directory: "C:/Projects/Shellium", branch: Some("main") };
                    themes::preview(&spec, context, color_enabled(color), ascii)?
                }
            };
            Ok((output, true))
        }
        Command::Profile { command } => {
            let output = match command {
                ProfileCommand::List => store.list("profiles")?.join("\n"),
                ProfileCommand::Create { name, theme, ascii } => {
                    store.create_profile(&name, &theme, ascii)?;
                    format!("Created profile {name}")
                }
                ProfileCommand::Show { name } => toml::to_string_pretty(&store.profile(&name)?).map_err(|_| "cannot serialize profile")?,
                ProfileCommand::Switch { name } => {
                    let selected = store.profile(&name)?;
                    store.select(&selected)?;
                    format!("Selected profile {name}; re-enable Shellium or open a new shell")
                }
            };
            Ok((output, true))
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok((output, success)) => {
            if !output.is_empty() {
            if let Err(error) = writeln!(io::stdout().lock(), "{output}") {
                if error.kind() != io::ErrorKind::BrokenPipe {
                    eprintln!("shellium: output failed: {}", error.kind());
                    return ExitCode::FAILURE;
                }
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
