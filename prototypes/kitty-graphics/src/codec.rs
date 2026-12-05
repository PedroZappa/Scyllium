//! Kitty Graphics Protocol APC encoding for direct RGBA8 transmission.
//!
//! Reference: <https://sw.kovidgoyal.net/kitty/graphics-protocol/>

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EncodeError {
    InvalidImageId,
    PixelLength { expected: usize, actual: usize },
}

impl std::fmt::Display for EncodeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidImageId => write!(formatter, "image id must be in 1..=u32::MAX"),
            Self::PixelLength { expected, actual } => {
                write!(formatter, "expected {expected} RGBA8 bytes, got {actual}")
            }
        }
    }
}

impl std::error::Error for EncodeError {}

/// Standard base64 with padding (RFC 4648).
pub fn base64(data: &[u8]) -> String {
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
            let block = (u32::from(data[index]) << 16) | (u32::from(data[index + 1]) << 8);
            out.push(BASE64[((block >> 18) & 63) as usize] as char);
            out.push(BASE64[((block >> 12) & 63) as usize] as char);
            out.push(BASE64[((block >> 6) & 63) as usize] as char);
            out.push('=');
        }
        _ => {}
    }
    out
}

/// Splits an already-base64-encoded payload into protocol-compliant chunks.
///
/// Every non-final chunk must be a multiple of four bytes and no chunk may
/// exceed 4096 bytes, as required by the specification.
pub fn chunk_encoded(encoded: &str, max_bytes: usize) -> Vec<&str> {
    if encoded.is_empty() {
        return Vec::new();
    }
    let mut width = max_bytes.clamp(4, 4096);
    width -= width % 4;

    let bytes = encoded.as_bytes();
    let mut chunks = Vec::with_capacity(bytes.len().div_ceil(width));
    let mut index = 0;
    while index < bytes.len() {
        let end = (index + width).min(bytes.len());
        chunks.push(&encoded[index..end]);
        index = end;
    }
    chunks
}

/// Wraps control data and an optional payload in an APC graphics sequence.
pub fn apc(control: &str, payload: &str) -> String {
    if payload.is_empty() {
        format!("\x1b_G{control}\x1b\\")
    } else {
        format!("\x1b_G{control};{payload}\x1b\\")
    }
}

/// Encodes a complete RGBA8 image as one or more APC transmissions.
///
/// Only the first chunk carries image metadata; continuation chunks carry
/// `m` and `q` only, as required by the specification. Responses are
/// suppressed with `q=1` because this prototype does not read a PTY.
pub fn transmit_rgba(
    width: u32,
    height: u32,
    pixels: &[u8],
    image_id: u32,
    chunk_bytes: usize,
) -> Result<Vec<String>, EncodeError> {
    transmit(width, height, pixels, image_id, chunk_bytes, true)
}

/// Encodes a complete RGBA8 image without creating a placement.
///
/// Used by the reuse mode, which transmits one image and then updates only
/// its placement for later frames.
pub fn transmit_rgba_data(
    width: u32,
    height: u32,
    pixels: &[u8],
    image_id: u32,
    chunk_bytes: usize,
) -> Result<Vec<String>, EncodeError> {
    transmit(width, height, pixels, image_id, chunk_bytes, false)
}

fn transmit(
    width: u32,
    height: u32,
    pixels: &[u8],
    image_id: u32,
    chunk_bytes: usize,
    display: bool,
) -> Result<Vec<String>, EncodeError> {
    if image_id == 0 {
        return Err(EncodeError::InvalidImageId);
    }
    let expected = width as usize * height as usize * 4;
    if pixels.len() != expected {
        return Err(EncodeError::PixelLength {
            expected,
            actual: pixels.len(),
        });
    }

    let action = if display { "a=T" } else { "a=t" };
    let encoded = base64(pixels);
    let chunks = chunk_encoded(&encoded, chunk_bytes);
    let mut sequences = Vec::with_capacity(chunks.len());
    for (index, chunk) in chunks.iter().enumerate() {
        let more = index + 1 < chunks.len();
        let control = if index == 0 {
            format!(
                "{action},f=32,s={width},v={height},i={image_id},q=1,m={}",
                u8::from(more)
            )
        } else {
            format!("q=1,m={}", u8::from(more))
        };
        sequences.push(apc(&control, chunk));
    }
    Ok(sequences)
}

/// Displays a previously transmitted image at the current cursor position.
pub fn put_image(image_id: u32, columns: u32, rows: u32, keep_cursor: bool) -> String {
    put_image_control(image_id, None, columns, rows, keep_cursor)
}

/// Updates a named placement; a repeated placement ID replaces the earlier one.
pub fn put_image_with_placement(
    image_id: u32,
    placement_id: u32,
    columns: u32,
    rows: u32,
    keep_cursor: bool,
) -> String {
    put_image_control(image_id, Some(placement_id), columns, rows, keep_cursor)
}

fn put_image_control(
    image_id: u32,
    placement_id: Option<u32>,
    columns: u32,
    rows: u32,
    keep_cursor: bool,
) -> String {
    let placement = placement_id.map_or_else(String::new, |id| format!(",p={id}"));
    apc(
        &format!(
            "a=p,i={image_id}{placement},c={columns},r={rows},C={},q=1",
            u8::from(keep_cursor)
        ),
        "",
    )
}

/// Deletes an image and its placements.
pub fn delete_image(image_id: u32) -> String {
    apc(&format!("a=d,d=i,i={image_id},q=1"), "")
}

/// Queries graphics support with a one-pixel RGBA8 probe.
pub fn support_query(image_id: u32) -> Result<String, EncodeError> {
    if image_id == 0 {
        return Err(EncodeError::InvalidImageId);
    }
    Ok(apc(
        &format!("a=q,f=32,s=1,v=1,i={image_id}"),
        &base64(&[0, 0, 0, 0]),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_rfc_vectors() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foob"), "Zm9vYg==");
        assert_eq!(base64(b"fooba"), "Zm9vYmE=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn chunks_are_bounded_and_multiple_of_four() {
        let encoded = "ABCDEFGHIJKLMNOPQRSTUV";
        let chunks = chunk_encoded(encoded, 8);
        assert_eq!(chunks, ["ABCDEFGH", "IJKLMNOP", "QRSTUV"]);
        for chunk in chunks.iter().take(chunks.len() - 1) {
            assert_eq!(chunk.len() % 4, 0);
        }
        assert!(
            chunk_encoded("ABCDEF", 3)
                .iter()
                .all(|chunk| chunk.len() <= 4)
        );
        assert!(chunk_encoded("", 8).is_empty());
    }

    #[test]
    fn apc_uses_expected_apc_and_string_terminator() {
        assert_eq!(apc("a=d,d=i,i=1", ""), "\x1b_Ga=d,d=i,i=1\x1b\\");
        assert_eq!(apc("f=32", "QUJD"), "\x1b_Gf=32;QUJD\x1b\\");
    }

    #[test]
    fn transmission_rejects_bad_inputs() {
        assert_eq!(
            transmit_rgba(1, 1, &[0, 0, 0], 1, 4096),
            Err(EncodeError::PixelLength {
                expected: 4,
                actual: 3
            })
        );
        assert_eq!(
            transmit_rgba(1, 1, &[0; 4], 0, 4096),
            Err(EncodeError::InvalidImageId)
        );
        assert_eq!(support_query(0), Err(EncodeError::InvalidImageId));
    }

    #[test]
    fn transmission_metadata_only_on_first_chunk() {
        let pixels = vec![0u8; 18 * 4];
        let sequences = transmit_rgba(18, 1, &pixels, 9, 16).unwrap();
        assert_eq!(sequences.len(), 6);
        assert!(sequences[0].starts_with("\x1b_Ga=T,f=32,s=18,v=1,i=9,q=1,m=1;"));
        for sequence in sequences.iter().skip(1).take(4) {
            assert!(sequence.starts_with("\x1b_Gq=1,m=1;"));
        }
        assert!(sequences[5].starts_with("\x1b_Gq=1,m=0;"));
        assert!(
            sequences
                .iter()
                .all(|sequence| sequence.ends_with("\x1b\\"))
        );
    }

    #[test]
    fn small_transmission_has_single_final_chunk() {
        let sequences = transmit_rgba(1, 1, &[0; 4], 1, 4096).unwrap();
        assert_eq!(sequences.len(), 1);
        assert!(sequences[0].starts_with("\x1b_Ga=T,f=32,s=1,v=1,i=1,q=1,m=0;"));
    }

    #[test]
    fn data_transmission_does_not_display() {
        let sequences = transmit_rgba_data(1, 1, &[0; 4], 7, 4096).unwrap();
        assert_eq!(sequences.len(), 1);
        assert!(sequences[0].starts_with("\x1b_Ga=t,f=32,s=1,v=1,i=7,q=1,m=0;"));
    }

    #[test]
    fn put_delete_and_query_are_well_formed() {
        assert_eq!(
            put_image(3, 80, 24, true),
            "\x1b_Ga=p,i=3,c=80,r=24,C=1,q=1\x1b\\"
        );
        assert_eq!(
            put_image_with_placement(3, 1, 80, 24, true),
            "\x1b_Ga=p,i=3,p=1,c=80,r=24,C=1,q=1\x1b\\"
        );
        assert_eq!(delete_image(3), "\x1b_Ga=d,d=i,i=3,q=1\x1b\\");
        assert_eq!(
            support_query(1).unwrap(),
            "\x1b_Ga=q,f=32,s=1,v=1,i=1;AAAAAA==\x1b\\"
        );
    }
}
