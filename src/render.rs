use crate::config::Theme;

#[derive(Debug, Clone, Copy)]
pub struct Context<'a> {
    pub user: &'a str,
    pub directory: &'a str,
    pub branch: Option<&'a str>,
}

fn sanitize(input: &str, ascii: bool) -> String {
    input
        .chars()
        .take(256)
        .map(|ch| {
            if ch.is_control()
                || matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
                || (ascii && !ch.is_ascii())
            {
                '?'
            } else {
                ch
            }
        })
        .collect()
}

fn palette(theme: Theme) -> (&'static str, &'static str, &'static str) {
    match theme {
        Theme::Obsidian => ("97", "36", "32"),
        Theme::Arctic => ("96", "94", "97"),
        Theme::Cyberpunk => ("95", "96", "93"),
        Theme::Matrix => ("32", "92", "32"),
        Theme::Minimal => ("39", "39", "39"),
    }
}

fn paint(value: &str, color: &str, ansi: bool) -> String {
    if ansi {
        format!("\x1b[{color}m{value}\x1b[0m")
    } else {
        value.to_string()
    }
}

pub fn prompt(theme: Theme, context: Context<'_>, ansi: bool, ascii: bool) -> String {
    let (first, second, third) = palette(theme);
    let user = sanitize(context.user, ascii);
    let directory = sanitize(context.directory, ascii);
    let mut parts = vec![paint(&user, first, ansi), paint(&directory, second, ansi)];
    if let Some(branch) = context.branch {
        let mark = if ascii { "git:" } else { "⎇ " };
        let branch = format!("{mark}{}", sanitize(branch, ascii));
        parts.push(paint(&branch, third, ansi));
    }
    let arrow = if ascii { ">" } else { "❯" };
    format!("{}\n{} ", parts.join(" | "), paint(arrow, third, ansi))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Context<'static> {
        Context {
            user: "dev",
            directory: "C:/Projects",
            branch: Some("main"),
        }
    }

    #[test]
    fn plain_has_no_escape() {
        for theme in Theme::ALL {
            let rendered = prompt(theme, sample(), false, false);
            assert!(!rendered.contains('\x1b'));
            assert!(rendered.contains("main"));
        }
    }

    #[test]
    fn ansi_resets_styles() {
        let rendered = prompt(Theme::Arctic, sample(), true, false);
        assert!(rendered.contains("\x1b[96m"));
        assert!(rendered.ends_with("\x1b[0m "));
    }

    #[test]
    fn control_and_bidi_are_replaced() {
        let context = Context {
            user: "x\x1b[31m\n\u{202e}",
            directory: "test",
            branch: None,
        };
        let rendered = prompt(Theme::Minimal, context, false, false);
        assert_eq!(rendered.lines().count(), 2);
        assert!(!rendered.contains('\x1b'));
        assert!(!rendered.contains('\u{202e}'));
    }

    #[test]
    fn ascii_fallback() {
        assert!(prompt(Theme::Matrix, sample(), false, true).is_ascii());
    }
}
