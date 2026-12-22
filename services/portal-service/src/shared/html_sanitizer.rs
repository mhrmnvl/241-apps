use platform_core::html::{LinkPolicy, sanitize_rich_text};

pub fn sanitize_html(dirty: &str) -> String {
    sanitize_rich_text(dirty, LinkPolicy::AllowRootRelative)
}
