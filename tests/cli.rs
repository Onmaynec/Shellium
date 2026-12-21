use std::{fs, process::Command};

fn cli() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_shellium"));
    command.env_remove("LOCALAPPDATA");
    command
}

#[test]
fn version_and_themes() {
    let version = cli().arg("--version").output().unwrap();
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).contains(env!("CARGO_PKG_VERSION")));
    let themes = cli().args(["theme", "list"]).output().unwrap();
    assert!(themes.status.success());
    assert_eq!(String::from_utf8_lossy(&themes.stdout).lines().count(), 13);
}

#[test]
fn redirected_preview_is_plain() {
    let output = cli().args(["theme", "preview", "matrix", "--ascii"]).output().unwrap();
    assert!(output.status.success());
    assert!(output.stdout.is_ascii());
    assert!(!output.stdout.contains(&27));
}

#[test]
fn explicit_config_is_read_only() {
    let dir = std::env::temp_dir().join(format!("shellium test {}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("theme.toml");
    let content = "schema_version = 1\ntheme = 'arctic'\n";
    fs::write(&path, content).unwrap();
    let output = cli().args(["config", "validate", "--file"]).arg(&path).output().unwrap();
    assert!(output.status.success());
    let output = cli().arg("--config").arg(&path).args(["theme", "preview"]).output().unwrap();
    assert!(output.status.success());
    assert_eq!(fs::read_to_string(&path).unwrap(), content);
    fs::write(&path, "invalid").unwrap();
    let output = cli().arg("--config").arg(&path).args(["doctor", "--json"]).output().unwrap();
    assert!(!output.status.success());
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["config_status"], "invalid_or_unreadable");
    assert_eq!(fs::read_to_string(&path).unwrap(), "invalid");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn doctor_json() {
    let output = cli().args(["doctor", "--json"]).output().unwrap();
    assert!(output.status.success());
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["schema_version"], 1);
    assert_eq!(json["integration"], "powershell_and_cmd_session_available");
}

#[test]
fn resolve_theme_for_adapter() {
    let output = cli()
        .args(["theme", "resolve", "cyberpunk", "--ascii"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["theme"], "cyberpunk");
    assert_eq!(value["ascii"], true);
}

#[test]
fn cmd_plan_rejects_unsafe_state() {
    let output = cli().args(["cmd", "plan-enable"])
        .env("PROMPT", "a&b")
        .env_remove("SHELLIUM_CMD_ORIGINAL")
        .env_remove("SHELLIUM_CMD_APPLIED")
        .env_remove("SHELLIUM_CMD_THEME")
        .env_remove("SHELLIUM_CMD_COLOR")
        .output().unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn custom_catalog_and_profile_roundtrip() {
    let dir = std::env::temp_dir().join(format!("shellium-catalog-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let config = dir.join("shellium.toml");
    fs::write(&config, "schema_version = 1\ntheme = 'obsidian'\n").unwrap();
    let source = dir.join("import.toml");
    fs::write(&source, include_str!("../examples/developer.theme.toml")).unwrap();
    let run = |args: &[&str]| cli().arg("--config").arg(&config).args(args).output().unwrap();
    let import = cli().arg("--config").arg(&config).args(["theme", "import"]).arg(&source).output().unwrap();
    assert!(import.status.success(), "{:?}", import);
    let duplicate = cli().arg("--config").arg(&config).args(["theme", "import"]).arg(&source).output().unwrap();
    assert!(!duplicate.status.success());
    assert!(run(&["profile", "create", "work", "--theme", "developer", "--ascii"]).status.success());
    assert!(run(&["profile", "switch", "work"]).status.success());
    let resolved = run(&["theme", "resolve"]);
    assert!(resolved.status.success());
    let value: serde_json::Value = serde_json::from_slice(&resolved.stdout).unwrap();
    assert_eq!(value["theme"], "developer");
    assert_eq!(value["ascii"], true);
    assert_eq!(value["layout"], "single_line");
    assert!(run(&["theme", "apply", "ocean"]).status.success());
    assert!(run(&["theme", "reset"]).status.success());
    assert!(!dir.join("active.toml").exists());
    assert_eq!(fs::read_to_string(&config).unwrap(), "schema_version = 1\ntheme = 'obsidian'\n");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn theme_capabilities_and_template() {
    let dir = std::env::temp_dir().join(format!("shellium-template-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let config = dir.join("shellium.toml");
    fs::write(&config, "schema_version = 1\ntheme = 'obsidian'\n").unwrap();
    let template = dir.join("template.toml");
    let make = || cli().arg("--config").arg(&config).args(["theme", "new", "my-ocean"]).arg(&template).args(["--from", "ocean"]).output().unwrap();
    assert!(make().status.success());
    assert!(!make().status.success());
    assert!(cli().arg("--config").arg(&config).args(["theme", "import"]).arg(&template).output().unwrap().status.success());
    let output = cli().arg("--config").arg(&config).args(["theme", "capabilities", "my-ocean"]).output().unwrap();
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["cmd"]["supported"], true);
    let plan = cli().arg("--config").arg(&config).args(["cmd", "plan-enable"])
        .env("PROMPT", "$P$G")
        .env_remove("SHELLIUM_CMD_ORIGINAL").env_remove("SHELLIUM_CMD_APPLIED")
        .env_remove("SHELLIUM_CMD_PROFILE")
        .env("SHELLIUM_CMD_THEME", "my-ocean").env("SHELLIUM_CMD_COLOR", "always")
        .output().unwrap();
    assert!(plan.status.success());
    let text = String::from_utf8(plan.stdout).unwrap();
    assert!(text.starts_with("SHELLIUM3|$P$G|"));
    assert!(text.contains("$E[38;2;"));
    fs::remove_dir_all(dir).unwrap();
}
