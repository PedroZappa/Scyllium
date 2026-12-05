//! Frame Provider contract, RGBA8 frames and the native CPU renderer.
//!
//! This crate is independent of presentation backends and the engine. See
//! ADR-0009 for the boundary.

pub mod composition;
pub mod cpu;
pub mod frame;
pub mod provider;

pub use composition::composite;
pub use cpu::{CpuConfig, CpuRenderer};
pub use frame::{ALPHA_SEMANTICS, COLOR_SPACE, Frame, PIXEL_FORMAT, Pixel, RenderError};
pub use provider::{FrameProvider, ProviderCapabilities};
