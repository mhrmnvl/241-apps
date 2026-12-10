use std::fmt::Write;

use super::domain::{DEFAULT_SITE_NAME, PageMetaDto, PageMetaType, SitemapEntryDto};

const META_START_MARKER: &str = "<!-- speckit:meta:start -->";
const META_END_MARKER: &str = "<!-- speckit:meta:end -->";

pub(crate) fn escape_xml(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

pub(crate) fn escape_html_attr(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            other => out.push(other),
        }
    }
    out
}

pub(crate) fn build_sitemap_xml(base_url: &str, entries: &[SitemapEntryDto]) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for entry in entries {
        let loc = escape_xml(&format!("{base_url}{}", entry.path));
        let lastmod = escape_xml(&entry.last_modified.to_rfc3339());
        let _ = writeln!(
            xml,
            "  <url><loc>{loc}</loc><lastmod>{lastmod}</lastmod></url>"
        );
    }
    xml.push_str("</urlset>\n");
    xml
}

pub(crate) fn build_robots_txt(base_url: &str) -> String {
    format!(
        "User-agent: *\nAllow: /\nDisallow: /admin/\nDisallow: /login\n\nSitemap: {base_url}/sitemap.xml\n"
    )
}

fn build_meta_tags(meta: &PageMetaDto) -> String {
    let title = escape_html_attr(&meta.title);
    let description = escape_html_attr(&meta.description);
    let site_name = escape_html_attr(DEFAULT_SITE_NAME);
    let og_type = match meta.meta_type {
        PageMetaType::Website => "website",
        PageMetaType::Article => "article",
    };
    let mut lines = vec![
        format!("<title>{title}</title>"),
        format!("<meta name=\"description\" content=\"{description}\">"),
        format!("<meta property=\"og:site_name\" content=\"{site_name}\">"),
        format!("<meta property=\"og:title\" content=\"{title}\">"),
        format!("<meta property=\"og:description\" content=\"{description}\">"),
        format!("<meta property=\"og:type\" content=\"{og_type}\">"),
    ];
    if !meta.canonical_url.is_empty() {
        let canonical = escape_html_attr(&meta.canonical_url);
        lines.push(format!(
            "<meta property=\"og:url\" content=\"{canonical}\">"
        ));
        lines.push(format!("<link rel=\"canonical\" href=\"{canonical}\">"));
    }
    if let Some(image_url) = &meta.image_url {
        let img = escape_html_attr(image_url);
        lines.push(format!("<meta property=\"og:image\" content=\"{img}\">"));
        lines.push("<meta property=\"og:image:width\" content=\"1200\">".to_owned());
        lines.push("<meta property=\"og:image:height\" content=\"630\">".to_owned());
        lines.push("<meta name=\"twitter:card\" content=\"summary_large_image\">".to_owned());
    } else {
        lines.push("<meta name=\"twitter:card\" content=\"summary\">".to_owned());
    }
    if let Some(published_at) = meta.published_at {
        let ts = escape_html_attr(&published_at.to_rfc3339());
        lines.push(format!(
            "<meta property=\"article:published_time\" content=\"{ts}\">"
        ));
    }
    lines.join("\n")
}

pub(crate) fn inject_meta_html(template: &str, meta: &PageMetaDto) -> String {
    let tags = build_meta_tags(meta);
    let block = format!("{META_START_MARKER}\n{tags}\n{META_END_MARKER}");
    if let (Some(start), Some(end)) = (
        template.find(META_START_MARKER),
        template.find(META_END_MARKER),
    ) && start < end
    {
        let tail_start = end + META_END_MARKER.len();
        let mut out = String::with_capacity(template.len() + block.len());
        if let Some(head) = template.get(..start) {
            out.push_str(head);
        }
        out.push_str(&block);
        if let Some(tail) = template.get(tail_start..) {
            out.push_str(tail);
        }
        return out;
    }
    if let Some(head_end) = template.find("</head>") {
        let mut out = String::with_capacity(template.len() + block.len() + 1);
        if let Some(head) = template.get(..head_end) {
            out.push_str(head);
        }
        out.push_str(&block);
        out.push('\n');
        if let Some(tail) = template.get(head_end..) {
            out.push_str(tail);
        }
        return out;
    }
    template.to_owned()
}
