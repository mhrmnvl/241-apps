use platform_core::error::AppError;

pub const MAX_IMAGE_PIXELS: u64 = 40_000_000;
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageDimensions {
    pub width: u32,
    pub height: u32,
}

fn invalid_image() -> AppError {
    AppError::bad_request_code(
        "INVALID_IMAGE",
        "Gambar rusak, tidak terbaca, atau melebihi batas resolusi",
    )
}

fn validate_dimensions(width: u32, height: u32) -> Result<ImageDimensions, AppError> {
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_IMAGE_PIXELS {
        return Err(invalid_image());
    }
    Ok(ImageDimensions { width, height })
}

fn read_u16_be(bytes: &[u8], offset: usize) -> Option<u16> {
    let hi = *bytes.get(offset)?;
    let lo = *bytes.get(offset + 1)?;
    Some(u16::from_be_bytes([hi, lo]))
}

fn read_u32_be(bytes: &[u8], offset: usize) -> Option<u32> {
    let b0 = *bytes.get(offset)?;
    let b1 = *bytes.get(offset + 1)?;
    let b2 = *bytes.get(offset + 2)?;
    let b3 = *bytes.get(offset + 3)?;
    Some(u32::from_be_bytes([b0, b1, b2, b3]))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let b0 = *bytes.get(offset)?;
    let b1 = *bytes.get(offset + 1)?;
    let b2 = *bytes.get(offset + 2)?;
    let b3 = *bytes.get(offset + 3)?;
    Some(u32::from_le_bytes([b0, b1, b2, b3]))
}

fn parse_png_dimensions(bytes: &[u8]) -> Result<ImageDimensions, AppError> {
    if bytes.len() < 24 || !bytes.starts_with(&PNG_SIGNATURE) || bytes.get(12..16) != Some(b"IHDR")
    {
        return Err(invalid_image());
    }
    let width = read_u32_be(bytes, 16).ok_or_else(invalid_image)?;
    let height = read_u32_be(bytes, 20).ok_or_else(invalid_image)?;
    validate_dimensions(width, height)
}

fn next_jpeg_marker(bytes: &[u8], pos: &mut usize) -> Option<u8> {
    if *bytes.get(*pos)? != 0xFF {
        return None;
    }
    while *bytes.get(*pos)? == 0xFF {
        *pos += 1;
    }
    let marker = *bytes.get(*pos)?;
    *pos += 1;
    Some(marker)
}

fn parse_jpeg_dimensions(bytes: &[u8]) -> Result<ImageDimensions, AppError> {
    let mut pos = 2usize;
    while pos < bytes.len() {
        let Some(marker) = next_jpeg_marker(bytes, &mut pos) else {
            return Err(invalid_image());
        };
        if matches!(marker, 0xD9 | 0xDA | 0x00) {
            return Err(invalid_image());
        }
        if marker == 0x01 || (0xD0..=0xD8).contains(&marker) {
            continue;
        }
        let seg_len = usize::from(read_u16_be(bytes, pos).ok_or_else(invalid_image)?);
        if seg_len < 2 || pos + seg_len > bytes.len() {
            return Err(invalid_image());
        }
        if (0xC0..=0xC3).contains(&marker) {
            if seg_len < 7 {
                return Err(invalid_image());
            }
            let height = u32::from(read_u16_be(bytes, pos + 3).ok_or_else(invalid_image)?);
            let width = u32::from(read_u16_be(bytes, pos + 5).ok_or_else(invalid_image)?);
            return validate_dimensions(width, height);
        }
        pos += seg_len;
    }
    Err(invalid_image())
}

fn parse_vp8_lossy(bytes: &[u8]) -> Result<ImageDimensions, AppError> {
    if bytes.len() < 30 || bytes.get(23..26) != Some(&[0x9D, 0x01, 0x2A][..]) {
        return Err(invalid_image());
    }
    let w_lo = *bytes.get(26).ok_or_else(invalid_image)?;
    let w_hi = *bytes.get(27).ok_or_else(invalid_image)?;
    let h_lo = *bytes.get(28).ok_or_else(invalid_image)?;
    let h_hi = *bytes.get(29).ok_or_else(invalid_image)?;
    let width = u32::from(u16::from_le_bytes([w_lo, w_hi]) & 0x3FFF);
    let height = u32::from(u16::from_le_bytes([h_lo, h_hi]) & 0x3FFF);
    validate_dimensions(width, height)
}

fn parse_vp8l(bytes: &[u8]) -> Result<ImageDimensions, AppError> {
    if bytes.len() < 25 || bytes.get(20) != Some(&0x2F) {
        return Err(invalid_image());
    }
    let bits = read_u32_le(bytes, 21).ok_or_else(invalid_image)?;
    let width = (bits & 0x3FFF) + 1;
    let height = ((bits >> 14) & 0x3FFF) + 1;
    validate_dimensions(width, height)
}

fn parse_vp8x(bytes: &[u8]) -> Result<ImageDimensions, AppError> {
    if bytes.len() < 30 {
        return Err(invalid_image());
    }
    let width = (u32::from(*bytes.get(24).ok_or_else(invalid_image)?)
        | (u32::from(*bytes.get(25).ok_or_else(invalid_image)?) << 8)
        | (u32::from(*bytes.get(26).ok_or_else(invalid_image)?) << 16))
        + 1;
    let height = (u32::from(*bytes.get(27).ok_or_else(invalid_image)?)
        | (u32::from(*bytes.get(28).ok_or_else(invalid_image)?) << 8)
        | (u32::from(*bytes.get(29).ok_or_else(invalid_image)?) << 16))
        + 1;
    validate_dimensions(width, height)
}

fn parse_webp_dimensions(bytes: &[u8]) -> Result<ImageDimensions, AppError> {
    match bytes.get(12..16) {
        Some(b"VP8 ") => parse_vp8_lossy(bytes),
        Some(b"VP8L") => parse_vp8l(bytes),
        Some(b"VP8X") => parse_vp8x(bytes),
        _ => Err(invalid_image()),
    }
}

pub fn parse_image_dimensions(bytes: &[u8]) -> Result<ImageDimensions, AppError> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        return parse_png_dimensions(bytes);
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return parse_jpeg_dimensions(bytes);
    }
    if bytes.len() >= 12 && bytes.get(..4) == Some(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        return parse_webp_dimensions(bytes);
    }
    Err(invalid_image())
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn png_with_dims(w: u32, h: u32) -> Vec<u8> {
        let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
        out.extend_from_slice(&13u32.to_be_bytes());
        out.extend_from_slice(b"IHDR");
        out.extend_from_slice(&w.to_be_bytes());
        out.extend_from_slice(&h.to_be_bytes());
        out.extend_from_slice(&[8, 6, 0, 0, 0]);
        out
    }

    fn jpeg_with_sof(marker: u8, w: u16, h: u16) -> Vec<u8> {
        let mut out = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00];
        out.extend_from_slice(&[0xFF, marker, 0x00, 0x0B, 8]);
        out.extend_from_slice(&h.to_be_bytes());
        out.extend_from_slice(&w.to_be_bytes());
        out.extend_from_slice(&[3, 1, 0x11, 0, 0xFF, 0xD9]);
        out
    }

    fn webp_vp8(w: u16, h: u16) -> Vec<u8> {
        let mut out = b"RIFF\x1a\x00\x00\x00WEBPVP8 ".to_vec();
        out.extend_from_slice(&10u32.to_le_bytes());
        out.extend_from_slice(&[0x00, 0x00, 0x00, 0x9D, 0x01, 0x2A]);
        out.extend_from_slice(&(w & 0x3FFF).to_le_bytes());
        out.extend_from_slice(&(h & 0x3FFF).to_le_bytes());
        out
    }

    fn webp_vp8l(w: u32, h: u32) -> Vec<u8> {
        let mut out = b"RIFF\x15\x00\x00\x00WEBPVP8L".to_vec();
        out.extend_from_slice(&5u32.to_le_bytes());
        out.push(0x2F);
        let packed = (w - 1) | ((h - 1) << 14);
        out.extend_from_slice(&packed.to_le_bytes());
        out
    }

    fn webp_vp8x(w: u32, h: u32) -> Vec<u8> {
        let mut out = b"RIFF\x1a\x00\x00\x00WEBPVP8X".to_vec();
        out.extend_from_slice(&10u32.to_le_bytes());
        out.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
        let wm1 = (w - 1).to_le_bytes();
        let hm1 = (h - 1).to_le_bytes();
        out.extend_from_slice(&wm1[..3]);
        out.extend_from_slice(&hm1[..3]);
        out
    }

    #[test]
    fn parses_png_jpeg_and_webp_variants_accurately() -> TestResult {
        assert_eq!(
            parse_image_dimensions(&png_with_dims(1920, 1080))?,
            ImageDimensions {
                width: 1920,
                height: 1080
            }
        );
        for marker in [0xC0, 0xC1, 0xC2, 0xC3] {
            assert_eq!(
                parse_image_dimensions(&jpeg_with_sof(marker, 800, 600))?,
                ImageDimensions {
                    width: 800,
                    height: 600
                }
            );
        }
        assert_eq!(
            parse_image_dimensions(&webp_vp8(1280, 720))?,
            ImageDimensions {
                width: 1280,
                height: 720
            }
        );
        assert_eq!(
            parse_image_dimensions(&webp_vp8l(640, 480))?,
            ImageDimensions {
                width: 640,
                height: 480
            }
        );
        assert_eq!(
            parse_image_dimensions(&webp_vp8x(1600, 900))?,
            ImageDimensions {
                width: 1600,
                height: 900
            }
        );
        Ok(())
    }

    #[test]
    fn rejects_zero_dimensions_excess_pixels_and_truncated_headers() {
        assert!(parse_image_dimensions(&png_with_dims(0, 100)).is_err());
        assert!(parse_image_dimensions(&png_with_dims(8000, 5001)).is_err());
        assert!(parse_image_dimensions(&png_with_dims(8000, 5000)).is_ok());
        assert!(parse_image_dimensions(&[0xFF, 0xD8, 0xFF, 0xE0]).is_err());
        assert!(parse_image_dimensions(&[0x89, b'P', b'N', b'G']).is_err());
        assert!(parse_image_dimensions(b"RIFF\x00\x00\x00\x00WEBP").is_err());
        assert!(parse_image_dimensions(b"<html></html>").is_err());
    }
}
