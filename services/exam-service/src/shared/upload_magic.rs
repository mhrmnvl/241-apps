pub const EXAM_IMAGE_MAX_BYTES: usize = 2 * 1024 * 1024;
pub const REPORT_FILE_MAX_BYTES: usize = 10 * 1024 * 1024;
pub const SEB_CONFIG_MAX_BYTES: usize = 1024 * 1024;
pub const OFFLINE_IMPORT_MAX_BYTES: usize = 1024 * 1024;
pub const IMPORT_MAX_BYTES: usize = 10 * 1024 * 1024;

const PNG_MAGIC: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
const PNG_SHORT_MAGIC: [u8; 4] = [0x89, 0x50, 0x4E, 0x47];
const JPEG_MAGIC: [u8; 3] = [0xFF, 0xD8, 0xFF];
const PDF_MAGIC: &[u8] = b"%PDF-";
const ZIP_MAGIC: [u8; 4] = [0x50, 0x4B, 0x03, 0x04];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageMime {
    Jpeg,
    Png,
    Webp,
}

impl ImageMime {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Webp => "image/webp",
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Jpeg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFileMime {
    Pdf,
    Jpeg,
    Png,
}

impl ReportFileMime {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pdf => "application/pdf",
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Pdf => "pdf",
            Self::Jpeg => "jpg",
            Self::Png => "png",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetectedReportFile {
    pub mime_type: ReportFileMime,
    pub extension: &'static str,
}

pub fn detect_image_type(bytes: &[u8]) -> Option<ImageMime> {
    if bytes.starts_with(&PNG_MAGIC) {
        return Some(ImageMime::Png);
    }
    if bytes.starts_with(&JPEG_MAGIC) {
        return Some(ImageMime::Jpeg);
    }
    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(ImageMime::Webp);
    }
    None
}

pub fn detect_report_file(bytes: &[u8]) -> Option<DetectedReportFile> {
    let mime_type = if bytes.starts_with(PDF_MAGIC) {
        ReportFileMime::Pdf
    } else if bytes.starts_with(&JPEG_MAGIC) {
        ReportFileMime::Jpeg
    } else if bytes.starts_with(&PNG_SHORT_MAGIC) {
        ReportFileMime::Png
    } else {
        return None;
    };
    Some(DetectedReportFile {
        mime_type,
        extension: mime_type.extension(),
    })
}

pub fn is_zip_magic(bytes: &[u8]) -> bool {
    bytes.starts_with(&ZIP_MAGIC)
}

pub fn extension_of_mime(mime_type: &str) -> &'static str {
    match mime_type {
        "application/pdf" => "pdf",
        "image/jpeg" => "jpg",
        "image/png" => "png",
        _ => "bin",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_jpeg_png_and_webp_images() {
        assert_eq!(
            detect_image_type(&[0xFF, 0xD8, 0xFF, 0xE0]),
            Some(ImageMime::Jpeg)
        );
        assert_eq!(
            detect_image_type(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]),
            Some(ImageMime::Png)
        );
        assert_eq!(
            detect_image_type(b"RIFF\x24\x00\x00\x00WEBPVP8 "),
            Some(ImageMime::Webp)
        );
        assert_eq!(detect_image_type(b"%PDF-1.7"), None);
        assert_eq!(detect_image_type(b"<html>"), None);
    }

    #[test]
    fn detects_pdf_jpeg_png_report_files_and_zip() {
        assert_eq!(
            detect_report_file(b"%PDF-1.7\n"),
            Some(DetectedReportFile {
                mime_type: ReportFileMime::Pdf,
                extension: "pdf",
            })
        );
        assert_eq!(
            detect_report_file(&[0xFF, 0xD8, 0xFF, 0xDB]),
            Some(DetectedReportFile {
                mime_type: ReportFileMime::Jpeg,
                extension: "jpg",
            })
        );
        assert_eq!(
            detect_report_file(&[0x89, 0x50, 0x4E, 0x47, 0x00]),
            Some(DetectedReportFile {
                mime_type: ReportFileMime::Png,
                extension: "png",
            })
        );
        assert_eq!(detect_report_file(b"RIFF\x24\x00\x00\x00WEBPVP8 "), None);
        assert!(is_zip_magic(&[0x50, 0x4B, 0x03, 0x04, 0x14]));
        assert!(!is_zip_magic(b"%PDF-1.7"));
        assert_eq!(extension_of_mime("application/pdf"), "pdf");
        assert_eq!(extension_of_mime("image/jpeg"), "jpg");
        assert_eq!(extension_of_mime("image/png"), "png");
        assert_eq!(extension_of_mime("text/plain"), "bin");
    }
}
