use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use ammonia::{Builder, UrlRelative};
use regex::{Captures, Regex};

static SANITIZER: OnceLock<Builder<'static>> = OnceLock::new();
static IMG_TAG_RE: OnceLock<Option<Regex>> = OnceLock::new();
static VALID_FILE_ID_ATTR_RE: OnceLock<Option<Regex>> = OnceLock::new();

fn build_sanitizer() -> Builder<'static> {
    let mut builder = Builder::empty();
    builder.tags(HashSet::from([
        "p",
        "br",
        "strong",
        "em",
        "u",
        "s",
        "sub",
        "sup",
        "ol",
        "ul",
        "li",
        "span",
        "img",
        "blockquote",
        "table",
        "thead",
        "tbody",
        "tr",
        "th",
        "td",
    ]));
    builder.generic_attributes(HashSet::from(["dir"]));
    builder.tag_attributes(HashMap::from([
        ("span", HashSet::from(["data-latex", "dir"])),
        ("img", HashSet::from(["data-file-id", "alt"])),
        ("th", HashSet::from(["colspan", "rowspan"])),
        ("td", HashSet::from(["colspan", "rowspan"])),
    ]));
    builder.url_schemes(HashSet::new());
    builder.url_relative(UrlRelative::Deny);
    builder.clean_content_tags(HashSet::from([
        "script", "style", "textarea", "option", "noscript",
    ]));
    builder
}

fn strip_invalid_images(html: &str) -> String {
    let img_re = IMG_TAG_RE.get_or_init(|| Regex::new(r"(?i)<img\b[^>]*>").ok());
    let file_id_re = VALID_FILE_ID_ATTR_RE.get_or_init(|| {
        Regex::new(
            r#"(?i)\sdata-file-id="[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}""#,
        )
        .ok()
    });
    let (Some(img_re), Some(file_id_re)) = (img_re, file_id_re) else {
        return String::new();
    };
    img_re
        .replace_all(html, |caps: &Captures<'_>| {
            let tag = caps.get(0).map_or("", |m| m.as_str());
            if file_id_re.is_match(tag) {
                tag.to_owned()
            } else {
                String::new()
            }
        })
        .into_owned()
}

pub(crate) fn sanitize_question_html(html: &str) -> String {
    let cleaned = SANITIZER
        .get_or_init(build_sanitizer)
        .clean(html)
        .to_string();
    strip_invalid_images(&cleaned).trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_scripts_event_handlers_links_and_foreign_images() {
        let dirty = concat!(
            "<p onclick=\"x()\">Halo<script>alert(1)</script></p>",
            "<a href=\"javascript:alert(1)\">klik</a>",
            "<img src=\"http://evil.example/a.png\" onerror=\"x()\" data-file-id=\"3d2a9b2e-6a4f-4b1c-9d0e-1f2a3b4c5d6e\">",
            "<img src=\"http://evil.example/b.png\">"
        );
        let clean = sanitize_question_html(dirty);
        assert!(!clean.contains("script"));
        assert!(!clean.contains("onclick"));
        assert!(!clean.contains("javascript"));
        assert!(!clean.contains("evil.example"));
        assert!(!clean.contains("onerror"));
        assert!(clean.contains("data-file-id=\"3d2a9b2e-6a4f-4b1c-9d0e-1f2a3b4c5d6e\""));
        assert!(clean.contains("klik"));
    }

    #[test]
    fn preserves_latex_rtl_arabic_valid_images_and_tables() {
        let html = concat!(
            "<p dir=\"rtl\">بِسْمِ اللّٰهِ <span data-latex=\"\\frac{1}{2}\" dir=\"ltr\">\\frac{1}{2}</span></p>",
            "<img data-file-id=\"3d2a9b2e-6a4f-4b1c-9d0e-1f2a3b4c5d6e\" alt=\"Grafik\">",
            "<table><tbody><tr><td colspan=\"2\" rowspan=\"1\">sel</td></tr></tbody></table>"
        );
        let clean = sanitize_question_html(html);
        assert!(clean.contains("dir=\"rtl\""));
        assert!(clean.contains("بِسْمِ اللّٰهِ"));
        assert!(clean.contains("data-latex=\"\\frac{1}{2}\""));
        assert!(clean.contains("data-file-id=\"3d2a9b2e-6a4f-4b1c-9d0e-1f2a3b4c5d6e\""));
        assert!(clean.contains("alt=\"Grafik\""));
        assert!(clean.contains("colspan=\"2\""));
    }

    #[test]
    fn drops_images_without_valid_uuid_file_id_and_keeps_uppercase_uuid() {
        assert_eq!(
            sanitize_question_html("<p>a<img data-file-id=\"../../users/me\">b</p>"),
            "<p>ab</p>"
        );
        assert_eq!(
            sanitize_question_html("<p><img data-file-id=\"\"></p>"),
            "<p></p>"
        );
        assert_eq!(sanitize_question_html("<p><img alt=\"x\"></p>"), "<p></p>");
        assert_eq!(
            sanitize_question_html(
                "<p><img alt=' data-file-id=\"3d2a9b2e-6a4f-4b1c-9d0e-1f2a3b4c5d6e\"'></p>"
            ),
            "<p></p>"
        );
        assert_eq!(sanitize_question_html("   "), "");

        let upper = "3D2A9B2E-6A4F-4B1C-9D0E-1F2A3B4C5D6E";
        let kept = sanitize_question_html(&format!("<p><img data-file-id=\"{upper}\"></p>"));
        assert!(kept.contains(upper));
        assert!(kept.contains("<img"));
    }
}
