#[path = "common/bulk_update_subjects_tests.rs"]
mod bulk_update_subjects_tests;
mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

struct Curriculum {
    app: TestApp,
    pool: PgPool,
    id: Uuid,
}

impl Curriculum {
    async fn open(pool: PgPool) -> Outcome<Self> {
        let app = TestApp::new(pool.clone());
        app.identity
            .grant("admin", &["curriculum-subjects.create"])
            .await;
        let id = sqlx::query_scalar(
            "WITH year AS ( \
               INSERT INTO academic_years (name, start_year, is_active) \
               VALUES ('2026/2027', 2026, true) RETURNING id) \
             INSERT INTO curricula (academic_year_id, name) \
             SELECT id, 'Kurikulum Merdeka' FROM year RETURNING id",
        )
        .fetch_one(&pool)
        .await?;
        Ok(Self { app, pool, id })
    }

    async fn subject(&self, name: &str) -> Outcome<Uuid> {
        Ok(
            sqlx::query_scalar("INSERT INTO subjects (name) VALUES ($1) RETURNING id")
                .bind(name)
                .fetch_one(&self.pool)
                .await?,
        )
    }

    async fn removed(&self, subject: Uuid, days_ago: i32) -> Outcome<Uuid> {
        Ok(sqlx::query_scalar(
            "INSERT INTO curriculum_subjects \
               (curriculum_id, subject_id, hours_per_week, passing_score, deleted_at) \
             VALUES ($1, $2, 2, 60, now() - make_interval(days => $3)) RETURNING id",
        )
        .bind(self.id)
        .bind(subject)
        .bind(days_ago)
        .fetch_one(&self.pool)
        .await?)
    }

    fn item(&self, subject: Uuid) -> Value {
        json!({
            "curriculumId": self.id, "subjectId": subject,
            "hoursPerWeek": 4, "passingScore": 80
        })
    }

    async fn add_one(&self, item: Value) -> Outcome<(StatusCode, Value)> {
        self.app
            .bearer(Method::POST, "/curriculum-subjects", "admin", Some(item))
            .await
    }

    async fn add_many(&self, items: Vec<Value>) -> Outcome<(StatusCode, Value)> {
        let body = json!({ "items": items });
        self.app
            .bearer(
                Method::POST,
                "/curriculum-subjects/bulk",
                "admin",
                Some(body),
            )
            .await
    }

    async fn patch_many(&self, username: &str, items: Vec<Value>) -> Outcome<(StatusCode, Value)> {
        self.app
            .bearer(
                Method::PATCH,
                "/curriculum-subjects/bulk",
                username,
                Some(json!({ "items": items })),
            )
            .await
    }

    async fn live(&self, subject: Uuid) -> Outcome<Vec<(Uuid, i32, i32)>> {
        Ok(sqlx::query_as(
            "SELECT id, hours_per_week, passing_score FROM curriculum_subjects \
             WHERE subject_id = $1 AND deleted_at IS NULL",
        )
        .bind(subject)
        .fetch_all(&self.pool)
        .await?)
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn one_and_many_bring_back_the_row_that_was_removed_last(pool: PgPool) -> TestResult {
    let curriculum = Curriculum::open(pool).await?;
    let (fiqh, arabic) = (
        curriculum.subject("Fikih").await?,
        curriculum.subject("Bahasa Arab").await?,
    );
    let mut last = Vec::new();
    for subject in [fiqh, arabic] {
        curriculum.removed(subject, 30).await?;
        last.push(curriculum.removed(subject, 1).await?);
    }

    let (status, answer) = curriculum.add_one(curriculum.item(fiqh)).await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(answer["data"]["id"], json!(last[0]));
    let (status, answer) = curriculum.add_many(vec![curriculum.item(arabic)]).await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(answer["data"], json!({ "created": 1, "skipped": 0 }));
    assert_eq!(curriculum.live(fiqh).await?, [(last[0], 4, 80)]);
    assert_eq!(curriculum.live(arabic).await?, [(last[1], 4, 80)]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn one_and_many_follow_the_same_duplicate_and_reference_rules(pool: PgPool) -> TestResult {
    let curriculum = Curriculum::open(pool).await?;
    let fiqh = curriculum.subject("Fikih").await?;
    let item = curriculum.item(fiqh);
    assert_eq!(
        curriculum.add_one(item.clone()).await?.0,
        StatusCode::CREATED
    );
    let first = curriculum.live(fiqh).await?;

    let (status, refusal) = curriculum.add_one(item.clone()).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(refusal["code"], "DUPLICATE_CURRICULUM_SUBJECT");
    let (_, answer) = curriculum.add_many(vec![item]).await?;
    assert_eq!(answer["data"], json!({ "created": 0, "skipped": 1 }));
    assert_eq!(curriculum.live(fiqh).await?, first);

    let mut unknown_curriculum = curriculum.item(fiqh);
    unknown_curriculum["curriculumId"] = json!(Uuid::new_v4());
    for (item, code) in [
        (curriculum.item(Uuid::new_v4()), "SUBJECT_NOT_FOUND"),
        (unknown_curriculum, "CURRICULUM_NOT_FOUND"),
    ] {
        for (status, refusal) in [
            curriculum.add_one(item.clone()).await?,
            curriculum.add_many(vec![item]).await?,
        ] {
            assert_eq!(status, StatusCode::NOT_FOUND);
            assert_eq!(refusal["code"], code);
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn two_people_adding_the_same_subject_create_one_row(pool: PgPool) -> TestResult {
    let curriculum = Curriculum::open(pool).await?;
    let fiqh = curriculum.subject("Fikih").await?;
    curriculum.removed(fiqh, 1).await?;
    let (left, right) = tokio::join!(
        curriculum.add_one(curriculum.item(fiqh)),
        curriculum.add_one(curriculum.item(fiqh)),
    );
    let mut statuses = [left?.0, right?.0];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::CREATED, StatusCode::CONFLICT]);
    assert_eq!(curriculum.live(fiqh).await?.len(), 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn single_and_bulk_create_use_settings_or_fallback_for_new_rows_only(
    pool: PgPool,
) -> TestResult {
    let curriculum = Curriculum::open(pool).await?;
    sqlx::query("DELETE FROM academic_settings")
        .execute(&curriculum.pool)
        .await?;
    for score in [75, 83] {
        if score == 83 {
            sqlx::query("INSERT INTO academic_settings (default_passing_score) VALUES (83)")
                .execute(&curriculum.pool)
                .await?;
        }
        let first = curriculum.subject(&format!("Single {score}")).await?;
        let second = curriculum.subject(&format!("Bulk {score}")).await?;
        let (status, body) = curriculum
            .add_one(json!({ "curriculumId": curriculum.id, "subjectId": first }))
            .await?;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(body["data"]["passingScore"], score);
        let (status, body) = curriculum
            .add_many(vec![
                json!({ "curriculumId": curriculum.id, "subjectId": second }),
            ])
            .await?;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        assert_eq!(curriculum.live(second).await?[0].2, score);
    }
    let existing: i32 = sqlx::query_scalar("SELECT cs.passing_score FROM curriculum_subjects cs JOIN subjects s ON s.id = cs.subject_id WHERE s.name = 'Bulk 75'").fetch_one(&curriculum.pool).await?;
    assert_eq!(existing, 75);
    Ok(())
}
