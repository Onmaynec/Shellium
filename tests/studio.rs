use shellium::{studio,store::Store,productivity::{Catalog,Kind}};
use std::{fs,io::Cursor,path::PathBuf};
fn temp(name:&str)->PathBuf{
    let p=std::env::temp_dir().join(format!("shellium-studio-{name}-{}",std::process::id()));
    fs::create_dir_all(&p).unwrap();
    p
}
fn run(script:&str,config:&std::path::Path)->String{
    let mut out=Vec::new();
    studio::run(Cursor::new(script.as_bytes()),&mut out,Some(config),false).unwrap();
    String::from_utf8(out).unwrap()
}
#[test]
fn edit_preview_save_and_no_overwrite(){
    let root=temp("edit");
    let cfg=root.join("shellium.toml");
    let script="1\nworkbench\n1\nmy-studio\n2\n999 0 0\n2\n20 30 40\n6\nuser,directory,project\n10\nyes\n0\n";
    let output=run(script,&cfg);
    assert!(output.contains("Не принято:"));
    assert!(output.contains("Сохранено."));
    let store=Store::new(Some(&cfg));
    let spec=store.theme("my-studio").unwrap();
    assert_eq!(spec.palette.user,"#141E28");
    assert_eq!(spec.segments.len(),3);
    assert!(!output.contains('\x1b'));
    let saved=fs::read(root.join("themes/my-studio.toml")).unwrap();
    assert!(run("1\nmy-studio\n2\n#123456\n10\nyes\n0\n",&cfg).contains("cannot create new file"));
    assert_eq!(saved,fs::read(root.join("themes/my-studio.toml")).unwrap());
    assert!(!root.join("active.toml").exists());
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn discard_and_eof_never_save(){
    let root=temp("cancel");
    let cfg=root.join("shellium.toml");
    run("1\nocean\n1\nnot-saved\n0\n1\nmatrix\n1\nalso-not-saved\n",&cfg);
    assert!(!root.join("themes").exists());
    run("8\nworkbench\nno\ncompact\nno\n0\n",&cfg);
    assert!(!root.join("active.toml").exists());
    assert!(!root.join("startup.toml").exists());
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn profile_and_catalog(){
    let root=temp("catalog");
    let cfg=root.join("shellium.toml");
    run("4\n1\nwork\nworkbench\nno\nyes\n4\n2\nwork\nyes\n5\nfavorite\n1\nbuild\ncargo build --release\nyes\n0\n",&cfg);
    assert_eq!(Store::new(Some(&cfg)).selection().unwrap().unwrap().theme,"workbench");
    assert_eq!(Catalog::new(Some(&cfg)).unwrap().get(Kind::Favorite,"build").unwrap().value,"cargo build --release");
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn appearance_and_startup_export(){
    let root=temp("export");
    let cfg=root.join("shellium.toml");
    let appearance=root.join("appearance.toml");
    let banner=root.join("banner.toml");
    let script=format!("2\nocean\n1\nmy-appearance\n2\n1 2 3\n9\n{}\nyes\n0\n3\ncompact\n1\nHello Studio\n6\n{}\nyes\n0\n0\n",appearance.display(),banner.display());
    run(&script,&cfg);
    let a=shellium::terminal::Appearance::parse(&fs::read_to_string(appearance).unwrap()).unwrap();
    assert_eq!(a.background,"#010203");
    let s=shellium::startup::Startup::parse(&fs::read_to_string(banner).unwrap()).unwrap();
    assert_eq!(s.greeting,"Hello Studio");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn russian_palette_and_confirm(){
    let root=temp("russian");
    let cfg=root.join("shellium.toml");
    let out=run("1\nworkbench\n1\nrussian-test\n2\n2\n3\nred\n4\nff0000\n10\nда\n0\n",&cfg);
    assert!(out.contains("Центр управления"));
    assert!(out.contains("Сохранено."));
    let spec=Store::new(Some(&cfg)).theme("russian-test").unwrap();
    assert_eq!(spec.palette.user,"#60A5FA");
    assert_eq!(spec.palette.directory,"#FF0000");
    assert_eq!(spec.palette.accent,"#FF0000");
    fs::remove_dir_all(root).unwrap();
}
#[test]
fn welcome_fallback(){
    let root=temp("welcome");
    let banner=shellium::startup::welcome(Some(&root.join("shellium.toml")),false).unwrap();
    assert!(banner.contains("SHELLIUM"));
    assert!(banner.contains("shellium studio"));
    assert!(!banner.contains('\x1b'));
    fs::remove_dir_all(root).unwrap();
}
