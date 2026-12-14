//! Line-oriented terminal studio: no raw mode, no terminal state to restore.
use crate::{config, productivity::{Catalog,Kind}, render::Context, startup, store::{self,Profile,Store}, system, terminal, themes::{self,Layout,Segment,ThemeSpec}};
use std::{io::{self,BufRead,Write},path::Path};

const MENU:&str="\n===============================================\n  SHELLIUM STUDIO / CONTROL CENTER\n===============================================\n  1  Prompt Theme\n  2  Windows Terminal Appearance\n  3  Startup Greeting\n  4  Profiles\n  5  Bookmarks, Commands, and Aliases\n  6  Theme Import / Export\n  7  Diagnostics\n  8  Quick Setup\n  9  Output Appearance and Animation\n 10  Extensions\n  0  Exit\n-----------------------------------------------\nEnter a number and press Enter. 0 — back or exit.";
const SEGMENTS:&str="  user — user | directory — path (required) | host — computer\n  time — time | date — date | branch — Git branch | project — project\n  ram — memory | battery — battery | admin — administrator privileges\n  duration — elapsed time | exit_code — success | native_exit — process exit code | cpu — CPU";

// Invalid editor field input preserves the last validated draft.
macro_rules! edit_value {
    ($ui:expr,$value:expr) => {
        match $value { Ok(v)=>v, Err(e)=>{ $ui.say(&format!("Rejected: {e}"))?; continue; } }
    };
}
struct Ui<R,W>{ input:R, output:W, color:bool }
impl<R:BufRead,W:Write> Ui<R,W>{
    fn say(&mut self,s:&str)->Result<(),String>{
        writeln!(self.output,"{s}").map_err(|_|"studio output failed".into())
    }
    fn ask(&mut self,label:&str)->Result<Option<String>,String>{
        write!(self.output,"{label}: ").and_then(|_|self.output.flush()).map_err(|_|"studio output failed")?;
        let mut line=String::new();
        // Cap input even when stdin is redirected. EOF exits without committing drafts.
        let mut reader=std::io::Read::take(&mut self.input,8193);
        let n=reader.read_line(&mut line).map_err(|_|"studio input failed")?;
        if n==0{return Ok(None);}
        if n>8192{return Err("studio input too long".into());}
        let text=line.trim_end_matches(['\r','\n']);
        if text.chars().any(themes::unsafe_char){return Err("control characters in studio input".into());}
        Ok(Some(text.to_owned()))
    }
    fn confirm(&mut self,label:&str)->Result<bool,String>{Ok(self.ask(label)?.is_some_and(|s|matches!(s.trim().to_lowercase().as_str(),"yes"|"y"|"да"|"д")) )}
    fn choose_theme(&mut self,store:&Store)->Result<Option<ThemeSpec>,String>{
        let names=store.list("themes")?;
        for (i,name) in names.iter().enumerate(){self.say(&format!("  {}. {}",i+1,name))?;}
        let Some(name)=self.ask("Theme number or name (blank Enter — back)")? else{return Ok(None)};
        if name.is_empty(){return Ok(None);}
        let name=pick(&name,&names.iter().map(String::as_str).collect::<Vec<_>>());
        store.theme(&name).map(Some)
    }
    fn colors(&mut self)->Result<(),String>{
        for (i,(name,hex)) in COLORS.iter().enumerate(){
            let swatch=if self.color{format!("\x1b[{}m██\x1b[0m",themes::sgr(hex)?)}else{"[]".into()};
            self.say(&format!("  {:2}. {swatch} {name} {hex}",i+1))?;
        }
        Ok(())
    }
    fn theme_preview(&mut self,spec:&ThemeSpec)->Result<(),String>{
        self.say(&format!("\n--- Draft: {} | {:?} | {} / {} / {} ---\nPreview (sample data):",spec.name,spec.layout,spec.palette.user,spec.palette.directory,spec.palette.accent))?;
        self.say(&themes::preview(spec,Context{user:"developer",directory:"C:/Projects/Shellium",branch:Some("main")},self.color,false)?)
    }
    fn theme(&mut self,store:&Store)->Result<(),String>{
        let Some(mut draft)=self.choose_theme(store)? else{return Ok(())};
        loop{
            self.theme_preview(&draft)?;
            self.say("  1 Theme Name       2 User Color   3 Path Color\n  4 Акцент         5 Single/Two Lines    6 Segments\n  7 Separator    8 Marker              9 ASCII Marker\n 10 Save as New Theme             0 Cancel")?;
            let Some(action)=self.ask("Action Number")? else{return Ok(())};
            let mut next=draft.clone();
            match action.as_str(){
                "0"=>return Ok(()),
                "1"=>{let Some(v)=self.ask("New name using Latin characters (e.g. my-theme)")? else{return Ok(())};next.name=v;},
                "2"|"3"|"4"=>{
                    self.colors()?;
                    let Some(v)=self.ask("Color: palette index, red, FF0000, #FF0000, or 255 0 0")? else{return Ok(())};
                    let v=edit_value!(self,rgb_input(&v));
                    match action.as_str(){"2"=>next.palette.user=v,"3"=>next.palette.directory=v,_=>next.palette.accent=v}
                },
                "5"=>next.layout=if draft.layout==Layout::SingleLine{Layout::MultiLine}else{Layout::SingleLine},
                "6"=>{
                    self.say(SEGMENTS)?;
                    let Some(v)=self.ask("Segments через запятую, например directory,branch,project,ram")? else{return Ok(())};
                    next.segments=edit_value!(self,parse_segments(&v));
                },
                "7"|"8"|"9"=>{
                    let Some(v)=self.ask("Enter text (no control characters)")? else{return Ok(())};
                    match action.as_str(){"7"=>next.separator=v,"8"=>next.marker=v,_=>next.ascii_marker=v}
                },
                "10"=>{
                    if themes::builtin(&draft.name).is_some(){self.say("Set a new name using item 1 first. Built-in presets are protected.")?;continue;}
                    if self.confirm("Save the new theme? (yes/no)")?{
                        store.save_theme(&draft)?;
                        self.say("Saved. Activate the theme through section 4 or 8.")?;
                        return Ok(());
                    }
                    continue;
                },
                _=>{self.say("Unknown item. Enter a menu number.")?;continue;}
            }
            match next.validate(){Ok(())=>draft=next,Err(e)=>self.say(&format!("Rejected: {e}"))?}
        }
    }
    fn appearance(&mut self)->Result<(),String>{
        for (i,name) in terminal::PRESETS.iter().enumerate(){self.say(&format!("  {}. {}",i+1,name))?;}
        let Some(name)=self.ask("Preset number/name or file for TOML (Enter — back)")? else{return Ok(())};
        if name.is_empty(){return Ok(());}
        let name=pick(&name,terminal::PRESETS);
        let mut draft=if name=="file"{let Some(p)=self.ask("Path to an existing appearance TOML")? else{return Ok(())};terminal::Appearance::parse(&store::read_text(Path::new(&p))?)?}else{terminal::resolve(&name,None)?};
        loop{
            self.say(&format!("\n--- {} | text {} / background {} | {} {}pt | transparency {}% | Acrylic {} ---",draft.name,draft.foreground,draft.background,draft.font_face,draft.font_size,draft.opacity,draft.acrylic))?;
            if self.color{
                let fg=themes::sgr(&draft.foreground)?;
                let bg=themes::sgr(&draft.background)?.replacen("38;","48;",1);
                self.say(&format!("\x1b[{fg}m\x1b[{bg}m  Shellium terminal preview  \x1b[0m"))?;
            }
            self.say("  1 Имя        2 Фон          3 Текст       4 Шрифт\n  5 Размер     6 Неtransparency  7 Acrylic  8 Cursor Color\n  9 Save TOML  10 Export JSON  11 Install Profile\n 12 Cursor Shape   13 Padding       14 Tab Color\n 15 Background Image  16 ANSI Palette    0 Back")?;
            let Some(action)=self.ask("Action Number")? else{return Ok(())};
            let mut next=draft.clone();
            match action.as_str(){
                "0"=>return Ok(()),
                "1"|"2"|"3"|"4"|"5"|"6"|"8"|"12"|"13"|"14"|"15"=>{
                    let Some(v)=self.ask("New value")? else{return Ok(())};
                    match action.as_str(){
                        "1"=>next.name=v,"2"=>next.background=edit_value!(self,rgb_input(&v)),"3"=>next.foreground=edit_value!(self,rgb_input(&v)),
                        "4"=>next.font_face=v,"5"=>next.font_size=edit_value!(self,v.parse().map_err(|_|"invalid size")),
                        "6"=>next.opacity=edit_value!(self,v.parse().map_err(|_|"invalid opacity")),
                        "12"=>next.cursor_shape=v,"13"=>next.padding=edit_value!(self,v.parse().map_err(|_|"invalid padding")),
                        "14"=>next.tab_color=if v.is_empty(){None}else{Some(edit_value!(self,rgb_input(&v)))},
                        "15"=>next.background_image=if v.is_empty(){None}else{Some(v)},_=>next.cursor_color=edit_value!(self,rgb_input(&v))
                    }
                },
                "7"=>next.acrylic = !next.acrylic,
                "16"=>{self.say(&format!("ANSI Palette, индексы 0..15: {}",draft.ansi.join(" ")))?;let Some(i)=self.ask("Color index (0–15)")? else{return Ok(())};let i=edit_value!(self,i.parse::<usize>().map_err(|_|"invalid index"));if i>=16{self.say("Index must be between 0 and 15.")?;continue;}let Some(v)=self.ask("New color (e.g. FF0000)")? else{return Ok(())};next.ansi[i]=edit_value!(self,rgb_input(&v));},
                "9"|"10"|"11"=>{
                    if terminal::preset(&draft.name).is_some(){self.say("Set a new name using item 1 first. Built-in presets are protected.")?;continue;}
                    if action=="9"{
                        let Some(p)=self.ask("Путь к новому TOML-файлу")? else{return Ok(())};
                        if self.confirm("Write a new file? (yes/no)")?{save(Path::new(&p),&draft)?;self.say("Appearance saved.")?;}
                    }else{
                        let Some(shell)=self.ask("Shell: cmd, powershell, or pwsh")? else{return Ok(())};
                        let shell=parse_shell(&shell)?;
                        let fragment=terminal::render_fragment(&draft,shell,false,None)?;
                        if action=="10"{
                            let Some(p)=self.ask("Путь к новому JSON-файлу")? else{return Ok(())};
                            if self.confirm("Write a new fragment? (yes/no)")?{store::write_new(Path::new(&p),&fragment)?;self.say("Exported.")?;}
                        }else if self.confirm("Install a separate Windows Terminal profile? (yes/no)")?{
                            terminal::Managed::new(&terminal::local_root()?,&draft.name,shell)?.install(&fragment)?;
                            self.say("Installed. Restart Windows Terminal. Adapter integration is configured separately.")?;
                        }
                    }
                    continue;
                },
                _=>{self.say("Unknown item. Enter a menu number.")?;continue;}
            }
            match next.validate(){Ok(())=>draft=next,Err(e)=>self.say(&format!("Rejected: {e}"))?}
        }
    }
    fn startup(&mut self,config:Option<&Path>)->Result<(),String>{
        let Some(name)=self.ask("Greeting: 1 developer, 2 compact, 3 minimal, file — TOML; Enter — back")? else{return Ok(())};
        if name.is_empty(){return Ok(());}
        let name=pick(&name,&["developer","compact","minimal"]);
        let mut draft=if name=="file"{let Some(p)=self.ask("Path to greeting TOML")? else{return Ok(())};startup::Startup::parse(&store::read_text(Path::new(&p))?)?}else{startup::preset(&name).ok_or("unknown startup preset")?};
        loop{
            self.say(&draft.render(self.color)?)?;
            self.say("  1 Greeting   2 Color     3 Logo    4 ASCII\n  5 Fields          6 Save TOML       7 Enable\n  0 Back без сохранения")?;
            let Some(action)=self.ask("Action Number")? else{return Ok(())};
            let mut next=draft.clone();
            match action.as_str(){
                "0"=>return Ok(()),
                "1"|"2"|"3"|"5"=>{
                    if action=="2"{self.colors()?;}
                    let Some(v)=self.ask(if action=="3"{"Logo: 1 Shellium, 2 компактный, 3 без логотипа"}else if action=="5"{"Fields через запятую: user, host, platform, architecture, cpu_threads, version"}else{"New value"})? else{return Ok(())};
                    match action.as_str(){
                        "1"=>next.greeting=v,"2"=>next.color=edit_value!(self,rgb_input(&v)),
                        "3"=>next.logo=edit_value!(self,serde_json::from_value(serde_json::json!(pick(&v,&["shellium","compact","none"]))).map_err(|_|"unknown logo")),
                        _=>next.fields=edit_value!(self,serde_json::from_value(serde_json::json!(v.split(',').map(str::trim).filter(|s|!s.is_empty()).collect::<Vec<_>>())).map_err(|_|"unknown startup field")),
                    }
                },
                "4"=>next.ascii = !next.ascii,
                "6"=>{let Some(p)=self.ask("Путь к новому TOML-файлу")? else{return Ok(())};if self.confirm("Write a new file? (yes/no)")?{save(Path::new(&p),&draft)?;self.say("Saved.")?;}continue;},
                "7"=>{if self.confirm("Enable приветствие, если ещё нет настроек? (да/нет)")?{save(&startup::path(config)?,&draft)?;self.say("Greeting включено для установленных адаптеров.")?;return Ok(());}continue;},
                _=>{self.say("Unknown item. Enter a menu number.")?;continue;}
            }
            match next.validate(){Ok(())=>draft=next,Err(e)=>self.say(&format!("Rejected: {e}"))?}
        }
    }
    fn profiles(&mut self,store:&Store)->Result<(),String>{
        self.say(&format!("Profiles: {}",store.list("profiles")?.join("  ")))?;
        let Some(action)=self.ask("1 Create Profile   2 Activate Profile   3 Activate Theme   0 Back")? else{return Ok(())};
        match action.as_str(){
            "1"=>{let Some(name)=self.ask("New profile name using Latin characters")? else{return Ok(())};let Some(spec)=self.choose_theme(store)? else{return Ok(())};let ascii=self.confirm("Использовать ASCII Marker? (да/нет)")?;if self.confirm("Create Profile? (да/нет)")?{store.create_profile(&name,&spec.name,ascii)?;self.say("Created.")?;}},
            "2"=>{let Some(name)=self.ask("Profile name")? else{return Ok(())};let p=store.profile(&name)?;if self.confirm("Change active theme? (yes/no)")?{store.select(&p)?;self.say("Selected. Restart the shell or re-enable the adapter.")?;}},
            "3"=>{let Some(spec)=self.choose_theme(store)? else{return Ok(())};if self.confirm("Change active theme? (yes/no)")?{store.select(&Profile{schema_version:1,theme:spec.name,ascii:false})?;self.say("Selected. Restart the shell or re-enable the adapter.")?;}},
            _=>{}
        }
        Ok(())
    }
    fn productivity(&mut self,config:Option<&Path>)->Result<(),String>{
        let catalog=Catalog::new(config)?;
        let Some(kind)=self.ask("Catalog: 1 bookmarks, 2 favorite commands, 3 aliases (bookmark/favorite/alias)")? else{return Ok(())};
        let kind=match kind.trim(){"1"|"bookmark"=>Kind::Bookmark,"2"|"favorite"=>Kind::Favorite,"3"|"alias"=>Kind::Alias,_=>return Err("unknown catalog".into())};
        for item in catalog.list(kind)?{self.say(&format!("{}: {}",item.name,item.value))?;}
        let Some(action)=self.ask("1 Add   2 Remove   0 Back")? else{return Ok(())};
        if action=="1"{
            let Some(name)=self.ask("Name using Latin characters (e.g. work)")? else{return Ok(())};
            let Some(value)=self.ask(match kind {Kind::Bookmark=>"Full path to an existing directory",Kind::Favorite=>"Complete command (e.g. cargo build --release)",Kind::Alias=>"Command name without arguments (e.g. git)"})? else{return Ok(())};
            if self.confirm("Save entry? (yes/no)")?{catalog.add(kind,&name,&value)?;self.say("Saved.")?;}
        }else if action=="2"{
            let Some(name)=self.ask("Entry name")? else{return Ok(())};
            catalog.get(kind,&name)?;
            if self.confirm("Remove запись? (да/нет)")?{catalog.remove(kind,&name)?;self.say("Удалено.")?;}
        }
        Ok(())
    }
    fn transfer(&mut self,store:&Store)->Result<(),String>{
        let Some(action)=self.ask("1 Import TOML   2 Export TOML   0 Back")? else{return Ok(())};
        if action=="1"{
            let Some(p)=self.ask("Path to source TOML")? else{return Ok(())};
            let spec=ThemeSpec::parse(&store::read_text(Path::new(&p))?)?;
            self.theme_preview(&spec)?;
            if self.confirm("Import new theme? (yes/no)")?{store.save_theme(&spec)?;self.say("Imported.")?;}
        }else if action=="2"{
            let Some(spec)=self.choose_theme(store)? else{return Ok(())};
            let Some(p)=self.ask("Path to new file")? else{return Ok(())};
            if self.confirm("Export without overwriting? (yes/no)")?{store.export(&spec.name,Path::new(&p))?;self.say("Exported.")?;}
        }
        Ok(())
    }
    fn visual(&mut self,config:Option<&Path>)->Result<(),String>{
        use crate::visual::{Style,Visual};
        let mut draft=Visual::load(config)?;
        loop {
            self.say(&format!("Style: {:?} | Animation: {} | Command appearance: {} | Keys: {} | Tab: {:?}",draft.style,draft.animation,draft.routing,draft.keys,draft.tab))?;
            self.say("1 Modern — цвета и шкалы   2 Minimal — компактно   3 Mono — без цвета\n4 Toggle animation   5 Toggle command appearance\n6 Сохранить   7 Toggle keys   8 Tab mode   0 Back без сохранения")?;
            let Some(action)=self.ask("Selection")? else{return Ok(())};
            match action.as_str(){
                "1"=>draft.style=Style::Modern,"2"=>draft.style=Style::Minimal,"3"=>draft.style=Style::Mono,
                "4"=>draft.animation = !draft.animation,"5"=>draft.routing = !draft.routing,"7"=>draft.keys = !draft.keys,"8"=>draft.tab=match draft.tab{crate::visual::TabMode::Smart=>crate::visual::TabMode::Complete,crate::visual::TabMode::Complete=>crate::visual::TabMode::Native,crate::visual::TabMode::Native=>crate::visual::TabMode::Smart},
                "6"=>{if self.confirm("Save visual settings? (yes/no)")?{draft.save(config)?;self.say("Saved. Перезапустите оболочку.")?;return Ok(());}},
                "0"=>return Ok(()),_=>self.say("Enter a menu number.")?,
            }
        }
    }
    fn extensions(&mut self,config:Option<&Path>)->Result<(),String>{
        let reg=crate::plugin::Registry::new(config)?;
        loop{
            self.say("\n--- Extensions Shellium / API 1 ---")?;
            let entries=reg.list()?;
            if entries.is_empty(){self.say("No installed extensions.")?;}
            for entry in entries{self.say(&format!("  {} — {}",entry.id,entry.state))?;}
            self.say("1 Install TOML (disabled)   2 View Manifest\n3 Approve and Enable   4 Disable   5 Remove\n6 Import Theme   7 Apply Output Style   0 Back")?;
            let Some(action)=self.ask("Selection")? else{return Ok(())};
            if action=="0"{return Ok(());}
            let result=(||->Result<(),String>{
                if action=="1"{
                    let Some(path)=self.ask("Path to extension TOML file")? else{return Ok(())};
                    let manifest=crate::plugin::Manifest::read(Path::new(&path))?;
                    self.say(&serde_json::to_string_pretty(&manifest).map_err(|_|"cannot serialize manifest")?)?;
                    if self.confirm("Install package in disabled state? (yes/no)")?{
                        reg.install(Path::new(&path))?;
                        self.say("Installed. Approval is required before use.")?;
                    }
                    return Ok(());
                }
                if !matches!(action.as_str(),"2"|"3"|"4"|"5"|"6"|"7"){self.say("Choose a menu item.")?;return Ok(());}
                let Some(id)=self.ask("Extension ID")? else{return Ok(())};
                match action.as_str(){
                    "2"|"3"=>{
                        let status=reg.status(&id)?;
                        self.say(&serde_json::to_string_pretty(&status).map_err(|_|"cannot serialize extension")?)?;
                        if action=="3"&&self.confirm("Approve this exact package? Commands are unverified text (yes/no)")?{
                            reg.enable(&id)?;
                            self.say("Enabled.")?;
                        }
                    },
                    "4"=>{if self.confirm("Disable расширение? (да/нет)")?{reg.disable(&id)?;self.say("Disabled.")?;}},
                    "5"=>{if self.confirm("Remove пакет? Импортированные темы и стиль останутся (да/нет)")?{reg.remove(&id)?;self.say("Удалено.")?;}},
                    "6"=>{
                        let status=reg.status(&id)?;
                        if let Some(m)=status.manifest{for t in m.themes{self.say(&t.name)?;}}
                        let Some(name)=self.ask("Theme Name")? else{return Ok(())};
                        if self.confirm("Import a separate copy of the theme? (yes/no)")?{reg.import_theme(&id,&name)?;self.say("Imported. Активируйте тему в разделе Profiles.")?;}
                    },
                    "7"=>{
                        let status=reg.status(&id)?;
                        if let Some(p)=status.manifest.and_then(|m|m.presentation){self.say(&format!("Style: {:?}, animation: {}",p.style,p.animation))?;}
                        if self.confirm("Change current style and animation? (yes/no)")?{reg.apply_presentation(&id)?;self.say("Applied. Restart the shell.")?;}
                    },
                    _=>{}
                }
                Ok(())
            })();
            if let Err(e)=result{self.say(&format!("Error: {}",themes::sanitize(&e,false)))?;}
        }
    }
    fn diagnostics(&mut self,config_path:Option<&Path>,store:&Store)->Result<(),String>{
        let effective=config_path.map(Path::to_path_buf).or_else(config::default_path);
        let status=match &effective{Some(p)=>config::load(p,config_path.is_none()).map(|_|"valid").unwrap_or("invalid or unreadable"),None=>"not configured"};
        self.say(&format!("Shellium {} | {} | config: {status}",env!("CARGO_PKG_VERSION"),std::env::consts::OS))?;
        self.say(&format!("Active: {}",store.selection()?.map(|p|p.theme).unwrap_or_else(||"default".into())))?;
        self.say(&serde_json::to_string_pretty(&system::snapshot(false)).map_err(|_|"cannot serialize system")?)?;
        self.say("System settings were not changed.")
    }
    fn setup(&mut self,config:Option<&Path>,store:&Store)->Result<(),String>{
        let Some(spec)=self.choose_theme(store)? else{return Ok(())};
        self.theme_preview(&spec)?;
        let ascii=self.confirm("Use ASCII? (yes/no)")?;
        let Some(banner)=self.ask("Greeting: 1 developer, 2 compact, 3 minimal, 0 none")? else{return Ok(())};
        let banner=if banner.trim()=="0"{"none".into()}else{pick(&banner,&["developer","compact","minimal"])};
        let banner=if banner=="none"{None}else{Some(startup::preset(&banner).ok_or("unknown startup preset")?)};
        if banner.is_some() && startup::load(config)?.is_some(){return Err("startup already exists; use Startup editor or select none".into());}
        self.say("Plan: change the active theme and optionally create a greeting. Adapters and Windows Terminal profile will not be changed.")?;
        if self.confirm("Apply plan? (yes/no)")?{
            store.select(&Profile{schema_version:1,theme:spec.name,ascii})?;
            if let Some(banner)=banner{save(&startup::path(config)?,&banner).map_err(|e|format!("theme selected but startup was not saved: {e}"))?;}
            self.say("Setup complete. Restart the shell or re-enable the adapter.")?;
        }
        Ok(())
    }
}
fn save<T:serde::Serialize>(path:&Path,data:&T)->Result<(),String>{
    store::write_new(path,&toml::to_string_pretty(data).map_err(|_|"cannot serialize draft")?)
}
const COLORS:&[(&str,&str)]=&[("red","#FF5555"),("blue","#60A5FA"),("green","#34D399"),("yellow","#FACC15"),("purple","#A78BFA"),("teal","#2DD4BF"),("white","#F8FAFC"),("gray","#94A3B8"),("orange","#FB923C"),("pink","#F472B6"),("black","#101722"),("lime","#A3E635")];
fn pick(value:&str,choices:&[&str])->String{
    let value=value.trim().trim_end_matches(',');
    if let Ok(n)=value.parse::<usize>(){if n>0 && n<=choices.len(){return choices[n-1].into();}}
    value.to_owned()
}
fn rgb_input(s:&str)->Result<String,String>{
    let s=s.trim();
    if let Ok(n)=s.parse::<usize>(){if n>0 && n<=COLORS.len(){return Ok(COLORS[n-1].1.into());}}
    let lower=s.to_lowercase();
    let exact=match lower.as_str(){"red"|"red"=>Some("#FF0000"),"blue"|"blue"=>Some("#0000FF"),"green"|"green"|"green"=>Some("#00FF00"),"yellow"|"yellow"|"yellow"=>Some("#FFFF00"),"black"|"black"|"black"=>Some("#000000"),"white"|"white"=>Some("#FFFFFF"),_=>COLORS.iter().find(|(name,_)|*name==lower).map(|(_,hex)|*hex)};
    if let Some(hex)=exact{return Ok(hex.into());}
    if s.len()==6 && s.bytes().all(|b|b.is_ascii_hexdigit()){return Ok(format!("#{}",s.to_ascii_uppercase()));}
    let parts=s.split_whitespace().collect::<Vec<_>>();
    if parts.len()==3{
        let values=parts.iter().map(|p|p.parse::<u8>().map_err(|_|"RGB channels must be 0..255")).collect::<Result<Vec<_>,_>>()?;
        return Ok(format!("#{:02X}{:02X}{:02X}",values[0],values[1],values[2]));
    }
    themes::sgr(s).map_err(|_|"choose an index 1–12, color name, HEX, or three numbers 0–255")?;
    Ok(s.into())
}
fn parse_segments(s:&str)->Result<Vec<Segment>,String>{
    serde_json::from_value(serde_json::json!(s.split(',').map(str::trim).collect::<Vec<_>>())).map_err(|_|"unknown segment".into())
}
fn parse_shell(s:&str)->Result<terminal::Shell,String>{
    match s{"cmd"=>Ok(terminal::Shell::Cmd),"powershell"=>Ok(terminal::Shell::Powershell),"pwsh"=>Ok(terminal::Shell::Pwsh),_=>Err("unknown shell".into())}
}
pub fn run<R:BufRead,W:Write>(input:R,output:W,config:Option<&Path>,color:bool)->Result<(),String>{
    let mut ui=Ui{input,output,color};
    let store=Store::new(config);
    loop{
        if ui.color{ui.say("\x1b[38;2;45;212;191m[ >_ ] SHELLIUM\x1b[0m")?;}
        ui.say(MENU)?;
        let Some(action)=ui.ask("Selection")? else{return Ok(())};
        let result=match action.as_str(){
            "0"=>return Ok(()),"1"=>ui.theme(&store),"2"=>ui.appearance(),"3"=>ui.startup(config),
            "4"=>ui.profiles(&store),"5"=>ui.productivity(config),"6"=>ui.transfer(&store),
            "7"=>ui.diagnostics(config,&store),"8"=>ui.setup(config,&store),"9"=>ui.visual(config),"10"=>ui.extensions(config),
            _=>ui.say("Enter a menu number."),
        };
        if let Err(e)=result{ui.say(&format!("Studio: {}",themes::sanitize(&e,false)))?;}
    }
}
pub fn section(config:Option<&Path>,color:bool,number:usize)->Result<(),String>{
    let mut ui=Ui{input:io::stdin().lock(),output:io::stdout().lock(),color};
    let store=Store::new(config);
    let result=match number{
        2=>ui.appearance(),3=>ui.startup(config),4=>ui.profiles(&store),5=>ui.productivity(config),
        6=>ui.transfer(&store),7=>ui.diagnostics(config,&store),8=>ui.setup(config,&store),10=>ui.extensions(config),_=>Ok(()),
    };
    if let Err(e)=result{ui.say(&format!("Error: {}",themes::sanitize(&e,false)))?;}
    let _=ui.ask("Press Enter to return to Studio")?;
    Ok(())
}
pub fn interactive(config:Option<&Path>,color:bool)->Result<(),String>{
    run(io::stdin().lock(),io::stdout().lock(),config,color)
}
