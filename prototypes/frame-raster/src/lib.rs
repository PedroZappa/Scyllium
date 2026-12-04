//! Minimal RGBA8 frame prototype for Phase 0 feasibility testing.
//!
//! This is an independent experiment, not the Phase 3 renderer. It exists to
//! measure whether straightforward CPU rasterization and frame metadata are
//! sufficient for the planned Frame Provider contract. No external crates are
//! used so the experiment can run without a dependency-approval decision.

/// Straight-alpha RGBA8 pixel in sRGB color space.
pub type Pixel = [u8; 4];

/// An owned RGBA8 frame with basic metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
    sequence: u64,
    timestamp_ns: u128,
}

impl Frame {
    /// Creates a zero-filled (fully transparent) frame.
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width.saturating_mul(height).saturating_mul(4)],
            sequence: 0,
            timestamp_ns: 0,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.pixels
    }

    pub fn sequence(&self) -> u64 {
        self.sequence
    }

    pub fn set_sequence(&mut self, sequence: u64) {
        self.sequence = sequence;
    }

    pub fn timestamp_ns(&self) -> u128 {
        self.timestamp_ns
    }

    pub fn set_timestamp_ns(&mut self, timestamp_ns: u128) {
        self.timestamp_ns = timestamp_ns;
    }

    /// Replaces every pixel with `color`.
    pub fn clear(&mut self, color: Pixel) {
        for chunk in self.pixels.as_chunks_mut::<4>().0 {
            chunk.copy_from_slice(&color);
        }
    }

    /// Returns the pixel at `(x, y)`, or `None` when outside the frame.
    pub fn get(&self, x: i64, y: i64) -> Option<Pixel> {
        let (x, y) = self.coords(x, y)?;
        let index = (y * self.width + x) * 4;
        Some([
            self.pixels[index],
            self.pixels[index + 1],
            self.pixels[index + 2],
            self.pixels[index + 3],
        ])
    }

    /// Replaces the pixel at `(x, y)`. Returns `false` when out of bounds.
    pub fn set_pixel(&mut self, x: i64, y: i64, color: Pixel) -> bool {
        let Some((x, y)) = self.coords(x, y) else {
            return false;
        };
        let index = (y * self.width + x) * 4;
        self.pixels[index..index + 4].copy_from_slice(&color);
        true
    }

    /// Source-over alpha blends `color` into the pixel at `(x, y)`.
    /// Returns `false` when out of bounds.
    pub fn blend_pixel(&mut self, x: i64, y: i64, color: Pixel) -> bool {
        let Some((x, y)) = self.coords(x, y) else {
            return false;
        };
        let index = (y * self.width + x) * 4;
        let dst = [
            self.pixels[index],
            self.pixels[index + 1],
            self.pixels[index + 2],
            self.pixels[index + 3],
        ];
        let blended = blend(dst, color);
        self.pixels[index..index + 4].copy_from_slice(&blended);
        true
    }

    /// Fills a rectangle, clipping at frame edges. Non-positive size is a no-op.
    pub fn fill_rect(&mut self, x: i64, y: i64, width: usize, height: usize, color: Pixel) {
        for row in 0..height as i64 {
            for col in 0..width as i64 {
                self.blend_pixel(x + col, y + row, color);
            }
        }
    }

    /// Draws an anti-aliasing-free Bresenham line.
    pub fn draw_line(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, color: Pixel) {
        let (mut x, mut y) = (x0, y0);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut error = dx + dy;

        loop {
            self.blend_pixel(x, y, color);
            if x == x1 && y == y1 {
                break;
            }
            let doubled = 2 * error;
            if doubled >= dy {
                error += dy;
                x += sx;
            }
            if doubled <= dx {
                error += dx;
                y += sy;
            }
        }
    }

    /// Draws a circle outline using the midpoint algorithm.
    pub fn draw_circle(&mut self, cx: i64, cy: i64, radius: i64, color: Pixel) {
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
                self.blend_pixel(cx + dx, cy + dy, color);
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
        if x >= self.width || y >= self.height {
            return None;
        }
        Some((x, y))
    }
}

/// Straight-alpha source-over blend using integer arithmetic.
fn blend(dst: Pixel, src: Pixel) -> Pixel {
    let sa = u32::from(src[3]);
    if sa == 0 {
        return dst;
    }
    let da = u32::from(dst[3]);
    let out_a = sa + (da * (255 - sa) + 127) / 255;
    if out_a == 0 {
        return [0; 4];
    }
    let mut out = [0u8; 4];
    for i in 0..3 {
        let contributed_src = u32::from(src[i]) * sa;
        let contributed_dst = u32::from(dst[i]) * da * (255 - sa) / 255;
        out[i] = ((contributed_src + contributed_dst + out_a / 2) / out_a).min(255) as u8;
    }
    out[3] = out_a as u8;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_frame_is_transparent_and_has_metadata() {
        let mut frame = Frame::new(3, 2);
        assert_eq!(frame.width(), 3);
        assert_eq!(frame.height(), 2);
        assert_eq!(frame.as_bytes().len(), 24);
        assert!(frame.as_bytes().iter().all(|byte| *byte == 0));
        assert_eq!(frame.sequence(), 0);
        assert_eq!(frame.timestamp_ns(), 0);
        frame.set_sequence(17);
        frame.set_timestamp_ns(99);
        assert_eq!(frame.sequence(), 17);
        assert_eq!(frame.timestamp_ns(), 99);
    }

    #[test]
    fn clear_replaces_every_pixel() {
        let mut frame = Frame::new(2, 2);
        frame.clear([1, 2, 3, 255]);
        for y in 0..2 {
            for x in 0..2 {
                assert_eq!(frame.get(x, y), Some([1, 2, 3, 255]));
            }
        }
    }

    #[test]
    fn set_pixel_respects_bounds() {
        let mut frame = Frame::new(2, 1);
        assert!(frame.set_pixel(1, 0, [9, 8, 7, 255]));
        assert!(!frame.set_pixel(2, 0, [1, 1, 1, 255]));
        assert!(!frame.set_pixel(-1, 0, [1, 1, 1, 255]));
        assert_eq!(frame.get(1, 0), Some([9, 8, 7, 255]));
        assert_eq!(frame.get(2, 0), None);
        assert_eq!(frame.get(0, -1), None);
    }

    #[test]
    fn opaque_source_replaces_destination() {
        let mut frame = Frame::new(1, 1);
        frame.set_pixel(0, 0, [10, 20, 30, 255]);
        frame.blend_pixel(0, 0, [200, 100, 50, 255]);
        assert_eq!(frame.get(0, 0), Some([200, 100, 50, 255]));
    }

    #[test]
    fn transparent_source_is_a_noop() {
        let mut frame = Frame::new(1, 1);
        frame.set_pixel(0, 0, [10, 20, 30, 255]);
        frame.blend_pixel(0, 0, [200, 100, 50, 0]);
        assert_eq!(frame.get(0, 0), Some([10, 20, 30, 255]));
    }

    #[test]
    fn half_alpha_over_white_produces_expected_value() {
        let mut frame = Frame::new(1, 1);
        frame.set_pixel(0, 0, [255, 255, 255, 255]);
        frame.blend_pixel(0, 0, [0, 0, 0, 128]);
        assert_eq!(frame.get(0, 0), Some([127, 127, 127, 255]));
    }

    #[test]
    fn fill_rect_clips_at_edges() {
        let mut frame = Frame::new(3, 2);
        frame.fill_rect(2, 1, 5, 5, [7, 7, 7, 255]);
        assert_eq!(frame.get(2, 1), Some([7, 7, 7, 255]));
        assert_eq!(frame.get(2, 0), Some([0, 0, 0, 0]));
        assert_eq!(frame.get(0, 1), Some([0, 0, 0, 0]));
    }

    #[test]
    fn line_draws_both_endpoints_only_on_its_row() {
        let mut frame = Frame::new(5, 3);
        frame.draw_line(0, 1, 4, 1, [255, 255, 255, 255]);
        assert_eq!(frame.get(0, 1), Some([255, 255, 255, 255]));
        assert_eq!(frame.get(4, 1), Some([255, 255, 255, 255]));
        for x in 0..5 {
            assert_eq!(frame.get(x, 0), Some([0, 0, 0, 0]));
            assert_eq!(frame.get(x, 2), Some([0, 0, 0, 0]));
        }
    }

    #[test]
    fn circle_plots_cardinal_points() {
        let mut frame = Frame::new(11, 11);
        frame.draw_circle(5, 5, 2, [255, 0, 0, 255]);
        for (x, y) in [(7, 5), (3, 5), (5, 7), (5, 3)] {
            assert_eq!(frame.get(x, y), Some([255, 0, 0, 255]));
        }
        assert_eq!(frame.get(5, 5), Some([0, 0, 0, 0]));
    }
}
