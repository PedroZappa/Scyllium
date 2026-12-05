//! Owned RGBA8 frame representation and basic raster primitives.

use std::fmt;

pub type Pixel = [u8; 4];

pub const PIXEL_FORMAT: &str = "rgba8";
pub const COLOR_SPACE: &str = "srgb";
pub const ALPHA_SEMANTICS: &str = "straight";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    InvalidDimensions { width: u32, height: u32 },
    Shutdown,
}

impl fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDimensions { width, height } => {
                write!(formatter, "invalid frame dimensions {width}x{height}")
            }
            Self::Shutdown => write!(formatter, "renderer is shut down"),
        }
    }
}

impl std::error::Error for RenderError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    sequence: u64,
    timestamp_ns: u128,
}

impl Frame {
    pub fn new(width: u32, height: u32) -> Result<Self, RenderError> {
        let length = usize::try_from(width)
            .ok()
            .and_then(|width| width.checked_mul(usize::try_from(height).ok()?))
            .and_then(|pixels| pixels.checked_mul(4))
            .filter(|_| width != 0 && height != 0)
            .ok_or(RenderError::InvalidDimensions { width, height })?;
        Ok(Self {
            width,
            height,
            pixels: vec![0; length],
            sequence: 0,
            timestamp_ns: 0,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.pixels
    }

    /// Mutable access for renderers that write raw RGBA8 pixels.
    pub fn as_mut_bytes(&mut self) -> &mut [u8] {
        &mut self.pixels
    }

    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    pub fn timestamp_ns(&self) -> u128 {
        self.timestamp_ns
    }

    pub fn set_sequence(&mut self, sequence: u64) {
        self.sequence = sequence;
    }

    pub fn set_timestamp_ns(&mut self, timestamp_ns: u128) {
        self.timestamp_ns = timestamp_ns;
    }

    pub fn clear(&mut self, color: Pixel) {
        for chunk in self.pixels.as_chunks_mut::<4>().0 {
            chunk.copy_from_slice(&color);
        }
    }

    pub fn get(&self, x: i64, y: i64) -> Option<Pixel> {
        let (x, y) = self.coords(x, y)?;
        let index = (y * self.width as usize + x) * 4;
        Some([
            self.pixels[index],
            self.pixels[index + 1],
            self.pixels[index + 2],
            self.pixels[index + 3],
        ])
    }

    pub fn set_pixel(&mut self, x: i64, y: i64, color: Pixel) -> bool {
        let Some((x, y)) = self.coords(x, y) else {
            return false;
        };
        let index = (y * self.width as usize + x) * 4;
        self.pixels[index..index + 4].copy_from_slice(&color);
        true
    }

    /// Straight-alpha source-over blend.
    pub fn blend_pixel(&mut self, x: i64, y: i64, color: Pixel) -> bool {
        let Some((x, y)) = self.coords(x, y) else {
            return false;
        };
        let index = (y * self.width as usize + x) * 4;
        let mut destination = [0u8; 4];
        destination.copy_from_slice(&self.pixels[index..index + 4]);
        let blended = blend(destination, color);
        self.pixels[index..index + 4].copy_from_slice(&blended);
        true
    }

    pub fn fill_rect(&mut self, x: i64, y: i64, width: u32, height: u32, color: Pixel) {
        for row in 0..i64::from(width) {
            for column in 0..i64::from(height) {
                self.blend_pixel(x + column, y + row, color);
            }
        }
    }

    pub fn draw_line(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, color: Pixel) {
        let (mut x, mut y) = (x0, y0);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let step_x = if x0 < x1 { 1 } else { -1 };
        let step_y = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;
        loop {
            self.blend_pixel(x, y, color);
            if x == x1 && y == y1 {
                break;
            }
            let doubled = 2 * error;
            if doubled >= dy {
                error += dy;
                x += step_x;
            }
            if doubled <= dx {
                error += dx;
                y += step_y;
            }
        }
    }

    pub fn draw_circle(&mut self, center_x: i64, center_y: i64, radius: i64, color: Pixel) {
        if radius < 0 {
            return;
        }
        let (mut x, mut y, mut error) = (radius, 0i64, 1i64 - radius);
        while x >= y {
            for (dx, dy) in [
                (x, y),
                (y, x),
                (-y, x),
                (-x, y),
                (-x, -y),
                (-y, -x),
                (y, -x),
                (x, -y),
            ] {
                self.blend_pixel(center_x + dx, center_y + dy, color);
            }
            y += 1;
            if error < 0 {
                error += 2 * y + 1;
            } else {
                x -= 1;
                error += 2 * (y - x) + 1;
            }
        }
    }

    fn coords(&self, x: i64, y: i64) -> Option<(usize, usize)> {
        if x < 0 || y < 0 {
            return None;
        }
        let (x, y) = (x as usize, y as usize);
        if x >= self.width as usize || y >= self.height as usize {
            return None;
        }
        Some((x, y))
    }
}

fn blend(destination: Pixel, source: Pixel) -> Pixel {
    let source_alpha = u32::from(source[3]);
    if source_alpha == 0 {
        return destination;
    }
    let destination_alpha = u32::from(destination[3]);
    let out_alpha = source_alpha + (destination_alpha * (255 - source_alpha) + 127) / 255;
    if out_alpha == 0 {
        return [0; 4];
    }
    let mut out = [0u8; 4];
    for channel in 0..3 {
        let source_part = u32::from(source[channel]) * source_alpha;
        let destination_part =
            u32::from(destination[channel]) * destination_alpha * (255 - source_alpha) / 255;
        out[channel] =
            ((source_part + destination_part + out_alpha / 2) / out_alpha).min(255) as u8;
    }
    out[3] = out_alpha as u8;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_frame_has_rgba8_metadata() {
        let frame = Frame::new(2, 3).expect("frame");
        assert_eq!(frame.width(), 2);
        assert_eq!(frame.height(), 3);
        assert_eq!(frame.as_bytes().len(), 24);
        assert_eq!(frame.sequence(), 0);
        assert_eq!(frame.timestamp_ns(), 0);
        assert_eq!(PIXEL_FORMAT, "rgba8");
        assert_eq!(COLOR_SPACE, "srgb");
        assert_eq!(ALPHA_SEMANTICS, "straight");
    }

    #[test]
    fn invalid_dimensions_are_rejected() {
        assert!(Frame::new(0, 4).is_err());
        assert!(Frame::new(u32::MAX, u32::MAX).is_err());
    }

    #[test]
    fn blending_and_clipping_are_explicit() {
        let mut frame = Frame::new(3, 2).expect("frame");
        frame.clear([255, 255, 255, 255]);
        assert!(frame.blend_pixel(1, 1, [0, 0, 0, 128]));
        assert_eq!(frame.get(1, 1), Some([127, 127, 127, 255]));
        assert!(!frame.blend_pixel(3, 0, [9, 9, 9, 255]));
    }
}
