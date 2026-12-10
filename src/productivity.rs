//! Explicit user-owned productivity entries. No automatic command execution.
use crate::{config, store, themes};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all="lowercase")]
pub enum Kind { Bookmark, Favorite, Alias }
impl Kind {
    fn folder(self) -> &'static str {
        match self { Self::Bookmark => "bookmarks", Self::Favorite => "favorites", Self::Alias => "aliases" }
    }
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub schema_version: u32,
    pub name: String,
    pub kind: Kind,
    pub value: String,
}
impl Entry {
    fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 || !themes::valid_name(&self.name)
            || self.value.trim().is_empty() || self.value.len() > 4096 || self.value.chars().any(themes::unsafe_char) {
            return Err("invalid entry schema, name or value".into());
        }
        match self.kind {
            Kind::Alias if !self.value.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)) =>
                Err("alias target must be a single command name without arguments".into()),
            Kind::Bookmark if !Path::new(&self.value).is_absolute() =>
                Err("bookmark requires an absolute directory".into()),
            _ => Ok(()),
        }
    }
}

pub fn display_path(path: &Path) -> String {
    let s = path.to_string_lossy();
    #[cfg(windows)]
    {
        if let Some(rest) = s.strip_prefix(r"\\?\UNC\") { return format!(r"\\{rest}"); }
        if let Some(rest) = s.strip_prefix(r"\\?\") {
            let b = rest.as_bytes();
            if b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\' { return rest.into(); }
        }
    }
    s.into_owned()
}

pub struct Catalog { root: PathBuf }
impl Catalog {
    pub fn new(config_path: Option<&Path>) -> Result<Self,String> {
        let p = config_path.map(Path::to_path_buf).or_else(config::default_path).ok_or("no configuration root; specify --config PATH")?;
        Ok(Self {root:p.parent().ok_or("invalid configuration root")?.join("productivity")})
    }
    fn path(&self,kind:Kind,name:&str)->Result<PathBuf,String> {
        if !themes::valid_name(name) {return Err("invalid entry name".into());}
        let path=self.root.join(kind.folder()).join(format!("{name}.toml"));
        // Refuse symlinks/reparse points in managed paths.
        for p in path.ancestors().filter(|p|!p.as_os_str().is_empty()) {
            match fs::symlink_metadata(p) {
                Ok(m)=>{
                    if m.file_type().is_symlink() {return Err("symlink in productivity path".into());}
                    #[cfg(windows)] {
                        use std::os::windows::fs::MetadataExt;
                        if m.file_attributes() & 0x400 != 0 {return Err("reparse point in productivity path".into());}
                    }
                }
                Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},
                Err(e)=>return Err(format!("cannot inspect entry path: {}",e.kind())),
            }
        }
        Ok(path)
    }
    pub fn add(&self,kind:Kind,name:&str,value:&str)->Result<(),String> {
        let value=if kind==Kind::Bookmark {
            let p=fs::canonicalize(value).map_err(|_|"bookmark directory not accessible")?;
            if !p.is_dir() {return Err("bookmark must point to a directory".into());}
            display_path(&p)
        } else {value.into()};
        let entry=Entry{schema_version:1,kind,name:name.into(),value};
        entry.validate()?;
        store::write_new(&self.path(kind,name)?,&toml::to_string_pretty(&entry).map_err(|_|"cannot serialize entry")?)
    }
    pub fn get(&self,kind:Kind,name:&str)->Result<Entry,String> {
        let entry:Entry=toml::from_str(&store::read_text(&self.path(kind,name)?)?).map_err(|_|"invalid productivity entry")?;
        entry.validate()?;
        if entry.name!=name || entry.kind!=kind {return Err("entry identity mismatch".into());}
        Ok(entry)
    }
    pub fn list(&self,kind:Kind)->Result<Vec<Entry>,String> {
        let sample=self.path(kind,"placeholder")?;
        let entries=match fs::read_dir(sample.parent().ok_or("invalid catalog path")?) {
            Ok(e)=>e,Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(vec![]),
            Err(e)=>return Err(format!("cannot list entries: {}",e.kind())),
        };
        let mut out=Vec::new();
        for e in entries {
            let e=e.map_err(|_|"cannot inspect catalog")?;
            let p=e.path();
            if p.extension().and_then(|s|s.to_str())!=Some("toml") {continue;}
            if let Some(name)=p.file_stem().and_then(|s|s.to_str()) {
                if themes::valid_name(name) {
                    if out.len()>=256 {return Err("catalog exceeds 256 entries".into());}
                    out.push(self.get(kind,name)?);
                }
            }
        }
        out.sort_by(|a,b|a.name.cmp(&b.name));
        Ok(out)
    }
    pub fn remove(&self,kind:Kind,name:&str)->Result<(),String> {
        self.get(kind,name)?;
        fs::remove_file(self.path(kind,name)?).map_err(|e|format!("cannot remove entry: {}",e.kind()))
    }
}
