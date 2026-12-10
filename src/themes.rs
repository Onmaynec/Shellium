//! Declarative, validated themes shared by the CLI and shell adapters.
use crate::{config::Theme, render::Context};
use serde::{Deserialize, Serialize};

pub const BUILTINS: &[&str] = &[
    "obsidian", "arctic", "cyberpunk", "matrix", "minimal",
    "midnight", "ember", "ocean", "violet", "forest", "solar", "mono", "workbench",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Segment {
    User,
    Directory,
    Time,
    Date,
    Host,
    Branch,
    Project,
    Ram,
    Battery,
    Admin,
    Duration,
    ExitCode,
    NativeExit,
    Cpu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    SingleLine,
    MultiLine,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    pub user: String,
    pub directory: String,
    pub accent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeSpec {
    pub schema_version: u32,
    pub name: String,
    pub layout: Layout,
    pub separator: String,
    pub marker: String,
    pub ascii_marker: String,
    pub segments: Vec<Segment>,
    pub palette: Palette,
}

pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 48
        && name.as_bytes()[0].is_ascii_lowercase()
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !matches!(name, "con" | "prn" | "aux" | "nul")
        && !(name.len() == 4
            && (name.starts_with("com") || name.starts_with("lpt"))
            && name.as_bytes()[3].is_ascii_digit())
}

pub fn unsafe_char(c: char) -> bool {
    c.is_control() || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

fn valid_text(s: &str, max: usize) -> bool {
    !s.is_empty() && s.chars().count() <= max && !s.chars().any(unsafe_char)
}

// Accept only a named ANSI foreground code or exactly #RRGGBB.
pub fn sgr(color: &str) -> Result<String, String> {
    if let Some(hex) = color.strip_prefix('#') {
        if hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            let rgb = u32::from_str_radix(hex, 16).map_err(|_| "invalid RGB color")?;
            return Ok(format!("38;2;{};{};{}", rgb >> 16, (rgb >> 8) & 255, rgb & 255));
        }
    }
    if matches!(color, "30"|"31"|"32"|"33"|"34"|"35"|"36"|"37"|"39"|"90"|"91"|"92"|"93"|"94"|"95"|"96"|"97") {
        return Ok(color.into());
    }
    Err("color must be #RRGGBB or a supported ANSI foreground code".into())
}

impl ThemeSpec {
    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 || !valid_name(&self.name) {
            return Err("invalid theme schema or name".into());
        }
        if !valid_text(&self.separator, 16) || !valid_text(&self.marker, 12)
            || !valid_text(&self.ascii_marker, 12) || !self.ascii_marker.is_ascii()
            || self.marker.trim().is_empty() || self.ascii_marker.trim().is_empty()
        {
            return Err("invalid separator or marker".into());
        }
        if self.segments.is_empty() || self.segments.len() > 14 || !self.segments.contains(&Segment::Directory) {
            return Err("theme needs 1–14 segments including directory".into());
        }
        for (i, segment) in self.segments.iter().enumerate() {
            if self.segments[..i].contains(segment) {
                return Err("duplicate segment".into());
            }
        }
        for color in [&self.palette.user, &self.palette.directory, &self.palette.accent] {
            sgr(color)?;
        }
        Ok(())
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let spec: Self = toml::from_str(text).map_err(|_| "invalid theme TOML or unknown field")?;
        spec.validate()?;
        Ok(spec)
    }

    pub fn codes(&self) -> Result<[String; 3], String> {
        Ok([sgr(&self.palette.user)?, sgr(&self.palette.directory)?, sgr(&self.palette.accent)?])
    }
}

pub fn builtin(name: &str) -> Option<ThemeSpec> {
    let colors = match name {
        "obsidian" => ["97", "36", "32"],
        "arctic" => ["96", "94", "97"],
        "cyberpunk" => ["95", "96", "93"],
        "matrix" => ["32", "92", "32"],
        "minimal" => ["39", "39", "39"],
        "midnight" => ["#818CF8", "#60A5FA", "#A5B4FC"],
        "ember" => ["#FBBF24", "#FB923C", "#F87171"],
        "ocean" => ["#67E8F9", "#38BDF8", "#2DD4BF"],
        "violet" => ["#C4B5FD", "#A78BFA", "#F0ABFC"],
        "forest" => ["#86EFAC", "#34D399", "#BEF264"],
        "solar" => ["#FDE68A", "#FACC15", "#FDBA74"],
        "mono" => ["#D4D4D4", "#E5E7EB", "#A3A3A3"],
        "workbench" => ["#67E8F9", "#A78BFA", "#34D399"],
        _ => return None,
    };
    Some(ThemeSpec {
        schema_version: 1,
        name: name.into(),
        layout: if name == "mono" { Layout::SingleLine } else { Layout::MultiLine },
        separator: " | ".into(),
        marker: "❯".into(),
        ascii_marker: ">".into(),
        segments: if name == "workbench" {
            vec![Segment::Directory, Segment::Branch, Segment::Project, Segment::Ram, Segment::Battery, Segment::Admin, Segment::Duration, Segment::ExitCode]
        } else { vec![Segment::User, Segment::Directory, Segment::Branch] },
        palette: Palette { user: colors[0].into(), directory: colors[1].into(), accent: colors[2].into() },
    })
}

pub fn legacy(name: &str) -> Option<Theme> {
    Theme::ALL.into_iter().find(|t| t.name() == name)
}

pub fn sanitize(text: &str, ascii: bool) -> String {
    text.chars().take(256).map(|c| if unsafe_char(c) || (ascii && !c.is_ascii()) { '?' } else { c }).collect()
}

fn paint(text: &str, code: &str, color: bool) -> String {
    if color { format!("\x1b[{code}m{text}\x1b[0m") } else { text.into() }
}

// Preview only: time/date/host use documented fixture values.
pub fn preview(spec: &ThemeSpec, ctx: Context<'_>, color: bool, ascii: bool) -> Result<String, String> {
    let codes = spec.codes()?;
    let mut pieces = Vec::new();
    for segment in &spec.segments {
        let (value, index) = match segment {
            Segment::User => (Some(ctx.user), 0),
            Segment::Directory => (Some(ctx.directory), 1),
            Segment::Branch => (ctx.branch, 2),
            Segment::Time => (Some("14:30"), 2),
            Segment::Date => (Some("2026-01-01"), 2),
            Segment::Host => (Some("WORKSTATION"), 2),
            Segment::Project => (Some("rust"), 2),
            Segment::Ram => (Some("RAM 8.0/16.0 GiB"), 2),
            Segment::Battery => (Some("BAT 80%"), 2),
            Segment::Admin => (Some("ADMIN"), 2),
            Segment::Duration => (Some("42 ms"), 2),
            Segment::ExitCode => (Some("ok"), 2),
            Segment::NativeExit => (Some("native 0"), 2),
            Segment::Cpu => (Some("CPU 12%"), 2),
        };
        if let Some(value) = value {
            pieces.push(paint(&sanitize(value, ascii), &codes[index], color));
        }
    }
    let marker = if ascii { &spec.ascii_marker } else { &spec.marker };
    let boundary = if spec.layout == Layout::MultiLine { "\n" } else { " " };
    Ok(format!("{}{boundary}{} ", pieces.join(&sanitize(&spec.separator, ascii)), paint(marker, &codes[2], color)))
}

// Native CMD can only render a subset of the segments. Encode literal punctuation
// using PROMPT tokens; the returned string must pass cmd::safe before application.
fn cmd_text(text: &str) -> Result<String, String> {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '>' => out.push_str("$G"),
            '<' => out.push_str("$L"),
            '|' => out.push_str("$B"),
            '$' => out.push_str("$$"),
            ' ' => out.push_str("$S"),
            c if c.is_ascii_alphanumeric() || "[]:./\\_+-=()@,;".contains(c) => out.push(c),
            _ => return Err("CMD separator or ASCII marker contains unsupported punctuation".into()),
        }
    }
    Ok(out)
}

pub fn cmd_prompt(spec: &ThemeSpec, color: bool) -> Result<String, String> {
    if let Some(theme) = legacy(&spec.name) {
        return Ok(crate::cmd::native_prompt(theme, color));
    }
    let codes = spec.codes()?;
    let mut parts = Vec::new();
    for segment in &spec.segments {
        let (token, index) = match segment {
            Segment::Directory => ("$P", 1),
            Segment::Time => ("$T", 2),
            Segment::Date => ("$D", 2),
            _ => continue,
        };
        parts.push(if color { format!("$E[{}m{token}$E[0m", codes[index]) } else { token.into() });
    }
    let sep = cmd_text(&spec.separator)?;
    let mark = cmd_text(&spec.ascii_marker)?;
    let marker = if color { format!("$E[{}m{mark}$E[0m", codes[2]) } else { mark };
    let boundary = if spec.layout == Layout::MultiLine { "$_" } else { "$S" };
    Ok(format!("{}{boundary}{marker}$S", parts.join(&sep)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_builtins_valid() {
        for name in BUILTINS { builtin(name).unwrap().validate().unwrap(); }
    }
    #[test]
    fn rgb_and_injection() {
        assert_eq!(sgr("#12ABff").unwrap(), "38;2;18;171;255");
        assert!(sgr("31;0").is_err());
        assert!(!valid_name("../bad"));
        assert!(!valid_name("com1"));
        let mut spec = builtin("ocean").unwrap();
        spec.marker = "\x1b[0m".into();
        assert!(spec.validate().is_err());
    }
    #[test]
    fn native_subset() {
        let mut spec = builtin("ocean").unwrap();
        spec.segments = vec![Segment::User, Segment::Date, Segment::Directory];
        let text = cmd_prompt(&spec, true).unwrap();
        assert!(text.contains("$D"));
        assert!(text.contains("$P"));
        assert!(text.contains("$B"));
        spec.ascii_marker = "&".into();
        assert!(cmd_prompt(&spec, false).is_err());
    }
}
