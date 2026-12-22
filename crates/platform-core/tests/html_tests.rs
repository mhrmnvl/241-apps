#![cfg(feature = "html")]

use platform_core::html::{LinkPolicy, sanitize_rich_text};

#[test]
fn strips_scripts_handlers_and_unsafe_links() {
    let dirty =
        r#"<p onclick="x()">Halo<script>alert(1)</script></p><a href="javascript:alert(1)">a</a>"#;
    for policy in [LinkPolicy::AbsoluteOnly, LinkPolicy::AllowRootRelative] {
        let clean = sanitize_rich_text(dirty, policy);
        assert_eq!(clean, r#"<p>Halo</p><a rel="noopener noreferrer">a</a>"#);
        let external = sanitize_rich_text(r#"<a href="//evil.test/x">b</a>"#, policy);
        assert!(!external.contains("evil.test"), "{external}");
    }
}

#[test]
fn root_relative_links_depend_on_the_policy() {
    let link = r#"<a href="/berita">b</a>"#;
    assert!(!sanitize_rich_text(link, LinkPolicy::AbsoluteOnly).contains("/berita"));
    assert!(sanitize_rich_text(link, LinkPolicy::AllowRootRelative).contains(r#"href="/berita""#));
}
