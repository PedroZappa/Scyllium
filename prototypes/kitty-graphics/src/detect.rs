//! Environment-based terminal capability heuristics.
//!
//! These are hints only. Authoritative detection requires sending a graphics
//! query and reading the reply from a PTY; this prototype does not yet do so.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terminal {
    Kitty,
    Ghostty,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
    pub terminal: Terminal,
    pub inside_multiplexer: bool,
    pub graphics_likely: bool,
    pub evidence: Vec<&'static str>,
}

/// Detects a likely terminal from environment variables.
///
/// The lookup closure is injected so detection is deterministic in tests.
pub fn detect<E>(lookup: E) -> Detection
where
    E: Fn(&str) -> Option<String>,
{
    let mut evidence = Vec::new();

    let inside_multiplexer = lookup("TMUX").is_some();
    if inside_multiplexer {
        evidence.push("TMUX");
    }

    let term_program = lookup("TERM_PROGRAM").unwrap_or_default();
    let term = lookup("TERM").unwrap_or_default();

    let terminal = if term_program.to_lowercase().contains("ghostty")
        || lookup("GHOSTTY_RESOURCES_DIR").is_some()
    {
        evidence.push("TERM_PROGRAM/GHOSTTY_RESOURCES_DIR");
        Terminal::Ghostty
    } else if lookup("KITTY_WINDOW_ID").is_some()
        || term_program.to_lowercase().contains("kitty")
        || term.to_lowercase().contains("kitty")
    {
        evidence.push("KITTY_WINDOW_ID/TERM_PROGRAM/TERM");
        Terminal::Kitty
    } else if term.to_lowercase().contains("ghostty") {
        evidence.push("TERM");
        Terminal::Ghostty
    } else {
        Terminal::Unknown
    };

    Detection {
        terminal,
        inside_multiplexer,
        graphics_likely: terminal != Terminal::Unknown,
        evidence,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from(values: &[(&str, &str)]) -> Detection {
        detect(|key| {
            values
                .iter()
                .find(|(candidate, _)| *candidate == key)
                .map(|(_, value)| (*value).to_owned())
        })
    }

    #[test]
    fn detects_kitty_from_window_id() {
        let detection = from(&[("KITTY_WINDOW_ID", "1"), ("TERM", "xterm-256color")]);
        assert_eq!(detection.terminal, Terminal::Kitty);
        assert!(detection.graphics_likely);
        assert!(!detection.inside_multiplexer);
    }

    #[test]
    fn detects_ghostty_from_term_program() {
        let detection = from(&[("TERM_PROGRAM", "ghostty")]);
        assert_eq!(detection.terminal, Terminal::Ghostty);
        assert!(detection.graphics_likely);
    }

    #[test]
    fn reports_multiplexer_separately() {
        let detection = from(&[("TERM", "xterm-kitty"), ("TMUX", "/tmp/tmux-1/default")]);
        assert_eq!(detection.terminal, Terminal::Kitty);
        assert!(detection.inside_multiplexer);
        assert_eq!(
            detection.evidence,
            ["TMUX", "KITTY_WINDOW_ID/TERM_PROGRAM/TERM"]
        );
    }

    #[test]
    fn unknown_terminal_is_not_treated_as_graphics_capable() {
        let detection = from(&[("TERM", "dumb")]);
        assert_eq!(detection.terminal, Terminal::Unknown);
        assert!(!detection.graphics_likely);
        assert!(detection.evidence.is_empty());
    }
}
