//! Windows Terminal appearance presets and conservative fragment ownership.
use crate::{store, themes};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{fs, io::Read, path::{Path, PathBuf}};

pub const PRESETS: &[&str] = &["obsidian", "ocean", "cyberpunk", "matrix", "ember", "arctic", "paper", "violet"];
const COLORS: [&str; 16] = ["black","red","green","yellow","blue","purple","cyan","white","brightBlack","brightRed","brightGreen","brightYellow","brightBlue","brightPurple","brightCyan","brightWhite"];
const DEFAULT_ANSI: [&str; 16] = ["#151922","#E06C75","#98C379","#E5C07B","#61AFEF","#C678DD","#56B6C2","#ABB2BF","#5C6370","#FF8891","#B1E68B","#FFE09A","#8AC5FF","#E0A1F1","#80DDE4","#F4F4F5"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Shell {
    Cmd,
    Powershell,
    Pwsh,
}
impl Shell {
    pub fn key(self) -> &'static str {
        match self { Self::Cmd => "cmd", Self::Powershell => "powershell", Self::Pwsh => "pwsh" }
    }
    fn command(self) -> &'static str {
        match self {
            Self::Cmd => "%SystemRoot%\\System32\\cmd.exe /d",
            Self::Powershell => "%SystemRoot%\\System32\\WindowsPowerShell\\v1.0\\powershell.exe -NoLogo",
            Self::Pwsh => "pwsh.exe -NoLogo",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Appearance {
    pub schema_version: u32,
    pub name: String,
    pub background: String,
    pub foreground: String,
    pub cursor_color: String,
    pub selection: String,
    pub ansi: Vec<String>,
    pub font_face: String,
    pub font_size: u8,
    pub font_weight: String,
    pub opacity: u8,
    pub acrylic: bool,
    pub cursor_shape: String,
    pub padding: u8,
    pub scrollbar: String,
    #[serde(default)]
    pub tab_color: Option<String>,
    #[serde(default)]
    pub background_image: Option<String>,
    pub image_opacity_percent: u8,
    pub image_stretch: String,
    pub image_alignment: String,
}

fn rgb(value: &str) -> bool {
    value.len() == 7 && value.starts_with('#') && value.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
}
fn plain(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.chars().count() <= max && !value.chars().any(themes::unsafe_char)
}
impl Appearance {
    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 || !themes::valid_name(&self.name) { return Err("invalid appearance schema or name".into()); }
        if self.ansi.len() != 16 || !self.ansi.iter().chain([&self.background,&self.foreground,&self.cursor_color,&self.selection]).all(|c| rgb(c)) {
            return Err("appearance requires 16 ANSI colors and valid #RRGGBB colors".into());
        }
        if self.tab_color.as_deref().is_some_and(|c| !rgb(c)) { return Err("invalid tab color".into()); }
        if !plain(&self.font_face, 80) || !(8..=48).contains(&self.font_size) || !matches!(self.font_weight.as_str(), "normal"|"medium"|"semi-bold"|"bold"|"light") {
            return Err("invalid font settings".into());
        }
        if !(20..=100).contains(&self.opacity) || self.padding > 40 || self.image_opacity_percent > 100 {
            return Err("invalid opacity, padding or image opacity".into());
        }
        if !matches!(self.cursor_shape.as_str(), "bar"|"vintage"|"underscore"|"filledBox"|"emptyBox"|"doubleUnderscore")
            || !matches!(self.scrollbar.as_str(), "visible"|"hidden"|"always")
            || !matches!(self.image_stretch.as_str(), "none"|"fill"|"uniform"|"uniformToFill")
            || !matches!(self.image_alignment.as_str(), "center"|"top"|"bottom"|"left"|"right"|"topLeft"|"topRight"|"bottomLeft"|"bottomRight") {
            return Err("unsupported cursor, scrollbar or image setting".into());
        }
        if let Some(image) = &self.background_image {
            let bytes = image.as_bytes();
            // Only explicit local drive paths; no UNC, device paths, URL, environment interpolation or alternate streams.
            if !plain(image, 260) || bytes.len() < 4 || !bytes[0].is_ascii_alphabetic() || bytes[1] != b':' || bytes[2] != b'\\'
                || image[3..].contains([':', '%', '"', '*', '?', '<', '>', '|'])
                || image[3..].split(['\\','/']).any(|p| p == ".." || p == ".")
                || !matches!(Path::new(image).extension().and_then(|s| s.to_str()).map(str::to_ascii_lowercase).as_deref(), Some("png"|"jpg"|"jpeg"|"bmp"|"gif")) {
                return Err("background image must be an absolute local Windows image path".into());
            }
        }
        Ok(())
    }
    pub fn parse(text: &str) -> Result<Self, String> {
        let value: Self = toml::from_str(text).map_err(|_| "invalid appearance TOML or unknown field")?;
        value.validate()?;
        Ok(value)
    }
    pub fn fragment(&self, shell: Shell, command: &str) -> Result<Value, String> {
        self.validate()?;
        let label = format!("Shellium {} ({})", self.name, shell.key());
        let scheme_name = format!("Shellium {} {}", self.name, shell.key());
        let mut scheme = json!({
            "name": scheme_name, "background": self.background, "foreground": self.foreground,
            "cursorColor": self.cursor_color, "selectionBackground": self.selection
        });
        for (name, color) in COLORS.iter().zip(&self.ansi) { scheme[*name] = json!(color); }
        let mut profile = json!({
            "name": label, "commandline": command, "hidden": false,
            "colorScheme": scheme_name, "font": {"face": self.font_face, "size": self.font_size, "weight": self.font_weight},
            "opacity": self.opacity, "useAcrylic": self.acrylic, "cursorShape": self.cursor_shape,
            "padding": self.padding.to_string(), "scrollbarState": self.scrollbar,
            "startingDirectory": "%USERPROFILE%"
        });
        if let Some(tab) = &self.tab_color { profile["tabColor"] = json!(tab); }
        if let Some(image) = &self.background_image {
            profile["backgroundImage"] = json!(image);
            profile["backgroundImageOpacity"] = json!(f64::from(self.image_opacity_percent) / 100.0);
            profile["backgroundImageStretchMode"] = json!(self.image_stretch);
            profile["backgroundImageAlignment"] = json!(self.image_alignment);
        }
        Ok(json!({"profiles": [profile], "schemes": [scheme]}))
    }
}

pub fn preset(name: &str) -> Option<Appearance> {
    let (bg, fg, accent, selection, opacity, acrylic, cursor) = match name {
        "obsidian" => ("#101318","#E5E7EB","#2DD4BF","#244B4D",100,false,"bar"),
        "ocean" => ("#081827","#DBF4FF","#38BDF8","#224B65",85,true,"bar"),
        "cyberpunk" => ("#170A26","#F5E8FF","#F472B6","#52316A",88,true,"filledBox"),
        "matrix" => ("#071008","#A7F3A0","#22C55E","#164329",100,false,"filledBox"),
        "ember" => ("#211411","#FEE4C3","#FB923C","#5D362A",95,false,"underscore"),
        "arctic" => ("#182332","#E5F1FF","#93C5FD","#3D5677",92,true,"bar"),
        "paper" => ("#F4F1E8","#282B32","#315A99","#CDD9EE",100,false,"bar"),
        "violet" => ("#171326","#EEE7FF","#C4B5FD","#453461",88,true,"emptyBox"),
        _ => return None,
    };
    let mut ansi: Vec<String> = DEFAULT_ANSI.iter().map(|c| (*c).into()).collect();
    if name == "paper" {
        ansi = ["#202020","#A32020","#206B2B","#805900","#184E9E","#7C3092","#11666D","#545454","#707070","#BC3434","#267A39","#946800","#2861B0","#8B43A0","#16727A","#303030"].iter().map(|c| (*c).into()).collect();
    }
    Some(Appearance {
        schema_version: 1, name: name.into(), background: bg.into(), foreground: fg.into(), cursor_color: accent.into(), selection: selection.into(),
        ansi, font_face: "Cascadia Mono".into(), font_size: 12, font_weight: "normal".into(), opacity, acrylic, cursor_shape: cursor.into(), padding: 8,
        scrollbar: "visible".into(), tab_color: Some(accent.into()), background_image: None, image_opacity_percent: 20, image_stretch: "uniformToFill".into(), image_alignment: "center".into(),
    })
}

pub fn resolve(name: &str, file: Option<&Path>) -> Result<Appearance, String> {
    if let Some(file) = file {
        let spec = Appearance::parse(&store::read_text(file)?)?;
        if spec.name != name { return Err("appearance name does not match requested name".into()); }
        Ok(spec)
    } else { preset(name).ok_or_else(|| "unknown appearance preset; use --file for custom appearance".into()) }
}

pub fn render_fragment(spec: &Appearance, shell: Shell, integrated: bool, local: Option<&Path>) -> Result<String, String> {
    if integrated && shell != Shell::Cmd { return Err("--integrated is for CMD; PowerShell uses its installed profile".into()); }
    let command = if integrated {
        let root = local.ok_or("LocalAppData required for integrated CMD")?;
        let launch = root.join("Shellium").join("managed-v1").join("cmd").join("integrations").join("cmd").join("launch.cmd");
        if !launch.is_file() { return Err("install Shellium CMD before using --integrated".into()); }
        let path = launch.to_str().ok_or("invalid launch path")?;
        if path.contains(['%', '!', '^', '&', '|', '<', '>', '"']) || path.chars().any(themes::unsafe_char) {
            return Err("unsupported characters in CMD launch path".into());
        }
        format!("%SystemRoot%\\System32\\cmd.exe /d /k \"\"{path}\"\"")
    } else { shell.command().into() };
    serde_json::to_string_pretty(&spec.fragment(shell, &command)?).map_err(|_| "cannot serialize fragment".into())
}

pub fn local_root() -> Result<PathBuf, String> {
    if !cfg!(windows) { return Err("fragment installation requires Windows; preview/export work anywhere".into()); }
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).filter(|p| p.is_absolute()).ok_or_else(|| "LOCALAPPDATA missing or not absolute".into())
}

fn safe_path(path: &Path) -> Result<(), String> {
    for ancestor in path.ancestors() {
        if ancestor.as_os_str().is_empty() { continue; }
        match fs::symlink_metadata(ancestor) {
            Ok(meta) => {
                if meta.file_type().is_symlink() { return Err("symbolic links are not supported in managed fragment paths".into()); }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if meta.file_attributes() & 0x400 != 0 { return Err("reparse points are not supported in managed fragment paths".into()); }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("cannot inspect fragment path: {}", e.kind())),
        }
    }
    Ok(())
}

pub struct Managed {
    fragment: PathBuf,
    receipt: PathBuf,
}
impl Managed {
    pub fn new(local: &Path, name: &str, shell: Shell) -> Result<Self, String> {
        if !local.is_absolute() || !themes::valid_name(name) { return Err("invalid fragment root or name".into()); }
        let filename = format!("{}-{}.json", name, shell.key());
        let fragment = local.join("Microsoft").join("Windows Terminal").join("Fragments").join("Onmaynec.Shellium").join(&filename);
        let receipt = local.join("Shellium").join("terminal-receipts").join(filename);
        Ok(Self {fragment, receipt})
    }
    fn read(path: &Path) -> Result<Option<String>, String> {
        safe_path(path)?;
        match fs::symlink_metadata(path) {
            Ok(meta) => {
                if !meta.is_file() || meta.len() > 65536 { return Err("invalid managed fragment file".into()); }
                let mut bytes = Vec::new();
                fs::File::open(path).map_err(|e| format!("cannot open fragment: {}",e.kind()))?
                    .take(65537).read_to_end(&mut bytes).map_err(|e| format!("cannot read fragment: {}",e.kind()))?;
                if bytes.len() > 65536 { return Err("managed fragment too large".into()); }
                Ok(Some(String::from_utf8(bytes).map_err(|_| "invalid managed fragment encoding")?))
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("cannot inspect managed file: {}", e.kind())),
        }
    }
    pub fn status(&self) -> Result<&'static str, String> {
        match (Self::read(&self.fragment)?, Self::read(&self.receipt)?) {
            (None,None) => Ok("not-installed"),
            (Some(a),Some(b)) if a == b => Ok("installed"),
            (None,Some(_)) => Ok("incomplete"),
            _ => Ok("conflict"),
        }
    }
    pub fn report(&self) -> Result<Value, String> {
        Ok(json!({"status": self.status()?, "fragment": self.fragment, "receipt": self.receipt, "settings_json_modified": false}))
    }
    pub fn install(&self, text: &str) -> Result<(), String> {
        let state = self.status()?;
        if state == "installed" && Self::read(&self.fragment)?.as_deref() == Some(text) { return Ok(()); }
        if state != "not-installed" { return Err("fragment already exists, is incomplete, or changed; remove owned fragment first".into()); }
        safe_path(&self.receipt)?;
        store::write_new(&self.receipt,text)?;
        safe_path(&self.fragment)?;
        // Keep receipt if writing fails so recovery can identify incomplete operation.
        store::write_new(&self.fragment,text)
    }
    pub fn backup(&self, dest: &Path) -> Result<(), String> {
        if self.status()? != "installed" { return Err("backup requires an unchanged owned fragment".into()); }
        let text = Self::read(&self.receipt)?.ok_or("receipt missing")?;
        store::write_new(dest,&text)
    }
    pub fn remove(&self) -> Result<(), String> {
        match self.status()? {
            "not-installed" => return Ok(()),
            "conflict" => return Err("fragment changed externally or is unowned; nothing removed".into()),
            "installed" => {
                if Self::read(&self.fragment)? != Self::read(&self.receipt)? { return Err("fragment changed during removal".into()); }
                fs::remove_file(&self.fragment).map_err(|e| format!("cannot remove fragment: {}",e.kind()))?;
            }
            _ => {}
        }
        fs::remove_file(&self.receipt).map_err(|e| format!("cannot remove receipt: {}",e.kind()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_generate_complete_schemes() {
        for name in PRESETS {
            let spec = preset(name).unwrap();
            let fragment = spec.fragment(Shell::Cmd,Shell::Cmd.command()).unwrap();
            assert_eq!(fragment["schemes"][0].as_object().unwrap().len(),21);
            assert!(fragment["profiles"][0].get("updates").is_none());
        }
    }
    #[test]
    fn reject_bad_appearance() {
        let mut spec = preset("ocean").unwrap();
        spec.background_image = Some("https://example.com/image.png".into());
        assert!(spec.validate().is_err());
        spec.background_image = Some("C:\\Images\\wall.png".into());
        assert!(spec.validate().is_ok());
        spec.opacity = 0;
        assert!(spec.validate().is_err());
    }
    #[test]
    fn owned_fragment_roundtrip_and_conflict() {
        let root = std::env::temp_dir().join(format!("shellium-terminal-{}",std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let m = Managed::new(&root,"ocean",Shell::Cmd).unwrap();
        let text = render_fragment(&preset("ocean").unwrap(),Shell::Cmd,false,None).unwrap();
        assert_eq!(m.status().unwrap(),"not-installed");
        m.install(&text).unwrap();
        m.install(&text).unwrap();
        assert_eq!(m.status().unwrap(),"installed");
        let backup = root.join("backup.json");
        m.backup(&backup).unwrap();
        assert_eq!(fs::read_to_string(backup).unwrap(),text);
        fs::write(&m.fragment,format!("\u{feff}{text}")).unwrap();
        assert_eq!(m.status().unwrap(),"conflict");
        assert!(m.remove().is_err());
        fs::write(&m.fragment,"external").unwrap();
        assert!(m.remove().is_err());
        assert_eq!(fs::read_to_string(&m.fragment).unwrap(),"external");
        fs::write(&m.fragment,&text).unwrap();
        m.remove().unwrap();
        assert_eq!(m.status().unwrap(),"not-installed");
        fs::remove_dir_all(root).unwrap();
    }
}
