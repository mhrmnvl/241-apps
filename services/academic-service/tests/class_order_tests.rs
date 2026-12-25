mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult};
use serde_json::Value;
use sqlx::PgPool;

const IN_ORDER: [&str; 5] = ["VII-2", "VII-10", "VIII-A", "IX-A", "IX-B"];

async fn seed_classes(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "WITH year AS (
           INSERT INTO academic_years (name, start_year, is_active)
           VALUES ('2026/2027', 2026, true) RETURNING id),
         kind AS (
           INSERT INTO semester_types (code, name, sequence)
           VALUES ('ODD', 'Ganjil', 1) RETURNING id),
         term AS (
           INSERT INTO semesters (academic_year_id, type_id, is_active)
           SELECT year.id, kind.id, true FROM year, kind RETURNING id),
         levels AS (
           INSERT INTO grades (name, level) VALUES ('IX', 9), ('VII', 7), ('VIII', 8)
           RETURNING id, name),
         classes AS (
           INSERT INTO classrooms (academic_year_id, grade_id, code, capacity)
           SELECT year.id, levels.id, code, 30
           FROM year, unnest(ARRAY['VIII-A', 'IX-B', 'VII-10', 'VII-2', 'IX-A']) AS code
           JOIN levels ON levels.name = split_part(code, '-', 1)
           RETURNING id),
         lesson AS (INSERT INTO subjects (name) VALUES ('Fikih') RETURNING id)
         INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
         SELECT gen_random_uuid(), classes.id, lesson.id, term.id FROM classes, lesson, term",
    )
    .execute(pool)
    .await?;
    Ok(())
}

fn texts<'a>(body: &'a Value, pointer: &str) -> Vec<&'a str> {
    let rows = body["data"].as_array().map_or_default(Vec::as_slice);
    rows.iter()
        .filter_map(|row| row.pointer(pointer).and_then(Value::as_str))
        .collect()
}

#[sqlx::test(migrations = "./migrations")]
async fn every_list_puts_classes_in_order_of_their_grade_level(pool: PgPool) -> TestResult {
    seed_classes(&pool).await?;
    let app = TestApp::new(pool);
    app.identity
        .grant("reader", &["classrooms.read", "teaching-assignments.read"])
        .await;

    for (path, pointer) in [
        ("/classrooms", "/code"),
        ("/teaching-assignments", "/classroom/code"),
    ] {
        let (status, body) = app.bearer(Method::GET, path, "reader", None).await?;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        assert_eq!(texts(&body, pointer), IN_ORDER, "{path}");
    }
    let (status, body) = app.internal(Method::GET, "/classrooms/list", None).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(texts(&body, "/code"), IN_ORDER);
    Ok(())
}
