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
    assert_eq!(String::from_utf8_lossy(&themes.stdout).lines().count(), 5);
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
    let path = dir.join("тема.toml");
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
