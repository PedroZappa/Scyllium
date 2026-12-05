//! Basic source-over composition of opaque and straight-alpha RGBA8 frames.

use crate::frame::Frame;

/// Blends `overlay` onto `base` at a pixel offset. Pixels outside `base` are
/// clipped; the overlay is not modified.
pub fn composite(base: &mut Frame, overlay: &Frame, offset_x: i64, offset_y: i64) {
    for y in 0..i64::from(overlay.height()) {
        for x in 0..i64::from(overlay.width()) {
            if let Some(color) = overlay.get(x, y) {
                base.blend_pixel(offset_x + x, offset_y + y, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::Pixel;

    fn filled(width: u32, height: u32, color: Pixel) -> Frame {
        let mut frame = Frame::new(width, height).expect("frame");
        frame.clear(color);
        frame
    }

    #[test]
    fn opaque_overlay_replaces_the_base_region() {
        let mut base = filled(3, 2, [0, 0, 0, 255]);
        let overlay = filled(2, 1, [255, 0, 0, 255]);
        composite(&mut base, &overlay, 1, 1);
        assert_eq!(base.get(1, 1), Some([255, 0, 0, 255]));
        assert_eq!(base.get(0, 0), Some([0, 0, 0, 255]));
    }

    #[test]
    fn overlay_is_clipped_at_the_base_edge() {
        let mut base = filled(2, 2, [0, 0, 0, 255]);
        let overlay = filled(2, 2, [255, 255, 255, 255]);
        composite(&mut base, &overlay, 1, 1);
        assert_eq!(base.get(1, 1), Some([255, 255, 255, 255]));
        assert_eq!(base.get(0, 0), Some([0, 0, 0, 255]));
    }

    #[test]
    fn alpha_is_blended_not_replaced() {
        let mut base = filled(1, 1, [255, 255, 255, 255]);
        let overlay = filled(1, 1, [0, 0, 0, 128]);
        composite(&mut base, &overlay, 0, 0);
        assert_eq!(base.get(0, 0), Some([127, 127, 127, 255]));
    }
}
