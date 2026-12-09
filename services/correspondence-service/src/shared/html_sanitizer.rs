use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use ammonia::{Builder, UrlRelative};

static SANITIZER: OnceLock<Builder<'static>> = OnceLock::new();

fn build_sanitizer() -> Builder<'static> {
    let mut builder = Builder::empty();
    builder.tags(HashSet::from([
        "h2",
        "h3",
        "h4",
        "p",
        "br",
        "hr",
        "strong",
        "b",
        "em",
        "i",
        "u",
        "s",
        "ul",
        "ol",
        "li",
        "blockquote",
        "a",
        "img",
        "figure",
        "figcaption",
        "table",
        "thead",
        "tbody",
        "tr",
        "th",
        "td",
    ]));
    builder.generic_attributes(HashSet::new());
    builder.tag_attributes(HashMap::from([
        ("a", HashSet::from(["href", "title", "target"])),
        (
            "img",
            HashSet::from(["src", "alt", "title", "width", "height"]),
        ),
        ("th", HashSet::from(["colspan", "rowspan"])),
        ("td", HashSet::from(["colspan", "rowspan"])),
    ]));
    builder.link_rel(Some("noopener noreferrer"));
    builder.url_schemes(HashSet::from(["http", "https", "mailto"]));
    builder.url_relative(UrlRelative::Deny);
    builder.clean_content_tags(HashSet::from([
        "style", "script", "textarea", "option", "noscript",
    ]));
    builder
}

pub fn sanitize_html(dirty: &str) -> String {
    SANITIZER
        .get_or_init(build_sanitizer)
        .clean(dirty)
        .to_string()
}

pub fn sanitize_optional_html(dirty: Option<&str>) -> Option<String> {
    dirty.map(sanitize_html)
}
