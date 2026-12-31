mod common;

use academic_service::clients::employee_lookup::EmployeeRef;
use axum::http::{Method, StatusCode};
use serde_json::{Value, json};
use service_kit::profiles::NameProfile;
use sqlx::PgPool;
use uuid::Uuid;

use common::{TestApp, TestResult};

const PERMISSIONS: &[&str] = &[
    "academic-years.update",
    "semesters.update",
    "teaching-assignments.create",
    "teaching-assignments.update",
    "teaching-assignments.delete",
];

type Record = (String, Option<String>, Option<Value>);

fn records(app: &TestApp, admin: Uuid) -> Vec<Record> {
    let entries = app.audit_log.take().unwrap_or_default();
    entries
        .into_iter()
        .filter(|entry| entry.user_id == Some(admin.to_string()))
        .map(|entry| (entry.action, entry.resource_id, entry.metadata))
        .collect()
}

async fn insert(pool: &PgPool, statement: &'static str, parent: Uuid) -> sqlx::Result<Uuid> {
    sqlx::query_scalar(statement)
        .bind(parent)
        .fetch_one(pool)
        .await
}

struct Period {
    year: Uuid,
    semester: Uuid,
}

async fn insert_period(pool: &PgPool) -> sqlx::Result<Period> {
    let year = sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year, is_active) VALUES ('2026/2027', 2026, true) \
         RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let semester = insert(
        pool,
        "WITH kind AS (INSERT INTO semester_types (code, name, sequence) \
         VALUES ('ODD', 'Ganjil', 1) RETURNING id) \
         INSERT INTO semesters (academic_year_id, type_id, start_date, end_date, is_active) \
         SELECT $1, kind.id, DATE '2026-07-13', DATE '2026-12-19', true FROM kind RETURNING id",
        year,
    )
    .await?;
    Ok(Period { year, semester })
}

#[sqlx::test(migrations = "./migrations")]
async fn period_switches_are_recorded(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    let admin = app.identity.grant("admin", PERMISSIONS).await;
    app.identity.grant("reader", &["semesters.read"]).await;
    let period = insert_period(&pool).await?;
    let last_year: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year) VALUES ('2025/2026', 2025) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    let only_active = format!("/academic-years/{}/deactivate", period.year);
    let (refused, _) = app
        .bearer(Method::PATCH, &only_active, "admin", None)
        .await?;
    assert_eq!(refused, StatusCode::BAD_REQUEST);
    assert_eq!(records(&app, admin), []);

    let other = insert(&pool,"INSERT INTO semesters (academic_year_id,type_id) SELECT $1,id FROM semester_types RETURNING id",last_year).await?;
    for (resource, id, verb, payload) in [
        ("semesters", period.semester, "activate", None),
        ("academic-years", last_year, "deactivate", None),
        (
            "academic-years",
            last_year,
            "activate",
            Some(json!({"semesterId":other,"previousYearId":period.year})),
        ),
        ("semesters", period.semester, "deactivate", None),
    ] {
        let uri = format!("/{resource}/{id}/{verb}");
        let (refused, _) = app
            .bearer(Method::PATCH, &uri, "reader", payload.clone())
            .await?;
        assert_eq!(refused, StatusCode::FORBIDDEN);
        let (status, body) = app.bearer(Method::PATCH, &uri, "admin", payload).await?;
        assert_eq!(status, StatusCode::OK, "{uri} {body}");
        let expected = (format!("{resource}.{verb}"), Some(id.to_string()), None);
        assert_eq!(records(&app, admin), [expected]);
    }
    Ok(())
}

async fn assignment_body(
    app: &TestApp,
    pool: &PgPool,
) -> Result<Value, Box<dyn std::error::Error>> {
    let period = insert_period(pool).await?;
    let classroom = insert(
        pool,
        "WITH level AS (INSERT INTO grades (level, name) VALUES (7, 'VII') RETURNING id) \
         INSERT INTO classrooms (academic_year_id, grade_id, code, name, capacity, is_active) \
         SELECT $1, level.id, 'VII-A', 'VII A', 30, true FROM level RETURNING id",
        period.year,
    )
    .await?;
    let subject: Uuid = sqlx::query_scalar(
        "INSERT INTO subjects (code, name) VALUES ('MTK', 'Matematika') RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let employee = EmployeeRef {
        id: Uuid::new_v4(),
        user_id: Uuid::new_v4(),
        nip: Some("198101".to_owned()),
    };
    let profile = NameProfile {
        avatar_storage_key: None,
        user_id: employee.user_id,
        username: "guru.ali".to_owned(),
        is_active: true,
        name: "Ali".to_owned(),
    };
    let body = json!({
        "employeeId": employee.id,
        "classroomIds": [classroom],
        "subjectId": subject,
        "semesterId": period.semester
    });
    app.employee_lookup.insert(employee).await;
    app.profile_lookup.insert(profile).await;
    Ok(body)
}

#[sqlx::test(migrations = "./migrations")]
async fn teaching_assignment_changes_are_recorded(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    let admin = app.identity.grant("admin", PERMISSIONS).await;
    let body = assignment_body(&app, &pool).await?;

    let uri = "/teaching-assignments";
    let (status, answer) = app.bearer(Method::POST, uri, "admin", Some(body)).await?;
    assert_eq!(status, StatusCode::CREATED, "{answer}");
    let id = answer["data"]["created"][0]["id"]
        .as_str()
        .ok_or("created id")?
        .to_owned();
    let created = json!({ "count": 1, "ids": [id] });
    assert_eq!(
        records(&app, admin),
        [(
            "teaching-assignments.create".to_owned(),
            None,
            Some(created)
        )]
    );

    let uri = format!("/teaching-assignments/{id}");
    let change = Some(json!({ "passingScore": 81 }));
    let (status, answer) = app.bearer(Method::PATCH, &uri, "admin", change).await?;
    assert_eq!(status, StatusCode::OK, "{answer}");
    sqlx::query(
        "UPDATE semesters SET is_active = false, start_date = DATE '2999-07-01', end_date = NULL",
    )
    .execute(&pool)
    .await?;
    let (status, _) = app.bearer(Method::DELETE, &uri, "admin", None).await?;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let fields = json!({ "fields": ["passingScore"] });
    assert_eq!(
        records(&app, admin),
        [
            (
                "teaching-assignments.update".to_owned(),
                Some(id.clone()),
                Some(fields)
            ),
            ("teaching-assignments.delete".to_owned(), Some(id), None),
        ]
    );
    Ok(())
}
