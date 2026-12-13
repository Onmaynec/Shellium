use std::{fs, path::PathBuf, process::{Command, Output}};

fn cli() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_shellium"));
    command.env_remove("LOCALAPPDATA");
    command
}
fn temp(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("shellium-{label}-{}",std::process::id()));
    fs::create_dir_all(&path).unwrap();
    path
}
fn success(output: Output) -> String {
    assert!(output.status.success(),"{:?}",output);
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn appearance_custom_and_export() {
    let dir = temp("appearance-cli");
    let file = dir.join("my.toml");
    success(cli().args(["terminal","new","my-ocean"]).arg(&file).args(["--from","ocean"]).output().unwrap());
    success(cli().args(["terminal","validate"]).arg(&file).output().unwrap());
    let text = success(cli().args(["terminal","preview","my-ocean","--shell","powershell","--file"]).arg(&file).output().unwrap());
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["profiles"][0]["font"]["face"], "Cascadia Mono");
    assert_eq!(value["profiles"][0]["opacity"],85);
    assert_eq!(value["profiles"][0]["tabColor"],"#38BDF8");
    assert!(value["profiles"][0].get("updates").is_none());
    let output = dir.join("fragment.json");
    success(cli().args(["terminal","export","my-ocean"]).arg(&output).args(["--file"]).arg(&file).output().unwrap());
    assert!(!cli().args(["terminal","export","my-ocean"]).arg(&output).args(["--file"]).arg(&file).output().unwrap().status.success());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn startup_is_opt_in_and_preserves_settings() {
    let dir = temp("startup-cli");
    let config = dir.join("shellium.toml");
    let run = |args: &[&str]| cli().arg("--config").arg(&config).args(args).output().unwrap();
    assert!(success(run(&["startup","render"])).is_empty());
    success(run(&["startup","enable","compact"]));
    assert!(success(run(&["startup","render","--color","never"])).contains("SHELLIUM"));
    assert!(!run(&["startup","enable","developer"]).status.success());
    success(run(&["startup","disable"]));
    assert!(dir.join("startup.disabled.toml").is_file());
    assert!(success(run(&["startup","render"])).is_empty());
    assert!(!config.exists());
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(windows)]
#[test]
fn terminal_install_leaves_settings_untouched() {
    let dir = temp("terminal-install-cli");
    let settings = dir.join("Microsoft/Windows Terminal/settings.json");
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    fs::write(&settings,b"{\"profiles\":[]}").unwrap();
    let run = |args: &[&str]| cli().env("LOCALAPPDATA",&dir).args(args).output().unwrap();
    success(run(&["terminal","install","ocean"]));
    success(run(&["terminal","install","ocean"]));
    let status: serde_json::Value = serde_json::from_str(&success(run(&["terminal","status","ocean"]))).unwrap();
    assert_eq!(status["status"],"installed");
    let fragment = PathBuf::from(status["fragment"].as_str().unwrap());
    let content = fs::read(&fragment).unwrap();
    let backup = dir.join("export.json");
    success(cli().env("LOCALAPPDATA",&dir).args(["terminal","backup","ocean"]).arg(&backup).output().unwrap());
    assert_eq!(fs::read(backup).unwrap(),content);
    fs::write(&fragment,b"changed").unwrap();
    assert!(!run(&["terminal","remove","ocean"]).status.success());
    assert_eq!(fs::read(&fragment).unwrap(),b"changed");
    fs::write(&fragment,content).unwrap();
    success(run(&["terminal","remove","ocean"]));
    assert!(!fragment.exists());
    assert_eq!(fs::read(settings).unwrap(),b"{\"profiles\":[]}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn default_welcome_can_be_disabled_repeatedly(){
    let dir=temp("welcome-optout");
    let cfg=dir.join("shellium.toml");
    let run=|args:&[&str]|cli().arg("--config").arg(&cfg).args(args).output().unwrap();
    assert!(success(run(&["startup","welcome","--color","never"])).contains("SHELLIUM"));
    success(run(&["startup","disable"]));
    let backup=fs::read(dir.join("startup.disabled.toml")).unwrap();
    assert!(success(run(&["startup","welcome"])).is_empty());
    let status:serde_json::Value=serde_json::from_str(&success(run(&["startup","status"]))).unwrap();
    assert_eq!(status["welcome_enabled"],false);
    success(run(&["startup","disable"]));
    success(run(&["startup","enable","compact"]));
    assert!(success(run(&["startup","welcome"])).contains("SHELLIUM"));
    success(run(&["startup","disable"]));
    assert!(success(run(&["startup","welcome"])).is_empty());
    assert_eq!(fs::read(dir.join("startup.disabled.toml")).unwrap(),backup);
    assert_eq!(fs::read_dir(&dir).unwrap().count(),2);
    fs::remove_dir_all(dir).unwrap();
}
