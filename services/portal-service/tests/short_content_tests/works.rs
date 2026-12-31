use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::harness::{Editor, TestResult, WORK_EDITOR, add_file, build_app, see};

fn poem() -> Value {
    json!({
        "kind": "POEM",
        "title": "Hujan Pagi",
        "body": "Hujan turun\npelan sekali",
        "studentName": "Rafi",
        "className": "VIII-A"
    })
}

fn poem_with(changes: Value) -> Value {
    let mut body = poem();
    if let (Value::Object(body), Value::Object(changes)) = (&mut body, changes) {
        body.extend(changes);
    }
    body
}

fn editor(app: &Router) -> Editor<'_> {
    Editor {
        app,
        list: "/portal/works",
        permissions: WORK_EDITOR,
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn a_work_needs_a_text_or_a_picture_of_the_work(pool: PgPool) -> TestResult {
    let app = build_app(pool.clone())?;
    let editor = editor(&app);
    for body in [json!(null), json!(" \n ")] {
        let (status, refusal) = editor.create(poem_with(json!({ "body": body }))).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(refusal["code"], "WORK_CONTENT_REQUIRED");
    }
    let image = add_file(&pool, "image/webp").await?;
    let only_image = json!({ "body": null, "imageFileId": image, "imageAltText": "Kaligrafi" });
    editor.add(poem_with(only_image)).await?;
    let both = json!({ "imageFileId": image, "imageAltText": "Tulisan tangan" });
    editor.add(poem_with(both)).await?;
    editor.add(poem()).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_work_refuses_wrong_values_and_files(pool: PgPool) -> TestResult {
    let app = build_app(pool.clone())?;
    let editor = editor(&app);
    let pdf = add_file(&pool, "application/pdf").await?;
    let image = add_file(&pool, "image/png").await?;
    let gone = add_file(&pool, "image/png").await?;
    sqlx::query("UPDATE files SET deleted_at = now() WHERE id = $1")
        .bind(gone)
        .execute(&pool)
        .await?;
    let picture = |id: Uuid| json!({ "imageFileId": id, "imageAltText": "Foto karya" });
    let cases = [
        (json!({ "kind": "NOVEL" }), 422, "INVALID_BODY"),
        (json!({ "title": " " }), 400, "FIELD_LENGTH_OUT_OF_RANGE"),
        (
            json!({ "body": "a".repeat(6001) }),
            400,
            "FIELD_LENGTH_OUT_OF_RANGE",
        ),
        (
            json!({ "studentName": "" }),
            400,
            "FIELD_LENGTH_OUT_OF_RANGE",
        ),
        (
            json!({ "className": "a".repeat(51) }),
            400,
            "FIELD_LENGTH_OUT_OF_RANGE",
        ),
        (picture(pdf), 400, "INVALID_FILE_TYPE"),
        (picture(gone), 400, "FILE_NOT_FOUND"),
        (picture(Uuid::new_v4()), 400, "FILE_NOT_FOUND"),
        (
            json!({ "imageFileId": image }),
            400,
            "FIELD_LENGTH_OUT_OF_RANGE",
        ),
    ];
    for (changes, status, code) in cases {
        let (found, refusal) = editor.create(poem_with(changes.clone())).await?;
        assert_eq!(found.as_u16(), status, "{changes}: {refusal}");
        assert_eq!(refusal["code"], code, "{changes}");
    }
    editor
        .add(poem_with(json!({ "body": "a".repeat(6000) })))
        .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_change_never_leaves_a_work_empty_or_with_the_words_of_another_picture(
    pool: PgPool,
) -> TestResult {
    let app = build_app(pool.clone())?;
    let editor = editor(&app);
    let first = add_file(&pool, "image/png").await?;
    let second = add_file(&pool, "image/png").await?;
    let pdf = add_file(&pool, "application/pdf").await?;
    let picture = json!({ "imageFileId": first, "imageAltText": "Foto pertama" });
    let path = format!("/{}", editor.add(poem_with(picture)).await?);

    let (status, changed) = editor
        .send(
            Method::PATCH,
            &path,
            Some(json!({ "version": 0, "body": null })),
        )
        .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(changed["data"]["body"], Value::Null);
    assert_eq!(changed["data"]["imageAltText"], "Foto pertama");

    let refused = [
        (json!({ "imageFileId": null }), "WORK_CONTENT_REQUIRED"),
        (
            json!({ "imageFileId": second }),
            "FIELD_LENGTH_OUT_OF_RANGE",
        ),
        (
            json!({ "imageFileId": pdf, "imageAltText": "Berkas" }),
            "INVALID_FILE_TYPE",
        ),
    ];
    for (mut change, code) in refused {
        change["version"] = json!(1);
        let (status, refusal) = editor
            .send(Method::PATCH, &path, Some(change.clone()))
            .await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{change}");
        assert_eq!(refusal["code"], code, "{change}");
    }

    let without_picture = json!({ "version": 1, "body": "Puisi", "imageFileId": null });
    let (status, changed) = editor
        .send(Method::PATCH, &path, Some(without_picture))
        .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(changed["data"]["imageFileId"], Value::Null);
    assert_eq!(changed["data"]["imageAltText"], Value::Null);
    assert_eq!(changed["data"]["title"], "Hujan Pagi");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn two_changes_at_once_give_one_winner(pool: PgPool) -> TestResult {
    let app = build_app(pool)?;
    let editor = editor(&app);
    let path = format!("/{}", editor.add(poem()).await?);
    let change = |title: &str| Some(json!({ "version": 0, "title": title }));
    let (left, right) = tokio::join!(
        editor.send(Method::PATCH, &path, change("Kiri")),
        editor.send(Method::PATCH, &path, change("Kanan")),
    );
    let mut statuses = [left?.0.as_u16(), right?.0.as_u16()];
    statuses.sort_unstable();
    assert_eq!(statuses, [200, 409]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_site_gets_a_published_work_without_the_fields_of_the_editors(
    pool: PgPool,
) -> TestResult {
    let app = build_app(pool.clone())?;
    let image = add_file(&pool, "image/png").await?;
    let picture = json!({ "imageFileId": image, "imageAltText": "Tulisan tangan" });
    let id = editor(&app).publish_new(poem_with(picture)).await?;
    let page = see(&app, "/portal/public/works?kind=POEM").await?;
    let published_at = page["data"][0]["publishedAt"].clone();
    assert!(published_at.is_string());
    assert_eq!(
        page["data"],
        json!([{
            "id": id,
            "kind": "POEM",
            "title": "Hujan Pagi",
            "body": "Hujan turun\npelan sekali",
            "imageUrl": format!("/portal/public/media/{image}"),
            "imageAltText": "Tulisan tangan",
            "studentName": "Rafi",
            "className": "VIII-A",
            "publishedAt": published_at
        }])
    );
    Ok(())
}
