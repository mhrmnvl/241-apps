use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use super::{Curriculum, Outcome, TestResult};

async fn open(pool: PgPool) -> Outcome<Curriculum> {
    let curriculum = Curriculum::open(pool).await?;
    for token in ["editor", "other-editor"] {
        curriculum
            .app
            .identity
            .grant(token, &["curriculum-subjects.update"])
            .await;
    }
    Ok(curriculum)
}

async fn add(curriculum: &Curriculum, name: &str) -> Outcome<(Uuid, Uuid)> {
    let subject = curriculum.subject(name).await?;
    assert_eq!(
        curriculum.add_one(curriculum.item(subject)).await?.0,
        StatusCode::CREATED
    );
    Ok((subject, curriculum.live(subject).await?[0].0))
}

#[sqlx::test(migrations = "./migrations")]
async fn saves_partial_values_and_counts_changed_rows(pool: PgPool) -> TestResult {
    let curriculum = open(pool).await?;
    let (first, id) = add(&curriculum, "Fikih").await?;
    let (second, other) = add(&curriculum, "Bahasa Arab").await?;
    let items = vec![
        json!({ "id": id, "hoursPerWeek": 1 }),
        json!({ "id": other, "passingScore": 0 }),
    ];
    let (status, body) = curriculum.patch_many("editor", items.clone()).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"], json!({ "updated": 2 }));
    assert_eq!(curriculum.live(first).await?, [(id, 1, 80)]);
    assert_eq!(curriculum.live(second).await?, [(other, 4, 0)]);
    let (status, body) = curriculum.patch_many("editor", items).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"], json!({ "updated": 0 }));
    let (status, body) = curriculum
        .patch_many(
            "editor",
            vec![json!({ "id": id, "hoursPerWeek": 10, "passingScore": 100 })],
        )
        .await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(curriculum.live(first).await?, [(id, 10, 100)]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn refuses_missing_and_duplicate_rows_without_saving_any_row(pool: PgPool) -> TestResult {
    let curriculum = open(pool).await?;
    let (first, id) = add(&curriculum, "Fikih").await?;
    let second = curriculum.subject("Bahasa Arab").await?;
    let deleted = curriculum.removed(second, 1).await?;
    let valid = json!({ "id": id, "hoursPerWeek": 6 });
    for (invalid, expected_status, expected_code) in [
        (
            json!({ "id": Uuid::new_v4(), "hoursPerWeek": 3 }),
            StatusCode::NOT_FOUND,
            "CURRICULUM_SUBJECT_NOT_FOUND",
        ),
        (
            json!({ "id": deleted, "hoursPerWeek": 3 }),
            StatusCode::NOT_FOUND,
            "CURRICULUM_SUBJECT_NOT_FOUND",
        ),
        (valid.clone(), StatusCode::CONFLICT, "DUPLICATE_RECORD"),
    ] {
        let (status, body) = curriculum
            .patch_many("editor", vec![valid.clone(), invalid])
            .await?;
        assert_eq!(status, expected_status, "{body}");
        assert_eq!(body["code"], expected_code);
        assert_eq!(curriculum.live(first).await?, [(id, 4, 80)]);
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn refuses_out_of_range_values_without_saving_any_row(pool: PgPool) -> TestResult {
    let curriculum = open(pool).await?;
    let (first, id) = add(&curriculum, "Fikih").await?;
    let (second, other) = add(&curriculum, "Bahasa Arab").await?;
    let valid = json!({ "id": id, "hoursPerWeek": 6 });
    for (field, value) in [
        ("hoursPerWeek", 0),
        ("hoursPerWeek", 11),
        ("passingScore", -1),
        ("passingScore", 101),
    ] {
        let mut invalid = json!({ "id": other });
        invalid[field] = json!(value);
        let (status, body) = curriculum
            .patch_many("editor", vec![valid.clone(), invalid])
            .await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["code"], "FIELD_OUT_OF_RANGE");
        assert_eq!(body["data"]["field"], field);
        assert_eq!(curriculum.live(first).await?, [(id, 4, 80)]);
        assert_eq!(curriculum.live(second).await?, [(other, 4, 80)]);
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn refuses_invalid_batch_sizes_and_missing_permission(pool: PgPool) -> TestResult {
    let curriculum = open(pool).await?;
    let (first, id) = add(&curriculum, "Fikih").await?;
    let valid = json!({ "id": id, "hoursPerWeek": 6 });
    for (items, code) in [
        (vec![], "NO_SUBJECT_SELECTED"),
        (vec![valid.clone(); 501], "TOO_MANY_ITEMS"),
    ] {
        let (status, body) = curriculum.patch_many("editor", items).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["code"], code);
    }
    assert_eq!(
        curriculum.patch_many("admin", vec![valid]).await?.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(curriculum.live(first).await?, [(id, 4, 80)]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_updates_keep_each_others_cells(pool: PgPool) -> TestResult {
    let curriculum = open(pool).await?;
    let (first, id) = add(&curriculum, "Fikih").await?;
    let (second, other) = add(&curriculum, "Bahasa Arab").await?;
    let (hours, scores) = tokio::join!(
        curriculum.patch_many(
            "editor",
            vec![
                json!({ "id": id, "hoursPerWeek": 5 }),
                json!({ "id": other, "hoursPerWeek": 6 })
            ]
        ),
        curriculum.patch_many(
            "other-editor",
            vec![
                json!({ "id": other, "passingScore": 82 }),
                json!({ "id": id, "passingScore": 84 })
            ]
        ),
    );
    for (status, body) in [hours?, scores?] {
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"], json!({ "updated": 2 }));
    }
    assert_eq!(curriculum.live(first).await?, [(id, 5, 84)]);
    assert_eq!(curriculum.live(second).await?, [(other, 6, 82)]);
    Ok(())
}
