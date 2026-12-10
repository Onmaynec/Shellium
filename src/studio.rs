//! Line-oriented terminal studio: no raw mode, no terminal state to restore.
use crate::{config, productivity::{Catalog,Kind}, render::Context, startup, store::{self,Profile,Store}, system, terminal, themes::{self,Layout,Segment,ThemeSpec}};
use std::{io::{self,BufRead,Write},path::{Path,PathBuf}};

const MENU:&str="\nSHELLIUM STUDIO\n1  Prompt theme editor\n2  Windows Terminal appearance\n3  Startup banner\n4  Profiles\n5  Productivity catalog\n6  Import / export themes\n7  Diagnostics\n8  Quick setup\n0  Exit";
const SEGMENTS:&str="user, directory, time, date, host, branch, project, ram, battery, admin, duration, exit_code, native_exit, cpu";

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
    fn confirm(&mut self,label:&str)->Result<bool,String>{Ok(self.ask(label)?.as_deref()==Some("yes"))}
    fn choose_theme(&mut self,store:&Store)->Result<Option<ThemeSpec>,String>{
        self.say(&store.list("themes")?.join("  "))?;
        let Some(name)=self.ask("Theme name (blank cancels)")? else{return Ok(None)};
        if name.is_empty(){return Ok(None);}
        store.theme(&name).map(Some)
    }
    fn theme_preview(&mut self,spec:&ThemeSpec)->Result<(),String>{
        self.say(&format!("\nDraft: {} | {:?} | {} / {} / {}",spec.name,spec.layout,spec.palette.user,spec.palette.directory,spec.palette.accent))?;
        self.say(&themes::preview(spec,Context{user:"developer",directory:"C:/Projects/Shellium",branch:Some("main")},self.color,false)?)
    }
    fn theme(&mut self,store:&Store)->Result<(),String>{
        let Some(mut draft)=self.choose_theme(store)? else{return Ok(())};
        loop{
            self.theme_preview(&draft)?;
            self.say("1 Name  2 User color  3 Directory color  4 Accent color  5 Layout\n6 Segments  7 Separator  8 Marker  9 ASCII marker  10 Save new theme  0 Discard")?;
            let Some(action)=self.ask("Edit")? else{return Ok(())};
            let mut next=draft.clone();
            match action.as_str(){
                "0"=>return Ok(()),
                "1"=>{let Some(v)=self.ask("New lowercase theme name")? else{return Ok(())};next.name=v;},
                "2"|"3"|"4"=>{
                    let Some(v)=self.ask("Color (#RRGGBB or ANSI code; also R G B 0..255)")? else{return Ok(())};
                    let v=edit_value!(self,rgb_input(&v));
                    match action.as_str(){"2"=>next.palette.user=v,"3"=>next.palette.directory=v,_=>next.palette.accent=v}
                },
                "5"=>next.layout=if draft.layout==Layout::SingleLine{Layout::MultiLine}else{Layout::SingleLine},
                "6"=>{
                    self.say(SEGMENTS)?;
                    let Some(v)=self.ask("Ordered comma-separated segments")? else{return Ok(())};
                    next.segments=edit_value!(self,parse_segments(&v));
                },
                "7"|"8"|"9"=>{
                    let Some(v)=self.ask("Literal text")? else{return Ok(())};
                    match action.as_str(){"7"=>next.separator=v,"8"=>next.marker=v,_=>next.ascii_marker=v}
                },
                "10"=>{
                    if themes::builtin(&draft.name).is_some(){self.say("Choose a new custom name first.")?;continue;}
                    if self.confirm("Save new theme without overwriting (type yes)")?{
                        store.save_theme(&draft)?;
                        self.say("Saved. Use Profiles or Quick setup to activate.")?;
                        return Ok(());
                    }
                    continue;
                },
                _=>{self.say("Unknown action.")?;continue;}
            }
            match next.validate(){Ok(())=>draft=next,Err(e)=>self.say(&format!("Rejected: {e}"))?}
        }
    }
    fn appearance(&mut self)->Result<(),String>{
        self.say(&terminal::PRESETS.join("  "))?;
        let Some(name)=self.ask("Preset name or file (blank cancels)")? else{return Ok(())};
        if name.is_empty(){return Ok(());}
        let mut draft=if name=="file"{let Some(p)=self.ask("Existing appearance TOML path")? else{return Ok(())};terminal::Appearance::parse(&store::read_text(Path::new(&p))?)?}else{terminal::resolve(&name,None)?};
        loop{
            self.say(&format!("\n{} | {} on {} | {} {}pt | opacity {}% | acrylic {}",draft.name,draft.foreground,draft.background,draft.font_face,draft.font_size,draft.opacity,draft.acrylic))?;
            if self.color{
                let fg=themes::sgr(&draft.foreground)?;
                let bg=themes::sgr(&draft.background)?.replacen("38;","48;",1);
                self.say(&format!("\x1b[{fg}m\x1b[{bg}m  Shellium terminal preview  \x1b[0m"))?;
            }
            self.say("1 Name  2 Background  3 Foreground  4 Font  5 Size  6 Opacity  7 Acrylic\n8 Cursor color  9 Save TOML  10 Export fragment  11 Install fragment\n12 Cursor shape  13 Padding  14 Tab color  15 Background image  16 ANSI palette  0 Discard")?;
            let Some(action)=self.ask("Edit")? else{return Ok(())};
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
                "7"=>next.acrylic=!next.acrylic,
                "16"=>{self.say(&format!("ANSI 0..15: {}",draft.ansi.join(" ")))?;let Some(i)=self.ask("Palette index 0..15")? else{return Ok(())};let i=edit_value!(self,i.parse::<usize>().map_err(|_|"invalid index"));if i>=16{self.say("Invalid index.")?;continue;}let Some(v)=self.ask("New RGB color")? else{return Ok(())};next.ansi[i]=edit_value!(self,rgb_input(&v));},
                "9"|"10"|"11"=>{
                    if terminal::preset(&draft.name).is_some(){self.say("Choose a new custom name first.")?;continue;}
                    if action=="9"{
                        let Some(p)=self.ask("New TOML output path")? else{return Ok(())};
                        if self.confirm("Write new file (type yes)")?{save(Path::new(&p),&draft)?;self.say("Saved appearance.")?;}
                    }else{
                        let Some(shell)=self.ask("Shell: cmd, powershell or pwsh")? else{return Ok(())};
                        let shell=parse_shell(&shell)?;
                        let fragment=terminal::render_fragment(&draft,shell,false,None)?;
                        if action=="10"{
                            let Some(p)=self.ask("New JSON output path")? else{return Ok(())};
                            if self.confirm("Write new fragment (type yes)")?{store::write_new(Path::new(&p),&fragment)?;self.say("Exported.")?;}
                        }else if self.confirm("Install separate owned Windows Terminal profile (type yes)")?{
                            terminal::Managed::new(&terminal::local_root()?,&draft.name,shell)?.install(&fragment)?;
                            self.say("Installed. Reopen Windows Terminal. Adapter setup is separate.")?;
                        }
                    }
                    continue;
                },
                _=>{self.say("Unknown action.")?;continue;}
            }
            match next.validate(){Ok(())=>draft=next,Err(e)=>self.say(&format!("Rejected: {e}"))?}
        }
    }
    fn startup(&mut self,config:Option<&Path>)->Result<(),String>{
        let Some(name)=self.ask("Startup preset: developer, compact, minimal or file (blank cancels)")? else{return Ok(())};
        if name.is_empty(){return Ok(());}
        let mut draft=if name=="file"{let Some(p)=self.ask("Existing startup TOML path")? else{return Ok(())};startup::Startup::parse(&store::read_text(Path::new(&p))?)?}else{startup::preset(&name).ok_or("unknown startup preset")?};
        loop{
            self.say(&draft.render(self.color)?)?;
            self.say("1 Greeting  2 Color  3 Logo  4 Toggle ASCII  5 Fields  6 Save TOML  7 Enable  0 Discard")?;
            let Some(action)=self.ask("Edit")? else{return Ok(())};
            let mut next=draft.clone();
            match action.as_str(){
                "0"=>return Ok(()),
                "1"|"2"|"3"|"5"=>{
                    let Some(v)=self.ask(if action=="3"{"shellium, compact or none"}else if action=="5"{"user, host, platform, architecture, cpu_threads, version (comma separated)"}else{"New value"})? else{return Ok(())};
                    match action.as_str(){
                        "1"=>next.greeting=v,"2"=>next.color=edit_value!(self,rgb_input(&v)),
                        "3"=>next.logo=edit_value!(self,serde_json::from_value(serde_json::json!(v)).map_err(|_|"unknown logo")),
                        _=>next.fields=edit_value!(self,serde_json::from_value(serde_json::json!(v.split(',').map(str::trim).filter(|s|!s.is_empty()).collect::<Vec<_>>())).map_err(|_|"unknown startup field")),
                    }
                },
                "4"=>next.ascii=!next.ascii,
                "6"=>{let Some(p)=self.ask("New TOML output path")? else{return Ok(())};if self.confirm("Write new file (type yes)")?{save(Path::new(&p),&draft)?;self.say("Saved.")?;}continue;},
                "7"=>{if self.confirm("Enable startup only if no file exists (type yes)")?{save(&startup::path(config)?,&draft)?;self.say("Enabled for installed launchers.")?;return Ok(());}continue;},
                _=>{self.say("Unknown action.")?;continue;}
            }
            match next.validate(){Ok(())=>draft=next,Err(e)=>self.say(&format!("Rejected: {e}"))?}
        }
    }
    fn profiles(&mut self,store:&Store)->Result<(),String>{
        self.say(&format!("Profiles: {}",store.list("profiles")?.join("  ")))?;
        let Some(action)=self.ask("1 Create  2 Activate profile  3 Activate theme  0 Back")? else{return Ok(())};
        match action.as_str(){
            "1"=>{let Some(name)=self.ask("New profile name")? else{return Ok(())};let Some(spec)=self.choose_theme(store)? else{return Ok(())};let ascii=self.confirm("Use ASCII marker (type yes)")?;if self.confirm("Create profile (type yes)")?{store.create_profile(&name,&spec.name,ascii)?;self.say("Created.")?;}},
            "2"=>{let Some(name)=self.ask("Profile name")? else{return Ok(())};let p=store.profile(&name)?;if self.confirm("Change active selection (type yes)")?{store.select(&p)?;self.say("Selected. Re-enable adapter or reopen shell.")?;}},
            "3"=>{let Some(spec)=self.choose_theme(store)? else{return Ok(())};if self.confirm("Change active selection (type yes)")?{store.select(&Profile{schema_version:1,theme:spec.name,ascii:false})?;self.say("Selected. Re-enable adapter or reopen shell.")?;}},
            _=>{}
        }
        Ok(())
    }
    fn productivity(&mut self,config:Option<&Path>)->Result<(),String>{
        let catalog=Catalog::new(config)?;
        let Some(kind)=self.ask("Catalog: bookmark, favorite or alias")? else{return Ok(())};
        let kind=match kind.as_str(){"bookmark"=>Kind::Bookmark,"favorite"=>Kind::Favorite,"alias"=>Kind::Alias,_=>return Err("unknown catalog".into())};
        for item in catalog.list(kind)?{self.say(&format!("{}: {}",item.name,item.value))?;}
        let Some(action)=self.ask("1 Add  2 Remove  0 Back")? else{return Ok(())};
        if action=="1"{
            let Some(name)=self.ask("New name")? else{return Ok(())};
            let Some(value)=self.ask("Value (stored as data, never executed)")? else{return Ok(())};
            if self.confirm("Save entry (type yes)")?{catalog.add(kind,&name,&value)?;self.say("Saved.")?;}
        }else if action=="2"{
            let Some(name)=self.ask("Entry name")? else{return Ok(())};
            catalog.get(kind,&name)?;
            if self.confirm("Remove this catalog entry (type yes)")?{catalog.remove(kind,&name)?;self.say("Removed.")?;}
        }
        Ok(())
    }
    fn transfer(&mut self,store:&Store)->Result<(),String>{
        let Some(action)=self.ask("1 Import TOML  2 Export TOML  0 Back")? else{return Ok(())};
        if action=="1"{
            let Some(p)=self.ask("Input TOML path")? else{return Ok(())};
            let spec=ThemeSpec::parse(&store::read_text(Path::new(&p))?)?;
            self.theme_preview(&spec)?;
            if self.confirm("Import new theme (type yes)")?{store.save_theme(&spec)?;self.say("Imported.")?;}
        }else if action=="2"{
            let Some(spec)=self.choose_theme(store)? else{return Ok(())};
            let Some(p)=self.ask("New output path")? else{return Ok(())};
            if self.confirm("Export without overwriting (type yes)")?{store.export(&spec.name,Path::new(&p))?;self.say("Exported.")?;}
        }
        Ok(())
    }
    fn diagnostics(&mut self,config_path:Option<&Path>,store:&Store)->Result<(),String>{
        let effective=config_path.map(Path::to_path_buf).or_else(config::default_path);
        let status=match &effective{Some(p)=>config::load(p,config_path.is_none()).map(|_|"valid").unwrap_or("invalid or unreadable"),None=>"not configured"};
        self.say(&format!("Shellium {} | {} | config: {status}",env!("CARGO_PKG_VERSION"),std::env::consts::OS))?;
        self.say(&format!("Active: {}",store.selection()?.map(|p|p.theme).unwrap_or_else(||"default".into())))?;
        self.say(&serde_json::to_string_pretty(&system::snapshot(false)).map_err(|_|"cannot serialize system")?)?;
        self.say("No system changes made.")
    }
    fn setup(&mut self,config:Option<&Path>,store:&Store)->Result<(),String>{
        let Some(spec)=self.choose_theme(store)? else{return Ok(())};
        self.theme_preview(&spec)?;
        let ascii=self.confirm("Use ASCII (type yes)")?;
        let Some(banner)=self.ask("Startup preset: developer, compact, minimal or none")? else{return Ok(())};
        let banner=if banner=="none"{None}else{Some(startup::preset(&banner).ok_or("unknown startup preset")?)};
        if banner.is_some() && startup::load(config)?.is_some(){return Err("startup already exists; use Startup editor or select none".into());}
        self.say("Plan: change active prompt selection; optionally create startup file. Does not install shell adapters or change terminal defaults.")?;
        if self.confirm("Apply plan (type yes)")?{
            store.select(&Profile{schema_version:1,theme:spec.name,ascii})?;
            if let Some(banner)=banner{save(&startup::path(config)?,&banner).map_err(|e|format!("theme selected but startup was not saved: {e}"))?;}
            self.say("Setup complete. Re-enable adapter or reopen shell.")?;
        }
        Ok(())
    }
}
fn save<T:serde::Serialize>(path:&Path,data:&T)->Result<(),String>{
    store::write_new(path,&toml::to_string_pretty(data).map_err(|_|"cannot serialize draft")?)
}
fn rgb_input(s:&str)->Result<String,String>{
    let parts=s.split_whitespace().collect::<Vec<_>>();
    if parts.len()==3{
        let values=parts.iter().map(|p|p.parse::<u8>().map_err(|_|"RGB channels must be 0..255")).collect::<Result<Vec<_>,_>>()?;
        return Ok(format!("#{:02X}{:02X}{:02X}",values[0],values[1],values[2]));
    }
    themes::sgr(s)?;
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
        ui.say(MENU)?;
        let Some(action)=ui.ask("Select")? else{return Ok(())};
        let result=match action.as_str(){
            "0"=>return Ok(()),"1"=>ui.theme(&store),"2"=>ui.appearance(),"3"=>ui.startup(config),
            "4"=>ui.profiles(&store),"5"=>ui.productivity(config),"6"=>ui.transfer(&store),
            "7"=>ui.diagnostics(config,&store),"8"=>ui.setup(config,&store),
            _=>ui.say("Unknown selection."),
        };
        if let Err(e)=result{ui.say(&format!("Studio: {}",themes::sanitize(&e,false)))?;}
    }
}
pub fn interactive(config:Option<&Path>,color:bool)->Result<(),String>{
    run(io::stdin().lock(),io::stdout().lock(),config,color)
}
