use shellium::{palette,routing::{self,Shell,Verdict},visual::{Visual,TabMode}};
use std::process::Command;

#[test]
fn routing_is_conservative(){
    let hint=routing::inspect("Get-Date",Shell::Cmd);
    assert_eq!(hint.verdict,Verdict::OtherShell);
    assert_eq!(hint.recipe,Some("date"));
    assert_eq!(routing::inspect("DIR /B",Shell::Cmd).verdict,Verdict::Compatible);
    for line in ["dir","echo","Get-Date | Out-String","Get-Date; exit","Get-Date > x","%PATH%","Get-Date 'x'","unknown","Get-Date -Format x"]{
        assert_eq!(routing::inspect(line,Shell::Cmd).verdict,Verdict::Ambiguous,"{line}");
    }
    assert_eq!(routing::inspect("Get-Date\n",Shell::Cmd).verdict,Verdict::Unsupported);
    assert_eq!(routing::inspect(&"x".repeat(4097),Shell::Cmd).verdict,Verdict::Unsupported);
}
#[test]
fn searchable_palette(){
    assert!(!palette::search("NETWORK").is_empty());
    assert!(palette::search("systeminfo").iter().any(|x|x.command=="Show-ShelliumSystemInfo"));
    assert!(palette::search("not-a-command-123").is_empty());
    assert_eq!(palette::search("").len(),palette::ENTRIES.len());
    let cli=Command::new(env!("CARGO_BIN_EXE_shellium")).args(["route","inspect","--shell","cmd","--","Get-Date"]).output().unwrap();
    assert!(cli.status.success(),"{cli:?}");
    let json:serde_json::Value=serde_json::from_slice(&cli.stdout).unwrap();
    assert_eq!(json["verdict"],"other_shell");
    let output=Command::new(env!("CARGO_BIN_EXE_shellium")).args(["monitor","--once"]).output().unwrap();
    assert!(output.status.success());
    let json:serde_json::Value=serde_json::from_slice(&output.stdout).unwrap();
    assert!(json.get("platform").is_some());
}
#[test]
fn visual_migrates_tab(){
    let old="schema_version=1\nstyle='modern'\nanimation=true\nrouting=true\n";
    assert_eq!(Visual::parse(old).unwrap().tab,TabMode::Smart);
    assert!(Visual::parse(&format!("{old}tab='arbitrary'\n")).is_err());
}
