use serde::Deserialize;
use std::{
    env, fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

const MAX_CONFIG_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Obsidian,
    Arctic,
    Cyberpunk,
    Matrix,
    Minimal,
}

impl Theme {
    pub const ALL: [Self; 5] = [
        Self::Obsidian,
        Self::Arctic,
        Self::Cyberpunk,
        Self::Matrix,
        Self::Minimal,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Obsidian => "obsidian",
            Self::Arctic => "arctic",
            Self::Cyberpunk => "cyberpunk",
            Self::Matrix => "matrix",
            Self::Minimal => "minimal",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub schema_version: u32,
    pub theme: String,
    #[serde(default)]
    pub ascii: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: 1,
            theme: "obsidian".into(),
            ascii: false,
        }
    }
}

impl Config {
    pub fn parse(input: &str) -> Result<Self, String> {
        if input.len() as u64 > MAX_CONFIG_BYTES {
            return Err("configuration exceeds 64 KiB".into());
        }
        // Do not echo TOML contents: error spans may expose private values.
        let config: Self = toml::from_str(input)
            .map_err(|_| "invalid TOML, unknown field, or unsupported theme".to_string())?;
        if config.schema_version != 1 {
            return Err("unsupported schema_version; expected 1".into());
        }
        if !crate::themes::valid_name(&config.theme) { return Err("invalid theme identifier".into()); }
        Ok(config)
    }
}

pub fn default_path() -> Option<PathBuf> {
    env::var_os("LOCALAPPDATA")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .map(|path| path.join("Shellium").join("shellium.toml"))
}

pub fn load(path: &Path, allow_missing: bool) -> Result<Config, String> {
    // Inspect before opening to avoid blocking on a named pipe or device.
    // Follow explicit configuration symlinks to regular files, as before.
    match fs::metadata(path) {
        Ok(meta) if !meta.is_file() => return Err("configuration must be a regular file".into()),
        Ok(_) => {}
        Err(error) if allow_missing && error.kind() == io::ErrorKind::NotFound => return Ok(Config::default()),
        Err(error) => return Err(format!("cannot inspect configuration: {}", error.kind())),
    }
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if allow_missing && error.kind() == io::ErrorKind::NotFound => {
            return Ok(Config::default());
        }
        Err(error) => return Err(format!("cannot open configuration: {}", error.kind())),
    };
    if !file
        .metadata()
        .map_err(|error| format!("cannot inspect configuration: {}", error.kind()))?
        .is_file()
    {
        return Err("configuration must be a regular file".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_CONFIG_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read configuration: {}", error.kind()))?;
    if bytes.len() as u64 > MAX_CONFIG_BYTES {
        return Err("configuration exceeds 64 KiB".into());
    }
    let input = std::str::from_utf8(&bytes).map_err(|_| "configuration must be UTF-8")?;
    Config::parse(input.strip_prefix('\u{feff}').unwrap_or(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_config() {
        let config = Config::parse("schema_version = 1\ntheme = 'matrix'").unwrap();
        assert_eq!(config.theme, "matrix");
        assert!(!config.ascii);
    }

    #[test]
    fn invalid_configs() {
        for input in [
            "schema_version = 2\ntheme = 'matrix'",
            "schema_version = 1\ntheme = '../unknown'",
            "schema_version = 1\ntheme = 'matrix'\ncommand = 'whoami'",
            "theme = 'arctic'",
            "schema_version = 1\ntheme = 'arctic'\nascii = 'true'",
            "schema_version = 1\ntheme = 'matrix'\ntheme = 'arctic'",
        ] {
            assert!(Config::parse(input).is_err(), "{input}");
        }
    }
}
