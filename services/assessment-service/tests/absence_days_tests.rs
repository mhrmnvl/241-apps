mod common;
#[path = "report_card_print_tests/helpers.rs"]
mod helpers;
#[path = "report_card_print_tests/one_student.rs"]
mod one_student;

use axum::http::StatusCode;
use common::{MockIdentityPort, TestResult};
use helpers::{TestCtx, get, post, seed_submission, setup_app};
use one_student::{OneStudent, one_student};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

type AnyError = Box<dyn std::error::Error>;

const LESSONS_PER_DAY: [(&str, &[&str]); 6] = [
    ("2026-08-03", &["SICK", "SICK"]),
    ("2026-08-04", &["ABSENT", "PRESENT"]),
    ("2026-08-05", &["ABSENT", "EXCUSED"]),
    ("2026-08-06", &["LATE", "ABSENT"]),
    ("2026-08-07", &["ABSENT"]),
    ("2026-08-08", &["EXCUSED", "SICK"]),
];

struct School {
    ctx: TestCtx,
    term: String,
    classroom: Uuid,
    enrollment: Uuid,
}

async fn save_lessons(pool: &PgPool, enrollment: Uuid) -> TestResult {
    for (date, lessons) in LESSONS_PER_DAY {
        for status in lessons {
            sqlx::query(
                "INSERT INTO attendances (enrollment_id, schedule_id, date, status) \
                 VALUES ($1, gen_random_uuid(), $2::date, $3)",
            )
            .bind(enrollment)
            .bind(date)
            .bind(status)
            .execute(pool)
            .await?;
        }
    }
    Ok(())
}

async fn school_with_two_lessons_a_day(pool: &PgPool) -> Result<School, AnyError> {
    let OneStudent {
        world,
        semester,
        classroom,
        assignment,
        user,
        enrollment,
    } = one_student();
    seed_submission(pool, assignment, &[(enrollment, 90.0, None)]).await?;
    save_lessons(pool, enrollment).await?;
    let identity = MockIdentityPort::new()
        .with_user(
            "admin",
            Uuid::new_v4(),
            &[
                "attendances.read",
                "attendances.read-all",
                "report-cards.read",
                "report-cards.create",
                "homeroom-records.read",
                "homeroom-records.read-all",
            ],
        )
        .with_user(
            "student",
            user,
            &["student-scores.read-own", "dashboards.read-own"],
        );
    let ctx = setup_app(pool.clone(), world, identity).await?;
    Ok(School {
        ctx,
        term: format!("semesterId={semester}"),
        classroom,
        enrollment,
    })
}

async fn data(school: &School, path: &str, token: &str) -> Result<Value, AnyError> {
    let (status, body) = get(&school.ctx.app, path, Some(token)).await?;
    assert_eq!(status, StatusCode::OK, "{path} {body}");
    Ok(body["data"].clone())
}

#[sqlx::test(migrations = "./migrations")]
async fn every_page_counts_the_same_days(pool: PgPool) -> TestResult {
    let school = school_with_two_lessons_a_day(&pool).await?;
    let School {
        classroom, term, ..
    } = &school;
    let days = json!({ "sickDays": 2, "excusedDays": 1, "absentDays": 1 });

    let path = format!("/report-card-formats/classrooms/{classroom}/data?{term}&part=report");
    let print = data(&school, &path, "admin").await?;
    assert_eq!(print["students"][0]["absence"], days);

    let path = format!("/homeroom/classrooms/{classroom}/data?{term}");
    let homeroom = data(&school, &path, "admin").await?;
    let student = &homeroom["students"][0];
    for (name, count) in days.as_object().ok_or("no days")? {
        assert_eq!(&student[name], count, "{name}");
    }

    let path = format!("/homeroom/classrooms/{classroom}/ledger?{term}");
    let ledger = data(&school, &path, "admin").await?;
    assert_eq!(ledger["students"][0]["absence"], days);

    let path = "/student-report-cards/me/learning-summary";
    let summary = data(&school, path, "student").await?;
    assert_eq!(summary["absence"], days);

    let dashboard = data(&school, "/dashboards/me", "student").await?;
    assert_eq!(
        dashboard["student"]["attendance"],
        json!({ "present": 1, "late": 1, "sick": 2, "excused": 1, "absent": 1 })
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_report_card_without_stored_days_counts_days(pool: PgPool) -> TestResult {
    let school = school_with_two_lessons_a_day(&pool).await?;
    let (status, card) = post(
        &school.ctx.app,
        "/student-report-cards/generate",
        Some("admin"),
        json!({ "enrollmentId": school.enrollment }),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED, "{card}");
    let id = card["data"]["id"].as_str().ok_or("no card id")?;
    let detail = data(
        &school,
        &format!("/student-report-cards/{id}/detail"),
        "admin",
    )
    .await?;
    assert_eq!(
        detail["attendance"],
        json!({ "SICK": 2, "EXCUSED": 1, "ABSENT": 1 })
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_recap_counts_days_and_gives_the_class_percentage(pool: PgPool) -> TestResult {
    let school = school_with_two_lessons_a_day(&pool).await?;
    let class = format!("classroomIds={}&{}", school.classroom, school.term);
    let recap = data(&school, &format!("/attendances/recap?{class}"), "admin").await?;
    assert_eq!(recap["classPercentage"], 33.3);
    let student = &recap["students"][0];
    assert_eq!(
        (&student["total"], &student["percentage"], &student["SICK"]),
        (&json!(6), &json!(33.3), &json!(2))
    );
    let trend = data(
        &school,
        &format!("/attendances/recap/trend?{class}"),
        "admin",
    )
    .await?;
    assert_eq!(
        (&trend[0]["total"], &trend[0]["percentage"]),
        (&json!(6), &json!(33.3))
    );
    Ok(())
}
