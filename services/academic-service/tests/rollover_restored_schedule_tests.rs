mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct Lesson {
    source: Uuid,
    target: Uuid,
}

async fn seed_lesson(pool: &PgPool, room: &str) -> Result<Lesson, sqlx::Error> {
    let (source, target) = sqlx::query_as(
        "WITH year AS (
           INSERT INTO academic_years (name, start_year, is_active)
           VALUES ('2026/2027', 2026, true) RETURNING id),
         kinds AS (
           INSERT INTO semester_types (code, name, sequence)
           VALUES ('ODD', 'Ganjil', 1), ('EVEN', 'Genap', 2) RETURNING id, sequence),
         terms AS (
           INSERT INTO semesters (academic_year_id, type_id, is_active)
           SELECT year.id, kinds.id, false FROM year, kinds RETURNING id, type_id),
         grade AS (INSERT INTO grades (name, level) VALUES ('VII', 7) RETURNING id),
         class AS (
           INSERT INTO classrooms (academic_year_id, grade_id, code, capacity)
           SELECT year.id, grade.id, 'VII-A', 30 FROM year, grade RETURNING id),
         subject AS (INSERT INTO subjects (name) VALUES ('Fikih') RETURNING id),
         first AS (SELECT terms.id FROM terms JOIN kinds ON kinds.id = terms.type_id AND kinds.sequence = 1),
         second AS (SELECT terms.id FROM terms JOIN kinds ON kinds.id = terms.type_id AND kinds.sequence = 2),
         teaching AS (
           INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
           SELECT gen_random_uuid(), class.id, subject.id, first.id FROM class, subject, first
           RETURNING id),
         slot_type AS (INSERT INTO time_slot_types (code, name) VALUES ('LESSON', 'Pelajaran') RETURNING id),
         slot AS (
           INSERT INTO time_slots (type_id, name, start_time, end_time, \"order\")
           SELECT id, 'Jam 1', '07:00', '07:40', 1 FROM slot_type RETURNING id),
         lesson AS (
           INSERT INTO schedules (teaching_assignment_id, time_slot_id, day, room)
           SELECT teaching.id, slot.id, 'MONDAY', $1 FROM teaching, slot RETURNING id)
         SELECT first.id, second.id FROM first, second, lesson",
    )
    .bind(room)
    .fetch_one(pool)
    .await?;
    Ok(Lesson { source, target })
}

async fn roll_over(app: &TestApp, lesson: &Lesson) -> Result<Value, Box<dyn std::error::Error>> {
    let body = json!({ "sourceSemesterId": lesson.source, "targetSemesterId": lesson.target });
    let (status, answer) = app
        .bearer(Method::POST, "/semester-rollovers", "admin", Some(body))
        .await?;
    assert_eq!(status, StatusCode::CREATED, "{answer}");
    Ok(answer["data"]["schedules"].clone())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_removed_lesson_comes_back_with_the_room_of_the_source(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    app.identity.grant("admin", &["semesters.create"]).await;
    let lesson = seed_lesson(&pool, "R-1").await?;
    assert_eq!(
        roll_over(&app, &lesson).await?,
        json!({ "created": 1, "skipped": 0 })
    );
    let copy: Uuid = sqlx::query_scalar(
        "UPDATE schedules SET deleted_at = now(), room = 'R-9'
         FROM teaching_assignments ta
         WHERE ta.id = teaching_assignment_id AND ta.semester_id = $1 RETURNING schedules.id",
    )
    .bind(lesson.target)
    .fetch_one(&pool)
    .await?;

    assert_eq!(
        roll_over(&app, &lesson).await?,
        json!({ "created": 1, "skipped": 0 })
    );

    let kept: Vec<(Uuid, Option<String>, bool)> = sqlx::query_as(
        "SELECT sch.id, sch.room, sch.deleted_at IS NULL FROM schedules sch
         JOIN teaching_assignments ta ON ta.id = sch.teaching_assignment_id
         WHERE ta.semester_id = $1",
    )
    .bind(lesson.target)
    .fetch_all(&pool)
    .await?;
    assert_eq!(kept, vec![(copy, Some("R-1".to_owned()), true)]);
    Ok(())
}
