//! Line-oriented terminal studio: no raw mode, no terminal state to restore.
use crate::{config, productivity::{Catalog,Kind}, render::Context, startup, store::{self,Profile,Store}, system, terminal, themes::{self,Layout,Segment,ThemeSpec}};
use std::{io::{self,BufRead,Write},path::Path};

const MENU:&str="\n===============================================\n  SHELLIUM STUDIO  /  Центр управления\n===============================================\n  1  Тема командной строки\n  2  Оформление окна Windows Terminal\n  3  Приветствие при запуске\n  4  Профили\n  5  Закладки, команды и алиасы\n  6  Импорт / экспорт тем\n  7  Диагностика\n  8  Быстрая настройка\n  9  Оформление вывода и анимации\n 10  Расширения\n  0  Выход\n-----------------------------------------------\nВведите номер и нажмите Enter. 0 — назад или выход.";
const SEGMENTS:&str="  user — пользователь | directory — путь (обязателен) | host — компьютер\n  time — время | date — дата | branch — Git-ветка | project — проект\n  ram — память | battery — батарея | admin — права администратора\n  duration — длительность | exit_code — успех | native_exit — код процесса | cpu — CPU";

// Invalid editor field input preserves the last validated draft.
macro_rules! edit_value {
    ($ui:expr,$value:expr) => {
        match $value { Ok(v)=>v, Err(e)=>{ $ui.say(&format!("Не принято: {e}"))?; continue; } }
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
        let Some(name)=self.ask("Номер или имя темы (Enter без текста — назад)")? else{return Ok(None)};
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
        self.say(&format!("\n--- Черновик: {} | {:?} | {} / {} / {} ---\nПредпросмотр (пример данных):",spec.name,spec.layout,spec.palette.user,spec.palette.directory,spec.palette.accent))?;
        self.say(&themes::preview(spec,Context{user:"developer",directory:"C:/Projects/Shellium",branch:Some("main")},self.color,false)?)
    }
    fn theme(&mut self,store:&Store)->Result<(),String>{
        let Some(mut draft)=self.choose_theme(store)? else{return Ok(())};
        loop{
            self.theme_preview(&draft)?;
            self.say("  1 Имя темы       2 Цвет пользователя   3 Цвет пути\n  4 Акцент         5 Одна/две строки    6 Сегменты\n  7 Разделитель    8 Маркер              9 ASCII-маркер\n 10 Сохранить как новую тему             0 Отменить")?;
            let Some(action)=self.ask("Номер действия")? else{return Ok(())};
            let mut next=draft.clone();
            match action.as_str(){
                "0"=>return Ok(()),
                "1"=>{let Some(v)=self.ask("Новое имя латиницей (например my-theme)")? else{return Ok(())};next.name=v;},
                "2"|"3"|"4"=>{
                    self.colors()?;
                    let Some(v)=self.ask("Цвет: номер палитры, red/красный, FF0000, #FF0000 или 255 0 0")? else{return Ok(())};
                    let v=edit_value!(self,rgb_input(&v));
                    match action.as_str(){"2"=>next.palette.user=v,"3"=>next.palette.directory=v,_=>next.palette.accent=v}
                },
                "5"=>next.layout=if draft.layout==Layout::SingleLine{Layout::MultiLine}else{Layout::SingleLine},
                "6"=>{
                    self.say(SEGMENTS)?;
                    let Some(v)=self.ask("Сегменты через запятую, например directory,branch,project,ram")? else{return Ok(())};
                    next.segments=edit_value!(self,parse_segments(&v));
                },
                "7"|"8"|"9"=>{
                    let Some(v)=self.ask("Введите текст (без управляющих символов)")? else{return Ok(())};
                    match action.as_str(){"7"=>next.separator=v,"8"=>next.marker=v,_=>next.ascii_marker=v}
                },
                "10"=>{
                    if themes::builtin(&draft.name).is_some(){self.say("Сначала задайте новое имя через пункт 1. Встроенные пресеты защищены.")?;continue;}
                    if self.confirm("Сохранить новую тему? (да/нет)")?{
                        store.save_theme(&draft)?;
                        self.say("Сохранено. Активируйте тему через раздел 4 или 8.")?;
                        return Ok(());
                    }
                    continue;
                },
                _=>{self.say("Неизвестный пункт. Введите номер из меню.")?;continue;}
            }
            match next.validate(){Ok(())=>draft=next,Err(e)=>self.say(&format!("Не принято: {e}"))?}
        }
    }
    fn appearance(&mut self)->Result<(),String>{
        for (i,name) in terminal::PRESETS.iter().enumerate(){self.say(&format!("  {}. {}",i+1,name))?;}
        let Some(name)=self.ask("Номер, имя пресета или file для TOML (Enter — назад)")? else{return Ok(())};
        if name.is_empty(){return Ok(());}
        let name=pick(&name,terminal::PRESETS);
        let mut draft=if name=="file"{let Some(p)=self.ask("Путь к существующему TOML оформления")? else{return Ok(())};terminal::Appearance::parse(&store::read_text(Path::new(&p))?)?}else{terminal::resolve(&name,None)?};
        loop{
            self.say(&format!("\n--- {} | текст {} / фон {} | {} {}pt | прозрачность {}% | Acrylic {} ---",draft.name,draft.foreground,draft.background,draft.font_face,draft.font_size,draft.opacity,draft.acrylic))?;
            if self.color{
                let fg=themes::sgr(&draft.foreground)?;
                let bg=themes::sgr(&draft.background)?.replacen("38;","48;",1);
                self.say(&format!("\x1b[{fg}m\x1b[{bg}m  Shellium terminal preview  \x1b[0m"))?;
            }
            self.say("  1 Имя        2 Фон          3 Текст       4 Шрифт\n  5 Размер     6 Непрозрачность  7 Acrylic  8 Цвет курсора\n  9 Сохранить TOML  10 Экспорт JSON  11 Установить профиль\n 12 Форма курсора   13 Отступы       14 Цвет вкладки\n 15 Фоновое изображение  16 Палитра ANSI    0 Назад")?;
            let Some(action)=self.ask("Номер действия")? else{return Ok(())};
            let mut next=draft.clone();
            match action.as_str(){
                "0"=>return Ok(()),
                "1"|"2"|"3"|"4"|"5"|"6"|"8"|"12"|"13"|"14"|"15"=>{
                    let Some(v)=self.ask("Новое значение")? else{return Ok(())};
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
                "16"=>{self.say(&format!("Палитра ANSI, индексы 0..15: {}",draft.ansi.join(" ")))?;let Some(i)=self.ask("Индекс цвета (0–15)")? else{return Ok(())};let i=edit_value!(self,i.parse::<usize>().map_err(|_|"invalid index"));if i>=16{self.say("Индекс должен быть от 0 до 15.")?;continue;}let Some(v)=self.ask("Новый цвет (например FF0000)")? else{return Ok(())};next.ansi[i]=edit_value!(self,rgb_input(&v));},
                "9"|"10"|"11"=>{
                    if terminal::preset(&draft.name).is_some(){self.say("Сначала задайте новое имя через пункт 1. Встроенные пресеты защищены.")?;continue;}
                    if action=="9"{
                        let Some(p)=self.ask("Путь к новому TOML-файлу")? else{return Ok(())};
                        if self.confirm("Записать новый файл? (да/нет)")?{save(Path::new(&p),&draft)?;self.say("Оформление сохранено.")?;}
                    }else{
                        let Some(shell)=self.ask("Оболочка: cmd, powershell или pwsh")? else{return Ok(())};
                        let shell=parse_shell(&shell)?;
                        let fragment=terminal::render_fragment(&draft,shell,false,None)?;
                        if action=="10"{
                            let Some(p)=self.ask("Путь к новому JSON-файлу")? else{return Ok(())};
                            if self.confirm("Записать новый фрагмент? (да/нет)")?{store::write_new(Path::new(&p),&fragment)?;self.say("Экспортировано.")?;}
                        }else if self.confirm("Установить отдельный профиль Windows Terminal? (да/нет)")?{
                            terminal::Managed::new(&terminal::local_root()?,&draft.name,shell)?.install(&fragment)?;
                            self.say("Установлено. Перезапустите Windows Terminal. Подключение адаптера выполняется отдельно.")?;
                        }
                    }
                    continue;
                },
                _=>{self.say("Неизвестный пункт. Введите номер из меню.")?;continue;}
            }
            match next.validate(){Ok(())=>draft=next,Err(e)=>self.say(&format!("Не принято: {e}"))?}
        }
    }
    fn startup(&mut self,config:Option<&Path>)->Result<(),String>{
        let Some(name)=self.ask("Приветствие: 1 developer, 2 compact, 3 minimal, file — TOML; Enter — назад")? else{return Ok(())};
        if name.is_empty(){return Ok(());}
        let name=pick(&name,&["developer","compact","minimal"]);
        let mut draft=if name=="file"{let Some(p)=self.ask("Путь к TOML приветствия")? else{return Ok(())};startup::Startup::parse(&store::read_text(Path::new(&p))?)?}else{startup::preset(&name).ok_or("unknown startup preset")?};
        loop{
            self.say(&draft.render(self.color)?)?;
            self.say("  1 Приветствие   2 Цвет     3 Логотип    4 ASCII\n  5 Поля          6 Сохранить TOML       7 Включить\n  0 Назад без сохранения")?;
            let Some(action)=self.ask("Номер действия")? else{return Ok(())};
            let mut next=draft.clone();
            match action.as_str(){
                "0"=>return Ok(()),
                "1"|"2"|"3"|"5"=>{
                    if action=="2"{self.colors()?;}
                    let Some(v)=self.ask(if action=="3"{"Логотип: 1 Shellium, 2 компактный, 3 без логотипа"}else if action=="5"{"Поля через запятую: user, host, platform, architecture, cpu_threads, version"}else{"Новое значение"})? else{return Ok(())};
                    match action.as_str(){
                        "1"=>next.greeting=v,"2"=>next.color=edit_value!(self,rgb_input(&v)),
                        "3"=>next.logo=edit_value!(self,serde_json::from_value(serde_json::json!(pick(&v,&["shellium","compact","none"]))).map_err(|_|"unknown logo")),
                        _=>next.fields=edit_value!(self,serde_json::from_value(serde_json::json!(v.split(',').map(str::trim).filter(|s|!s.is_empty()).collect::<Vec<_>>())).map_err(|_|"unknown startup field")),
                    }
                },
                "4"=>next.ascii = !next.ascii,
                "6"=>{let Some(p)=self.ask("Путь к новому TOML-файлу")? else{return Ok(())};if self.confirm("Записать новый файл? (да/нет)")?{save(Path::new(&p),&draft)?;self.say("Сохранено.")?;}continue;},
                "7"=>{if self.confirm("Включить приветствие, если ещё нет настроек? (да/нет)")?{save(&startup::path(config)?,&draft)?;self.say("Приветствие включено для установленных адаптеров.")?;return Ok(());}continue;},
                _=>{self.say("Неизвестный пункт. Введите номер из меню.")?;continue;}
            }
            match next.validate(){Ok(())=>draft=next,Err(e)=>self.say(&format!("Не принято: {e}"))?}
        }
    }
    fn profiles(&mut self,store:&Store)->Result<(),String>{
        self.say(&format!("Профили: {}",store.list("profiles")?.join("  ")))?;
        let Some(action)=self.ask("1 Создать профиль   2 Активировать профиль   3 Активировать тему   0 Назад")? else{return Ok(())};
        match action.as_str(){
            "1"=>{let Some(name)=self.ask("Имя нового профиля латиницей")? else{return Ok(())};let Some(spec)=self.choose_theme(store)? else{return Ok(())};let ascii=self.confirm("Использовать ASCII-маркер? (да/нет)")?;if self.confirm("Создать профиль? (да/нет)")?{store.create_profile(&name,&spec.name,ascii)?;self.say("Создано.")?;}},
            "2"=>{let Some(name)=self.ask("Имя профиля")? else{return Ok(())};let p=store.profile(&name)?;if self.confirm("Сменить активную тему? (да/нет)")?{store.select(&p)?;self.say("Выбрано. Перезапустите оболочку или повторно включите адаптер.")?;}},
            "3"=>{let Some(spec)=self.choose_theme(store)? else{return Ok(())};if self.confirm("Сменить активную тему? (да/нет)")?{store.select(&Profile{schema_version:1,theme:spec.name,ascii:false})?;self.say("Выбрано. Перезапустите оболочку или повторно включите адаптер.")?;}},
            _=>{}
        }
        Ok(())
    }
    fn productivity(&mut self,config:Option<&Path>)->Result<(),String>{
        let catalog=Catalog::new(config)?;
        let Some(kind)=self.ask("Каталог: 1 закладки, 2 избранные команды, 3 алиасы (bookmark/favorite/alias)")? else{return Ok(())};
        let kind=match kind.trim(){"1"|"bookmark"=>Kind::Bookmark,"2"|"favorite"=>Kind::Favorite,"3"|"alias"=>Kind::Alias,_=>return Err("unknown catalog".into())};
        for item in catalog.list(kind)?{self.say(&format!("{}: {}",item.name,item.value))?;}
        let Some(action)=self.ask("1 Добавить   2 Удалить   0 Назад")? else{return Ok(())};
        if action=="1"{
            let Some(name)=self.ask("Имя латиницей (например work)")? else{return Ok(())};
            let Some(value)=self.ask(match kind {Kind::Bookmark=>"Полный путь к существующей папке",Kind::Favorite=>"Команда целиком (например cargo build --release)",Kind::Alias=>"Имя команды без аргументов (например git)"})? else{return Ok(())};
            if self.confirm("Сохранить запись? (да/нет)")?{catalog.add(kind,&name,&value)?;self.say("Сохранено.")?;}
        }else if action=="2"{
            let Some(name)=self.ask("Имя записи")? else{return Ok(())};
            catalog.get(kind,&name)?;
            if self.confirm("Удалить запись? (да/нет)")?{catalog.remove(kind,&name)?;self.say("Удалено.")?;}
        }
        Ok(())
    }
    fn transfer(&mut self,store:&Store)->Result<(),String>{
        let Some(action)=self.ask("1 Импорт TOML   2 Экспорт TOML   0 Назад")? else{return Ok(())};
        if action=="1"{
            let Some(p)=self.ask("Путь к исходному TOML")? else{return Ok(())};
            let spec=ThemeSpec::parse(&store::read_text(Path::new(&p))?)?;
            self.theme_preview(&spec)?;
            if self.confirm("Импортировать новую тему? (да/нет)")?{store.save_theme(&spec)?;self.say("Импортировано.")?;}
        }else if action=="2"{
            let Some(spec)=self.choose_theme(store)? else{return Ok(())};
            let Some(p)=self.ask("Путь к новому файлу")? else{return Ok(())};
            if self.confirm("Экспортировать без перезаписи? (да/нет)")?{store.export(&spec.name,Path::new(&p))?;self.say("Экспортировано.")?;}
        }
        Ok(())
    }
    fn visual(&mut self,config:Option<&Path>)->Result<(),String>{
        use crate::visual::{Style,Visual};
        let mut draft=Visual::load(config)?;
        loop {
            self.say(&format!("Стиль: {:?} | Анимация: {} | Оформление команд: {} | Клавиши: {} | Tab: {:?}",draft.style,draft.animation,draft.routing,draft.keys,draft.tab))?;
            self.say("1 Modern — цвета и шкалы   2 Minimal — компактно   3 Mono — без цвета\n4 Анимация вкл/выкл   5 Оформление команд вкл/выкл\n6 Сохранить   7 Клавиши вкл/выкл   8 Режим Tab   0 Назад без сохранения")?;
            let Some(action)=self.ask("Выбор")? else{return Ok(())};
            match action.as_str(){
                "1"=>draft.style=Style::Modern,"2"=>draft.style=Style::Minimal,"3"=>draft.style=Style::Mono,
                "4"=>draft.animation = !draft.animation,"5"=>draft.routing = !draft.routing,"7"=>draft.keys = !draft.keys,"8"=>draft.tab=match draft.tab{crate::visual::TabMode::Smart=>crate::visual::TabMode::Complete,crate::visual::TabMode::Complete=>crate::visual::TabMode::Native,crate::visual::TabMode::Native=>crate::visual::TabMode::Smart},
                "6"=>{if self.confirm("Сохранить визуальные настройки? (да/нет)")?{draft.save(config)?;self.say("Сохранено. Перезапустите оболочку.")?;return Ok(());}},
                "0"=>return Ok(()),_=>self.say("Введите номер из меню.")?,
            }
        }
    }
    fn extensions(&mut self,config:Option<&Path>)->Result<(),String>{
        let reg=crate::plugin::Registry::new(config)?;
        loop{
            self.say("\n--- Расширения Shellium / API 1 ---")?;
            let entries=reg.list()?;
            if entries.is_empty(){self.say("Нет установленных расширений.")?;}
            for entry in entries{self.say(&format!("  {} — {}",entry.id,entry.state))?;}
            self.say("1 Установить TOML (выключено)   2 Просмотр манифеста\n3 Одобрить и включить   4 Выключить   5 Удалить\n6 Импорт темы   7 Применить стиль вывода   0 Назад")?;
            let Some(action)=self.ask("Выбор")? else{return Ok(())};
            if action=="0"{return Ok(());}
            let result=(||->Result<(),String>{
                if action=="1"{
                    let Some(path)=self.ask("Путь к файлу расширения TOML")? else{return Ok(())};
                    let manifest=crate::plugin::Manifest::read(Path::new(&path))?;
                    self.say(&serde_json::to_string_pretty(&manifest).map_err(|_|"cannot serialize manifest")?)?;
                    if self.confirm("Установить пакет выключенным? (да/нет)")?{
                        reg.install(Path::new(&path))?;
                        self.say("Установлено. Для использования требуется одобрение.")?;
                    }
                    return Ok(());
                }
                if !matches!(action.as_str(),"2"|"3"|"4"|"5"|"6"|"7"){self.say("Выберите пункт меню.")?;return Ok(());}
                let Some(id)=self.ask("Идентификатор расширения")? else{return Ok(())};
                match action.as_str(){
                    "2"|"3"=>{
                        let status=reg.status(&id)?;
                        self.say(&serde_json::to_string_pretty(&status).map_err(|_|"cannot serialize extension")?)?;
                        if action=="3"&&self.confirm("Одобрить именно этот пакет? Команды являются непроверенным текстом (да/нет)")?{
                            reg.enable(&id)?;
                            self.say("Включено.")?;
                        }
                    },
                    "4"=>{if self.confirm("Выключить расширение? (да/нет)")?{reg.disable(&id)?;self.say("Выключено.")?;}},
                    "5"=>{if self.confirm("Удалить пакет? Импортированные темы и стиль останутся (да/нет)")?{reg.remove(&id)?;self.say("Удалено.")?;}},
                    "6"=>{
                        let status=reg.status(&id)?;
                        if let Some(m)=status.manifest{for t in m.themes{self.say(&t.name)?;}}
                        let Some(name)=self.ask("Имя темы")? else{return Ok(())};
                        if self.confirm("Импортировать отдельную копию темы? (да/нет)")?{reg.import_theme(&id,&name)?;self.say("Импортировано. Активируйте тему в разделе Профили.")?;}
                    },
                    "7"=>{
                        let status=reg.status(&id)?;
                        if let Some(p)=status.manifest.and_then(|m|m.presentation){self.say(&format!("Стиль: {:?}, анимации: {}",p.style,p.animation))?;}
                        if self.confirm("Изменить текущий стиль и анимации? (да/нет)")?{reg.apply_presentation(&id)?;self.say("Применено. Перезапустите оболочку.")?;}
                    },
                    _=>{}
                }
                Ok(())
            })();
            if let Err(e)=result{self.say(&format!("Ошибка: {}",themes::sanitize(&e,false)))?;}
        }
    }
    fn diagnostics(&mut self,config_path:Option<&Path>,store:&Store)->Result<(),String>{
        let effective=config_path.map(Path::to_path_buf).or_else(config::default_path);
        let status=match &effective{Some(p)=>config::load(p,config_path.is_none()).map(|_|"valid").unwrap_or("invalid or unreadable"),None=>"not configured"};
        self.say(&format!("Shellium {} | {} | config: {status}",env!("CARGO_PKG_VERSION"),std::env::consts::OS))?;
        self.say(&format!("Active: {}",store.selection()?.map(|p|p.theme).unwrap_or_else(||"default".into())))?;
        self.say(&serde_json::to_string_pretty(&system::snapshot(false)).map_err(|_|"cannot serialize system")?)?;
        self.say("Настройки системы не изменены.")
    }
    fn setup(&mut self,config:Option<&Path>,store:&Store)->Result<(),String>{
        let Some(spec)=self.choose_theme(store)? else{return Ok(())};
        self.theme_preview(&spec)?;
        let ascii=self.confirm("Использовать ASCII? (да/нет)")?;
        let Some(banner)=self.ask("Приветствие: 1 developer, 2 compact, 3 minimal, 0 none")? else{return Ok(())};
        let banner=if banner.trim()=="0"{"none".into()}else{pick(&banner,&["developer","compact","minimal"])};
        let banner=if banner=="none"{None}else{Some(startup::preset(&banner).ok_or("unknown startup preset")?)};
        if banner.is_some() && startup::load(config)?.is_some(){return Err("startup already exists; use Startup editor or select none".into());}
        self.say("План: сменить активную тему и при необходимости создать приветствие. Адаптеры и профиль Windows Terminal не меняются.")?;
        if self.confirm("Применить план? (да/нет)")?{
            store.select(&Profile{schema_version:1,theme:spec.name,ascii})?;
            if let Some(banner)=banner{save(&startup::path(config)?,&banner).map_err(|e|format!("theme selected but startup was not saved: {e}"))?;}
            self.say("Настройка завершена. Перезапустите оболочку или включите адаптер снова.")?;
        }
        Ok(())
    }
}
fn save<T:serde::Serialize>(path:&Path,data:&T)->Result<(),String>{
    store::write_new(path,&toml::to_string_pretty(data).map_err(|_|"cannot serialize draft")?)
}
const COLORS:&[(&str,&str)]=&[("красный","#FF5555"),("синий","#60A5FA"),("зелёный","#34D399"),("жёлтый","#FACC15"),("фиолетовый","#A78BFA"),("бирюзовый","#2DD4BF"),("белый","#F8FAFC"),("серый","#94A3B8"),("оранжевый","#FB923C"),("розовый","#F472B6"),("чёрный","#101722"),("лайм","#A3E635")];
fn pick(value:&str,choices:&[&str])->String{
    let value=value.trim().trim_end_matches(',');
    if let Ok(n)=value.parse::<usize>(){if n>0 && n<=choices.len(){return choices[n-1].into();}}
    value.to_owned()
}
fn rgb_input(s:&str)->Result<String,String>{
    let s=s.trim();
    if let Ok(n)=s.parse::<usize>(){if n>0 && n<=COLORS.len(){return Ok(COLORS[n-1].1.into());}}
    let lower=s.to_lowercase();
    let exact=match lower.as_str(){"red"|"красный"=>Some("#FF0000"),"blue"|"синий"=>Some("#0000FF"),"green"|"зелёный"|"зеленый"=>Some("#00FF00"),"yellow"|"жёлтый"|"желтый"=>Some("#FFFF00"),"black"|"чёрный"|"черный"=>Some("#000000"),"white"|"белый"=>Some("#FFFFFF"),_=>COLORS.iter().find(|(name,_)|*name==lower).map(|(_,hex)|*hex)};
    if let Some(hex)=exact{return Ok(hex.into());}
    if s.len()==6 && s.bytes().all(|b|b.is_ascii_hexdigit()){return Ok(format!("#{}",s.to_ascii_uppercase()));}
    let parts=s.split_whitespace().collect::<Vec<_>>();
    if parts.len()==3{
        let values=parts.iter().map(|p|p.parse::<u8>().map_err(|_|"RGB channels must be 0..255")).collect::<Result<Vec<_>,_>>()?;
        return Ok(format!("#{:02X}{:02X}{:02X}",values[0],values[1],values[2]));
    }
    themes::sgr(s).map_err(|_|"выберите номер 1–12, имя цвета, HEX или три числа 0–255")?;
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
        let Some(action)=ui.ask("Выбор")? else{return Ok(())};
        let result=match action.as_str(){
            "0"=>return Ok(()),"1"=>ui.theme(&store),"2"=>ui.appearance(),"3"=>ui.startup(config),
            "4"=>ui.profiles(&store),"5"=>ui.productivity(config),"6"=>ui.transfer(&store),
            "7"=>ui.diagnostics(config,&store),"8"=>ui.setup(config,&store),"9"=>ui.visual(config),"10"=>ui.extensions(config),
            _=>ui.say("Введите номер из меню."),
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
    if let Err(e)=result{ui.say(&format!("Ошибка: {}",themes::sanitize(&e,false)))?;}
    let _=ui.ask("Enter — вернуться в Studio")?;
    Ok(())
}
pub fn interactive(config:Option<&Path>,color:bool)->Result<(),String>{
    run(io::stdin().lock(),io::stdout().lock(),config,color)
}
