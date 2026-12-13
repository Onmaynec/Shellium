//! API v1: local declarative packages, exact-content approval, no code loading.
use crate::{config,store::{self,Store},themes::{self,ThemeSpec},visual::{Style,Visual}};
use serde::{Deserialize,Serialize};
use std::{fs,path::{Path,PathBuf}};
const MAX_BYTES:usize=64*1024;
const MAX_PLUGINS:usize=64;
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Permission { Palette, Themes, Presentation }
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandEntry {pub title:String,pub command:String,#[serde(default)]pub keywords:String}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Presentation {pub style:Style,pub animation:bool}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema_version:u32,
    pub api_version:u32,
    pub id:String,
    pub name:String,
    pub version:String,
    pub description:String,
    pub permissions:Vec<Permission>,
    #[serde(default)]pub commands:Vec<CommandEntry>,
    #[serde(default)]pub themes:Vec<ThemeSpec>,
    pub presentation:Option<Presentation>,
}
fn text_ok(s:&str,max:usize)->bool{!s.trim().is_empty()&&s.len()<=max&&!s.chars().any(themes::unsafe_char)}
fn version_ok(s:&str)->bool{
    let parts:Vec<&str>=s.split('.').collect();
    parts.len()==3&&parts.iter().all(|p|!p.is_empty()&&p.len()<=5&&p.bytes().all(|b|b.is_ascii_digit())&&(p.len()==1||!p.starts_with('0')))
}
impl Manifest{
    pub fn parse(s:&str)->Result<Self,String>{
        if s.len()>MAX_BYTES{return Err("manifest exceeds 64 KiB".into());}
        let m:Self=toml::from_str(s).map_err(|_|"invalid extension manifest or unknown field")?;
        m.validate()?;
        Ok(m)
    }
    pub fn validate(&self)->Result<(),String>{
        if self.schema_version!=1||self.api_version!=1{return Err("incompatible extension schema/API; expected 1".into());}
        if self.id=="builtin"||!themes::valid_name(&self.id)||!text_ok(&self.name,96)||!text_ok(&self.description,512)||!version_ok(&self.version){return Err("invalid extension identity or version".into());}
        if self.commands.len()>32||self.themes.len()>8{return Err("extension contribution limit exceeded".into());}
        let actual=[(Permission::Palette,!self.commands.is_empty()),(Permission::Themes,!self.themes.is_empty()),(Permission::Presentation,self.presentation.is_some())];
        for (p,needed) in actual{
            if self.permissions.iter().filter(|v|**v==p).count()!=usize::from(needed){return Err("permissions must exactly match contributions".into());}
        }
        if self.permissions.is_empty(){return Err("extension has no contributions".into());}
        for c in &self.commands{
            if !text_ok(&c.title,120)||!text_ok(&c.command,1024)||c.keywords.len()>256||c.keywords.chars().any(themes::unsafe_char){return Err("invalid palette contribution".into());}
        }
        for (i,t) in self.themes.iter().enumerate(){
            t.validate()?;
            if !t.name.starts_with(&format!("{}-",self.id))||themes::builtin(&t.name).is_some()||self.themes[..i].iter().any(|x|x.name==t.name){return Err("extension themes require unique names prefixed by extension id".into());}
        }
        Ok(())
    }
    pub fn read(path:&Path)->Result<Self,String>{Self::parse(&store::read_text(path)?)}
}
fn check_path(path:&Path)->Result<(),String>{
    for p in path.ancestors().filter(|p|!p.as_os_str().is_empty()){
        match fs::symlink_metadata(p){
            Ok(m)=>{
                if m.file_type().is_symlink(){return Err("symlink in extension path".into());}
                #[cfg(windows)]{
                    use std::os::windows::fs::MetadataExt;
                    if m.file_attributes()&0x400!=0{return Err("reparse point in extension path".into());}
                }
            },
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},
            Err(e)=>return Err(format!("cannot inspect extension path: {}",e.kind())),
        }
    }
    Ok(())
}
fn optional_text(p:&Path)->Result<Option<String>,String>{
    check_path(p)?;
    match fs::symlink_metadata(p){
        Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(None),
        Err(e)=>Err(format!("cannot inspect extension file: {}",e.kind())),
        Ok(_)=>store::read_text(p).map(Some),
    }
}
#[derive(Debug,Serialize)]
pub struct Status{pub id:String,pub state:&'static str,pub manifest:Option<Manifest>}
pub struct Registry{root:PathBuf,config:PathBuf}
impl Registry{
    pub fn new(config:Option<&Path>)->Result<Self,String>{
        let config=config.map(Path::to_path_buf).or_else(config::default_path).ok_or("no configuration root; specify --config PATH")?;
        let root=config.parent().ok_or("invalid configuration root")?.join("extensions");
        check_path(&root)?;
        Ok(Self{root,config})
    }
    fn path(&self,id:&str,approval:bool)->Result<PathBuf,String>{
        if !themes::valid_name(id){return Err("invalid extension id".into());}
        let dir=if approval{self.root.join("approved")}else{self.root.join("packages")};
        let p=dir.join(format!("{id}.toml"));
        check_path(&p)?;
        Ok(p)
    }
    fn read(&self,id:&str)->Result<(String,Manifest),String>{
        let raw=store::read_text(&self.path(id,false)?)?;
        let m=Manifest::parse(&raw)?;
        if m.id!=id{return Err("extension identity mismatch".into());}
        Ok((raw,m))
    }
    pub fn install(&self,path:&Path)->Result<Manifest,String>{
        let m=Manifest::read(path)?;
        if self.list()?.len()>=MAX_PLUGINS{return Err("extension count limit exceeded".into());}
        let p=self.path(&m.id,false)?;
        if optional_text(&self.path(&m.id,true)?)?.is_some(){return Err("stale approval exists; disable first".into());}
        let raw=toml::to_string_pretty(&m).map_err(|_|"cannot serialize extension")?;
        if raw.len()>MAX_BYTES{return Err("serialized extension exceeds 64 KiB".into());}
        store::write_new(&p,&raw)?;
        Ok(m)
    }
    pub fn status(&self,id:&str)->Result<Status,String>{
        let (raw,m)=self.read(id)?;
        let approved=optional_text(&self.path(id,true)?)?;
        let state=match approved{None=>"disabled",Some(a) if a==raw=>"enabled",Some(_)=>"changed"};
        Ok(Status{id:id.into(),state,manifest:Some(m)})
    }
    pub fn list(&self)->Result<Vec<Status>,String>{
        let dir=self.root.join("packages");
        check_path(&dir)?;
        let entries=match fs::read_dir(&dir){Ok(e)=>e,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(vec![]),Err(e)=>return Err(format!("cannot list extensions: {}",e.kind()))};
        let mut result=Vec::new();
        for e in entries{
            let path=e.map_err(|_|"cannot inspect extension entry")?.path();
            if path.extension().and_then(|s|s.to_str())!=Some("toml"){continue;}
            let Some(id)=path.file_stem().and_then(|s|s.to_str()).filter(|s|themes::valid_name(s)) else{continue;};
            if result.len()>=MAX_PLUGINS{return Err("extension count limit exceeded".into());}
            result.push(self.status(id).unwrap_or_else(|_|Status{id:id.into(),state:"invalid",manifest:None}));
        }
        result.sort_by(|a,b|a.id.cmp(&b.id));
        Ok(result)
    }
    pub fn enable(&self,id:&str)->Result<(),String>{
        let (raw,_)=self.read(id)?;
        let p=self.path(id,true)?;
        match optional_text(&p)?{
            Some(a) if a==raw=>Ok(()),
            Some(_)=>Err("approval differs; disable and review before enabling".into()),
            None=>store::write_new(&p,&raw),
        }
    }
    pub fn disable(&self,id:&str)->Result<(),String>{
        let p=self.path(id,true)?;
        match fs::symlink_metadata(&p){
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(()),
            Err(e)=>Err(format!("cannot inspect approval: {}",e.kind())),
            Ok(m) if m.is_file()=>fs::remove_file(p).map_err(|e|format!("cannot remove approval: {}",e.kind())),
            Ok(_)=>Err("approval must be a regular file".into()),
        }
    }
    pub fn remove(&self,id:&str)->Result<(),String>{
        let p=self.path(id,false)?;
        let m=fs::symlink_metadata(&p).map_err(|_|"extension not installed")?;
        if !m.is_file(){return Err("extension must be a regular file".into());}
        self.disable(id)?;
        fs::remove_file(p).map_err(|e|format!("cannot remove extension: {}",e.kind()))
    }
    fn approved(&self,id:&str)->Result<Manifest,String>{
        let status=self.status(id)?;
        if status.state!="enabled"{return Err("extension is not approved or has changed".into());}
        status.manifest.ok_or_else(||"extension missing".into())
    }
    pub fn import_theme(&self,id:&str,name:&str)->Result<(),String>{
        let m=self.approved(id)?;
        let t=m.themes.iter().find(|t|t.name==name).ok_or("extension theme not found")?;
        let dest=self.config.parent().ok_or("invalid configuration root")?.join("themes").join(format!("{name}.toml"));
        check_path(&dest)?;
        Store::new(Some(&self.config)).save_theme(t)
    }
    pub fn apply_presentation(&self,id:&str)->Result<(),String>{
        let m=self.approved(id)?;
        let p=m.presentation.ok_or("extension has no presentation preset")?;
        check_path(&self.config.parent().ok_or("invalid configuration root")?.join("visual.toml"))?;
        let mut v=Visual::load(Some(&self.config))?;
        v.style=p.style;
        v.animation=p.animation;
        v.save(Some(&self.config))
    }
}
