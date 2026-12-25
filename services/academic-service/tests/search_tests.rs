mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use academic_service::clients::employee_lookup::EmployeeRef;
use platform_core::profiles::NameProfile;

#[sqlx::test(migrations = "./migrations")]
async fn search_matches_wildcard_characters_literally(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool);
    app.identity
        .grant("edu", &["educations.read", "educations.create"])
        .await;
    for name in ["Paket_A", "Paket-B", "50% Beasiswa", "500 Beasiswa"] {
        let body = json!({ "name": name });
        let (st, _) = app
            .bearer(Method::POST, "/educations", "edu", Some(body))
            .await?;
        assert_eq!(st, StatusCode::CREATED);
    }
    for (query, expected) in [("_", "Paket_A"), ("50%25", "50% Beasiswa")] {
        let uri = format!("/educations?search={query}");
        let (st, body) = app.bearer(Method::GET, &uri, "edu", None).await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["meta"]["total"], 1, "{query}");
        assert_eq!(body["data"][0]["name"], expected);
    }
    Ok(())
}

async fn seed_assignments(pool: &PgPool, teacher: Uuid, classes: i32) -> TestResult {
    sqlx::query(
        "WITH class AS (
             INSERT INTO classrooms (academic_year_id, grade_id, code, capacity, is_active)
             SELECT y.id, g.id, left($1::text, 8) || '-' || n, 30, true
             FROM academic_years y, grades g, generate_series(1, $2) n
             RETURNING id
         )
         INSERT INTO teaching_assignments (employee_id, classroom_id, subject_id, semester_id)
         SELECT $1, class.id, subj.id, s.id FROM class, subjects subj, semesters s",
    )
    .bind(teacher)
    .bind(classes)
    .execute(pool)
    .await?;
    Ok(())
}

async fn seed_teacher(app: &TestApp, name: &str) -> Uuid {
    let (id, user_id) = (Uuid::new_v4(), Uuid::new_v4());
    app.employee_lookup
        .insert(EmployeeRef {
            id,
            user_id,
            nip: None,
        })
        .await;
    app.profile_lookup
        .insert(NameProfile {
            avatar_storage_key: None,
            user_id,
            username: name.to_lowercase(),
            is_active: true,
            name: name.to_owned(),
        })
        .await;
    id
}

#[sqlx::test(migrations = "./migrations")]
async fn teaching_assignments_are_searched_by_teacher_beyond_the_first_page(
    pool: PgPool,
) -> TestResult {
    sqlx::raw_sql(
        "INSERT INTO academic_years (name, start_year, is_active) VALUES ('2025/2026', 2025, true);
         INSERT INTO grades (level, name) VALUES (7, 'VII');
         INSERT INTO subjects (code, name) VALUES ('MTK', 'Matematika');
         INSERT INTO semester_types (code, name, sequence) VALUES ('ODD', 'Ganjil', 1);
         INSERT INTO semesters (academic_year_id, type_id, start_date, end_date, is_active)
         SELECT y.id, t.id, DATE '2025-07-14', DATE '2025-12-20', true
         FROM academic_years y, semester_types t;",
    )
    .execute(&pool)
    .await?;
    let app = TestApp::new(pool.clone());
    app.identity
        .grant("read", &["teaching-assignments.read"])
        .await;
    let ahmad = seed_teacher(&app, "Ahmad Fauzi").await;
    let siti = seed_teacher(&app, "Siti Aminah").await;
    seed_assignments(&pool, ahmad, 3).await?;
    seed_assignments(&pool, siti, 2).await?;

    for (search, total) in [
        ("", 5),
        ("%20", 5),
        ("aminah", 2),
        ("%20AHMAD%20", 3),
        ("a", 5),
        ("nobody", 0),
        ("%25", 0),
    ] {
        let uri = format!("/teaching-assignments?limit=1&search={search}");
        let (status, body) = app.bearer(Method::GET, &uri, "read", None).await?;
        assert_eq!(status, StatusCode::OK, "{search}");
        assert_eq!(body["meta"]["total"], total, "{search}");
    }
    let (_, body) = app
        .bearer(
            Method::GET,
            "/teaching-assignments?limit=1&page=2&search=siti",
            "read",
            None,
        )
        .await?;
    assert_eq!(body["data"][0]["employeeId"], json!(siti));

    app.employee_lookup.set_fail_503(true);
    let (status, _) = app
        .bearer(
            Method::GET,
            "/teaching-assignments?search=siti",
            "read",
            None,
        )
        .await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}
