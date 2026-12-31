use axum::Router;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::harness::{Editor, STORY_EDITOR, TestResult, build_app, see};

fn story() -> Value {
    json!({
        "kind": "STUDENT",
        "body": "Saya senang belajar di sini.",
        "name": "Aisyah",
        "detail": "Kelas VIII"
    })
}

fn story_with(field: &str, value: Value) -> Value {
    let mut body = story();
    body[field] = value;
    body
}

fn editor(app: &Router) -> Editor<'_> {
    Editor {
        app,
        list: "/portal/stories",
        permissions: STORY_EDITOR,
    }
}

const PUBLIC: &str = "/portal/public/stories?kind=STUDENT";

#[sqlx::test(migrations = "./migrations")]
async fn a_story_stands_on_the_site_only_while_it_is_published(pool: PgPool) -> TestResult {
    let app = build_app(pool)?;
    let editor = editor(&app);
    let id = editor.add(story()).await?;
    assert_eq!(see(&app, PUBLIC).await?["data"], json!([]));

    let (status, published) = editor.step(&id, "publish", 0).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(published["data"]["status"], "PUBLISHED");
    assert_eq!(published["data"]["version"], 1);
    assert_eq!(
        see(&app, PUBLIC).await?["data"],
        json!([{
            "id": id,
            "kind": "STUDENT",
            "body": "Saya senang belajar di sini.",
            "name": "Aisyah",
            "detail": "Kelas VIII",
            "publishedAt": published["data"]["publishedAt"]
        }])
    );

    let (status, draft) = editor.step(&id, "unpublish", 1).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(draft["data"]["status"], "DRAFT");
    assert_eq!(draft["data"]["publishedAt"], Value::Null);
    assert_eq!(see(&app, PUBLIC).await?["data"], json!([]));

    editor.step(&id, "publish", 2).await?;
    let (status, archived) = editor.step(&id, "archive", 3).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(archived["data"]["status"], "ARCHIVED");
    assert_eq!(see(&app, PUBLIC).await?["data"], json!([]));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_story_refuses_wrong_values(pool: PgPool) -> TestResult {
    let app = build_app(pool)?;
    let editor = editor(&app);
    let cases = [
        ("kind", json!("TEACHER"), 422, "INVALID_BODY"),
        ("body", json!("  \n "), 400, "FIELD_LENGTH_OUT_OF_RANGE"),
        (
            "body",
            json!("a".repeat(1001)),
            400,
            "FIELD_LENGTH_OUT_OF_RANGE",
        ),
        ("name", json!(""), 400, "FIELD_LENGTH_OUT_OF_RANGE"),
        (
            "name",
            json!("a".repeat(101)),
            400,
            "FIELD_LENGTH_OUT_OF_RANGE",
        ),
        (
            "detail",
            json!("a".repeat(101)),
            400,
            "FIELD_LENGTH_OUT_OF_RANGE",
        ),
    ];
    for (field, value, status, code) in cases {
        let (found, refusal) = editor.create(story_with(field, value)).await?;
        assert_eq!(found.as_u16(), status, "{field}: {refusal}");
        assert_eq!(refusal["code"], code, "{field}");
    }
    editor
        .add(story_with("body", json!("a".repeat(1000))))
        .await?;

    let id = editor.add(story()).await?;
    let change = json!({ "version": 0, "body": " " });
    let (status, _) = editor
        .send(Method::PATCH, &format!("/{id}"), Some(change))
        .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_story_keeps_its_paragraphs_as_plain_text(pool: PgPool) -> TestResult {
    let app = build_app(pool)?;
    let raw = "\r\nSatu <b>dua</b>\r\n\r\nTiga\u{0}\u{7} \n";
    let (status, created) = editor(&app).create(story_with("body", json!(raw))).await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["data"]["body"], "Satu <b>dua</b>\n\nTiga");
    let (_, named) = editor(&app)
        .create(story_with("name", json!("Siti\n\u{0}Aisyah")))
        .await?;
    assert_eq!(named["data"]["name"], "Siti Aisyah");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_change_leaves_the_other_fields_and_an_old_version_is_refused(
    pool: PgPool,
) -> TestResult {
    let app = build_app(pool)?;
    let editor = editor(&app);
    let id = editor.add(story()).await?;
    let path = format!("/{id}");

    let change = json!({ "version": 0, "kind": "ALUMNI", "detail": "Lulus 2015" });
    let (status, changed) = editor
        .send(Method::PATCH, &path, Some(change.clone()))
        .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(changed["data"]["kind"], "ALUMNI");
    assert_eq!(changed["data"]["detail"], "Lulus 2015");
    assert_eq!(changed["data"]["name"], "Aisyah");
    assert_eq!(changed["data"]["version"], 1);

    let (status, refusal) = editor.send(Method::PATCH, &path, Some(change)).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(refusal["code"], "CONCURRENT_MODIFICATION");
    for step in ["publish", "unpublish", "archive"] {
        let (status, _) = editor.step(&id, step, 0).await?;
        assert_eq!(status, StatusCode::CONFLICT, "{step}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_deleted_story_leaves_the_site_and_can_come_back(pool: PgPool) -> TestResult {
    let app = build_app(pool)?;
    let editor = editor(&app);
    let id = editor.publish_new(story()).await?;
    assert_eq!(see(&app, PUBLIC).await?["meta"]["total"], 1);
    let path = format!("/{id}");
    let restore = format!("/{id}/restore");

    let (status, refusal) = editor.send(Method::POST, &restore, None).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(refusal["code"], "STORY_NOT_DELETED");

    let (status, _) = editor.send(Method::DELETE, &path, None).await?;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(see(&app, PUBLIC).await?["meta"]["total"], 0);
    let (status, refusal) = editor.send(Method::DELETE, &path, None).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(refusal["code"], "STORY_NOT_FOUND");
    let (status, _) = editor.send(Method::GET, &path, None).await?;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (_, kept) = editor.send(Method::GET, "", None).await?;
    assert_eq!(kept["meta"]["total"], 0);
    let (_, all) = editor
        .send(Method::GET, "?includeDeleted=true", None)
        .await?;
    assert_eq!(all["data"][0]["id"], json!(id));

    let (status, restored) = editor.send(Method::POST, &restore, None).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(restored["data"]["deletedAt"], Value::Null);
    assert_eq!(see(&app, PUBLIC).await?["meta"]["total"], 1);
    Ok(())
}
