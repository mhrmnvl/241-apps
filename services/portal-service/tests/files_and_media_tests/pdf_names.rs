use std::sync::Arc;

use axum::body::Body;
use axum::http::header::LOCATION;
use axum::http::{Method, Request};
use portal_service::app::build_router;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

use super::{InMemoryStorage, SAMPLE_PDF, TestResult, build_state, send_req, send_upload};

const SK_DISPOSITION: &str = "inline; filename=\"sk.pdf\"; filename*=UTF-8''sk.pdf";

fn saved_name(url: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
    Ok(reqwest::Url::parse(url)?
        .query_pairs()
        .find(|(field, _)| field == "response-content-disposition")
        .map(|(_, value)| value.into_owned()))
}

#[sqlx::test(migrations = "./migrations")]
async fn only_a_pdf_is_opened_with_its_original_name(pool: PgPool) -> TestResult {
    let author_id = Uuid::new_v4();
    let state = build_state(
        pool.clone(),
        Arc::new(InMemoryStorage::default()),
        author_id,
    )?;
    let app = build_router(state);
    let (_, body) = send_upload(
        &app,
        "/files/upload?appKey=PORTAL",
        Some("tok-files"),
        "sk.pdf",
        "application/pdf",
        SAMPLE_PDF,
    )
    .await?;
    let uploaded = body["data"]["url"].as_str().ok_or("missing url")?;
    assert_eq!(saved_name(uploaded)?.as_deref(), Some(SK_DISPOSITION));
    let (_, listed) = send_req(&app, Method::GET, "/files", Some("tok-files")).await?;
    let listed = listed["data"][0]["url"].as_str().ok_or("missing url")?;
    assert_eq!(saved_name(listed)?.as_deref(), Some(SK_DISPOSITION));

    let post_id: Uuid = sqlx::query_scalar(
        "INSERT INTO portal_posts (type, title, slug, summary, body, status, published_at, author_id)
         VALUES ('BERITA', 'Berita', 'berita', 'Ringkas', '<p>Isi</p>', 'PUBLISHED', now() - interval '5 minutes', $1)
         RETURNING id",
    )
    .bind(author_id)
    .fetch_one(&pool)
    .await?;
    for (mime, name, kind, expected) in [
        ("application/pdf", "sk.pdf", "COVER", Some(SK_DISPOSITION)),
        ("image/png", "logo.png", "BODY", None),
    ] {
        let file_id: Uuid = sqlx::query_scalar(
            "INSERT INTO files (filename, original_name, mime_type, size_bytes, storage_key)
             VALUES ($1, $1, $2, 10, 'portal/files/general/' || $1)
             RETURNING id",
        )
        .bind(name)
        .bind(mime)
        .fetch_one(&pool)
        .await?;
        sqlx::query("INSERT INTO portal_media_usages (file_id, kind, post_id) VALUES ($1, $2, $3)")
            .bind(file_id)
            .bind(kind)
            .bind(post_id)
            .execute(&pool)
            .await?;
        let uri = format!("/portal/public/media/{file_id}");
        let answer = app
            .clone()
            .oneshot(Request::get(&uri).body(Body::empty())?)
            .await?;
        let location = answer.headers().get(LOCATION).ok_or("missing Location")?;
        assert_eq!(saved_name(location.to_str()?)?.as_deref(), expected);

        let (_, media) = send_req(&app, Method::GET, "/portal/media", Some("tok-files")).await?;
        let items = media["data"].as_array().ok_or("missing media")?;
        let item = items
            .iter()
            .find(|item| item["id"] == file_id.to_string())
            .ok_or("missing item")?;
        let preview = item["previewUrl"].as_str().ok_or("missing previewUrl")?;
        assert_eq!(saved_name(preview)?.as_deref(), expected);
    }
    Ok(())
}
