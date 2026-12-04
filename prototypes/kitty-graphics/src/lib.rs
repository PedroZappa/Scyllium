//! Independent prototype of the Kitty Graphics Protocol encoder and terminal
//! capability heuristics used by Phase 0.
//!
//! It deliberately does not open a PTY, parse terminal replies, or define the
//! production Presentation Backend interface. See the feasibility report for
//! the open questions those experiments must answer.

pub mod codec;
pub mod detect;
pub mod tmux;
