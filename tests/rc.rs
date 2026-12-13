use shellium::health;
#[cfg(unix)]
use shellium::{store::{Store,Profile},visual::Visual};
use std::{fs,path::PathBuf,process::Command};
fn root(name:&str)->PathBuf{
    let p=std::env::temp_dir().join(format!("shellium-rc-{name}-{}",std::process::id()));
    fs::create_dir_all(&p).unwrap();
    p
}
#[test]
fn health_is_read_only_and_redacted(){
    let r=root("health");let cfg=r.join("shellium.toml");
    let report=health::inspect(Some(&cfg));
    assert!(report.healthy);
    let out=Command::new(env!("CARGO_BIN_EXE_shellium")).arg("--config").arg(&cfg).args(["health","--strict","--json"]).output().unwrap();
    assert!(out.status.success());
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()["healthy"],true);
    let text=Command::new(env!("CARGO_BIN_EXE_shellium")).arg("--config").arg(&cfg).args(["health","--strict"]).output().unwrap();
    assert!(text.status.success());
    assert_eq!(fs::read_dir(&r).unwrap().count(),0);
    let private="invalid_secret_value";
    fs::write(&cfg,format!("theme='{private}'")).unwrap();
    let result=Command::new(env!("CARGO_BIN_EXE_shellium")).arg("--config").arg(&cfg).args(["health","--json"]).output().unwrap();
    assert!(result.status.success());
    let json=String::from_utf8(result.stdout).unwrap();
    assert!(!json.contains(private));
    let data:serde_json::Value=serde_json::from_str(&json).unwrap();
    assert_eq!(data["healthy"],false);
    let strict=Command::new(env!("CARGO_BIN_EXE_shellium")).arg("--config").arg(&cfg).args(["health","--json","--strict"]).output().unwrap();
    assert!(!strict.status.success());
    let parsed:serde_json::Value=serde_json::from_slice(&strict.stdout).unwrap();
    assert_eq!(parsed["healthy"],false);
    let text=Command::new(env!("CARGO_BIN_EXE_shellium")).arg("--config").arg(&cfg).args(["health","--strict"]).output().unwrap();
    assert!(!text.status.success());
    assert!(String::from_utf8(text.stdout).unwrap().contains("[error]"));
    assert_eq!(fs::read_to_string(&cfg).unwrap(),format!("theme='{private}'"));
    fs::remove_dir_all(r).unwrap();
}
#[cfg(unix)]
#[test]
fn managed_paths_reject_symlink(){
    let r=root("links");let cfg=r.join("shellium.toml");
    let outside=r.join("outside");fs::create_dir(&outside).unwrap();
    std::os::unix::fs::symlink(&outside,r.join("themes")).unwrap();
    let mut spec=shellium::themes::builtin("workbench").unwrap();spec.name="test-custom".into();
    assert!(Store::new(Some(&cfg)).save_theme(&spec).is_err());
    assert_eq!(fs::read_dir(&outside).unwrap().count(),0);
    std::os::unix::fs::symlink(outside.join("active.toml"),r.join("active.toml")).unwrap();
    assert!(Store::new(Some(&cfg)).select(&Profile{schema_version:1,theme:"workbench".into(),ascii:false}).is_err());
    std::os::unix::fs::symlink(outside.join("visual.toml"),r.join("visual.toml")).unwrap();
    assert!(Visual::default().save(Some(&cfg)).is_err());
    fs::remove_dir_all(r).unwrap();
}
