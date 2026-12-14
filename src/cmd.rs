use crate::config::Theme;

pub const UNSET: &str = "~unset~";

// Deliberately narrow ASCII grammar for data crossing the CMD parser.
// Do not accept quotes, %, !, carets, pipes, command separators or control bytes.
fn safe(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 512
        && value.bytes().all(|b| {
            b.is_ascii_alphanumeric()
                || b" $[]:./\\_+-=()@,;".contains(&b)
        })
}

#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub original: String,
    pub applied: String,
}

impl Plan {
    pub fn encode(&self) -> String {
        format!("SHELLIUM3|{}|{}", self.original, self.applied)
    }
}

fn validate_original(value: &str) -> bool {
    value == UNSET || safe(value)
}

fn check_state<'a>(
    current: Option<&str>,
    original: Option<&'a str>,
    applied: Option<&str>,
) -> Result<Option<&'a str>, String> {
    match (original, applied) {
        (None, None) => Ok(None),
        (Some(original), Some(applied))
            if validate_original(original) && safe(applied) =>
        {
            if current != Some(applied) {
                return Err("CMD prompt changed externally; existing prompt preserved".into());
            }
            Ok(Some(original))
        }
        _ => Err("invalid Shellium CMD session state; no changes made".into()),
    }
}

pub fn native_prompt(theme: Theme, color: bool) -> String {
    let (path, marker) = match theme {
        Theme::Obsidian => ("36", "32"),
        Theme::Arctic => ("94", "97"),
        Theme::Cyberpunk => ("96", "95"),
        Theme::Matrix => ("32", "92"),
        Theme::Minimal => ("39", "39"),
    };
    if color {
        format!("$E[{path}m$P$E[0m$_$E[{marker}m$G$E[0m$S")
    } else {
        "$P$_$G$S".into()
    }
}

pub fn enable(
    current: Option<&str>,
    original: Option<&str>,
    applied: Option<&str>,
    theme: Theme,
    color: bool,
) -> Result<Plan, String> {
    enable_with(current, original, applied, native_prompt(theme, color))
}

pub fn enable_with(
    current: Option<&str>,
    original: Option<&str>,
    applied: Option<&str>,
    next: String,
) -> Result<Plan, String> {
    if !safe(&next) { return Err("generated CMD prompt is not safe or exceeds 512 bytes".into()); }
    let saved = match check_state(current, original, applied)? {
        Some(value) => value,
        None => match current {
            None => UNSET,
            Some(value) if safe(value) => value,
            Some(_) => return Err("existing PROMPT contains unsupported characters; no changes made".into()),
        },
    };
    Ok(Plan {
        original: saved.into(),
        applied: next,
    })
}

pub fn disable(
    current: Option<&str>,
    original: Option<&str>,
    applied: Option<&str>,
) -> Result<Option<String>, String> {
    Ok(check_state(current, original, applied)?.map(str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn themes_and_restore() {
        for theme in Theme::ALL {
            let plan = enable(Some("$P$G"), None, None, theme, true).unwrap();
            assert!(safe(&plan.applied));
            let switched = enable(
                Some(&plan.applied), Some(&plan.original), Some(&plan.applied),
                Theme::Matrix, false,
            ).unwrap();
            assert_eq!(switched.original, "$P$G");
            assert_eq!(disable(Some(&switched.applied), Some(&switched.original), Some(&switched.applied)).unwrap().as_deref(), Some("$P$G"));
        }
    }

    #[test]
    fn refuses_unsafe_or_conflicting_state() {
        for value in ["a&b", "a!b", "a%b", "a\"b", "a|b", "a^b", "a\nb", "a>b", "~unset~", "\u{00E9}"] {
            assert!(enable(Some(value), None, None, Theme::Minimal, false).is_err());
        }
        assert!(disable(Some("external"), Some("$P$G"), Some("$P$_$G$S")).is_err());
        assert!(disable(Some("external"), Some("$P$G"), None).is_err());
    }

    #[test]
    fn absent_and_inactive() {
        let plan = enable(None, None, None, Theme::Minimal, false).unwrap();
        assert_eq!(plan.original, UNSET);
        assert_eq!(disable(Some(&plan.applied), Some(UNSET), Some(&plan.applied)).unwrap().as_deref(), Some(UNSET));
        assert_eq!(disable(None, None, None).unwrap(), None);
    }
}
