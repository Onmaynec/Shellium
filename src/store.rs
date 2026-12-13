//! Local theme/profile catalog. Explicit writes never overwrite an existing file.
use crate::{config, themes::{self, ThemeSpec}};
use serde::{Deserialize, Serialize};
use std::{fs, io::{Read, Write}, path::{Path, PathBuf}};

const LIMIT: u64 = 64 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub schema_version: u32,
    pub theme: String,
    #[serde(default)]
    pub ascii: bool,
}

impl Profile {
    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 || !themes::valid_name(&self.theme) {
            return Err("invalid profile schema or theme identifier".into());
        }
        Ok(())
    }
}

pub fn read_text(path: &Path) -> Result<String, String> {
    let metadata = fs::symlink_metadata(path).map_err(|e| format!("cannot inspect file: {}", e.kind()))?;
    if !metadata.is_file() || metadata.len() > LIMIT {
        return Err("expected a regular file of at most 64 KiB".into());
    }
    let file = fs::File::open(path).map_err(|e| format!("cannot open file: {}", e.kind()))?;
    let mut bytes = Vec::new();
    file.take(LIMIT + 1).read_to_end(&mut bytes).map_err(|e| format!("cannot read file: {}", e.kind()))?;
    if bytes.len() as u64 > LIMIT { return Err("file exceeds 64 KiB".into()); }
    let text = String::from_utf8(bytes).map_err(|_| "file must be UTF-8")?;
    Ok(text.strip_prefix('\u{feff}').unwrap_or(&text).to_owned())
}

pub(crate) fn check_path(path:&Path)->Result<(),String>{
    for p in path.ancestors().filter(|p|!p.as_os_str().is_empty()){
        match fs::symlink_metadata(p){
            Ok(m)=>{
                if m.file_type().is_symlink(){return Err("symlink in managed path".into());}
                #[cfg(windows)]{
                    use std::os::windows::fs::MetadataExt;
                    if m.file_attributes()&0x400!=0{return Err("reparse point in managed path".into());}
                }
            },
            Err(e) if e.kind()==std::io::ErrorKind::NotFound=>{},
            Err(e)=>return Err(format!("cannot inspect managed path: {}",e.kind())),
        }
    }
    Ok(())
}

fn ensure_directory(path: &Path) -> Result<(), String> {
    if path.as_os_str().is_empty() { return Ok(()); }
    check_path(path)?;
    fs::create_dir_all(path).map_err(|e| format!("cannot create directory: {}", e.kind()))
}

pub fn write_new(path: &Path, text: &str) -> Result<(), String> {
    check_path(path)?;
    if let Some(parent) = path.parent() { ensure_directory(parent)?; }
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(path)
        .map_err(|e| format!("cannot create new file: {}", e.kind()))?;
    if let Err(error) = file.write_all(text.as_bytes()).and_then(|_| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(format!("cannot write file: {}", error.kind()));
    }
    Ok(())
}

pub struct Store {
    root: Option<PathBuf>,
}

impl Store {
    pub fn new(config_path: Option<&Path>) -> Self {
        let root = config_path.map(Path::to_path_buf).or_else(config::default_path)
            .and_then(|p| p.parent().map(Path::to_path_buf));
        Self { root }
    }
    fn path(&self, folder: &str, name: &str) -> Result<PathBuf, String> {
        if !themes::valid_name(name) { return Err("invalid catalog name".into()); }
        Ok(self.root.as_ref().ok_or("no configuration root; specify --config PATH")?
            .join(folder).join(format!("{name}.toml")))
    }
    pub fn theme(&self, name: &str) -> Result<ThemeSpec, String> {
        if let Some(spec) = themes::builtin(name) { return Ok(spec); }
        let path = self.path("themes", name)?;
        check_path(&path)?;
        let spec = ThemeSpec::parse(&read_text(&path)?)?;
        if spec.name != name { return Err("theme name does not match its filename".into()); }
        Ok(spec)
    }
    pub fn save_theme(&self, spec: &ThemeSpec) -> Result<(), String> {
        spec.validate()?;
        if themes::builtin(&spec.name).is_some() { return Err("built-in theme names are reserved".into()); }
        let path = self.path("themes", &spec.name)?;
        write_new(&path, &toml::to_string_pretty(spec).map_err(|_| "cannot serialize theme")?)
    }
    pub fn import(&self, file: &Path) -> Result<String, String> {
        let spec = ThemeSpec::parse(&read_text(file)?)?;
        self.save_theme(&spec)?;
        Ok(spec.name)
    }
    pub fn export(&self, name: &str, file: &Path) -> Result<(), String> {
        let spec = self.theme(name)?;
        write_new(file, &toml::to_string_pretty(&spec).map_err(|_| "cannot serialize theme")?)
    }
    pub fn list(&self, folder: &str) -> Result<Vec<String>, String> {
        let mut names: Vec<String> = if folder == "themes" {
            themes::BUILTINS.iter().map(|n| (*n).to_owned()).collect()
        } else { Vec::new() };
        if let Some(root) = &self.root {
            let dir = root.join(folder);
            check_path(&dir)?;
            let entries = match fs::read_dir(dir) {
                Ok(entries) => entries,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(names),
                Err(e) => return Err(format!("cannot read catalog: {}", e.kind())),
            };
            for entry in entries {
                let entry = entry.map_err(|_| "cannot read catalog entry")?;
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("toml") { continue; }
                if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                    if themes::valid_name(name) && !names.iter().any(|n| n == name) && entry.file_type().map_err(|_| "cannot inspect catalog entry")?.is_file() {
                        names.push(name.into());
                    }
                }
            }
        }
        names.sort();
        Ok(names)
    }
    /// Strict diagnostic enumeration. Ordinary list remains backwards-compatible.
    pub(crate) fn validate_catalog(&self, folder: &str) -> Result<(), String> {
        if !matches!(folder, "themes" | "profiles") { return Err("unknown catalog".into()); }
        let Some(root) = &self.root else { return Ok(()); };
        let dir = root.join(folder);
        check_path(&dir)?;
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(format!("cannot read catalog: {}", e.kind())),
        };
        // Bound diagnostic work even when a directory contains unrelated files.
        for (index, entry) in entries.enumerate() {
            if index >= 1024 { return Err("catalog diagnostic entry limit exceeded".into()); }
            let path = entry.map_err(|_| "cannot inspect catalog entry")?.path();
            if !path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("toml")) { continue; }
            let name = path.file_stem().and_then(|s| s.to_str()).filter(|s| themes::valid_name(s)).ok_or("invalid catalog filename")?;
            if path.extension().and_then(|e| e.to_str()) != Some("toml") { return Err("catalog extension must be lowercase".into()); }
            check_path(&path)?;
            if folder == "themes" {
                if themes::builtin(name).is_some() { return Err("reserved built-in theme filename".into()); }
                self.theme(name)?;
            } else {
                self.profile(name)?;
            }
        }
        Ok(())
    }
    pub fn selection(&self) -> Result<Option<Profile>, String> {
        let Some(root) = &self.root else { return Ok(None); };
        let path = root.join("active.toml");
        check_path(&path)?;
        match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(format!("cannot inspect selection: {}", e.kind())),
            Ok(_) => {}
        }
        let p: Profile = toml::from_str(&read_text(&path)?).map_err(|_| "invalid active selection")?;
        p.validate()?;
        self.theme(&p.theme)?;
        Ok(Some(p))
    }
    pub fn select(&self, p: &Profile) -> Result<(), String> {
        p.validate()?;
        self.theme(&p.theme)?;
        let root = self.root.as_ref().ok_or("no configuration root; specify --config PATH")?;
        ensure_directory(root)?;
        let dest = root.join("active.toml");
        check_path(&dest)?;
        if let Ok(meta) = fs::symlink_metadata(&dest) {
            if !meta.is_file() { return Err("active selection is not a regular file".into()); }
        }
        let contents = toml::to_string_pretty(p).map_err(|_| "cannot serialize selection")?;
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "invalid system clock")?.as_nanos();
        let temp = root.join(format!(".active-{}-{nonce}.tmp", std::process::id()));
        write_new(&temp, &contents)?;
        if let Err(e) = fs::rename(&temp, &dest) {
            let _ = fs::remove_file(&temp);
            return Err(format!("cannot replace active selection: {}", e.kind()));
        }
        Ok(())
    }
    pub fn reset_selection(&self) -> Result<(), String> {
        let root = self.root.as_ref().ok_or("no configuration root; specify --config PATH")?;
        let path = root.join("active.toml");
        check_path(&path)?;
        match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("cannot inspect selection: {}", e.kind())),
            Ok(meta) if meta.is_file() => fs::remove_file(path).map_err(|e| format!("cannot reset selection: {}", e.kind())),
            Ok(_) => Err("active selection is not a regular file".into()),
        }
    }
    pub fn profile(&self, name: &str) -> Result<Profile, String> {
        let path=self.path("profiles",name)?;
        check_path(&path)?;
        let p: Profile = toml::from_str(&read_text(&path)?)
            .map_err(|_| "invalid profile TOML")?;
        p.validate()?;
        self.theme(&p.theme)?;
        Ok(p)
    }
    pub fn create_profile(&self, name: &str, theme: &str, ascii: bool) -> Result<(), String> {
        self.theme(theme)?;
        let p = Profile { schema_version: 1, theme: theme.into(), ascii };
        p.validate()?;
        write_new(&self.path("profiles", name)?, &toml::to_string_pretty(&p).map_err(|_| "cannot serialize profile")?)
    }
}
