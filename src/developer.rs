//! Read-only, bounded project discovery. Never executes project files.
use serde::Serialize;
use std::{fs, io::Read, path::{Path, PathBuf}, process::{Command, Stdio}, thread, time::{Duration, Instant}};

const MARKERS: &[(&str, &str)] = &[
    ("Cargo.toml","rust"), ("package.json","node"), ("pyproject.toml","python"),
    ("requirements.txt","python"), ("go.mod","go"), ("pom.xml","java"),
    ("build.gradle","java"), ("build.gradle.kts","java"), ("global.json","dotnet"),
    ("Dockerfile","docker"), ("compose.yaml","docker"), ("compose.yml","docker"),
    ("docker-compose.yml","docker"), ("CMakeLists.txt","cmake"), ("Makefile","make"),
];

#[derive(Debug, Serialize)]
pub struct Project {
    pub directory: PathBuf,
    pub project_root: Option<PathBuf>,
    pub kinds: Vec<&'static str>,
    pub git_root: Option<PathBuf>,
    pub branch: Option<String>,
}

fn small_text(path: &Path) -> Option<String> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > 8192 { return None; }
    let mut bytes = Vec::new();
    fs::File::open(path).ok()?.take(8193).read_to_end(&mut bytes).ok()?;
    if bytes.len() > 8192 { return None; }
    String::from_utf8(bytes).ok()
}

fn git_dir(root: &Path) -> Option<PathBuf> {
    let dot = root.join(".git");
    if dot.is_dir() { return Some(dot); }
    let text = small_text(&dot)?;
    let path = PathBuf::from(text.trim().strip_prefix("gitdir: ")?);
    // Reject explicit UNC/device pointers before joining a canonical local path.
    if cfg!(windows) && path.to_string_lossy().starts_with("\\\\") { return None; }
    let path = if path.is_absolute() { path } else { root.join(path) };
    // Limit worktree indirection to the local filesystem. No commands are run.
    if path.is_dir() { Some(path) } else { None }
}

fn read_branch(dir: &Path) -> Option<String> {
    let text = small_text(&dir.join("HEAD"))?;
    let head = text.trim();
    if let Some(branch) = head.strip_prefix("ref: refs/heads/") {
        if !branch.is_empty() && branch.len() <= 512 && !branch.chars().any(crate::themes::unsafe_char) {
            return Some(branch.into());
        }
    }
    if matches!(head.len(),40|64) && head.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Some(format!("detached:{}", &head[..8]));
    }
    None
}

pub fn inspect(path: &Path) -> Result<Project,String> {
    let directory = fs::canonicalize(path).map_err(|e| format!("cannot resolve directory: {}",e.kind()))?;
    if !directory.is_dir() { return Err("context path must be a directory".into()); }
    let mut report = Project { directory: directory.clone(), project_root: None, kinds: vec![], git_root: None, branch: None };
    for root in directory.ancestors().take(32) {
        if report.project_root.is_none() {
            let mut kinds = Vec::new();
            for (marker,kind) in MARKERS {
                if root.join(marker).is_file() && !kinds.contains(kind) { kinds.push(*kind); }
            }
            // Bound enumeration of .NET project files; ignore unreadable directories.
            if let Ok(entries) = fs::read_dir(root) {
                if entries.take(128).flatten().any(|e| {
                    e.file_type().is_ok_and(|t|t.is_file()) && matches!(e.path().extension().and_then(|s|s.to_str()),Some("csproj"|"fsproj"|"sln"|"slnx"))
                }) && !kinds.contains(&"dotnet") { kinds.push("dotnet"); }
            }
            if !kinds.is_empty() {
                report.project_root = Some(root.into());
                report.kinds = kinds;
            }
        }
        if report.git_root.is_none() {
            if let Some(git) = git_dir(root) {
                report.branch = read_branch(&git);
                report.git_root = Some(root.into());
            }
        }
        if report.git_root.is_some() && report.project_root.is_some() { break; }
    }
    Ok(report)
}

pub const TOOLS: &[(&str, &[&str])] = &[
    ("git",&["--version"]), ("rustc",&["--version"]), ("cargo",&["--version"]),
    ("python",&["--version"]), ("node",&["--version"]), ("go",&["version"]),
    ("java",&["-version"]), ("dotnet",&["--version"]), ("docker",&["--version"]),
];

fn executable(name: &str) -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok();
    let path = std::env::var_os("PATH")?;
    let file = if cfg!(windows) { format!("{name}.exe") } else { name.into() };
    for dir in std::env::split_paths(&path) {
        if !dir.is_absolute() || cwd.as_ref().is_some_and(|cwd| cwd == &dir) { continue; }
        let candidate = dir.join(&file);
        if candidate.is_file() { return Some(candidate); }
    }
    None
}

// Fixed argv only, bounded retained stdout/stderr. Timeouts terminate the
// direct child; external tools may have descendants and are explicit opt-in.
fn run_tool(exe: &Path, args: &[&str], cwd: &Path, timeout: Duration) -> Result<(String,bool),String> {
    let mut child = Command::new(exe).args(args).current_dir(cwd)
        .env("GIT_OPTIONAL_LOCKS","0").env("GIT_TERMINAL_PROMPT","0")
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|e| format!("cannot start tool: {}",e.kind()))?;
    let stdout = child.stdout.take().ok_or("stdout unavailable")?;
    let stderr = child.stderr.take().ok_or("stderr unavailable")?;
    // Drain both streams on separate threads; retain only the first 32 KiB.
    fn drain(mut reader: impl Read) -> Vec<u8> {
        let mut out = Vec::new();
        let mut buffer = [0;4096];
        while let Ok(n) = reader.read(&mut buffer) {
            if n == 0 { break; }
            let keep = n.min(32768usize.saturating_sub(out.len()));
            out.extend_from_slice(&buffer[..keep]);
        }
        out
    }
    let a = thread::spawn(move || drain(stdout));
    let b = thread::spawn(move || drain(stderr));
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if start.elapsed() < timeout => thread::sleep(Duration::from_millis(10)),
            _ => { let _ = child.kill(); let _ = child.wait(); return Err("tool timed out or failed".into()); }
        }
    };
    // Descendants may hold inherited pipes. Do not wait without a deadline.
    while !(a.is_finished() && b.is_finished()) {
        if start.elapsed() >= timeout { return Err("tool output timed out".into()); }
        thread::sleep(Duration::from_millis(5));
    }
    let mut bytes = a.join().map_err(|_|"output reader failed")?;
    let errors = b.join().map_err(|_|"output reader failed")?;
    if bytes.is_empty() { bytes = errors; }
    Ok((String::from_utf8_lossy(&bytes).into_owned(),status.success()))
}

#[derive(Debug, Serialize)]
pub struct Tool {
    pub name: &'static str,
    pub found: bool,
    pub version: Option<String>,
    pub error: Option<String>,
}

pub fn tools(versions: bool) -> Vec<Tool> {
    TOOLS.iter().map(|(name,args)| {
        let path = executable(name);
        let mut report = Tool {name,found:path.is_some(),version:None,error:None};
        if versions {
            if let Some(path) = path {
                let cwd = std::env::temp_dir();
                match run_tool(&path,args,&cwd,Duration::from_secs(2)) {
                    Ok((text,true)) => report.version = text.lines().find(|s|!s.trim().is_empty()).map(|s|crate::themes::sanitize(s,false)),
                    Ok(_) => report.error = Some("nonzero exit".into()),
                    Err(e) => report.error = Some(e),
                }
            }
        }
        report
    }).collect()
}

#[derive(Debug, Serialize)]
pub struct GitStatus {
    pub tracked_changes: usize,
    pub staged: usize,
    pub unstaged: usize,
    pub truncated: bool,
}

pub fn git_status(path: &Path) -> Result<GitStatus,String> {
    let git = executable("git").ok_or("git not found in absolute PATH directories")?;
    let (text,success) = run_tool(&git,&["-c","core.fsmonitor=false","-c","core.hooksPath=/dev/null","status","--porcelain=v1","--untracked-files=no"],path,Duration::from_secs(3))?;
    if !success { return Err("git status failed (not a trusted repository or git error)".into()); }
    let mut report = GitStatus {tracked_changes:0,staged:0,unstaged:0,truncated:text.len()>=32768};
    for line in text.lines() {
        let bytes = line.as_bytes();
        if bytes.len() < 3 || bytes[2] != b' ' { continue; }
        report.tracked_changes += 1;
        if bytes[0] != b' ' { report.staged += 1; }
        if bytes[1] != b' ' { report.unstaged += 1; }
    }
    Ok(report)
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    schema_version: u32,
    #[serde(default)]
    default: Option<String>,
    rules: Vec<Rule>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule { kind: String, profile: String }

impl Rules {
    pub fn parse(text: &str) -> Result<Self,String> {
        let r: Self = toml::from_str(text).map_err(|_|"invalid context rules TOML")?;
        if r.schema_version != 1 || r.rules.len()>32 || r.default.as_deref().is_some_and(|n|!crate::themes::valid_name(n))
            || r.rules.iter().any(|rule| !MARKERS.iter().any(|(_,k)|*k==rule.kind.as_str()) || !crate::themes::valid_name(&rule.profile)) {
            return Err("invalid context rules".into());
        }
        Ok(r)
    }
    pub fn select(&self,kinds:&[&str])->Option<&str> {
        self.rules.iter().find(|r|kinds.contains(&r.kind.as_str())).map(|r|r.profile.as_str()).or(self.default.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovers_nested_project_and_branch() {
        let root = std::env::temp_dir().join(format!("shellium-project-{}",std::process::id()));
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::create_dir_all(root.join("src/nested")).unwrap();
        fs::write(root.join("Cargo.toml"),b"[package]").unwrap();
        fs::write(root.join(".git/HEAD"),"ref: refs/heads/feature/demo\n").unwrap();
        let project = inspect(&root.join("src/nested")).unwrap();
        assert_eq!(project.branch.as_deref(),Some("feature/demo"));
        assert_eq!(project.kinds,vec!["rust"]);
        fs::write(root.join(".git/HEAD"),"0123456789012345678901234567890123456789\n").unwrap();
        assert_eq!(inspect(&root).unwrap().branch.as_deref(),Some("detached:01234567"));
        fs::remove_dir_all(root).unwrap();
    }
}
