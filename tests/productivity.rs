use std::{fs,process::Command};

#[test]
fn catalog_roundtrip_and_validation() {
    let root=std::env::temp_dir().join(format!("shellium-productivity-{}",std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let cfg=root.join("shellium.toml");
    fs::write(&cfg,"schema_version=1\ntheme='obsidian'\n").unwrap();
    let run=|args:&[&str]|Command::new(env!("CARGO_BIN_EXE_shellium")).arg("--config").arg(&cfg).args(args).output().unwrap();
    let dir=root.to_str().unwrap();
    assert!(run(&["bookmark","add","work",dir]).status.success());
    assert!(!run(&["bookmark","add","work",dir]).status.success());
    assert!(!run(&["bookmark","add","../escape",dir]).status.success());
    let output=run(&["bookmark","show","work","--json"]);
    let v:serde_json::Value=serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(v["name"],"work");
    assert_eq!(v["kind"],"bookmark");
    assert!(run(&["favorite","add","build","cargo build --release"]).status.success());
    assert_eq!(String::from_utf8(run(&["favorite","show","build"]).stdout).unwrap().trim(),"cargo build --release");
    assert!(!run(&["favorite","add","bad","echo\nexit"]).status.success());
    assert!(!run(&["alias","add","bad","git status"]).status.success());
    assert!(run(&["alias","add","g","git"]).status.success());
    assert!(run(&["alias","remove","g"]).status.success());
    assert!(!run(&["alias","show","g"]).status.success());
    assert!(run(&["profile","create","rust-work","--theme","workbench"]).status.success());
    fs::write(root.join("Cargo.toml"),"[package]").unwrap();
    let rules=root.join("rules.toml");
    fs::write(&rules,"schema_version=1\n[[rules]]\nkind='rust'\nprofile='rust-work'\n").unwrap();
    let result=run(&["theme","resolve","obsidian","--context-rules",rules.to_str().unwrap(),"--directory",dir]);
    assert!(result.status.success(),"{:?}",result);
    let v:serde_json::Value=serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(v["theme"],"workbench");
    assert!(!root.join("active.toml").exists());
    fs::remove_dir_all(root).unwrap();
}
