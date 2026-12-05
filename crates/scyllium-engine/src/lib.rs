//! Runtime foundation for the Scyllium engine.
//!
//! Phase 1a owns configuration, logging and lifecycle state only. It does not
//! dispatch protocol methods, bind sockets or render frames.

pub mod config;
pub mod lifecycle;
pub mod logging;
