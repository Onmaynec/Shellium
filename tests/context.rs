use std::{fs, process::Command};

fn cli() -> Command {
    let mut c=Command::new(env!("CARGO_BIN_EXE_shellium"));
    c.env_remove("LOCALAPPDATA");
    c
}

#[test]
fn project_context_and_recommendation() {
    let root=std::env::temp_dir().join(format!("shellium-context-cli-{}",std::process::id()));
    fs::create_dir_all(root.join(".git")).unwrap();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("Cargo.toml"),"[package]").unwrap();
    fs::write(root.join(".git/HEAD"),"ref: refs/heads/main\n").unwrap();
    let r=cli().args(["context","inspect","--json","--path"]).arg(root.join("src")).output().unwrap();
    assert!(r.status.success(),"{:?}",r);
    let data:serde_json::Value=serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(data["branch"],"main");
    assert_eq!(data["kinds"][0],"rust");
    let cfg=root.join("shellium.toml");
    fs::write(&cfg,"schema_version=1\ntheme='obsidian'\n").unwrap();
    let rules=root.join("rules.toml");
    fs::write(&rules,"schema_version=1\n[[rules]]\nkind='rust'\nprofile='rust-work'\n").unwrap();
    assert!(cli().arg("--config").arg(&cfg).args(["profile","create","rust-work","--theme","workbench"]).output().unwrap().status.success());
    let r=cli().arg("--config").arg(&cfg).args(["context","profile","--rules"]).arg(&rules).arg("--path").arg(&root).output().unwrap();
    assert!(r.status.success(),"{:?}",r);
    let data:serde_json::Value=serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(data["profile"],"rust-work");
    assert!(!root.join("active.toml").exists());
    assert!(!cli().args(["context","git","--path"]).arg(&root).output().unwrap().status.success());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn system_and_workbench() {
    let r=cli().args(["system","--json"]).output().unwrap();
    assert!(r.status.success());
    let data:serde_json::Value=serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(data["platform"],std::env::consts::OS);
    assert!(data["cpu_percent"].is_null());
    #[cfg(windows)]
    assert!(data["ram_total_bytes"].as_u64().unwrap()>0);
    let r=cli().args(["theme","resolve","workbench"]).output().unwrap();
    assert!(r.status.success());
    let data:serde_json::Value=serde_json::from_slice(&r.stdout).unwrap();
    assert!(data["segments"].as_array().unwrap().iter().any(|s|s=="project"));
    let r=cli().args(["context","tools","--json"]).output().unwrap();
    assert!(r.status.success());
    let data:serde_json::Value=serde_json::from_slice(&r.stdout).unwrap();
    assert_eq!(data.as_array().unwrap().len(),9);
}
