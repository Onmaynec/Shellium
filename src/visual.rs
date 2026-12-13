//! Persistent, declarative presentation settings. No executable fields.
use crate::{config,store};
use serde::{Deserialize,Serialize};
use std::{fs,path::{Path,PathBuf}};

#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize,clap::ValueEnum)]
#[serde(rename_all="lowercase")]
pub enum Style { Modern, Minimal, Mono }

#[derive(Debug,Default,Clone,Copy,PartialEq,Eq,Serialize,Deserialize,clap::ValueEnum)]
#[serde(rename_all="lowercase")]
pub enum TabMode { #[default] Smart, Complete, Native }

#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Visual {
    pub schema_version:u32,
    pub style:Style,
    pub animation:bool,
    pub routing:bool,
    #[serde(default = "default_keys")]
    pub keys:bool,
    #[serde(default)]
    pub tab:TabMode,
}
fn default_keys()->bool{true}
impl Default for Visual {
    fn default()->Self{Self{schema_version:1,style:Style::Modern,animation:true,routing:true,keys:true,tab:TabMode::Smart}}
}
fn path(config_path:Option<&Path>)->Result<PathBuf,String>{
    let p=config_path.map(Path::to_path_buf).or_else(config::default_path).ok_or("no configuration root")?;
    Ok(p.parent().ok_or("invalid configuration root")?.join("visual.toml"))
}
impl Visual {
    pub fn parse(text:&str)->Result<Self,String>{
        let s:Self=toml::from_str(text).map_err(|_|"invalid visual settings TOML")?;
        if s.schema_version!=1{return Err("unsupported visual schema".into());}
        Ok(s)
    }
    pub fn load(config:Option<&Path>)->Result<Self,String>{
        let p=path(config)?;
        store::check_path(&p)?;
        match fs::symlink_metadata(&p){
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(Self::default()),
            Err(e)=>Err(format!("cannot inspect visual settings: {}",e.kind())),
            Ok(_)=>Self::parse(&store::read_text(&p)?),
        }
    }
    pub fn save(&self,config:Option<&Path>)->Result<(),String>{
        if self.schema_version!=1{return Err("unsupported visual schema".into());}
        let dest=path(config)?;
        store::check_path(&dest)?;
        if let Ok(m)=fs::symlink_metadata(&dest){if !m.is_file(){return Err("visual settings must be a regular file".into());}}
        let root=dest.parent().ok_or("invalid visual root")?;
        let nonce=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|"invalid clock")?.as_nanos();
        let tmp=root.join(format!(".visual-{}-{nonce}.tmp",std::process::id()));
        store::write_new(&tmp,&toml::to_string_pretty(self).map_err(|_|"cannot serialize visual settings")?)?;
        if let Err(e)=fs::rename(&tmp,&dest){let _=fs::remove_file(&tmp);return Err(format!("cannot replace visual settings: {}",e.kind()));}
        Ok(())
    }
    pub fn reset(config:Option<&Path>)->Result<(),String>{
        let p=path(config)?;
        store::check_path(&p)?;
        match fs::symlink_metadata(&p){
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(()),
            Err(e)=>Err(format!("cannot inspect visual settings: {}",e.kind())),
            Ok(m) if m.is_file()=>{Self::parse(&store::read_text(&p)?)?;fs::remove_file(&p).map_err(|e|format!("cannot reset visual settings: {}",e.kind()))},
            Ok(_)=>Err("visual settings must be a regular file".into()),
        }
    }
}
