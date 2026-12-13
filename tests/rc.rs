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

#[test]
fn health_checks_productivity_without_leaking_values(){
    use shellium::productivity::{Catalog,Kind};
    let r=root("productivity-health");let cfg=r.join("shellium.toml");
    let cat=Catalog::new(Some(&cfg)).unwrap();
    cat.add(Kind::Favorite,"build","cargo check").unwrap();
    assert!(health::inspect(Some(&cfg)).healthy);
    let broken=r.join("productivity/favorites/build.toml");
    let private="secret_should_not_be_disclosed";
    fs::write(&broken,format!("schema_version=2\nvalue='{private}'")).unwrap();
    let report=health::inspect(Some(&cfg));
    assert!(!report.healthy);
    assert!(report.checks.iter().any(|c|c.component=="favorites"&&c.state=="error"));
    assert!(!serde_json::to_string(&report).unwrap().contains(private));
    assert!(fs::read_to_string(&broken).unwrap().contains(private));
    fs::remove_dir_all(r).unwrap();
}
#[cfg(unix)]
#[test]
fn reset_refuses_redirected_parent(){
    let r=root("reset-parent");
    let outside=r.join("outside");fs::create_dir(&outside).unwrap();
    let active=outside.join("active.toml");
    fs::write(&active,"must be preserved").unwrap();
    let redirect=r.join("redirect");
    std::os::unix::fs::symlink(&outside,&redirect).unwrap();
    assert!(Store::new(Some(&redirect.join("shellium.toml"))).reset_selection().is_err());
    assert_eq!(fs::read_to_string(active).unwrap(),"must be preserved");
    fs::remove_dir_all(r).unwrap();
}
#[test]
fn configuration_rejects_directory(){
    let r=root("config-dir");
    assert!(shellium::config::load(&r,false).is_err());
    fs::remove_dir_all(r).unwrap();
}

#[test]
fn health_detects_hidden_catalog_entries() {
    let r=root("hidden-catalog");
    let cfg=r.join("shellium.toml");
    let dir=r.join("themes");
    fs::create_dir(&dir).unwrap();
    let reserved=dir.join("workbench.toml");
    fs::write(&reserved,"not a theme").unwrap();
    let report=health::inspect(Some(&cfg));
    assert!(report.checks.iter().any(|c|c.component=="themes"&&c.state=="error"));
    fs::remove_file(reserved).unwrap();
    let invalid=dir.join("INVALID.toml");
    fs::write(&invalid,"not a theme").unwrap();
    assert!(!health::inspect(Some(&cfg)).healthy);
    fs::remove_file(invalid).unwrap();
    fs::create_dir(dir.join("directory.toml")).unwrap();
    assert!(!health::inspect(Some(&cfg)).healthy);
    fs::remove_dir_all(r).unwrap();
}
