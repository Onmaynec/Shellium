//! Read-only local configuration health report. No command execution or repair.
use crate::{config,plugin::Registry,productivity::{Catalog,Kind},startup,store::Store,visual::Visual};
use serde::Serialize;
use std::path::Path;
#[derive(Debug,Serialize)]
pub struct Check { pub component:&'static str,pub state:&'static str,pub detail:&'static str }
#[derive(Debug,Serialize)]
pub struct Report { pub schema_version:u32,pub version:&'static str,pub platform:&'static str,pub healthy:bool,pub checks:Vec<Check> }
fn check(component:&'static str,result:Result<(),String>,success:&'static str,failure:&'static str)->Check {
    match result {
        Ok(())=>Check{component,state:"ok",detail:success},
        Err(_)=>Check{component,state:"error",detail:failure},
    }
}
pub fn inspect(path:Option<&Path>)->Report {
    let mut checks=Vec::new();
    let effective=path.map(Path::to_path_buf).or_else(config::default_path);
    if let Some(p)=effective.as_deref(){
        let store=Store::new(Some(p));
        checks.push(check("configuration",config::load(p,true).and_then(|c|store.theme(&c.theme).map(|_|())),"configuration or defaults valid","configuration invalid or theme unavailable"));
        checks.push(check("selection",store.selection().map(|_|()),"active selection valid or absent","active selection invalid or theme missing"));
        checks.push(check("visual",Visual::load(Some(p)).map(|_|()),"visual settings valid or absent","visual settings invalid"));
        checks.push(check("startup",startup::welcome_enabled(Some(p)).map(|_|()),"startup valid or absent","startup settings invalid"));
        checks.push(check("themes",store.list("themes").and_then(|names|{for n in names{store.theme(&n)?;}Ok(())}),"theme catalog valid","theme catalog contains an invalid entry"));
        checks.push(check("profiles",store.list("profiles").and_then(|names|{for n in names{store.profile(&n)?;}Ok(())}),"profile catalog valid","profile catalog contains an invalid entry"));
        for (component,kind) in [("bookmarks",Kind::Bookmark),("favorites",Kind::Favorite),("aliases",Kind::Alias)] {
            checks.push(check(component,Catalog::new(Some(p)).and_then(|c|c.list(kind)).map(|_|()),"catalog entries valid","catalog contains an invalid entry or cannot be read"));
        }
        match Registry::new(Some(p)).and_then(|r|r.list()) {
            Ok(entries)=>{
                let bad=entries.iter().any(|e|matches!(e.state,"invalid"|"changed"));
                checks.push(Check{component:"extensions",state:if bad{"warning"}else{"ok"},detail:if bad{"invalid or changed extension excluded; review before approving"}else{"extension registry readable"}});
            },
            Err(_)=>checks.push(Check{component:"extensions",state:"error",detail:"extension registry unavailable"}),
        }
    }else{
        checks.push(Check{component:"configuration",state:"warning",detail:"configuration root unavailable; specify --config PATH"});
    }
    let healthy=checks.iter().all(|c|c.state=="ok");
    Report{schema_version:1,version:env!("CARGO_PKG_VERSION"),platform:std::env::consts::OS,healthy,checks}
}
