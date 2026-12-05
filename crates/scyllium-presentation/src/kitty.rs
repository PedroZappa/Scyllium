//! Kitty Graphics Protocol presentation backend.
//!
//! It transmits RGBA8 frames and places them at the cursor. The direct update
//! sequence validated in Phase 0 is used: `a=T` for each frame, then `a=p`
//! without a placement ID.

use crate::capability::{Capability, TerminalKind};
use scyllium_render::Frame;
use std::fmt;
use std::io::Write;
use std::time::Duration;

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const CHUNK_BYTES: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackendCapabilities {
    pub terminal: TerminalKind,
    pub pixel_format: &'static str,
    pub color_space: &'static str,
    pub alpha_semantics: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PresentationStats {
    pub presented: u64,
    pub skipped: u64,
    pub bytes_written: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresentOutcome {
    Presented,
    Skipped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresentationError {
    UnsupportedTerminal,
    InvalidConfiguration,
    InvalidFrame { width: u32, height: u32 },
    Shutdown,
    Io(String),
}

impl fmt::Display for PresentationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedTerminal => {
                write!(formatter, "terminal does not support graphics")
            }
            Self::InvalidConfiguration => write!(formatter, "invalid backend configuration"),
            Self::InvalidFrame { width, height } => {
                write!(formatter, "invalid frame dimensions {width}x{height}")
            }
            Self::Shutdown => write!(formatter, "presentation backend is shut down"),
            Self::Io(message) => write!(formatter, "presentation write failed: {message}"),
        }
    }
}

impl std::error::Error for PresentationError {}

/// Displays frames produced by a Frame Provider. It never produces frames.
pub trait PresentationBackend {
    fn capabilities(&self) -> BackendCapabilities;
    fn present_at(
        &mut self,
        frame: &Frame,
        now_ns: u128,
    ) -> Result<PresentOutcome, PresentationError>;
    fn resize(&mut self, columns: u32, rows: u32) -> Result<(), PresentationError>;
    fn set_min_interval(&mut self, interval: Duration);
    fn shutdown(&mut self) -> Result<(), PresentationError>;
    fn stats(&self) -> PresentationStats;
}

pub struct KittyBackend<W: Write> {
    writer: W,
    capability: Capability,
    image_id: u32,
    columns: u32,
    rows: u32,
    min_interval_ns: u128,
    last_present_ns: Option<u128>,
    shutdown: bool,
    stats: PresentationStats,
}

impl<W: Write> KittyBackend<W> {
    pub fn new(
        writer: W,
        capability: Capability,
        image_id: u32,
        columns: u32,
        rows: u32,
    ) -> Result<Self, PresentationError> {
        if !capability.graphics_supported() {
            return Err(PresentationError::UnsupportedTerminal);
        }
        if image_id == 0 || columns == 0 || rows == 0 {
            return Err(PresentationError::InvalidConfiguration);
        }
        Ok(Self {
            writer,
            capability,
            image_id,
            columns,
            rows,
            min_interval_ns: 0,
            last_present_ns: None,
            shutdown: false,
            stats: PresentationStats::default(),
        })
    }

    fn write_sequence(&mut self, sequence: &str) -> Result<(), PresentationError> {
        self.writer
            .write_all(sequence.as_bytes())
            .map_err(|error| PresentationError::Io(error.to_string()))?;
        self.stats.bytes_written += sequence.len() as u64;
        Ok(())
    }
}

impl<W: Write> PresentationBackend for KittyBackend<W> {
    fn capabilities(&self) -> BackendCapabilities {
        BackendCapabilities {
            terminal: self.capability.terminal,
            pixel_format: scyllium_render::PIXEL_FORMAT,
            color_space: scyllium_render::COLOR_SPACE,
            alpha_semantics: scyllium_render::ALPHA_SEMANTICS,
        }
    }

    fn present_at(
        &mut self,
        frame: &Frame,
        now_ns: u128,
    ) -> Result<PresentOutcome, PresentationError> {
        if self.shutdown {
            return Err(PresentationError::Shutdown);
        }
        if let Some(last) = self.last_present_ns
            && now_ns.saturating_sub(last) < self.min_interval_ns
        {
            self.stats.skipped += 1;
            return Ok(PresentOutcome::Skipped);
        }
        if frame.width() == 0 || frame.height() == 0 {
            return Err(PresentationError::InvalidFrame {
                width: frame.width(),
                height: frame.height(),
            });
        }

        for sequence in transmit(frame, self.image_id) {
            self.write_sequence(&sequence)?;
        }
        self.write_sequence(&put_image(self.image_id, self.columns, self.rows))?;
        self.last_present_ns = Some(now_ns);
        self.stats.presented += 1;
        Ok(PresentOutcome::Presented)
    }

    fn resize(&mut self, columns: u32, rows: u32) -> Result<(), PresentationError> {
        if columns == 0 || rows == 0 {
            return Err(PresentationError::InvalidConfiguration);
        }
        self.columns = columns;
        self.rows = rows;
        Ok(())
    }

    fn set_min_interval(&mut self, interval: Duration) {
        self.min_interval_ns = interval.as_nanos();
    }

    fn shutdown(&mut self) -> Result<(), PresentationError> {
        if self.shutdown {
            return Ok(());
        }
        self.write_sequence(&delete_image(self.image_id))?;
        self.shutdown = true;
        Ok(())
    }

    fn stats(&self) -> PresentationStats {
        self.stats
    }
}

fn base64(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    let mut index = 0;
    while index + 3 <= data.len() {
        let block = (u32::from(data[index]) << 16)
            | (u32::from(data[index + 1]) << 8)
            | u32::from(data[index + 2]);
        out.push(BASE64[((block >> 18) & 63) as usize] as char);
        out.push(BASE64[((block >> 12) & 63) as usize] as char);
        out.push(BASE64[((block >> 6) & 63) as usize] as char);
        out.push(BASE64[(block & 63) as usize] as char);
        index += 3;
    }
    match data.len() - index {
        1 => {
            let block = u32::from(data[index]) << 16;
            out.push(BASE64[((block >> 18) & 63) as usize] as char);
            out.push(BASE64[((block >> 12) & 63) as usize] as char);
            out.push_str("==");
        }
        2 => {
            let block = (u32::from(data[index]) << 16) | u32::from(data[index + 1]) << 8;
            out.push(BASE64[((block >> 18) & 63) as usize] as char);
            out.push(BASE64[((block >> 12) & 63) as usize] as char);
            out.push(BASE64[((block >> 6) & 63) as usize] as char);
            out.push('=');
        }
        _ => {}
    }
    out
}

fn transmit(frame: &Frame, image_id: u32) -> Vec<String> {
    let encoded = base64(frame.as_bytes());
    let mut sequences = Vec::new();
    let mut index = 0;
    while index < encoded.len() {
        let end = (index + CHUNK_BYTES).min(encoded.len());
        let chunk = &encoded[index..end];
        let more = end < encoded.len();
        let control = if index == 0 {
            format!(
                "a=T,f=32,s={},v={},i={image_id},q=1,m={}",
                frame.width(),
                frame.height(),
                u8::from(more)
            )
        } else {
            format!("q=1,m={}", u8::from(more))
        };
        sequences.push(format!("\x1b_G{control};{chunk}\x1b\\"));
        index = end;
    }
    sequences
}

fn put_image(image_id: u32, columns: u32, rows: u32) -> String {
    format!("\x1b_Ga=p,i={image_id},c={columns},r={rows},C=1,q=1\x1b\\")
}

fn delete_image(image_id: u32) -> String {
    format!("\x1b_Ga=d,d=i,i={image_id},q=1\x1b\\")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kitty() -> Capability {
        Capability {
            terminal: TerminalKind::Kitty,
            inside_multiplexer: false,
        }
    }

    #[test]
    fn base64_matches_rfc_vectors() {
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn present_writes_transmit_and_placement() {
        let mut output = Vec::new();
        let mut backend = KittyBackend::new(&mut output, kitty(), 77, 80, 24).expect("backend");
        let frame = Frame::new(2, 1).expect("frame");
        assert_eq!(
            backend.present_at(&frame, 0).expect("present"),
            PresentOutcome::Presented
        );
        let emitted = String::from_utf8(output).expect("utf8");
        assert!(emitted.contains("a=T,f=32,s=2,v=1,i=77"), "{emitted}");
        assert!(emitted.contains("a=p,i=77,c=80,r=24,C=1"), "{emitted}");
        assert!(
            !emitted.contains(",p="),
            "no placement ID in known-good path"
        );
    }

    #[test]
    fn unsupported_terminal_is_rejected_without_output() {
        let mut output = Vec::new();
        let capability = Capability {
            terminal: TerminalKind::Unsupported,
            inside_multiplexer: false,
        };
        match KittyBackend::new(&mut output, capability, 77, 80, 24) {
            Err(error) => assert_eq!(error, PresentationError::UnsupportedTerminal),
            Ok(_) => panic!("unsupported terminal should be rejected"),
        }
        assert!(output.is_empty());
    }

    #[test]
    fn resize_changes_the_next_placement() {
        let mut output = Vec::new();
        let mut backend = KittyBackend::new(&mut output, kitty(), 77, 80, 24).expect("backend");
        backend.resize(40, 12).expect("resize");
        backend
            .present_at(&Frame::new(2, 1).expect("frame"), 0)
            .expect("present");
        let emitted = String::from_utf8(output).expect("utf8");
        assert!(emitted.contains("a=p,i=77,c=40,r=12"), "{emitted}");
    }

    #[test]
    fn frame_rate_limit_skips_updates() {
        let mut output = Vec::new();
        let mut backend = KittyBackend::new(&mut output, kitty(), 77, 80, 24).expect("backend");
        backend.set_min_interval(Duration::from_nanos(100));
        let frame = Frame::new(2, 1).expect("frame");
        assert_eq!(
            backend.present_at(&frame, 0).expect("first"),
            PresentOutcome::Presented
        );
        assert_eq!(
            backend.present_at(&frame, 50).expect("skipped"),
            PresentOutcome::Skipped
        );
        assert_eq!(
            backend.present_at(&frame, 100).expect("third"),
            PresentOutcome::Presented
        );
        assert_eq!(backend.stats().presented, 2);
        assert_eq!(backend.stats().skipped, 1);
    }

    #[test]
    fn shutdown_deletes_the_image_and_stops_presentation() {
        let mut output = Vec::new();
        let mut backend = KittyBackend::new(&mut output, kitty(), 77, 80, 24).expect("backend");
        backend.shutdown().expect("shutdown");
        backend.shutdown().expect("idempotent shutdown");
        assert_eq!(
            backend.present_at(&Frame::new(2, 1).expect("frame"), 0),
            Err(PresentationError::Shutdown)
        );
        let emitted = String::from_utf8(output).expect("utf8");
        assert_eq!(emitted, "\x1b_Ga=d,d=i,i=77,q=1\x1b\\");
    }
}
