use shellium::bridge::{self,Recipe};
use std::process::Command;
#[test]
fn recipes_are_fixed(){
    let plan=bridge::plan(Recipe::Date);
    assert_eq!(plan.shell,"powershell");
    assert_eq!(plan.args.last(),Some(&"Get-Date"));
    assert_eq!(bridge::plan(Recipe::Files).args,vec!["/d","/c","dir /b"]);
    let out=Command::new(env!("CARGO_BIN_EXE_shellium")).args(["bridge","plan","windows-version"]).output().unwrap();
    assert!(out.status.success());
    let json:serde_json::Value=serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["shell"],"cmd");
    assert!(!Command::new(env!("CARGO_BIN_EXE_shellium")).args(["bridge","plan","arbitrary"]).output().unwrap().status.success());
}
#[cfg(windows)]
#[test]
fn native_bridge_runs(){
    let output=Command::new(env!("CARGO_BIN_EXE_shellium")).args(["bridge","run","windows-version"]).output().unwrap();
    assert!(output.status.success(),"{output:?}");
    assert!(!output.stdout.is_empty());
}
