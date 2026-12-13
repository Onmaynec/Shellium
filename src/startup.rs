//! Opt-in startup banner. No command execution or external data collection.
use crate::{config, store, themes};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Logo { Shellium, Compact, None }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Field { User, Host, Platform, Architecture, CpuThreads, Version }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Startup {
    pub schema_version: u32,
    pub logo: Logo,
    pub greeting: String,
    pub color: String,
    pub fields: Vec<Field>,
    #[serde(default)]
    pub ascii: bool,
    #[serde(default)]
    pub custom_logo: Vec<String>,
}

impl Startup {
    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 || self.greeting.chars().count() > 160 || self.greeting.chars().any(themes::unsafe_char)
            || self.fields.len() > 8 || self.custom_logo.len() > 12
            || self.custom_logo.iter().any(|line| line.chars().count() > 80 || line.chars().any(themes::unsafe_char)) {
            return Err("invalid startup schema, greeting, fields or logo".into());
        }
        themes::sgr(&self.color)?;
        Ok(())
    }
    pub fn parse(text: &str) -> Result<Self,String> {
        let value: Self = toml::from_str(text).map_err(|_| "invalid startup TOML or unknown field")?;
        value.validate()?;
        Ok(value)
    }
    pub fn render(&self, color: bool) -> Result<String,String> {
        self.validate()?;
        let code = themes::sgr(&self.color)?;
        let paint = |s: &str| {
            let safe = themes::sanitize(s,self.ascii);
            if color { format!("\x1b[{code}m{safe}\x1b[0m") } else { safe }
        };
        let logo = match self.logo {
            Logo::Shellium => vec![" ____  _          _ _ _                 ","/ ___|| |__   ___| | (_)_   _ _ __ ___ ","\\___ \\| '_ \\ / _ \\ | | | | | | '_ \u{60} _ \\"," ___) | | | |  __/ | | | |_| | | | | | |","|____/|_| |_|\\___|_|_|_|\\__,_|_| |_| |_|"],
            Logo::Compact => vec!["[ >_ ] SHELLIUM"],
            Logo::None => vec![],
        };
        let mut lines: Vec<String> = if self.custom_logo.is_empty() {
            logo.into_iter().map(paint).collect()
        } else { self.custom_logo.iter().map(|s| paint(s)).collect() };
        if !self.greeting.is_empty() { lines.push(paint(&self.greeting)); }
        for field in &self.fields {
            let (label,value) = match field {
                Field::User => ("User",std::env::var("USERNAME").or_else(|_|std::env::var("USER")).unwrap_or_else(|_|"unknown".into())),
                Field::Host => ("Host",std::env::var("COMPUTERNAME").or_else(|_|std::env::var("HOSTNAME")).unwrap_or_else(|_|"unknown".into())),
                Field::Platform => ("Platform",std::env::consts::OS.into()),
                Field::Architecture => ("Architecture",std::env::consts::ARCH.into()),
                Field::CpuThreads => ("Available threads",std::thread::available_parallelism().map(|n|n.to_string()).unwrap_or_else(|_|"unknown".into())),
                Field::Version => ("Shellium",env!("CARGO_PKG_VERSION").into()),
            };
            lines.push(format!("{label}: {}",themes::sanitize(&value,self.ascii)));
        }
        Ok(lines.join("\n"))
    }
}

pub fn preset(name: &str) -> Option<Startup> {
    let (logo,greeting,color,fields) = match name {
        "developer" => (Logo::Shellium,"Your Shell. Your Rules.","#2DD4BF",vec![Field::User,Field::Host,Field::Platform,Field::Architecture,Field::CpuThreads,Field::Version]),
        "compact" => (Logo::Compact,"Ready.","#38BDF8",vec![Field::Host,Field::Version]),
        "minimal" => (Logo::None,"Welcome.","39",vec![]),
        _ => return None,
    };
    Some(Startup {schema_version:1,logo,greeting:greeting.into(),color:color.into(),fields,ascii:false,custom_logo:vec![]})
}
pub fn path(config_path: Option<&Path>) -> Result<PathBuf,String> {
    let p = config_path.map(Path::to_path_buf).or_else(config::default_path).ok_or("no config root; specify --config PATH")?;
    Ok(p.parent().ok_or("invalid config path")?.join("startup.toml"))
}
pub fn load(config_path: Option<&Path>) -> Result<Option<Startup>,String> {
    let path = match path(config_path) { Ok(p) => p, Err(_) => return Ok(None) };
    store::check_path(&path)?;
    match std::fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot inspect startup configuration: {}",e.kind())),
        Ok(_) => Ok(Some(Startup::parse(&store::read_text(&path)?)?)),
    }
}

// A saved disabled configuration is also the durable opt-out for the
// default welcome. An explicitly enabled startup.toml takes precedence.
fn disabled_backup(config_path:Option<&Path>)->Result<Option<PathBuf>,String>{
    let p=match path(config_path){Ok(p)=>p,Err(_)=>return Ok(None)};
    let backup=p.with_file_name("startup.disabled.toml");
    store::check_path(&backup)?;
    match std::fs::symlink_metadata(&backup){
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(None),
        Err(e)=>Err(format!("cannot inspect disabled startup: {}",e.kind())),
        Ok(_)=>{Startup::parse(&store::read_text(&backup)?)?;Ok(Some(backup))}
    }
}
pub fn welcome_enabled(config_path:Option<&Path>)->Result<bool,String>{
    if load(config_path)?.is_some(){return Ok(true);}
    Ok(disabled_backup(config_path)?.is_none())
}
pub fn disable(config_path:Option<&Path>)->Result<bool,String>{
    let p=path(config_path)?;
    let current=load(config_path)?;
    let previous=disabled_backup(config_path)?;
    if current.is_none()&&previous.is_some(){return Ok(false);}
    let spec=current.as_ref().cloned().unwrap_or_else(||preset("developer").expect("built-in startup"));
    let backup=if previous.is_some(){
        let nonce=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"invalid clock")?.as_nanos();
        p.with_file_name(format!("startup.disabled-{}-{nonce}.toml",std::process::id()))
    }else{p.with_file_name("startup.disabled.toml")};
    let raw=if current.is_some(){store::read_text(&p)?}else{toml::to_string_pretty(&spec).map_err(|_|"cannot serialize startup")?};
    store::write_new(&backup,&raw)?;
    if current.is_some(){
        if store::read_text(&p)?!=raw{return Err("startup changed while creating backup; original retained".into());}
        std::fs::remove_file(&p).map_err(|e|format!("cannot disable startup: {}",e.kind()))?;
    }
    Ok(true)
}
pub fn welcome(config_path: Option<&Path>,color:bool)->Result<String,String>{
    let spec=match load(config_path)?{
        Some(spec)=>spec,
        None if disabled_backup(config_path)?.is_some()=>return Ok(String::new()),
        None=>preset("developer").expect("built-in startup"),
    };
    let banner=spec.render(color)?;
    let heading=if color{"\x1b[38;2;45;212;191mSHELLIUM / Рабочее окружение\x1b[0m"}else{"SHELLIUM / Рабочее окружение"};
    Ok(format!("{banner}\n\n{heading}\n----------------------------------------\n  shellium studio   - настройки и темы\n  systeminfo        - информация о системе (PowerShell)\n  ipconfig          - сетевые подключения (PowerShell)\n  tasklist          - процессы (PowerShell)\n  shellium visual show - визуальные настройки\n  shellium plugin list - установленные расширения\n  shellium palette     - поиск команд\n  shellium monitor     - системный монитор\n  shellium bridge plan date - межоболочечные команды\n  shellium studio --classic - резервное меню\n  shellium health   - проверка конфигурации\n  shellium --help   - справка\n----------------------------------------"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn banner_and_validation() {
        let mut spec = preset("developer").unwrap();
        let text = spec.render(false).unwrap();
        assert!(text.contains("Shellium: "));
        assert!(!text.contains('\x1b'));
        spec.custom_logo = vec!["bad\x1b".into()];
        assert!(spec.validate().is_err());
    }
}
