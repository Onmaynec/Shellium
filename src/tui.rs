//! Full-screen hub and RGB editor, with deterministic terminal restoration.
use crate::{render::Context,store::{Profile,Store},themes::{self,ThemeSpec,Layout},visual::{Style,Visual}};
use crossterm::{cursor::{Hide,Show,MoveTo},event::{self,Event,KeyCode,KeyEvent,KeyEventKind,KeyModifiers},execute,queue,style::{Color,Print,ResetColor,SetForegroundColor,SetBackgroundColor},terminal::{self,Clear,ClearType,EnterAlternateScreen,LeaveAlternateScreen}};
use std::{io::{self,Write,IsTerminal},path::Path};

const MENU:&[(&str,&str)]=&[
 ("RGB Theme Editor","Colors, prompt layout, and theme saving"),
 ("Windows Terminal Appearance","Fonts, background, transparency, and window profile"),
 ("Welcome Screen","Logo and startup information"),
 ("Профили","Create and Activate"),
 ("Bookmarks and Commands","Favorites, aliases, and navigation"),
 ("Import / Export","Transfer TOML themes"),
 ("Диагностика","System and configuration information"),
 ("Быстрая настройка","Choose a theme and greeting"),
 ("Визуальные настройки","Style, animation, routing, and keys"),
 ("Справка","Commands and controls"),
 ("Палитра команд","Search by name and command"),
 ("Системный монитор","CPU, RAM, power, and architecture"),
 ("Расширения","Local packages and trust management"),
 ("Выход","Return to terminal"),
];

struct Screen;
impl Screen {
    fn enter()->io::Result<Self>{
        terminal::enable_raw_mode()?;
        let guard=Self;
        execute!(io::stdout(),EnterAlternateScreen,Hide)?;
        Ok(guard)
    }
}
impl Drop for Screen{
    fn drop(&mut self){
        let _=execute!(io::stdout(),ResetColor,Show,LeaveAlternateScreen);
        let _=terminal::disable_raw_mode();
    }
}
fn err(e:io::Error)->String{format!("terminal: {}",e.kind())}
fn row(out:&mut impl Write,y:u16,text:&str,color:bool,selected:bool,width:u16)->io::Result<()>{
    let safe:String=text.chars().filter(|c|!themes::unsafe_char(*c)).take(width.saturating_sub(1) as usize).collect();
    queue!(out,MoveTo(0,y),ResetColor)?;
    if color{
        if selected{queue!(out,SetBackgroundColor(Color::DarkCyan),SetForegroundColor(Color::White))?;}
        else{queue!(out,SetForegroundColor(Color::Grey))?;}
    }
    queue!(out,Print(safe),ResetColor)?;
    Ok(())
}
fn heading(out:&mut impl Write,title:&str,color:bool,width:u16)->io::Result<()>{
    queue!(out,Clear(ClearType::All),MoveTo(0,0))?;
    if color{queue!(out,SetForegroundColor(Color::Cyan))?;}
    queue!(out,Print("  [ >_ ] SHELLIUM STUDIO 2.0"),ResetColor)?;
    row(out,1,title,color,false,width)?;
    Ok(())
}
fn next_key()->io::Result<KeyEvent>{
    loop{
        match event::read()?{
            Event::Key(k) if k.kind!=KeyEventKind::Release=>return Ok(k),
            Event::Resize(_,_)=>return Ok(KeyEvent::new(KeyCode::Null,KeyModifiers::NONE)),
            _=>{}
        }
    }
}
fn quit(key:KeyEvent)->bool{key.code==KeyCode::Esc || (key.code==KeyCode::Char('c')&&key.modifiers.contains(KeyModifiers::CONTROL))}
fn step(index:usize,len:usize,down:bool)->usize{if down{(index+1)%len}else{(index+len-1)%len}}
fn rgb(code:&str)->[u8;3]{
    if let Some(hex)=code.strip_prefix('#'){
        if let Ok(n)=u32::from_str_radix(hex,16){return [(n>>16) as u8,(n>>8) as u8,n as u8];}
    }
    match code{
        "30"=>[0,0,0],"31"|"91"=>[255,85,85],"32"|"92"=>[52,211,153],"33"|"93"=>[250,204,21],
        "34"|"94"=>[96,165,250],"35"|"95"=>[167,139,250],"36"|"96"=>[45,212,191],"90"=>[148,163,184],_=>[248,250,252],
    }
}
fn hex(v:[u8;3])->String{format!("#{:02X}{:02X}{:02X}",v[0],v[1],v[2])}
fn palette(spec:&ThemeSpec,index:usize)->&str{match index{0=>&spec.palette.user,1=>&spec.palette.directory,_=>&spec.palette.accent}}
fn update_rgb(spec:&mut ThemeSpec,index:usize,channel:usize,delta:i16){
    let mut value=rgb(palette(spec,index));
    value[channel]=(i16::from(value[channel])+delta).clamp(0,255) as u8;
    let value=hex(value);
    match index{0=>spec.palette.user=value,1=>spec.palette.directory=value,_=>spec.palette.accent=value}
}
fn size_ok(out:&mut impl Write,color:bool)->io::Result<Option<(u16,u16)>>{
    let (w,h)=terminal::size()?;
    if w<62 || h<20 {
        heading(out,"Resize the window to at least 62 × 20 or press Esc to exit.",color,w)?;
        out.flush()?;
        Ok(None)
    }else{Ok(Some((w,h)))}
}
fn select_theme(store:&Store,color:bool)->Result<Option<ThemeSpec>,String>{
    let names=store.list("themes")?;
    if names.is_empty(){return Err("No themes available".into());}
    let mut index=0usize;
    let mut out=io::stdout();
    loop{
        if let Some((w,h))=size_ok(&mut out,color).map_err(err)?{
            heading(&mut out,"Select a source theme • ↑↓ Enter • Esc back",color,w).map_err(err)?;
            let visible=(h-4) as usize;
            let start=index.saturating_sub(visible-1);
            for (i,name) in names.iter().enumerate().skip(start).take(visible){
                row(&mut out,3+(i-start) as u16,&format!("  {} {name}",if i==index{">"}else{" "}),color,i==index,w).map_err(err)?;
            }
            out.flush().map_err(err)?;
        }
        let k=next_key().map_err(err)?;
        if quit(k){return Ok(None);}
        match k.code{KeyCode::Up=>index=step(index,names.len(),false),KeyCode::Down=>index=step(index,names.len(),true),KeyCode::Enter=>return store.theme(&names[index]).map(Some),_=>{}}
    }
}
fn editor(store:&Store,color:bool)->Result<(),String>{
    let Some(mut draft)=select_theme(store,color)? else{return Ok(())};
    let mut field=2usize;
    let mut channel=0usize;
    let mut name=String::new();
    let mut editing_name=false;
    let mut confirm=false;
    let mut activate=false;
    let mut message=String::new();
    let mut out=io::stdout();
    loop{
        if let Some((w,_))=size_ok(&mut out,color).map_err(err)?{
            heading(&mut out,"RGB editor • ↑↓ color • ←→ channel • +/- value",color,w).map_err(err)?;
            for (i,label) in ["User","Path","Accent"].iter().enumerate(){
                let v=rgb(palette(&draft,i));
                row(&mut out,3+i as u16,&format!("  {label:14} {}  R {:3} G {:3} B {:3}",palette(&draft,i),v[0],v[1],v[2]),color,i==field,w).map_err(err)?;
                if color {
                    queue!(out,MoveTo(w-7,3+i as u16),SetBackgroundColor(Color::Rgb{r:v[0],g:v[1],b:v[2]}),Print("     "),ResetColor).map_err(err)?;
                }
            }
            row(&mut out,7,&format!("  Канал: {}  |  {:?}  |  пробел: изменить layout",["R","G","B"][channel],draft.layout),color,false,w).map_err(err)?;
            row(&mut out,9,"  PREVIEW",color,false,w).map_err(err)?;
            let fixture=Context{user:"dev",directory:"C:/Shellium",branch:Some("main")};
            let plain=themes::preview(&draft,fixture,false,false)?;
            let fits=plain.lines().all(|line|line.chars().count()<w.saturating_sub(3) as usize);
            let preview=if fits{themes::preview(&draft,Context{user:"dev",directory:"C:/Shellium",branch:Some("main")},color,false)?}else{plain.lines().map(|line|line.chars().take(w.saturating_sub(3) as usize).collect::<String>()).collect::<Vec<_>>().join("\n")};
            // Theme preview is validated; write each line at an explicit row.
            for (i,line) in preview.lines().take(2).enumerate(){
                queue!(out,MoveTo(2,10+i as u16),Print(line),ResetColor).map_err(err)?;
            }
            row(&mut out,14,"  N: name   S: save   A: save and activate",color,false,w).map_err(err)?;
            row(&mut out,15,&format!("  New theme name: {name}{}",if editing_name{"_"}else{""}),color,editing_name,w).map_err(err)?;
            row(&mut out,16,if confirm{"  Enter — confirm write; Esc — cancel write"}else{"  Shift +/-: step 16   Esc: back without saving"},color,confirm,w).map_err(err)?;
            row(&mut out,18,&message,color,false,w).map_err(err)?;
            out.flush().map_err(err)?;
        }
        let k=next_key().map_err(err)?;
        if k.code==KeyCode::Char('c')&&k.modifiers.contains(KeyModifiers::CONTROL){return Ok(());}
        let (w,h)=terminal::size().map_err(err)?;
        if (w<62||h<20)&&k.code!=KeyCode::Esc{continue;}
        if confirm{
            match k.code{
                KeyCode::Esc=>confirm=false,
                KeyCode::Enter=>{
                    draft.name=name.clone();
                    let result=store.save_theme(&draft);
                    match result{
                        Ok(())=>{
                            message=if activate{match store.select(&Profile{schema_version:1,theme:draft.name.clone(),ascii:false}){Ok(())=>"Saved and selected. Restart the shell.".into(),Err(e)=>format!("Theme saved but not activated: {e}")}}else{"Theme saved. Activate it through Profiles.".into()};
                        },
                        Err(e)=>message=format!("Error: {e}"),
                    }
                    confirm=false;
                },
                _=>{}
            }
            continue;
        }
        if editing_name{
            match k.code{
                KeyCode::Esc|KeyCode::Enter=>editing_name=false,
                KeyCode::Backspace=>{name.pop();},
                KeyCode::Char(c) if (c.is_ascii_lowercase()||c.is_ascii_digit()||c=='-')&&name.len()<48=>name.push(c),
                _=>{}
            }
            continue;
        }
        match k.code{
            KeyCode::Esc=>return Ok(()),
            KeyCode::Up=>field=step(field,3,false),KeyCode::Down=>field=step(field,3,true),
            KeyCode::Left=>channel=step(channel,3,false),KeyCode::Right=>channel=step(channel,3,true),
            KeyCode::Char('+'|'=')=>update_rgb(&mut draft,field,channel,if k.modifiers.contains(KeyModifiers::SHIFT){16}else{1}),
            KeyCode::Char('-'|'_')=>update_rgb(&mut draft,field,channel,if k.modifiers.contains(KeyModifiers::SHIFT){-16}else{-1}),
            KeyCode::Char(' ')=>draft.layout=if draft.layout==Layout::SingleLine{Layout::MultiLine}else{Layout::SingleLine},
            KeyCode::Char('n'|'N')=>editing_name=true,
            KeyCode::Char('s'|'S'|'a'|'A')=>{
                if !themes::valid_name(&name)||themes::builtin(&name).is_some(){message="Enter a new name using Latin characters via N.".into();}
                else{activate=matches!(k.code,KeyCode::Char('a'|'A'));confirm=true;}
            },
            _=>{}
        }
    }
}
fn visual(config:Option<&Path>,color:bool)->Result<(),String>{
    let mut v=Visual::load(config)?;
    let mut index=0usize;
    let mut out=io::stdout();
    let mut message=String::new();
    let mut confirm=false;
    loop{
        if let Some((w,_))=size_ok(&mut out,color).map_err(err)?{
            heading(&mut out,"Appearance • ↑↓ select • Enter/Space change",color,w).map_err(err)?;
            let entries=[format!("Style: {:?}",v.style),format!("Animation: {}",v.animation),format!("Routing: {}",v.routing),format!("Hotkeys: {}",v.keys),format!("Tab: {:?}",v.tab),"Save".into()];
            for (i,item) in entries.iter().enumerate(){row(&mut out,3+i as u16,&format!("  {} {item}",if i==index{">"}else{" "}),color,i==index,w).map_err(err)?;}
            row(&mut out,10,if confirm{"Enter — write settings, Esc — cancel"}else{"Esc — exit without saving"},color,false,w).map_err(err)?;
            row(&mut out,12,&message,color,false,w).map_err(err)?;
            out.flush().map_err(err)?;
        }
        let k=next_key().map_err(err)?;
        if k.code==KeyCode::Char('c')&&k.modifiers.contains(KeyModifiers::CONTROL){return Ok(());}
        let (w,h)=terminal::size().map_err(err)?;
        if (w<62||h<20)&&k.code!=KeyCode::Esc{continue;}
        if confirm{
            match k.code{KeyCode::Enter=>{v.save(config)?;message="Saved. Restart the shell.".into();confirm=false;},KeyCode::Esc=>confirm=false,_=>{}}
            continue;
        }
        match k.code{
            KeyCode::Esc=>return Ok(()),KeyCode::Up=>index=step(index,6,false),KeyCode::Down=>index=step(index,6,true),
            KeyCode::Enter|KeyCode::Char(' ')=>match index{0=>v.style=match v.style{Style::Modern=>Style::Minimal,Style::Minimal=>Style::Mono,Style::Mono=>Style::Modern},1=>v.animation = !v.animation,2=>v.routing = !v.routing,3=>v.keys = !v.keys,4=>v.tab=match v.tab{crate::visual::TabMode::Smart=>crate::visual::TabMode::Complete,crate::visual::TabMode::Complete=>crate::visual::TabMode::Native,crate::visual::TabMode::Native=>crate::visual::TabMode::Smart},_=>confirm=true},_=>{}
        }
    }
}

fn command_palette(config:Option<&Path>,color:bool)->Result<(),String>{
    let mut out=io::stdout();
    let mut query=String::new();
    let mut index=0usize;
    let mut detail=false;
    loop{
        let entries=crate::palette::search_local(&query,config);
        if index>=entries.len(){index=entries.len().saturating_sub(1);}
        if let Some((w,h))=size_ok(&mut out,color).map_err(err)?{
            heading(&mut out,"Palette • enter search • ↑↓ • Enter details • Esc back",color,w).map_err(err)?;
            row(&mut out,3,&format!("  Search: {query}_"),color,true,w).map_err(err)?;
            if detail {
                if let Some(e)=entries.get(index){
                    row(&mut out,6,&format!("[{}] {}",e.source,e.title),color,false,w).map_err(err)?;
                    row(&mut out,8,&e.command,color,true,w).map_err(err)?;
                    row(&mut out,11,"Command text is unverified; review it before running.",color,false,w).map_err(err)?;
                    row(&mut out,13,"Esc — return to search",color,false,w).map_err(err)?;
                }
            }else{
                let visible=(h-8) as usize;
                let start=index.saturating_sub(visible.saturating_sub(1));
                for (i,e) in entries.iter().enumerate().skip(start).take(visible){
                    row(&mut out,5+(i-start) as u16,&format!("{} [{}] {} | {}",if i==index{">"}else{" "},e.source,e.title,e.command),color,i==index,w).map_err(err)?;
                }
                row(&mut out,h-2,&format!("Found: {}",entries.len()),color,false,w).map_err(err)?;
            }
            out.flush().map_err(err)?;
        }
        let k=next_key().map_err(err)?;
        if k.code==KeyCode::Char('c')&&k.modifiers.contains(KeyModifiers::CONTROL){return Ok(());}
        if detail {if k.code==KeyCode::Esc{detail=false;}continue;}
        match k.code{
            KeyCode::Esc=>return Ok(()),
            KeyCode::Up if !entries.is_empty()=>index=step(index,entries.len(),false),
            KeyCode::Down if !entries.is_empty()=>index=step(index,entries.len(),true),
            KeyCode::Enter if !entries.is_empty()=>detail=true,
            KeyCode::Backspace=>{query.pop();index=0;},
            KeyCode::Char(c) if !k.modifiers.intersects(KeyModifiers::CONTROL|KeyModifiers::ALT)&&!themes::unsafe_char(c)&&query.chars().count()<100=>{query.push(c);index=0;},
            _=>{}
        }
    }
}
fn percent(used:Option<f64>)->String{
    match used.filter(|x|x.is_finite()){
        Some(p)=>{let p=p.clamp(0.,100.);let n=(p/5.).round() as usize;format!("[{}{}] {:5.1}%","█".repeat(n),"░".repeat(20-n),p)},
        None=>"no data".into(),
    }
}
fn monitor_panel(color:bool)->Result<(),String>{
    let mut out=io::stdout();
    let mut snapshot=crate::system::snapshot(true);
    let mut paused=false;
    let mut last=std::time::Instant::now();
    let mut dirty=true;
    loop{
        if dirty {
        if let Some((w,_))=size_ok(&mut out,color).map_err(err)?{
            heading(&mut out,"System monitor • Space pause • R refresh • Esc back",color,w).map_err(err)?;
            row(&mut out,3,&format!("  CPU  {}",percent(snapshot.cpu_percent)),color,false,w).map_err(err)?;
            let used=snapshot.ram_total_bytes.zip(snapshot.ram_available_bytes).filter(|(t,_)|*t>0).map(|(t,a)|100.*t.saturating_sub(a) as f64/t as f64);
            row(&mut out,5,&format!("  RAM  {}",percent(used)),color,false,w).map_err(err)?;
            if let Some((t,a))=snapshot.ram_total_bytes.zip(snapshot.ram_available_bytes){
                row(&mut out,6,&format!("  {:.2} / {:.2} GiB",t.saturating_sub(a) as f64/1073741824.,t as f64/1073741824.),color,false,w).map_err(err)?;
            }
            row(&mut out,8,&format!("  Battery: {}",snapshot.battery_percent.map_or("no data".into(),|p|format!("{p}%"))),color,false,w).map_err(err)?;
            row(&mut out,9,&format!("  Питание: {}",match snapshot.ac_connected{Some(true)=>"AC power",Some(false)=>"battery",None=>"no data"}),color,false,w).map_err(err)?;
            row(&mut out,11,&format!("  {} / {} / потоки: {:?}",snapshot.platform,snapshot.architecture,snapshot.available_threads),color,false,w).map_err(err)?;
            row(&mut out,13,if paused{"  Updates paused"}else{"  Refreshes about once per second; data is local"},color,false,w).map_err(err)?;
            out.flush().map_err(err)?;
        }
        dirty=false;
        }
        if event::poll(std::time::Duration::from_millis(200)).map_err(err)?{
            let e=event::read().map_err(err)?;
            if matches!(e,Event::Resize(_, _)){dirty=true;}
            if let Event::Key(k)=e{
                if k.kind==KeyEventKind::Release{continue;}
                if quit(k){return Ok(());}
                match k.code{KeyCode::Char(' ')=>{paused = !paused;dirty=true;},KeyCode::Char('r'|'R')=>{snapshot=crate::system::snapshot(true);last=std::time::Instant::now();dirty=true;},_=>{}}
            }
        }
        if !paused&&last.elapsed()>=std::time::Duration::from_secs(1){snapshot=crate::system::snapshot(true);last=std::time::Instant::now();dirty=true;}
    }
}
pub fn monitor(color:bool)->Result<(),String>{
    let _guard=Screen::enter().map_err(err)?;
    monitor_panel(color)
}
fn profiles_panel(store:&Store,color:bool)->Result<bool,String>{
    let mut out=io::stdout();
    let mut index=0usize;
    let mut confirm:Option<String>=None;
    let mut message=String::new();
    loop{
        let names=store.list("profiles")?;
        if index>=names.len(){index=names.len().saturating_sub(1);}
        if let Some((w,h))=size_ok(&mut out,color).map_err(err)?{
            heading(&mut out,"Profiles • ↑↓ select • Enter activate • Esc back",color,w).map_err(err)?;
            let active=store.selection()?.map(|p|p.theme).unwrap_or_else(||"default".into());
            row(&mut out,3,&format!("  Active theme: {active}"),color,false,w).map_err(err)?;
            let visible=(h-9) as usize;
            let start=index.saturating_sub(visible.saturating_sub(1));
            for (i,name) in names.iter().enumerate().skip(start).take(visible){
                row(&mut out,5+(i-start) as u16,&format!("  {} {name}",if i==index{">"}else{" "}),color,i==index,w).map_err(err)?;
            }
            let footer=confirm.as_ref().map_or("N — create profile in classic editor".into(),|name|format!("Enter — activate {name}; Esc — cancel"));
            row(&mut out,h-3,&footer,color,false,w).map_err(err)?;
            row(&mut out,h-2,&message,color,false,w).map_err(err)?;
            out.flush().map_err(err)?;
        }
        let k=next_key().map_err(err)?;
        if k.code==KeyCode::Char('c')&&k.modifiers.contains(KeyModifiers::CONTROL){return Ok(false);}
        let (w,h)=terminal::size().map_err(err)?;
        if (w<62||h<20)&&k.code!=KeyCode::Esc{continue;}
        if let Some(name)=confirm.as_ref(){
            match k.code{KeyCode::Esc=>confirm=None,KeyCode::Enter=>{let p=store.profile(name)?;store.select(&p)?;message="Activated. Restart the shell.".into();confirm=None;},_=>{}}
            continue;
        }
        match k.code{
            KeyCode::Esc=>return Ok(false),
            KeyCode::Up if !names.is_empty()=>index=step(index,names.len(),false),
            KeyCode::Down if !names.is_empty()=>index=step(index,names.len(),true),
            KeyCode::Enter=>confirm=names.get(index).cloned(),
            KeyCode::Char('n'|'N')=>return Ok(true),
            _=>{}
        }
    }
}

fn help(color:bool)->Result<(),String>{
    let mut out=io::stdout();
    loop{
        if let Some((w,_))=size_ok(&mut out,color).map_err(err)?{
            heading(&mut out,"Help • Esc back",color,w).map_err(err)?;
            for (i,l) in ["shellium studio --classic — classic menus","shellium visual show — JSON settings","shellium bridge plan date — command plan","shellium bridge run date — run recipe","Tab — prediction or completion","Ctrl+A — select the editable line","Ctrl+Space — completion menu","Show-ShelliumTree — file tree","Invoke-ShelliumBuild -Release — build","systeminfo.exe — original Windows command"].iter().enumerate(){
                row(&mut out,3+i as u16,l,color,false,w).map_err(err)?;
            }
            out.flush().map_err(err)?;
        }
        if quit(next_key().map_err(err)?){return Ok(());}
    }
}
pub fn interactive(config:Option<&Path>,color:bool)->Result<(),String>{
    if !io::stdin().is_terminal()||!io::stdout().is_terminal(){return crate::studio::interactive(config,color);}
    let store=Store::new(config);
    let mut index=0usize;
    loop{
        let guard=match Screen::enter(){Ok(guard)=>guard,Err(_)=>return crate::studio::interactive(config,color)};
        let mut out=io::stdout();
        loop{
            if let Some((w,h))=size_ok(&mut out,color).map_err(err)?{
                heading(&mut out,"Control Center / ↑↓ Enter • Esc exit",color,w).map_err(err)?;
                let visible=(h-6) as usize;
                let start=index.saturating_sub(visible.saturating_sub(1));
                for (i,(title,_)) in MENU.iter().enumerate().skip(start).take(visible){
                    row(&mut out,3+(i-start) as u16,&format!("  {} {title}",if i==index{">"}else{" "}),color,i==index,w).map_err(err)?;
                }
                row(&mut out,h-3,MENU[index].1,color,false,w).map_err(err)?;
                row(&mut out,h-2,"  F1 — help | F2 — search | Ctrl+C — exit",color,false,w).map_err(err)?;
                out.flush().map_err(err)?;
            }
            let k=next_key().map_err(err)?;
            if quit(k){return Ok(());}
            match k.code{
                KeyCode::Up=>index=step(index,MENU.len(),false),KeyCode::Down=>index=step(index,MENU.len(),true),
                KeyCode::F(1)=>help(color)?,
                KeyCode::F(2)=>command_palette(config,color)?,
                KeyCode::Enter=>match index{0=>editor(&store,color)?,3=>{if profiles_panel(&store,color)?{break;}},8=>visual(config,color)?,9=>help(color)?,10=>command_palette(config,color)?,11=>monitor_panel(color)?,12=>break,13=>return Ok(()),_=>break},
                _=>{}
            }
        }
        // Text editors run in the normal terminal with cooked input.
        drop(guard);
        crate::studio::section(config,color,if index==12{10}else{index+1})?;
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn rgb_clamps_and_wraps(){
        let mut theme=themes::builtin("workbench").unwrap();
        theme.palette.accent="#FE0001".into();
        update_rgb(&mut theme,2,0,16);
        update_rgb(&mut theme,2,2,-16);
        assert_eq!(theme.palette.accent,"#FF0000");
        assert_eq!(step(0,3,false),2);
        assert_eq!(step(2,3,true),0);
    }
}
