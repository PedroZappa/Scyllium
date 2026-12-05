//! Frame Provider contract shared by all rendering implementations.

use crate::frame::{ALPHA_SEMANTICS, COLOR_SPACE, Frame, PIXEL_FORMAT, RenderError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProviderCapabilities {
    pub width: u32,
    pub height: u32,
    pub pixel_format: &'static str,
    pub color_space: &'static str,
    pub alpha_semantics: &'static str,
}

impl ProviderCapabilities {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixel_format: PIXEL_FORMAT,
            color_space: COLOR_SPACE,
            alpha_semantics: ALPHA_SEMANTICS,
        }
    }
}

/// Produces owned frames. Timing is supplied by the caller; no provider owns a
/// frame-rate or a presentation backend.
pub trait FrameProvider {
    fn capabilities(&self) -> ProviderCapabilities;
    fn produce(&mut self, timestamp_ns: u128) -> Result<Frame, RenderError>;
    fn shutdown(&mut self) -> Result<(), RenderError>;
}
