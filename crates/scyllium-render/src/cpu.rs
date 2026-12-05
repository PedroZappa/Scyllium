//! Native CPU Frame Provider. No GPU, terminal or wall-clock dependency.

use crate::frame::{Frame, RenderError};
use crate::provider::{FrameProvider, ProviderCapabilities};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuConfig {
    pub width: u32,
    pub height: u32,
}

pub struct CpuRenderer {
    config: CpuConfig,
    next_sequence: u64,
    shutdown: bool,
}

impl CpuRenderer {
    pub fn new(config: CpuConfig) -> Result<Self, RenderError> {
        Frame::new(config.width, config.height)?;
        Ok(Self {
            config,
            next_sequence: 0,
            shutdown: false,
        })
    }

    fn draw(&self, frame: &mut Frame, sequence: u64) {
        let width = frame.width();
        let height = frame.height();
        let phase = sequence as u32;
        for y in 0..height as usize {
            for x in 0..width as usize {
                let index = (y * width as usize + x) * 4;
                let bytes = frame.as_mut_bytes();
                bytes[index] = (x as u32 + phase) as u8;
                bytes[index + 1] = (y as u32 * 2) as u8;
                bytes[index + 2] = (x as u32 + y as u32 + phase) as u8;
                bytes[index + 3] = 255;
            }
        }
        frame.fill_rect(
            4,
            4,
            width.saturating_sub(8),
            height.saturating_sub(8),
            [40, 90, 160, 120],
        );
        frame.draw_line(0, 0, width as i64 - 1, height as i64 - 1, [255; 4]);
        frame.draw_circle(
            (width / 2) as i64,
            (height / 2) as i64,
            (height / 4).max(1) as i64,
            [255, 180, 80, 255],
        );
    }
}

impl FrameProvider for CpuRenderer {
    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities::new(self.config.width, self.config.height)
    }

    fn produce(&mut self, timestamp_ns: u128) -> Result<Frame, RenderError> {
        if self.shutdown {
            return Err(RenderError::Shutdown);
        }
        let mut frame = Frame::new(self.config.width, self.config.height)?;
        let sequence = self.next_sequence;
        self.draw(&mut frame, sequence);
        frame.set_sequence(sequence);
        frame.set_timestamp_ns(timestamp_ns);
        self.next_sequence = self.next_sequence.saturating_add(1);
        Ok(frame)
    }

    fn shutdown(&mut self) -> Result<(), RenderError> {
        self.shutdown = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capabilities_describe_the_configured_frame() {
        let renderer = CpuRenderer::new(CpuConfig {
            width: 8,
            height: 6,
        })
        .expect("renderer");
        let capabilities = renderer.capabilities();
        assert_eq!(capabilities.width, 8);
        assert_eq!(capabilities.height, 6);
        assert_eq!(capabilities.pixel_format, "rgba8");
        assert_eq!(capabilities.color_space, "srgb");
    }

    #[test]
    fn production_is_deterministic_and_advances_sequence() {
        let mut renderer = CpuRenderer::new(CpuConfig {
            width: 8,
            height: 6,
        })
        .expect("renderer");
        let first = renderer.produce(100).expect("first frame");
        let second = renderer.produce(200).expect("second frame");
        assert_eq!(first.sequence(), 0);
        assert_eq!(second.sequence(), 1);
        assert_eq!(first.timestamp_ns(), 100);
        assert_ne!(first.as_bytes(), second.as_bytes());
    }

    #[test]
    fn shutdown_prevents_further_production() {
        let mut renderer = CpuRenderer::new(CpuConfig {
            width: 4,
            height: 4,
        })
        .expect("renderer");
        renderer.shutdown().expect("shutdown");
        assert_eq!(renderer.produce(0), Err(RenderError::Shutdown));
    }
}
