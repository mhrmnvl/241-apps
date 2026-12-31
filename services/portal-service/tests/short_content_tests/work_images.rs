use axum::http::{Method, StatusCode};
use serde_json::json;
use sqlx::PgPool;

use crate::harness::{Editor, TestResult, WORK_EDITOR, add_file, build_app, send};

#[sqlx::test(migrations = "./migrations")]
async fn a_picture_is_open_with_its_work_and_stays_while_it_is_used(pool: PgPool) -> TestResult {
    let app = build_app(pool.clone())?;
    let editor = Editor {
        app: &app,
        list: "/portal/works",
        permissions: WORK_EDITOR,
    };
    let image = add_file(&pool, "image/png").await?;
    let media = format!("/portal/public/media/{image}");
    let file = format!("/files/{image}");
    let id = editor
        .add(json!({
            "kind": "DRAWING",
            "title": "Gunung",
            "imageFileId": image,
            "imageAltText": "Gambar gunung",
            "studentName": "Rafi",
            "className": "VII-B"
        }))
        .await?;

    let (status, _) = send(&app, Method::GET, &media, None, None).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    editor.step(&id, "publish", 0).await?;
    let (status, _) = send(&app, Method::GET, &media, None, None).await?;
    assert_eq!(status, StatusCode::FOUND);

    let usage = format!("/portal/media/{image}/usage");
    let (_, usage) = send(&app, Method::GET, &usage, Some(WORK_EDITOR), None).await?;
    assert_eq!(usage["data"]["isPubliclyReachable"], true);
    assert_eq!(
        usage["data"]["usedBy"],
        json!([{ "kind": "COVER", "ownerType": "work", "ownerId": id, "title": "Gunung", "isPublic": true }])
    );
    let (status, refusal) = send(&app, Method::DELETE, &file, Some(WORK_EDITOR), None).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(refusal["code"], "FILE_IN_USE");
    assert_eq!(
        refusal["data"]["references"],
        json!([{ "ownerType": "work", "title": "Gunung", "isPublic": true }])
    );

    editor.send(Method::DELETE, &format!("/{id}"), None).await?;
    let (status, _) = send(&app, Method::GET, &media, None, None).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = send(&app, Method::DELETE, &file, Some(WORK_EDITOR), None).await?;
    assert_eq!(status, StatusCode::CONFLICT);

    editor
        .send(Method::POST, &format!("/{id}/restore"), None)
        .await?;
    let change = json!({ "version": 2, "body": "Gunung biru", "imageFileId": null });
    let (status, _) = editor
        .send(Method::PATCH, &format!("/{id}"), Some(change))
        .await?;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send(&app, Method::DELETE, &file, Some(WORK_EDITOR), None).await?;
    assert_eq!(status, StatusCode::NO_CONTENT);
    Ok(())
}
