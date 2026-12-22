use platform_core::html::{LinkPolicy, sanitize_rich_text};

pub fn sanitize_html(dirty: &str) -> String {
    sanitize_rich_text(dirty, LinkPolicy::AbsoluteOnly)
}

pub fn sanitize_optional_html(dirty: Option<&str>) -> Option<String> {
    dirty.map(sanitize_html)
}
