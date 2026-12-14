use shellium::{visual::{Visual,Style},studio};
use std::{fs,io::Cursor,process::Command};
#[test]
fn visual_cli_roundtrip_and_studio(){
    let root=std::env::temp_dir().join(format!("shellium-visual-{}",std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let cfg=root.join("shellium.toml");
    let run=|args:&[&str]|Command::new(env!("CARGO_BIN_EXE_shellium")).arg("--config").arg(&cfg).args(args).output().unwrap();
    let default=Visual::load(Some(&cfg)).unwrap();
    assert_eq!(default.style,Style::Modern);
    assert!(!root.join("visual.toml").exists());
    assert!(run(&["visual","set","--style","mono","--animation","false","--routing","false","--keys","false","--tab","native"]).status.success());
    let saved=Visual::load(Some(&cfg)).unwrap();
    assert_eq!(saved.style,Style::Mono);
    assert!(!saved.animation && !saved.routing && !saved.keys);
    assert_eq!(saved.tab,shellium::visual::TabMode::Native);
    let before=fs::read(root.join("visual.toml")).unwrap();
    let mut out=Vec::new();
    studio::run(Cursor::new(b"9\n1\n4\n0\n0\n"),&mut out,Some(&cfg),false).unwrap();
    assert_eq!(before,fs::read(root.join("visual.toml")).unwrap());
    studio::run(Cursor::new("9\n2\n4\n6\nyes\n0\n".as_bytes()),&mut out,Some(&cfg),false).unwrap();
    let saved=Visual::load(Some(&cfg)).unwrap();
    assert_eq!(saved.style,Style::Minimal);
    assert!(saved.animation && !saved.routing && !saved.keys);
    assert!(Visual::parse("schema_version=1\nstyle='mono'\nanimation=true\nrouting=true").unwrap().keys);
    assert!(run(&["visual","reset"]).status.success());
    assert!(!root.join("visual.toml").exists());
    assert!(Visual::parse("schema_version=1\nstyle='mono'\nanimation=true\nrouting=true\ncommand='bad'").is_err());
    fs::remove_dir_all(root).unwrap();
}
