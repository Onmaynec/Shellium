use shellium::{plugin::{Manifest,Registry},palette,store::Store,visual::{Visual,Style,TabMode}};
use std::{fs,path::PathBuf,process::Command};
const EXAMPLE:&str=include_str!("../examples/extensions/dev-workbench.toml");
fn root(name:&str)->PathBuf{
    let p=std::env::temp_dir().join(format!("shellium-plugin-{name}-{}",std::process::id()));
    fs::create_dir_all(&p).unwrap();p
}
#[test]
fn validates_schema_permissions_and_names(){
    let m=Manifest::parse(EXAMPLE).unwrap();
    assert_eq!(m.id,"dev-workbench");
    for invalid in [
        EXAMPLE.replace("api_version = 1","api_version = 2"),
        EXAMPLE.replace("id = \"dev-workbench\"","id = \"../escape\""),
        EXAMPLE.replace("\"palette\", \"themes\", \"presentation\"","\"themes\", \"presentation\""),
        EXAMPLE.replace("\"palette\", \"themes\", \"presentation\"","\"palette\", \"palette\", \"themes\", \"presentation\""),
        EXAMPLE.replace("dev-workbench-night","workbench"),
        EXAMPLE.replace("cargo check","cargo\\u001bcheck"),
        format!("script = \"run.ps1\"\n{EXAMPLE}"),
    ]{assert!(Manifest::parse(&invalid).is_err(),"{invalid}");}
    assert!(Manifest::parse(&"x".repeat(65537)).is_err());
}
#[test]
fn lifecycle_and_content_approval(){
    let r=root("lifecycle");
    let cfg=r.join("shellium.toml");
    let source=r.join("sample.toml");
    fs::write(&source,EXAMPLE).unwrap();
    let reg=Registry::new(Some(&cfg)).unwrap();
    assert!(reg.list().unwrap().is_empty());
    reg.install(&source).unwrap();
    assert!(reg.install(&source).is_err());
    assert_eq!(reg.status("dev-workbench").unwrap().state,"disabled");
    assert!(palette::search_local("cargo check",Some(&cfg)).is_empty());
    assert!(reg.import_theme("dev-workbench","dev-workbench-night").is_err());
    reg.enable("dev-workbench").unwrap();
    assert_eq!(reg.status("dev-workbench").unwrap().state,"enabled");
    assert!(palette::search_local("cargo check",Some(&cfg)).iter().any(|e|e.source=="dev-workbench"));
    reg.import_theme("dev-workbench","dev-workbench-night").unwrap();
    assert!(reg.import_theme("dev-workbench","dev-workbench-night").is_err());
    assert!(Store::new(Some(&cfg)).theme("dev-workbench-night").is_ok());
    let mut v=Visual::load(Some(&cfg)).unwrap();
    v.keys=false;v.routing=false;v.tab=TabMode::Native;v.style=Style::Mono;
    v.save(Some(&cfg)).unwrap();
    reg.apply_presentation("dev-workbench").unwrap();
    let v=Visual::load(Some(&cfg)).unwrap();
    assert_eq!(v.style,Style::Modern);assert!(!v.keys&&!v.routing);assert_eq!(v.tab,TabMode::Native);
    let installed=r.join("extensions/packages/dev-workbench.toml");
    let text=fs::read_to_string(&installed).unwrap();
    fs::write(&installed,format!("{text}\n# changed")).unwrap();
    assert_eq!(reg.status("dev-workbench").unwrap().state,"changed");
    assert!(palette::search_local("cargo check",Some(&cfg)).is_empty());
    assert!(reg.enable("dev-workbench").is_err());
    reg.disable("dev-workbench").unwrap();
    reg.enable("dev-workbench").unwrap();
    reg.remove("dev-workbench").unwrap();
    assert!(reg.list().unwrap().is_empty());
    assert!(Store::new(Some(&cfg)).theme("dev-workbench-night").is_ok());
    fs::remove_dir_all(r).unwrap();
}
#[test]
fn cli_approval_and_invalid_package_isolation(){
    let r=root("cli");let cfg=r.join("shellium.toml");let source=r.join("example.toml");
    fs::write(&source,EXAMPLE).unwrap();
    let run=|args:&[&str]|Command::new(env!("CARGO_BIN_EXE_shellium")).arg("--config").arg(&cfg).args(args).output().unwrap();
    assert!(run(&["plugin","install",source.to_str().unwrap()]).status.success());
    assert!(!run(&["plugin","enable","dev-workbench"]).status.success());
    assert!(run(&["plugin","enable","dev-workbench","--approve"]).status.success());
    let palette=run(&["palette","cargo check","--json"]);
    assert!(palette.status.success());
    let json:serde_json::Value=serde_json::from_slice(&palette.stdout).unwrap();
    assert_eq!(json[0]["source"],"dev-workbench");
    fs::write(r.join("extensions/packages/dev-workbench.toml"),"bad").unwrap();
    assert_eq!(Registry::new(Some(&cfg)).unwrap().list().unwrap()[0].state,"invalid");
    assert!(!palette::search_local("systeminfo",Some(&cfg)).is_empty());
    assert!(palette::search_local("cargo check",Some(&cfg)).is_empty());
    fs::remove_dir_all(r).unwrap();
}
#[cfg(unix)]
#[test]
fn refuses_symlink_in_registry(){
    let r=root("symlink");let cfg=r.join("shellium.toml");
    let other=r.join("other");fs::create_dir(&other).unwrap();
    std::os::unix::fs::symlink(&other,r.join("extensions")).unwrap();
    assert!(Registry::new(Some(&cfg)).is_err());
    fs::remove_dir_all(r).unwrap();
}
