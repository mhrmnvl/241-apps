use std::collections::HashMap;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Multipart;
use axum::http::header::{CACHE_CONTROL, CONTENT_LENGTH, CONTENT_TYPE, X_CONTENT_TYPE_OPTIONS};
use axum::http::{Request, StatusCode};
use axum::response::IntoResponse;
use axum::routing::post;
use chrono::{TimeZone, Utc};
use platform_core::config::ConfigError;
use platform_core::error::AppError;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use portal_service::config::{DEFAULT_PORT, PortalConfig};
use portal_service::shared::error::{FileUsageReference, PortalHttpError};
use portal_service::shared::html_sanitizer::sanitize_html;
use portal_service::shared::public_cache::PublicCache;
use portal_service::shared::s3_presign::presign_get_url;
use portal_service::shared::slug::{to_plain_summary, to_slug, to_unique_slug};
use portal_service::shared::upload::{
    MAX_UPLOAD_BODY_BYTES, MAX_UPLOAD_BYTES, build_storage_key, extract_single_file,
    inline_image_response, sanitize_image_mime, validate_portal_upload,
};
use portal_service::shared::visibility::{
    AppKey, ContentStatus, MediaUsageKind, MediaVariant, PUBLIC_MEDIA_PATH, PostType,
    advisory_lock_key, extract_editorial_file_ids, extract_media_ids,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

async fn assert_seed_counts(pool: &PgPool) -> TestResult {
    let cat_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM portal_post_categories")
        .fetch_one(pool)
        .await?;
    let sec_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM portal_homepage_sections")
        .fetch_one(pool)
        .await?;
    let nav_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM portal_nav_items")
        .fetch_one(pool)
        .await?;
    assert_eq!(cat_count, 4);
    assert_eq!(sec_count, 4);
    assert_eq!(nav_count, 5);
    Ok(())
}

async fn re_run_idempotent_seeds(pool: &PgPool) -> TestResult {
    sqlx::query(
        "INSERT INTO portal_post_categories (name, slug, display_order)
         VALUES ('Kegiatan', 'kegiatan', 1), ('Prestasi', 'prestasi', 2)
         ON CONFLICT (slug) WHERE deleted_at IS NULL DO NOTHING",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO portal_homepage_sections (key, item_count, display_order)
         VALUES ('berita', 3, 1), ('galeri', 6, 4)
         ON CONFLICT (key) DO NOTHING",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO portal_nav_items (label, route_key, display_order)
         SELECT 'Extra', 'extra', 99
         WHERE NOT EXISTS (SELECT 1 FROM portal_nav_items)",
    )
    .execute(pool)
    .await?;
    assert_seed_counts(pool).await
}

async fn assert_post_and_agenda_checks(pool: &PgPool) -> TestResult {
    let author_id = Uuid::new_v4();
    let bad_post = sqlx::query(
        "INSERT INTO portal_posts (type, title, slug, summary, body, author_id)
         VALUES ('LAINNYA', 'T', 't', 'S', 'B', $1)",
    )
    .bind(author_id)
    .execute(pool)
    .await;
    assert!(bad_post.is_err());

    let start = Utc::now();
    let bad_agenda = sqlx::query(
        "INSERT INTO portal_agenda_entries
         (title, slug, description, start_time, end_time, location, author_id)
         VALUES ('A', 'a', 'D', $1, $2, 'Aula', $3)",
    )
    .bind(start)
    .bind(start)
    .bind(author_id)
    .execute(pool)
    .await;
    assert!(bad_agenda.is_err());

    let bad_sec = sqlx::query(
        "INSERT INTO portal_homepage_sections (key, item_count, display_order)
         VALUES ('bad', 13, 9)",
    )
    .execute(pool)
    .await;
    assert!(bad_sec.is_err());
    Ok(())
}

async fn assert_nav_destination_checks(pool: &PgPool) -> TestResult {
    let nav_zero = sqlx::query("INSERT INTO portal_nav_items (label) VALUES ('Zero')")
        .execute(pool)
        .await;
    assert!(nav_zero.is_err());

    let nav_two = sqlx::query(
        "INSERT INTO portal_nav_items (label, route_key, external_url)
         VALUES ('Two', 'berita', 'https://example.com')",
    )
    .execute(pool)
    .await;
    assert!(nav_two.is_err());
    Ok(())
}

async fn assert_nav_and_media_usage_checks(pool: &PgPool) -> TestResult {
    assert_nav_destination_checks(pool).await?;
    let file_id: Uuid = sqlx::query_scalar(
        "INSERT INTO files (filename, original_name, mime_type, size_bytes, storage_key)
         VALUES ('a.jpg', 'a.jpg', 'image/jpeg', 100, 'portal/files/Umum/a.jpg')
         RETURNING id",
    )
    .fetch_one(pool)
    .await?;

    let zero_owner =
        sqlx::query("INSERT INTO portal_media_usages (file_id, kind) VALUES ($1, 'BODY')")
            .bind(file_id)
            .execute(pool)
            .await;
    assert!(zero_owner.is_err());

    let author_id = Uuid::new_v4();
    let post_id: Uuid = sqlx::query_scalar(
        "INSERT INTO portal_posts (type, title, slug, summary, body, author_id)
         VALUES ('BERITA', 'T', 'slug-1', 'S', 'B', $1)
         RETURNING id",
    )
    .bind(author_id)
    .fetch_one(pool)
    .await?;
    let page_id: Uuid = sqlx::query_scalar(
        "INSERT INTO portal_pages (title, slug, body, author_id)
         VALUES ('P', 'page-1', 'B', $1)
         RETURNING id",
    )
    .bind(author_id)
    .fetch_one(pool)
    .await?;

    let two_owners = sqlx::query(
        "INSERT INTO portal_media_usages (file_id, kind, post_id, page_id)
         VALUES ($1, 'BODY', $2, $3)",
    )
    .bind(file_id)
    .bind(post_id)
    .bind(page_id)
    .execute(pool)
    .await;
    assert!(two_owners.is_err());
    Ok(())
}

async fn assert_category_partial_unique_index(pool: &PgPool) -> TestResult {
    let dup_active = sqlx::query(
        "INSERT INTO portal_post_categories (name, slug, display_order)
         VALUES ('Kegiatan Baru', 'kegiatan', 9)",
    )
    .execute(pool)
    .await;
    assert!(dup_active.is_err());

    sqlx::query("UPDATE portal_post_categories SET deleted_at = NOW() WHERE slug = 'kegiatan'")
        .execute(pool)
        .await?;

    sqlx::query(
        "INSERT INTO portal_post_categories (name, slug, display_order)
         VALUES ('Kegiatan Reborn', 'kegiatan', 1)",
    )
    .execute(pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn schema_applies_seeds_idempotently_and_enforces_checks(pool: PgPool) -> TestResult {
    assert_seed_counts(&pool).await?;
    re_run_idempotent_seeds(&pool).await?;
    assert_post_and_agenda_checks(&pool).await?;
    assert_nav_and_media_usage_checks(&pool).await?;
    assert_category_partial_unique_index(&pool).await?;
    Ok(())
}

#[test]
fn html_sanitizer_preserves_single_slash_media_and_strips_xss() {
    let dirty = concat!(
        r#"<p>Halo <a href="/berita/uji">Berita</a> dan "#,
        r#"<a href="https://example.com" target="_blank">Web</a></p>"#,
        r#"<img src="/portal/public/media/11111111-1111-4111-8111-111111111111" alt="ok">"#,
        r#"<img src="//evil.com/x.png" alt="proto">"#,
        r#"<img src="/\evil.com/y.png" alt="bs">"#,
        r#"<a href="foo/bar">rel</a>"#,
        r#"<a href="javascript:alert(1)">js</a>"#,
        r#"<img src="data:text/html,x" alt="data">"#,
        r#"<script>bad()</script><style>body{display:none}</style>"#
    );
    let clean = sanitize_html(dirty);
    assert!(clean.contains(r#"src="/portal/public/media/11111111-1111-4111-8111-111111111111""#));
    assert!(clean.contains(r#"href="/berita/uji""#));
    assert!(clean.contains(r#"href="https://example.com""#));
    assert!(clean.contains(r#"rel="noopener noreferrer""#));
    assert!(!clean.contains("//evil.com"));
    assert!(!clean.contains("evil.com"));
    assert!(!clean.contains("foo/bar"));
    assert!(!clean.contains("javascript:"));
    assert!(!clean.contains("data:text/html"));
    assert!(!clean.contains("<script"));
    assert!(!clean.contains("bad()"));
    assert!(!clean.contains("<style"));
}

#[test]
fn slug_and_plain_summary_handle_unicode_uniqueness_and_truncation() -> TestResult {
    assert_eq!(to_slug("Café & Résumé — MTs 241!"), "cafe-resume-mts-241");
    assert_eq!(to_slug("Cafe\u{0301} e\u{0302}tre"), "cafe-etre");
    assert_eq!(to_slug("   ---   "), "");

    let long_title = format!("{} {} {}", "kata".repeat(50), "-", "z".repeat(40));
    let long_slug = to_slug(&long_title);
    assert!(long_slug.len() <= 220);
    assert!(!long_slug.ends_with('-'));

    let taken = vec!["berita-uji".to_owned(), "berita-uji-2".to_owned()];
    assert_eq!(to_unique_slug("Berita Uji!", &taken)?, "berita-uji-3");

    let max_base = "a".repeat(220);
    let max_taken = vec![max_base.clone()];
    let unique_max = to_unique_slug(&max_base, &max_taken)?;
    assert_eq!(unique_max.len(), 220);
    assert!(unique_max.ends_with("-2"));

    let empty_err = to_unique_slug("!!!", &[])
        .err()
        .ok_or("expected empty slug error")?;
    assert_eq!(empty_err.status_code(), StatusCode::BAD_REQUEST);

    assert_eq!(to_plain_summary(None, 160), "");
    assert_eq!(
        to_plain_summary(Some("<p>Satu</p><p>Dua&nbsp;&nbsp;tiga empat lima</p>"), 15),
        "Satu Dua tiga…"
    );
    assert_eq!(
        to_plain_summary(Some("<p>Pendek&nbsp;saja</p>"), 40),
        "Pendek saja"
    );
    Ok(())
}

fn assert_presign_query_fields(url: &str) -> TestResult {
    let parsed = reqwest::Url::parse(url)?;
    let query: HashMap<String, String> = parsed.query_pairs().into_owned().collect();
    assert_eq!(
        query.get("X-Amz-Algorithm").map(String::as_str),
        Some("AWS4-HMAC-SHA256")
    );
    assert_eq!(
        query.get("X-Amz-Credential").map(String::as_str),
        Some("ak/20130524/ap-southeast-1/s3/aws4_request")
    );
    assert_eq!(
        query.get("X-Amz-Date").map(String::as_str),
        Some("20130524T000000Z")
    );
    assert_eq!(query.get("X-Amz-Expires").map(String::as_str), Some("1"));
    assert_eq!(
        query.get("X-Amz-SignedHeaders").map(String::as_str),
        Some("host")
    );
    assert_eq!(query.get("X-Amz-Signature").map(String::len), Some(64));
    Ok(())
}

fn assert_aws_sigv4_ref_vector(ref_ts: chrono::DateTime<Utc>) -> TestResult {
    let aws_ref = presign_get_url(
        "https://examplebucket.s3.amazonaws.com",
        "us-east-1",
        "",
        "AKIAIOSFODNN7EXAMPLE",
        "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
        "test.txt",
        86_400,
        ref_ts,
    )?;
    assert!(aws_ref.contains(
        "X-Amz-Signature=aeeed9bbccd4d02ee5c0109b86d86835f995330da4c265957d157751f604d404"
    ));
    Ok(())
}

#[test]
fn s3_presign_matches_sigv4_query_format_and_respects_public_endpoint() -> TestResult {
    let ref_ts = Utc
        .with_ymd_and_hms(2013, 5, 24, 0, 0, 0)
        .single()
        .ok_or("invalid ref timestamp")?;
    assert_aws_sigv4_ref_vector(ref_ts)?;

    let url = presign_get_url(
        "https://cdn.mts241.sch.id:8443/",
        "ap-southeast-1",
        "portal-bucket",
        "ak",
        "sk",
        "portal/files/Foto Kegiatan/file 1+2.jpg",
        0,
        ref_ts,
    )?;
    let url_repeat = presign_get_url(
        "https://cdn.mts241.sch.id:8443/",
        "ap-southeast-1",
        "portal-bucket",
        "ak",
        "sk",
        "portal/files/Foto Kegiatan/file 1+2.jpg",
        0,
        ref_ts,
    )?;
    assert_eq!(url, url_repeat);
    assert!(url.starts_with(
        "https://cdn.mts241.sch.id:8443/portal-bucket/portal/files/Foto%20Kegiatan/file%201%2B2.jpg?"
    ));
    assert_presign_query_fields(&url)?;

    let clamped_high = presign_get_url(
        "https://cdn.mts241.sch.id",
        "us-east-1",
        "b",
        "ak",
        "sk",
        "k.jpg",
        999_999,
        ref_ts,
    )?;
    assert!(clamped_high.contains("X-Amz-Expires=604800"));
    Ok(())
}

async fn run_multipart_extract_check() -> TestResult {
    async fn echo_upload(multipart: Multipart) -> Result<String, AppError> {
        let (name, bytes) = extract_single_file(multipart).await?;
        Ok(format!("{name}:{}", bytes.len()))
    }
    let app = Router::new().route("/up", post(echo_upload));
    let boundary = "PORTALBOUNDARY";
    let body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.jpg\"\r\nContent-Type: image/jpeg\r\n\r\n\x11\x22\x33\r\n--{boundary}--\r\n"
    );
    let req = Request::builder()
        .method("POST")
        .uri("/up")
        .header(
            CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))?;
    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let text = String::from_utf8(to_bytes(resp.into_body(), 1024).await?.to_vec())?;
    assert_eq!(text, "a.jpg:3");
    Ok(())
}

fn assert_upload_magic_and_rejections() -> TestResult {
    assert_eq!(MAX_UPLOAD_BYTES, 5 * 1024 * 1024);
    assert_eq!(MAX_UPLOAD_BODY_BYTES, 6 * 1024 * 1024);

    let jpg = validate_portal_upload("../../etc/passwd.jpg", vec![0xFF, 0xD8, 0xFF, 0xE0], false)?;
    assert_eq!(jpg.mime_type, "image/jpeg");
    assert_eq!(jpg.original_name, "passwd.jpg");

    let png = validate_portal_upload("a.png", vec![0x89, 0x50, 0x4E, 0x47, 0x0D], false)?;
    assert_eq!(png.mime_type, "image/png");

    let webp = validate_portal_upload("a.webp", b"RIFF\x24\x00\x00\x00WEBPVP8 ".to_vec(), false)?;
    assert_eq!(webp.mime_type, "image/webp");

    let gif87 = validate_portal_upload("g1.gif", b"GIF87a\x01\x00\x01\x00".to_vec(), false)?;
    assert_eq!(gif87.mime_type, "image/gif");
    let gif89 = validate_portal_upload("g2.gif", b"GIF89a\x01\x00\x01\x00".to_vec(), false)?;
    assert_eq!(gif89.mime_type, "image/gif");

    let pdf_ok = validate_portal_upload("doc.pdf", b"%PDF-1.7\n".to_vec(), true)?;
    assert_eq!(pdf_ok.mime_type, "application/pdf");

    assert!(validate_portal_upload("doc.pdf", b"%PDF-1.7\n".to_vec(), false).is_err());
    assert!(
        validate_portal_upload("x.jpg", b"<html><script></script></html>".to_vec(), true).is_err()
    );
    assert!(validate_portal_upload("empty.jpg", Vec::new(), true).is_err());

    let mut over = vec![0xFF, 0xD8, 0xFF];
    over.resize(MAX_UPLOAD_BYTES + 1, 0);
    assert!(validate_portal_upload("big.jpg", over, true).is_err());

    let mut docx = b"PK\x03\x04[Content_Types].xmlword/document.xml".to_vec();
    docx.extend_from_slice(&[0x50, 0x4B, 0x05, 0x06]);
    assert!(validate_portal_upload("a.docx", docx, true).is_err());
    Ok(())
}

#[tokio::test]
async fn upload_validator_checks_magic_bytes_gif_pdf_size_and_traversal() -> TestResult {
    assert_upload_magic_and_rejections()?;
    run_multipart_extract_check().await?;

    assert_eq!(
        build_storage_key(AppKey::Portal, None, "abc.jpg"),
        "portal/files/Umum/abc.jpg"
    );
    let custom_key = build_storage_key(AppKey::Admin, Some("../Foto Kegiatan"), "abc.jpg");
    assert!(custom_key.starts_with("admin/files/"));
    assert!(!custom_key.contains(".."));
    assert_eq!(custom_key.matches('/').count(), 3);

    assert_eq!(sanitize_image_mime("image/png; charset=utf-8"), "image/png");
    assert_eq!(
        sanitize_image_mime("image/svg+xml"),
        "application/octet-stream"
    );

    let resp = inline_image_response(vec![1, 2, 3, 4], "image/svg+xml");
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("application/octet-stream")
    );
    assert_eq!(
        resp.headers()
            .get(X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        resp.headers()
            .get(CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("private, no-store")
    );
    assert_eq!(
        resp.headers()
            .get(CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok()),
        Some("4")
    );
    Ok(())
}

async fn response_json(
    err: PortalHttpError,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let resp = err.into_response();
    let status = resp.status();
    let raw = to_bytes(resp.into_body(), 16_384).await?;
    Ok((status, serde_json::from_slice(&raw)?))
}

#[tokio::test]
async fn portal_http_error_renders_422_and_structured_409_envelopes() -> TestResult {
    let (s422, j422) = response_json(PortalHttpError::unprocessable(
        "INCOMPLETE_CONTENT",
        "Konten belum lengkap",
        vec!["coverFileId".to_owned(), "categoryId".to_owned()],
    ))
    .await?;
    assert_eq!(s422, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(j422["statusCode"], 422);
    assert_eq!(j422["code"], "INCOMPLETE_CONTENT");
    assert_eq!(j422["missingFields"], json!(["coverFileId", "categoryId"]));
    assert!(j422["data"].is_null());

    let (s_file, j_file) = response_json(PortalHttpError::file_in_use(
        "File masih digunakan",
        vec![FileUsageReference {
            label: "Konten \"Uji\"".to_owned(),
            is_public: true,
        }],
    ))
    .await?;
    assert_eq!(s_file, StatusCode::CONFLICT);
    assert_eq!(j_file["statusCode"], 409);
    assert_eq!(j_file["code"], "FILE_IN_USE");
    assert_eq!(j_file["references"][0]["isPublic"], true);
    assert!(j_file["data"].is_null());

    let (s_cat, j_cat) = response_json(PortalHttpError::category_in_use(
        "Kategori digunakan",
        2,
        vec!["Berita 1".to_owned(), "Berita 2".to_owned()],
    ))
    .await?;
    assert_eq!(s_cat, StatusCode::CONFLICT);
    assert_eq!(j_cat["statusCode"], 409);
    assert_eq!(j_cat["code"], "CATEGORY_IN_USE");
    assert_eq!(j_cat["count"], 2);
    assert_eq!(j_cat["sampleTitles"], json!(["Berita 1", "Berita 2"]));
    assert!(j_cat["data"].is_null());

    let (s404, _) = response_json(PortalHttpError::App(AppError::not_found("Tidak ada"))).await?;
    assert_eq!(s404, StatusCode::NOT_FOUND);
    Ok(())
}

#[tokio::test]
async fn public_cache_expires_bounds_and_invalidates() {
    let cache = PublicCache::new(Duration::from_millis(80), 2);
    cache.insert_json("k1".to_owned(), json!({"v": 1})).await;
    assert_eq!(cache.get_json("k1").await, Some(json!({"v": 1})));

    cache.insert_json("k2".to_owned(), json!({"v": 2})).await;
    cache.insert_json("k3".to_owned(), json!({"v": 3})).await;
    assert_eq!(cache.get_json("k1").await, None);
    assert_eq!(cache.get_json("k2").await, Some(json!({"v": 2})));
    assert_eq!(cache.get_json("k3").await, Some(json!({"v": 3})));

    cache.invalidate().await;
    assert_eq!(cache.get_json("k2").await, None);
    assert_eq!(cache.get_json("k3").await, None);

    cache.insert_json("k4".to_owned(), json!({"v": 4})).await;
    tokio::time::sleep(Duration::from_millis(110)).await;
    assert_eq!(cache.get_json("k4").await, None);

    let max_ttl = PublicCache::new(Duration::MAX, 2);
    max_ttl
        .insert_json("kmax".to_owned(), json!({"v": 9}))
        .await;
    assert_eq!(max_ttl.get_json("kmax").await, None);
}

#[tokio::test]
async fn public_cache_discards_stale_fill_after_in_flight_invalidate() -> TestResult {
    let cache = PublicCache::new(Duration::from_secs(60), 8);
    let started = std::sync::Arc::new(tokio::sync::Notify::new());
    let release = std::sync::Arc::new(tokio::sync::Notify::new());
    let started_loader = std::sync::Arc::clone(&started);
    let release_loader = std::sync::Arc::clone(&release);
    let cache_loader = cache.clone();

    let task = tokio::spawn(async move {
        cache_loader
            .get_or_load("k-race".to_owned(), || async move {
                started_loader.notify_one();
                release_loader.notified().await;
                Ok::<_, AppError>("stale".to_owned())
            })
            .await
    });

    started.notified().await;
    cache.invalidate().await;
    release.notify_one();

    let loaded = task.await??;
    assert_eq!(loaded, "stale");
    assert_eq!(cache.get_json("k-race").await, None);

    let fresh = cache
        .get_or_load("k-race".to_owned(), || async {
            Ok::<_, AppError>("fresh".to_owned())
        })
        .await?;
    assert_eq!(fresh, "fresh");
    assert_eq!(cache.get_json("k-race").await, Some(json!("fresh")));

    let (hit, gen_before) = cache.get_json_with_generation::<String>("k-cond").await;
    assert_eq!(hit, None);
    cache.invalidate().await;
    cache
        .insert_json_if_generation("k-cond".to_owned(), &"stale-cond", gen_before)
        .await;
    assert_eq!(cache.get_json("k-cond").await, None);
    Ok(())
}

fn assert_visibility_enums_and_locks() {
    assert_eq!(PUBLIC_MEDIA_PATH, "/portal/public/media");
    assert_eq!(PostType::from_public_path("BeRiTa"), Some(PostType::Berita));
    assert_eq!(PostType::Pengumuman.as_public_path(), "pengumuman");
    assert_eq!(PostType::Artikel.as_str(), "ARTIKEL");
    assert_eq!(ContentStatus::Scheduled.as_str(), "SCHEDULED");
    assert_eq!(MediaUsageKind::AlbumPhoto.as_str(), "ALBUM_PHOTO");
    assert_eq!(AppKey::Portal.as_lower(), "portal");
    assert_eq!(
        serde_json::to_string(&MediaVariant::Preview)
            .ok()
            .as_deref(),
        Some(r#""preview""#)
    );
    assert_eq!(
        advisory_lock_key("post_slug", "BERITA:uji"),
        advisory_lock_key("post_slug", "BERITA:uji")
    );
    assert_ne!(
        advisory_lock_key("post_slug", "BERITA:uji"),
        advisory_lock_key("post_slug", "ARTIKEL:uji")
    );
}

#[test]
fn extract_media_ids_deduplicates_and_lowercases_uuids() {
    assert_visibility_enums_and_locks();
    let html = concat!(
        r#"<p><img src="/portal/public/media/11111111-1111-4111-8111-111111111111"></p>"#,
        r#"<p><img src="/portal/public/media/11111111-1111-4111-8111-111111111111?variant=preview"></p>"#,
        r#"<p><img src="/portal/public/media/ABCDEFAB-1111-4111-8111-111111111112"></p>"#,
        r#"<p><img src="/portal/public/media/not-a-uuid"></p>"#
    );
    let ids = extract_media_ids(html);
    assert_eq!(
        ids.iter().map(Uuid::to_string).collect::<Vec<_>>(),
        vec![
            "11111111-1111-4111-8111-111111111111",
            "abcdefab-1111-4111-8111-111111111112",
        ]
    );

    let editorial = json!({
        "hero": {
            "slides": [
                { "fileId": "AAAAAAAA-1111-4111-8111-111111111111" },
                { "fileId": null },
                { "fileId": "aaaaaaaa-1111-4111-8111-111111111111" }
            ]
        },
        "about": {
            "principalPhotoFileId": "BBBBBBBB-1111-4111-8111-111111111111"
        }
    });
    let ed_ids = extract_editorial_file_ids(&editorial);
    assert_eq!(
        ed_ids.iter().map(Uuid::to_string).collect::<Vec<_>>(),
        vec![
            "aaaaaaaa-1111-4111-8111-111111111111",
            "bbbbbbbb-1111-4111-8111-111111111111",
        ]
    );
}

fn base_portal_env() -> HashMap<&'static str, String> {
    HashMap::from([
        (
            "DATABASE_URL",
            "postgresql://u:p@localhost:5432/portal".to_owned(),
        ),
        ("IDENTITY_SERVICE_URL", "http://127.0.0.1:4100".to_owned()),
        ("PROVISIONING_SERVICE_TOKEN", "tok".to_owned()),
        ("S3_ENDPOINT", "http://127.0.0.1:9000".to_owned()),
        ("S3_BUCKET", "portal".to_owned()),
        ("S3_ACCESS_KEY_ID", "ak".to_owned()),
        ("S3_SECRET_ACCESS_KEY", "sk".to_owned()),
        ("ACADEMIC_SERVICE_URL", "   ".to_owned()),
    ])
}

fn assert_default_portal_config(cfg: &PortalConfig) {
    assert_eq!(cfg.platform.port, DEFAULT_PORT);
    assert_eq!(cfg.s3_public_endpoint, "http://127.0.0.1:9000");
    assert_eq!(cfg.s3_signed_url_expiry_secs, 3_600);
    assert_eq!(cfg.academic_service_url, None);
    assert_eq!(cfg.hr_service_url, None);
    assert_eq!(cfg.student_service_url, None);
    assert_eq!(cfg.portal_base_url, "http://localhost:3600");
    assert_eq!(cfg.portal_dist_path, "./public");
    assert!(!cfg.portal_cache_html);
}

#[test]
fn portal_config_parses_defaults_clamping_and_optional_urls() -> TestResult {
    let base = base_portal_env();
    let cfg = PortalConfig::from_env_with(|k| base.get(k).cloned())?;
    assert_default_portal_config(&cfg);

    let mut prod = base.clone();
    prod.insert("S3_PUBLIC_ENDPOINT", "https://cdn.example.com".to_owned());
    prod.insert("S3_SIGNED_URL_EXPIRY_SECONDS", "5".to_owned());
    prod.insert("NODE_ENV", "production".to_owned());
    prod.insert("HR_SERVICE_URL", " http://127.0.0.1:4200 ".to_owned());
    let prod_cfg = PortalConfig::from_env_with(|k| prod.get(k).cloned())?;
    assert_eq!(prod_cfg.s3_public_endpoint, "https://cdn.example.com");
    assert_eq!(prod_cfg.s3_signed_url_expiry_secs, 60);
    assert!(prod_cfg.portal_cache_html);
    assert_eq!(
        prod_cfg.hr_service_url.as_deref(),
        Some("http://127.0.0.1:4200")
    );

    let mut missing = base;
    missing.remove("DATABASE_URL");
    let err = PortalConfig::from_env_with(|k| missing.get(k).cloned());
    assert!(matches!(err, Err(ConfigError::Missing("DATABASE_URL"))));
    Ok(())
}
