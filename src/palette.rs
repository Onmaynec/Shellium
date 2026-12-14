//! Searchable local command reference. Never executes entries.
use serde::Serialize;
#[derive(Debug,Clone,Copy,Serialize)]
pub struct Entry {pub title:&'static str,pub command:&'static str,pub category:&'static str,pub keywords:&'static str}
pub const ENTRIES:&[Entry]=&[
    Entry{title:"Configure Theme",command:"shellium studio",category:"Studio",keywords:"theme rgb color appearance"},
    Entry{title:"System Monitor",command:"shellium monitor",category:"System",keywords:"cpu ram memory monitoring"},
    Entry{title:"System Information",command:"Show-ShelliumSystemInfo",category:"PowerShell",keywords:"systeminfo OS computer"},
    Entry{title:"Local Drives",command:"Show-ShelliumVolumes",category:"PowerShell",keywords:"disk storage drives space"},
    Entry{title:"Network Connections",command:"Show-ShelliumNetwork",category:"PowerShell",keywords:"ipconfig network IP"},
    Entry{title:"Processes",command:"Show-ShelliumProcesses",category:"PowerShell",keywords:"tasklist process memory"},
    Entry{title:"File Tree",command:"Show-ShelliumTree",category:"PowerShell",keywords:"tree folder directory"},
    Entry{title:"Files",command:"Show-ShelliumDirectory",category:"PowerShell",keywords:"dir ls папка"},
    Entry{title:"Visual Settings",command:"shellium visual show",category:"Settings",keywords:"style animation keys animation"},
    Entry{title:"Keyboard Settings",command:"Get-ShelliumKeyPreferences",category:"PowerShell",keywords:"keys tab ctrl hotkeys"},
    Entry{title:"Bookmarks",command:"shellium bookmark list",category:"Productivity",keywords:"bookmark project navigation"},
    Entry{title:"Favorites",command:"shellium favorite list",category:"Productivity",keywords:"favorite commands"},
    Entry{title:"Profiles",command:"shellium profile list",category:"Settings",keywords:"profile theme"},
    Entry{title:"Configuration Check",command:"shellium health",category:"System",keywords:"health diagnostics errors settings"},
    Entry{title:"Diagnostics",command:"shellium doctor",category:"System",keywords:"doctor errors"},
    Entry{title:"План межоболочечной commands",command:"shellium bridge plan date",category:"Bridge",keywords:"cmd powershell syntax"},
    Entry{title:"Windows Version",command:"shellium bridge run windows-version",category:"Bridge",keywords:"cmd ver windows"},
    Entry{title:"Classic Menu",command:"shellium studio --classic",category:"Studio",keywords:"classic menu"},
    Entry{title:"Проверка syntaxа",command:"shellium route inspect --shell cmd -- Get-Date",category:"Bridge",keywords:"route hint shell hint"},
];
pub fn search(query:&str)->Vec<&'static Entry>{
    let query=query.to_lowercase();
    let words:Vec<&str>=query.split_whitespace().collect();
    ENTRIES.iter().filter(|entry|{
        let hay=format!("{} {} {} {}",entry.title,entry.command,entry.category,entry.keywords).to_lowercase();
        words.iter().all(|w|hay.contains(w))
    }).collect()
}

#[derive(Debug,Clone,Serialize)]
pub struct LocalEntry{pub title:String,pub command:String,pub category:String,pub keywords:String,pub source:String}
pub fn search_local(query:&str,config:Option<&std::path::Path>)->Vec<LocalEntry>{
    let mut out:Vec<LocalEntry>=search(query).into_iter().map(|e|LocalEntry{title:e.title.into(),command:e.command.into(),category:e.category.into(),keywords:e.keywords.into(),source:"builtin".into()}).collect();
    // Invalid or unavailable packages never break built-in command discovery.
    if let Ok(reg)=crate::plugin::Registry::new(config){
        if let Ok(entries)=reg.list(){
            let lower=query.to_lowercase();
            for entry in entries.into_iter().filter(|e|e.state=="enabled"){
                if let Some(m)=entry.manifest{
                    for c in m.commands{
                        let hay=format!("{} {} {} {}",c.title,c.command,c.keywords,m.id).to_lowercase();
                        if lower.split_whitespace().all(|w|hay.contains(w)){
                            out.push(LocalEntry{title:c.title,command:c.command,category:"Extension".into(),keywords:c.keywords,source:m.id.clone()});
                        }
                    }
                }
            }
        }
    }
    out
}
