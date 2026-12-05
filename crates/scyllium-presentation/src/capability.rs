//! Heuristic terminal capability detection.
//!
//! A production PTY query is still required; these hints only decide whether
//! it is safe to attempt direct APC transmission.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalKind {
    Kitty,
    Ghostty,
    Unsupported,
}

impl TerminalKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Kitty => "kitty",
            Self::Ghostty => "ghostty",
            Self::Unsupported => "unsupported",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capability {
    pub terminal: TerminalKind,
    pub inside_multiplexer: bool,
}

impl Capability {
    pub fn detect(lookup: &dyn Fn(&str) -> Option<String>) -> Self {
        let term_program = lookup("TERM_PROGRAM")
            .unwrap_or_default()
            .to_ascii_lowercase();
        let term = lookup("TERM").unwrap_or_default().to_ascii_lowercase();
        let terminal = if lookup("KITTY_WINDOW_ID").is_some()
            || term_program.contains("kitty")
            || term.contains("kitty")
        {
            TerminalKind::Kitty
        } else if lookup("GHOSTTY_RESOURCES_DIR").is_some()
            || term_program.contains("ghostty")
            || term.contains("ghostty")
        {
            TerminalKind::Ghostty
        } else {
            TerminalKind::Unsupported
        };
        Self {
            terminal,
            inside_multiplexer: lookup("TMUX").is_some(),
        }
    }

    pub fn graphics_supported(self) -> bool {
        self.terminal != TerminalKind::Unsupported && !self.inside_multiplexer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect_with(values: &[(&str, &str)]) -> Capability {
        Capability::detect(&|key| {
            values
                .iter()
                .find(|(candidate, _)| *candidate == key)
                .map(|(_, value)| (*value).to_owned())
        })
    }

    #[test]
    fn detects_kitty_and_ghostty() {
        assert_eq!(
            detect_with(&[("TERM", "xterm-kitty")]).terminal,
            TerminalKind::Kitty
        );
        assert_eq!(
            detect_with(&[("TERM_PROGRAM", "Ghostty")]).terminal,
            TerminalKind::Ghostty
        );
    }

    #[test]
    fn unsupported_terminal_has_no_graphics() {
        let capability = detect_with(&[("TERM", "dumb")]);
        assert_eq!(capability.terminal, TerminalKind::Unsupported);
        assert!(!capability.graphics_supported());
    }

    #[test]
    fn multiplexers_are_not_supported_in_this_version() {
        let capability = detect_with(&[("TERM", "xterm-kitty"), ("TMUX", "/tmp/tmux")]);
        assert!(capability.inside_multiplexer);
        assert!(!capability.graphics_supported());
    }
}
