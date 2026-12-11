//! Read-only shell hints. Never execute or rewrite input.
use serde::Serialize;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Serialize,clap::ValueEnum)]
#[serde(rename_all="lowercase")]
pub enum Shell { Cmd, Powershell }
#[derive(Debug,PartialEq,Eq,Serialize)]
#[serde(rename_all="snake_case")]
pub enum Verdict { Compatible, OtherShell, Ambiguous, Unsupported }
#[derive(Debug,Serialize)]
pub struct Hint { pub verdict:Verdict, pub suggested:Option<Shell>, pub reason:&'static str, pub recipe:Option<&'static str> }
pub fn inspect(line:&str,current:Shell)->Hint{
    let unknown=||Hint{verdict:Verdict::Ambiguous,suggested:None,reason:"no unambiguous known signature",recipe:None};
    if line.len()>4096||line.chars().any(crate::themes::unsafe_char){
        return Hint{verdict:Verdict::Unsupported,suggested:None,reason:"input exceeds limits or contains control characters",recipe:None};
    }
    if !line.bytes().all(|b|b.is_ascii_alphanumeric()||b" -_/.".contains(&b)){return unknown();}
    let words:Vec<String>=line.split_whitespace().map(str::to_ascii_lowercase).collect();
    let tokens:Vec<&str>=words.iter().map(String::as_str).collect();
    let (shell,recipe)=match tokens.as_slice(){
        ["get-date"] => (Shell::Powershell,Some("date")),
        ["get-location"] => (Shell::Powershell,Some("location")),
        ["ver"] => (Shell::Cmd,Some("windows-version")),
        ["dir","/b"] => (Shell::Cmd,Some("files")),
        ["get-childitem"]|["get-process"]|["get-service"]|["get-command"]|["get-help"] => (Shell::Powershell,None),
        _=>return unknown(),
    };
    Hint{verdict:if current==shell{Verdict::Compatible}else{Verdict::OtherShell},suggested:Some(shell),reason:"known standalone command signature; not a parser",recipe}
}
