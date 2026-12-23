use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{DefaultBodyLimit, Multipart};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, HeaderName,
    X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use correspondence_service::shared::decree::{
    DecreeDecision, DecreeSections, parse_optional_decree_sections, validate_decree_sections,
};
use correspondence_service::shared::hijri::{HIJRI_MONTHS, format_hijri_date};
use correspondence_service::shared::html_sanitizer::{sanitize_html, sanitize_optional_html};
use correspondence_service::shared::upload::{
    MAX_UPLOAD_BYTES, attachment_binary_response, extract_single_file, inline_binary_response,
    validate_archive_upload, validate_image_upload,
};
use jiff::civil::{Date, date};
use platform_core::error::AppError;
use platform_core::storage::StoredObject;
use serde_json::{Value, json};
use tower::ServiceExt;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const ICU_2020_2040_FNV1A_64: u64 = 0xe014_b68d_58ff_f419;

const EXPECTED_HIJRI_MONTHS: [&str; 12] = [
    "Muharram",
    "Safar",
    "Rabiul Awal",
    "Rabiul Akhir",
    "Jumadil Awal",
    "Jumadil Akhir",
    "Rajab",
    "Sya'ban",
    "Ramadhan",
    "Syawal",
    "Dzulqa'dah",
    "Dzulhijjah",
];

const HIJRI_GOLDEN_VECTORS: [((i16, i8, i8), &str); 42] = [
    ((1999, 4, 17), "1 Muharram 1420 H"),
    ((2020, 1, 1), "6 Jumadil Awal 1441 H"),
    ((2020, 2, 29), "5 Rajab 1441 H"),
    ((2020, 4, 24), "1 Ramadhan 1441 H"),
    ((2020, 5, 24), "1 Syawal 1441 H"),
    ((2020, 7, 31), "10 Dzulhijjah 1441 H"),
    ((2020, 8, 20), "1 Muharram 1442 H"),
    ((2021, 8, 9), "1 Muharram 1443 H"),
    ((2022, 7, 30), "1 Muharram 1444 H"),
    ((2023, 7, 19), "1 Muharram 1445 H"),
    ((2024, 2, 29), "19 Sya'ban 1445 H"),
    ((2024, 3, 11), "1 Ramadhan 1445 H"),
    ((2024, 4, 10), "1 Syawal 1445 H"),
    ((2024, 6, 16), "10 Dzulhijjah 1445 H"),
    ((2024, 7, 7), "1 Muharram 1446 H"),
    ((2025, 6, 26), "1 Muharram 1447 H"),
    ((2026, 2, 18), "1 Ramadhan 1447 H"),
    ((2026, 3, 20), "1 Syawal 1447 H"),
    ((2026, 5, 27), "10 Dzulhijjah 1447 H"),
    ((2026, 6, 16), "1 Muharram 1448 H"),
    ((2026, 11, 19), "9 Jumadil Akhir 1448 H"),
    ((2027, 6, 6), "1 Muharram 1449 H"),
    ((2028, 1, 28), "1 Ramadhan 1449 H"),
    ((2028, 2, 26), "1 Syawal 1449 H"),
    ((2028, 2, 29), "4 Syawal 1449 H"),
    ((2028, 5, 5), "10 Dzulhijjah 1449 H"),
    ((2028, 5, 25), "1 Muharram 1450 H"),
    ((2029, 5, 14), "1 Muharram 1451 H"),
    ((2030, 5, 4), "1 Muharram 1452 H"),
    ((2031, 4, 23), "1 Muharram 1453 H"),
    ((2032, 2, 29), "18 Dzulqa'dah 1453 H"),
    ((2032, 4, 11), "1 Muharram 1454 H"),
    ((2033, 4, 1), "1 Muharram 1455 H"),
    ((2034, 3, 22), "1 Muharram 1456 H"),
    ((2035, 3, 11), "1 Muharram 1457 H"),
    ((2036, 2, 29), "1 Muharram 1458 H"),
    ((2037, 2, 17), "1 Muharram 1459 H"),
    ((2038, 2, 6), "1 Muharram 1460 H"),
    ((2039, 1, 26), "1 Muharram 1461 H"),
    ((2040, 1, 15), "1 Muharram 1462 H"),
    ((2040, 12, 31), "26 Dzulhijjah 1462 H"),
    ((2058, 6, 21), "29 Dzulhijjah 1480 H"),
];

async fn error_status_and_code(
    err: AppError,
) -> Result<(StatusCode, Option<String>), Box<dyn std::error::Error>> {
    let resp = err.into_response();
    let status = resp.status();
    let raw = to_bytes(resp.into_body(), usize::MAX).await?;
    let json: Value = serde_json::from_slice(&raw)?;
    let code = json.get("code").and_then(Value::as_str).map(str::to_owned);
    Ok((status, code))
}

fn fnv1a_update(mut hash: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn header_str(resp: &Response, name: HeaderName) -> Option<&str> {
    resp.headers().get(name).and_then(|v| v.to_str().ok())
}

fn assert_sanitizer_xss_vectors() {
    assert_eq!(sanitize_html(""), "");
    assert_eq!(sanitize_optional_html(None), None);
    assert_eq!(
        sanitize_optional_html(Some("<p>Halo</p>")),
        Some("<p>Halo</p>".to_owned())
    );

    let img_xss = sanitize_html(r#"<img src="https://x.test/a.jpg" alt="a" onerror="alert(1)" />"#);
    assert!(!img_xss.contains("onerror"));
    assert!(img_xss.contains(r#"src="https://x.test/a.jpg""#));
    assert!(img_xss.contains(r#"alt="a""#));

    let js_link = sanitize_html(r#"<a href="javascript:alert(1)">klik</a>"#);
    assert!(!js_link.contains("javascript:"));
    assert!(js_link.contains("klik"));

    let js_img = sanitize_html(r#"<img src="javascript:alert(1)" alt="x" />"#);
    assert!(!js_img.contains("javascript:"));

    let data_img = sanitize_html(r#"<img src="data:text/html;base64,PHNjcmlwdD4=" alt="x" />"#);
    assert!(!data_img.contains("data:"));

    let rel_link = sanitize_html(r#"<a href="/internal">rel</a><img src="/a.png" alt="r">"#);
    assert!(!rel_link.contains(r#"href="/internal""#));
    assert!(!rel_link.contains(r#"src="/a.png""#));
}

fn assert_sanitizer_dangerous_tags() {
    let iframe = sanitize_html(
        r#"<iframe src="https://evil.test"></iframe><object data="x"></object><p>sisa</p>"#,
    );
    assert!(!iframe.contains("<iframe"));
    assert!(!iframe.contains("<object"));
    assert!(iframe.contains("<p>sisa</p>"));

    let style_tag = sanitize_html("<style>body{display:none}</style><p>konten</p>");
    assert!(!style_tag.contains("display:none"));
    assert!(style_tag.contains("<p>konten</p>"));

    let non_text = sanitize_html(
        "<textarea>rahasia</textarea><option>opsi</option><noscript>ns</noscript><p>ok</p>",
    );
    assert!(!non_text.contains("rahasia"));
    assert!(!non_text.contains("opsi"));
    assert!(!non_text.contains("ns"));
    assert!(non_text.contains("<p>ok</p>"));
}

fn assert_sanitizer_attrs_and_quotes() {
    let nested = sanitize_html(r#"<div><p>Aman <script>alert("xss")</script>lagi</p></div>"#);
    assert!(!nested.contains("<script"));
    assert!(!nested.contains("alert"));
    assert!(nested.contains("Aman"));
    assert!(nested.contains("lagi"));

    let quoted =
        sanitize_html(r#"<a href="https://x.test" title="&quot;onmouseover=&quot;alert(1)">t</a>"#);
    assert!(quoted.contains("&quot;"));
    assert!(!quoted.contains(r#"" onmouseover="#));
    assert!(!quoted.contains(r#""onmouseover="#));

    let stripped_attrs =
        sanitize_html(r#"<p class="lead" style="color:red" lang="id" title="x">teks</p>"#);
    assert_eq!(stripped_attrs, "<p>teks</p>");
}

fn assert_sanitizer_formatting() {
    let headings = "<h2>Judul 2</h2><h3>Judul 3</h3><h4>Judul 4</h4>";
    assert_eq!(sanitize_html(headings), headings);

    let h1 = sanitize_html("<h1>Judul Utama</h1>");
    assert!(!h1.contains("<h1"));
    assert!(h1.contains("Judul Utama"));

    let fmt = "<p><strong>Tebal</strong> <b>B</b> <em>Miring</em> <i>I</i> <u>Garis</u> <s>Coret</s><br></p><hr>";
    assert_eq!(sanitize_html(fmt), fmt);

    let lists =
        "<ul><li>Satu</li><li>Dua</li></ul><ol><li>Tiga</li></ol><blockquote>Kutipan</blockquote>";
    assert_eq!(sanitize_html(lists), lists);

    let fig = r#"<figure><img src="https://mts241.test/a.webp" alt="Foto kegiatan" width="100" height="50"><figcaption>Ket</figcaption></figure>"#;
    assert_eq!(sanitize_html(fig), fig);

    let table = r#"<table><thead><tr><th colspan="2">Header</th></tr></thead><tbody><tr><td rowspan="2">Data</td></tr></tbody></table>"#;
    assert_eq!(sanitize_html(table), table);
}

fn assert_sanitizer_links_and_idempotency() {
    let link = sanitize_html(
        r#"<a href="https://x.test" target="_blank" title="info" rel="opener">t</a>"#,
    );
    assert!(link.contains(r#"href="https://x.test""#));
    assert!(link.contains(r#"target="_blank""#));
    assert!(link.contains(r#"title="info""#));
    assert!(link.contains(r#"rel="noopener noreferrer""#));

    let mailto = sanitize_html(r#"<a href="mailto:info@mts241.test">email</a>"#);
    assert!(mailto.contains("mailto:info@mts241.test"));
    assert!(mailto.contains(r#"rel="noopener noreferrer""#));

    let once =
        sanitize_html(r#"<p>Halo</p><script>alert(1)</script><a href="https://x.test">t</a>"#);
    assert!(once.contains("<p>Halo</p>"));
    assert!(!once.contains("<script"));
    assert!(once.contains(r#"<a href="https://x.test""#));
    assert_eq!(sanitize_html(&once), once);
}

#[test]
fn html_sanitizer_matches_legacy_allowlist_and_blocks_xss() {
    assert_sanitizer_xss_vectors();
    assert_sanitizer_dangerous_tags();
    assert_sanitizer_attrs_and_quotes();
    assert_sanitizer_formatting();
    assert_sanitizer_links_and_idempotency();
}

#[test]
fn hijri_matches_icu_umalqura_2020_to_2040() -> TestResult {
    assert_eq!(HIJRI_MONTHS, EXPECTED_HIJRI_MONTHS);

    for ((year, month, day), expected) in HIJRI_GOLDEN_VECTORS {
        let current = Date::new(year, month, day)?;
        assert_eq!(
            format_hijri_date(current).as_deref(),
            Some(expected),
            "mismatch for {current}"
        );
    }

    let mut cur = date(2020, 1, 1);
    let end = date(2040, 12, 31);
    let mut days = 0_usize;
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    while cur <= end {
        let formatted = format_hijri_date(cur).ok_or("missing hijri in 2020..=2040")?;
        let line = format!("{cur}={formatted}\n");
        hash = fnv1a_update(hash, line.as_bytes());
        days += 1;
        cur = cur.tomorrow()?;
    }
    assert_eq!(days, 7_671);
    assert_eq!(hash, ICU_2020_2040_FNV1A_64);

    for (y, m, d) in [
        (1990_i16, 1_i8, 1_i8),
        (1999, 4, 16),
        (2058, 6, 22),
        (2090, 1, 1),
    ] {
        let out_of_range = Date::new(y, m, d)?;
        assert_eq!(format_hijri_date(out_of_range), None);
    }
    Ok(())
}

fn valid_decree() -> DecreeSections {
    DecreeSections {
        header_title: "  SURAT KEPUTUSAN KEPALA MADRASAH  ".to_owned(),
        about_title: "  PEMBENTUKAN PANITIA  ".to_owned(),
        considering: vec!["  Bahwa perlu dibentuk panitia.  ".to_owned()],
        recalling: vec!["  Undang-Undang Sisdiknas.  ".to_owned()],
        noticing: vec!["  Hasil rapat dewan guru.  ".to_owned()],
        decisions: vec![DecreeDecision {
            ordinal: "  KESATU  ".to_owned(),
            content: "  Menetapkan susunan panitia.  ".to_owned(),
        }],
        copies: vec!["  Arsip  ".to_owned()],
    }
}

async fn assert_decree_invalid(input: &DecreeSections, expected: &str) -> TestResult {
    let err = validate_decree_sections(input)
        .err()
        .ok_or("expected decree validation error")?;
    let (status, code) = error_status_and_code(err).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(code.as_deref(), Some(expected));
    Ok(())
}

async fn assert_decree_invalid_cases() -> TestResult {
    let mut cases = Vec::new();
    let mut blank_header = valid_decree();
    "   ".clone_into(&mut blank_header.header_title);
    cases.push((blank_header, "FIELD_REQUIRED"));

    let mut long_header = valid_decree();
    long_header.header_title = "h".repeat(256);
    cases.push((long_header, "FIELD_TOO_LONG"));

    let mut long_about = valid_decree();
    long_about.about_title = "a".repeat(501);
    cases.push((long_about, "FIELD_TOO_LONG"));

    let mut no_decisions = valid_decree();
    no_decisions.decisions.clear();
    cases.push((no_decisions, "DECREE_DECISION_REQUIRED"));

    let mut long_ordinal = valid_decree();
    long_ordinal.decisions[0].ordinal = "o".repeat(61);
    cases.push((long_ordinal, "FIELD_TOO_LONG"));

    let mut long_content = valid_decree();
    long_content.decisions[0].content = "x".repeat(4001);
    cases.push((long_content, "FIELD_TOO_LONG"));

    let mut bad_copy = valid_decree();
    bad_copy.copies = vec!["c".repeat(301)];
    cases.push((bad_copy, "FIELD_TOO_LONG"));

    let mut bad_clause = valid_decree();
    bad_clause.considering = vec!["   ".to_owned()];
    cases.push((bad_clause, "FIELD_REQUIRED"));

    let mut long_recalling = valid_decree();
    long_recalling.recalling = vec!["r".repeat(2001)];
    cases.push((long_recalling, "FIELD_TOO_LONG"));

    for (case, expected) in &cases {
        assert_decree_invalid(case, expected).await?;
    }
    Ok(())
}

#[tokio::test]
async fn decree_sections_validation_and_jsonb_null_handling() -> TestResult {
    let trimmed = validate_decree_sections(&valid_decree())?;
    assert_eq!(trimmed.header_title, "SURAT KEPUTUSAN KEPALA MADRASAH");
    assert_eq!(trimmed.about_title, "PEMBENTUKAN PANITIA");
    assert_eq!(trimmed.considering, vec!["Bahwa perlu dibentuk panitia."]);
    assert_eq!(trimmed.decisions[0].ordinal, "KESATU");
    assert_eq!(trimmed.copies, vec!["Arsip"]);

    let mut exact_max = valid_decree();
    exact_max.header_title = "h".repeat(255);
    assert_eq!(
        validate_decree_sections(&exact_max)?.header_title.len(),
        255
    );

    let minimal_json = json!({
        "headerTitle": "SURAT KEPUTUSAN",
        "aboutTitle": "PENETAPAN",
        "decisions": [{ "ordinal": "KESATU", "content": "Isi keputusan." }]
    });
    let parsed = parse_optional_decree_sections(Some(minimal_json))?.ok_or("expected Some")?;
    let empty: Vec<String> = Vec::new();
    assert_eq!(parsed.considering, empty);
    assert_eq!(parsed.recalling, empty);
    assert_eq!(parsed.noticing, empty);
    assert_eq!(parsed.copies, empty);
    assert_eq!(parse_optional_decree_sections(None)?, None);
    assert_eq!(parse_optional_decree_sections(Some(Value::Null))?, None);

    let corrupt = parse_optional_decree_sections(Some(json!({ "headerTitle": 123 })))
        .err()
        .ok_or("expected internal error on corrupt jsonb")?;
    assert_eq!(corrupt.status_code(), StatusCode::INTERNAL_SERVER_ERROR);

    assert_decree_invalid_cases().await?;
    Ok(())
}

async fn assert_upload_err(
    result: Result<platform_core::storage::ValidatedUpload, AppError>,
    expected_code: &str,
) -> TestResult {
    let err = result.err().ok_or("expected upload error")?;
    let expected_status = match expected_code {
        "FILE_TOO_LARGE" => StatusCode::PAYLOAD_TOO_LARGE,
        _ => StatusCode::BAD_REQUEST,
    };
    let (status, code) = error_status_and_code(err).await?;
    assert_eq!(status, expected_status);
    assert_eq!(code.as_deref(), Some(expected_code));
    Ok(())
}

async fn assert_upload_valid_and_size_limits() -> TestResult {
    assert_eq!(MAX_UPLOAD_BYTES, 5 * 1024 * 1024);

    let mut png_max = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    png_max.resize(MAX_UPLOAD_BYTES, 0);
    assert_eq!(
        validate_image_upload("logo.png", png_max.clone())?.mime_type,
        "image/png"
    );
    assert_eq!(
        validate_archive_upload("scan.png", png_max.clone())?.mime_type,
        "image/png"
    );

    png_max.push(0);
    let image = validate_image_upload("big.png", png_max.clone());
    assert_upload_err(image, "FILE_TOO_LARGE").await?;
    let archive = validate_archive_upload("big.png", png_max);
    assert_upload_err(archive, "FILE_TOO_LARGE").await?;

    assert_eq!(
        validate_image_upload("a.jpg", vec![0xFF, 0xD8, 0xFF, 0xE0])?.mime_type,
        "image/jpeg"
    );
    assert_eq!(
        validate_image_upload("a.webp", b"RIFF\x24\x00\x00\x00WEBPVP8 ".to_vec())?.mime_type,
        "image/webp"
    );

    let mut pdf_max = b"%PDF-1.7\n".to_vec();
    pdf_max.resize(MAX_UPLOAD_BYTES, 0);
    assert_eq!(
        validate_archive_upload("arsip.pdf", pdf_max.clone())?.mime_type,
        "application/pdf"
    );
    assert_upload_err(
        validate_image_upload("arsip.pdf", pdf_max),
        "INVALID_FILE_TYPE",
    )
    .await?;
    Ok(())
}

async fn assert_upload_rejected_types() -> TestResult {
    assert_upload_err(validate_image_upload("empty.png", Vec::new()), "EMPTY_FILE").await?;
    assert_upload_err(
        validate_archive_upload("empty.pdf", Vec::new()),
        "EMPTY_FILE",
    )
    .await?;

    let mut docx = b"PK\x03\x04[Content_Types].xmlword/document.xml".to_vec();
    docx.extend_from_slice(&[0x50, 0x4B, 0x05, 0x06, 0x00, 0x00]);
    assert_upload_err(
        validate_archive_upload("surat.docx", docx),
        "INVALID_FILE_TYPE",
    )
    .await?;

    let mut xlsx = b"PK\x03\x04[Content_Types].xmlxl/workbook.xml".to_vec();
    xlsx.extend_from_slice(&[0x50, 0x4B, 0x05, 0x06, 0x00, 0x00]);
    assert_upload_err(
        validate_archive_upload("rekap.xlsx", xlsx),
        "INVALID_FILE_TYPE",
    )
    .await?;

    let spoofed = b"<html><script>alert(1)</script></html>".to_vec();
    assert_upload_err(
        validate_image_upload("fake.jpg", spoofed.clone()),
        "INVALID_FILE_TYPE",
    )
    .await?;
    assert_upload_err(
        validate_archive_upload("fake.pdf", spoofed),
        "INVALID_FILE_TYPE",
    )
    .await?;
    Ok(())
}

async fn post_multipart(
    app: Router,
    boundary: &str,
    body: String,
) -> Result<(StatusCode, Vec<u8>), Box<dyn std::error::Error>> {
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/upload")
                .header(
                    CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body))?,
        )
        .await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?.to_vec();
    Ok((status, bytes))
}

async fn assert_multipart_extraction() -> TestResult {
    async fn echo_upload(multipart: Multipart) -> Result<String, AppError> {
        let (name, bytes) = extract_single_file(multipart).await?;
        Ok(format!("{name}:{}", bytes.len()))
    }

    let app = Router::new().route("/upload", post(echo_upload));
    let b = "BOUNDARY123";
    let ok_body = format!(
        "--{b}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"kop.png\"\r\nContent-Type: image/png\r\n\r\nPNGDATA\r\n--{b}--\r\n"
    );
    let (status, raw) = post_multipart(app.clone(), b, ok_body).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(raw, b"kop.png:7");

    let missing_body = format!(
        "--{b}\r\nContent-Disposition: form-data; name=\"other\"\r\n\r\nval\r\n--{b}--\r\n"
    );
    let (missing_status, missing_raw) = post_multipart(app.clone(), b, missing_body).await?;
    assert_eq!(missing_status, StatusCode::BAD_REQUEST);
    let missing_json: Value = serde_json::from_slice(&missing_raw)?;
    assert_eq!(missing_json["code"], "EMPTY_FILE");

    let (bad_status, bad_raw) = post_multipart(app, b, "not-multipart".to_owned()).await?;
    assert_eq!(bad_status, StatusCode::BAD_REQUEST);
    let bad_json: Value = serde_json::from_slice(&bad_raw)?;
    assert_eq!(bad_json["code"], "INVALID_MULTIPART");

    let tiny_app = Router::new()
        .route("/upload", post(echo_upload))
        .layer(DefaultBodyLimit::max(32));
    let big_body = format!(
        "--{b}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"big.png\"\r\n\r\n{}\r\n--{b}--\r\n",
        "A".repeat(128)
    );
    let (big_status, big_raw) = post_multipart(tiny_app, b, big_body).await?;
    assert_eq!(big_status, StatusCode::PAYLOAD_TOO_LARGE);
    let big_json: Value = serde_json::from_slice(&big_raw)?;
    assert_eq!(big_json["code"], "FILE_TOO_LARGE");
    Ok(())
}

async fn assert_inline_binary_response() -> TestResult {
    let inline = inline_binary_response(StoredObject {
        bytes: vec![1, 2, 3, 4],
        content_type: "image/png".to_owned(),
    });
    assert_eq!(inline.status(), StatusCode::OK);
    assert_eq!(header_str(&inline, CONTENT_TYPE), Some("image/png"));
    assert_eq!(header_str(&inline, CONTENT_LENGTH), Some("4"));
    assert_eq!(header_str(&inline, X_CONTENT_TYPE_OPTIONS), Some("nosniff"));
    assert_eq!(
        header_str(&inline, CACHE_CONTROL),
        Some("private, no-store")
    );
    assert!(inline.headers().get(CONTENT_DISPOSITION).is_none());
    assert_eq!(
        to_bytes(inline.into_body(), usize::MAX).await?,
        vec![1, 2, 3, 4]
    );
    Ok(())
}

async fn assert_attachment_binary_response() -> TestResult {
    let attach = attachment_binary_response(
        StoredObject {
            bytes: b"%PDF-1.7".to_vec(),
            content_type: "application/pdf".to_owned(),
        },
        "../../dir/surat \"resmi\"\r\nX-Evil: 1.pdf",
    );
    assert_eq!(attach.status(), StatusCode::OK);
    assert_eq!(header_str(&attach, CONTENT_TYPE), Some("application/pdf"));
    assert_eq!(header_str(&attach, CONTENT_LENGTH), Some("8"));
    assert_eq!(header_str(&attach, X_CONTENT_TYPE_OPTIONS), Some("nosniff"));
    assert_eq!(
        header_str(&attach, CACHE_CONTROL),
        Some("private, no-store")
    );
    let disp = header_str(&attach, CONTENT_DISPOSITION).ok_or("missing Content-Disposition")?;
    assert!(disp.starts_with("attachment; filename=\""));
    assert!(!disp.contains('\r'));
    assert!(!disp.contains('\n'));
    assert!(!disp.contains(".."));
    assert!(!disp.contains('/'));
    assert_eq!(
        to_bytes(attach.into_body(), usize::MAX).await?,
        b"%PDF-1.7".as_slice()
    );

    let fallback = attachment_binary_response(
        StoredObject {
            bytes: vec![9],
            content_type: "application/pdf".to_owned(),
        },
        "../../\r\n\"\"",
    );
    assert_eq!(
        header_str(&fallback, CONTENT_DISPOSITION),
        Some("attachment; filename=\"download\"")
    );
    Ok(())
}

#[tokio::test]
async fn upload_guard_enforces_5mb_and_rejects_docx_xlsx_and_spoofed_html() -> TestResult {
    assert_upload_valid_and_size_limits().await?;
    assert_upload_rejected_types().await?;
    assert_multipart_extraction().await?;
    assert_inline_binary_response().await?;
    assert_attachment_binary_response().await?;
    Ok(())
}
