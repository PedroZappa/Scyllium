//! Terminal presentation backend for Kitty Graphics Protocol.
//!
//! Rendering lives in `scyllium-render`; this crate only displays frames. See
//! ADR-0009 for the boundary.

pub mod capability;
pub mod kitty;

pub use capability::{Capability, TerminalKind};
pub use kitty::{
    BackendCapabilities, KittyBackend, PresentOutcome, PresentationBackend, PresentationError,
    PresentationStats,
};
