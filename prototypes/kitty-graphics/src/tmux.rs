//! tmux passthrough wrapping for APC sequences.
//!
//! Requires `set -g allow-passthrough on` in tmux. This is a separate
//! compatibility concern and must be tested independently (SPEC §13.4).

/// Wraps a graphics sequence in tmux's passthrough escape envelope.
pub fn wrap_for_tmux(sequence: &str) -> String {
    let mut out = String::with_capacity(sequence.len() + 16);
    out.push_str("\x1bPtmux;\x1b");
    for character in sequence.chars() {
        if character == '\u{1b}' {
            out.push('\u{1b}');
        }
        out.push(character);
    }
    out.push_str("\x1b\\");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_and_doubles_escapes() {
        assert_eq!(
            wrap_for_tmux("\x1b_Ga=d\x1b\\"),
            "\x1bPtmux;\x1b\x1b\x1b_Ga=d\x1b\x1b\\\x1b\\"
        );
    }

    #[test]
    fn plain_text_is_still_wrapped() {
        assert_eq!(wrap_for_tmux("AB"), "\x1bPtmux;\x1bAB\x1b\\");
    }
}
