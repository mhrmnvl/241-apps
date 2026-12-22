use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use ammonia::{Builder, UrlRelative};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkPolicy {
    AbsoluteOnly,
    AllowRootRelative,
}

static ABSOLUTE_ONLY: OnceLock<Builder<'static>> = OnceLock::new();
static ROOT_RELATIVE: OnceLock<Builder<'static>> = OnceLock::new();

pub fn sanitize_rich_text(html: &str, links: LinkPolicy) -> String {
    let builder = match links {
        LinkPolicy::AbsoluteOnly => ABSOLUTE_ONLY.get_or_init(|| rich_text(UrlRelative::Deny)),
        LinkPolicy::AllowRootRelative => {
            ROOT_RELATIVE.get_or_init(|| rich_text(UrlRelative::Custom(Box::new(root_relative))))
        }
    };
    builder.clean(html).to_string()
}

fn root_relative(url: &str) -> Option<Cow<'_, str>> {
    let trimmed = url.trim();
    let safe = trimmed.starts_with('/')
        && !trimmed.starts_with("//")
        && !trimmed.bytes().any(|byte| byte == b'\\' || byte < 0x20);
    safe.then_some(Cow::Borrowed(trimmed))
}

fn rich_text(relative: UrlRelative<'static>) -> Builder<'static> {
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
    builder.url_relative(relative);
    builder.clean_content_tags(HashSet::from([
        "style", "script", "textarea", "option", "noscript",
    ]));
    builder
}
