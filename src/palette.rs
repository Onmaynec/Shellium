//! Searchable local command reference. Never executes entries.
use serde::Serialize;
#[derive(Debug,Clone,Copy,Serialize)]
pub struct Entry {pub title:&'static str,pub command:&'static str,pub category:&'static str,pub keywords:&'static str}
pub const ENTRIES:&[Entry]=&[
    Entry{title:"Настроить тему",command:"shellium studio",category:"Studio",keywords:"theme rgb цвет оформление"},
    Entry{title:"Системный монитор",command:"shellium monitor",category:"System",keywords:"cpu ram память мониторинг"},
    Entry{title:"Системная информация",command:"Show-ShelliumSystemInfo",category:"PowerShell",keywords:"systeminfo ос компьютер"},
    Entry{title:"Локальные диски",command:"Show-ShelliumVolumes",category:"PowerShell",keywords:"disk storage диски место"},
    Entry{title:"Сетевые подключения",command:"Show-ShelliumNetwork",category:"PowerShell",keywords:"ipconfig сеть ip"},
    Entry{title:"Процессы",command:"Show-ShelliumProcesses",category:"PowerShell",keywords:"tasklist процесс память"},
    Entry{title:"Дерево файлов",command:"Show-ShelliumTree",category:"PowerShell",keywords:"tree папка каталог"},
    Entry{title:"Файлы",command:"Show-ShelliumDirectory",category:"PowerShell",keywords:"dir ls папка"},
    Entry{title:"Визуальные настройки",command:"shellium visual show",category:"Settings",keywords:"style animation клавиши анимация"},
    Entry{title:"Клавиатурные настройки",command:"Get-ShelliumKeyPreferences",category:"PowerShell",keywords:"keys tab ctrl горячие"},
    Entry{title:"Закладки",command:"shellium bookmark list",category:"Productivity",keywords:"bookmark project навигация"},
    Entry{title:"Избранное",command:"shellium favorite list",category:"Productivity",keywords:"favorite команды"},
    Entry{title:"Профили",command:"shellium profile list",category:"Settings",keywords:"profile тема"},
    Entry{title:"Проверка конфигурации",command:"shellium health",category:"System",keywords:"health диагностика ошибки настройки"},
    Entry{title:"Диагностика",command:"shellium doctor",category:"System",keywords:"doctor ошибки"},
    Entry{title:"План межоболочечной команды",command:"shellium bridge plan date",category:"Bridge",keywords:"cmd powershell синтаксис"},
    Entry{title:"Версия Windows",command:"shellium bridge run windows-version",category:"Bridge",keywords:"cmd ver windows"},
    Entry{title:"Классическое меню",command:"shellium studio --classic",category:"Studio",keywords:"classic меню"},
    Entry{title:"Проверка синтаксиса",command:"shellium route inspect --shell cmd -- Get-Date",category:"Bridge",keywords:"route hint подсказка оболочка"},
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
