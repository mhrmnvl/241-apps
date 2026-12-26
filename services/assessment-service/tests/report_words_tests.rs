mod common;
#[path = "report_card_print_tests/helpers.rs"]
mod helpers;
#[path = "report_card_print_tests/one_student.rs"]
mod one_student;

use assessment_service::clients::academic_lookup::ExtracurricularRoster;
use axum::http::StatusCode;
use common::{MockIdentityPort, TestResult};
use helpers::{TestCtx, get, patch, post, put, seed_submission, setup_app};
use one_student::{OneStudent, one_student};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

type AnyError = Box<dyn std::error::Error>;

const TODAYS_WORDS: [(&str, &str); 4] = [
    ("A", "Sangat baik"),
    ("B", "Baik"),
    ("C", "Cukup"),
    ("D", "Perlu bimbingan"),
];

fn scale(words: &[(&str, &str)]) -> Value {
    words
        .iter()
        .map(|(letter, label)| json!({ "letter": letter, "label": label }))
        .collect()
}

struct Printed {
    ctx: TestCtx,
    print_path: String,
    enrollment: Uuid,
    class_term: Value,
}

async fn save_letters(pool: &PgPool, enrollment: Uuid, club: Uuid, semester: Uuid) -> TestResult {
    sqlx::query(
        "INSERT INTO homeroom_records (enrollment_id, extracurriculars, worship_conduct, moral_conduct, diligence) \
         VALUES ($1, '[]'::jsonb, 'A', 'B', 'D')",
    )
    .bind(enrollment)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO extracurricular_scores (extracurricular_id, enrollment_id, semester_id, grade) \
         VALUES ($1, $2, $3, 'C')",
    )
    .bind(club)
    .bind(enrollment)
    .bind(semester)
    .execute(pool)
    .await?;
    Ok(())
}

async fn graded_student(pool: &PgPool) -> Result<Printed, AnyError> {
    let OneStudent {
        mut world,
        semester,
        classroom,
        assignment,
        user,
        enrollment,
    } = one_student();
    let club = Uuid::new_v4();
    world.extracurricular_rosters.insert(
        semester,
        vec![ExtracurricularRoster {
            id: club,
            name: "Pramuka".to_owned(),
            supervisor_employee_id: None,
            enrollment_ids: vec![enrollment],
        }],
    );
    seed_submission(pool, assignment, &[(enrollment, 90.0, None)]).await?;
    save_letters(pool, enrollment, club, semester).await?;
    let identity = MockIdentityPort::new()
        .with_user("student", user, &["student-scores.read-own"])
        .with_user(
            "admin",
            Uuid::new_v4(),
            &[
                "report-cards.read",
                "report-cards.create",
                "report-cards.update",
                "report-cards.publish",
                "homeroom-records.read",
                "homeroom-records.read-all",
            ],
        );
    Ok(Printed {
        ctx: setup_app(pool.clone(), world, identity).await?,
        print_path: format!(
            "/report-card-formats/classrooms/{classroom}/enrollments/{enrollment}/data?semesterId={semester}&part=report"
        ),
        enrollment,
        class_term: json!({ "classroomId": classroom, "semesterId": semester }),
    })
}

async fn printed_words(printed: &Printed) -> Result<[Value; 4], AnyError> {
    let (status, body) = get(&printed.ctx.app, &printed.print_path, Some("admin")).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    let student = &body["data"]["students"][0];
    assert_eq!(student["extracurriculars"][0]["predicate"], "C");
    Ok([
        student["personality"][0]["word"].clone(),
        student["personality"][1]["word"].clone(),
        student["extracurriculars"][0]["word"].clone(),
        student["personality"][2]["word"].clone(),
    ])
}

async fn save_words(ctx: &TestCtx, words: &Value) -> Result<(StatusCode, Value), AnyError> {
    put(
        &ctx.app,
        "/report-card-formats/settings",
        Some("admin"),
        json!({ "conductScale": words }),
    )
    .await
}

async fn publish(printed: &Printed) -> Result<String, AnyError> {
    let (status, card) = post(
        &printed.ctx.app,
        "/student-report-cards/generate",
        Some("admin"),
        json!({ "enrollmentId": printed.enrollment }),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED, "{card}");
    let id = card["data"]["id"].as_str().ok_or("no card id")?.to_owned();
    let path = format!("/student-report-cards/{id}/publish");
    let (status, body) = patch(&printed.ctx.app, &path, Some("admin"), None).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    Ok(id)
}

#[sqlx::test(migrations = "./migrations")]
async fn the_four_words_of_today_are_in_the_response(pool: PgPool) -> TestResult {
    let printed = graded_student(&pool).await?;
    assert_eq!(
        printed_words(&printed).await?,
        TODAYS_WORDS.map(|(_, word)| Value::from(word))
    );
    let path = "/student-report-cards/me/learning-summary";
    let (status, summary) = get(&printed.ctx.app, path, Some("student")).await?;
    assert_eq!(status, StatusCode::OK, "{summary}");
    assert_eq!(summary["data"]["personality"][0]["word"], "Sangat baik");
    assert_eq!(summary["data"]["extracurriculars"][0]["word"], "Cukup");
    let (status, settings) = get(
        &printed.ctx.app,
        "/report-card-formats/settings",
        Some("admin"),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(settings["data"]["conductScale"], scale(&TODAYS_WORDS));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_changed_word_reaches_drafts_but_no_published_report(pool: PgPool) -> TestResult {
    let printed = graded_student(&pool).await?;
    let mut changed = TODAYS_WORDS;
    changed[3].1 = "  Kurang  ";
    let id = publish(&printed).await?;
    let (status, saved) = save_words(&printed.ctx, &scale(&changed)).await?;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["data"]["conductScale"][3]["label"], "Kurang");
    assert_eq!(printed_words(&printed).await?[3], "Perlu bimbingan");

    let path = format!("/student-report-cards/{id}/detail");
    let (_, detail) = get(&printed.ctx.app, &path, Some("admin")).await?;
    assert_eq!(detail["data"]["personality"][2]["word"], "Perlu bimbingan");

    let (status, body) = post(
        &printed.ctx.app,
        "/student-report-cards/unpublish/bulk",
        Some("admin"),
        printed.class_term.clone(),
    )
    .await?;
    assert!(status.is_success(), "{status} {body}");
    assert_eq!(printed_words(&printed).await?[3], "Kurang");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_report_stored_without_words_keeps_the_words_of_today(pool: PgPool) -> TestResult {
    let printed = graded_student(&pool).await?;
    let id = publish(&printed).await?;
    let mut stored: Value = sqlx::query_scalar("SELECT print_snapshot FROM report_cards")
        .fetch_one(&pool)
        .await?;
    for list in ["personality", "extracurriculars"] {
        for item in stored[list].as_array_mut().ok_or("no list")? {
            item.as_object_mut().ok_or("no item")?.remove("word");
        }
    }
    sqlx::query("UPDATE report_cards SET print_snapshot = $1")
        .bind(stored)
        .execute(&pool)
        .await?;
    let changed = TODAYS_WORDS.map(|(letter, _)| (letter, "Kata baru"));
    assert_eq!(
        save_words(&printed.ctx, &scale(&changed)).await?.0,
        StatusCode::OK
    );
    assert_eq!(
        printed_words(&printed).await?,
        TODAYS_WORDS.map(|(_, word)| Value::from(word))
    );
    let path = format!("/student-report-cards/{id}/detail");
    let (_, detail) = get(&printed.ctx.app, &path, Some("admin")).await?;
    assert_eq!(detail["data"]["extracurriculars"][0]["word"], "Cukup");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn four_letters_with_a_word_each_are_required(pool: PgPool) -> TestResult {
    let printed = graded_student(&pool).await?;
    let [a, b, c, d] = TODAYS_WORDS;
    let long = "a".repeat(61);
    for refused in [
        scale(&[a, b, c]),
        scale(&[a, b, c, c]),
        scale(&[a, b, c, d, d]),
        scale(&[a, b, c, ("D", "   ")]),
        scale(&[a, b, c, ("D", &long)]),
        json!([]),
    ] {
        let (status, body) = save_words(&printed.ctx, &refused).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{refused}");
        assert_eq!(body["code"], "INVALID_PREDICATE_SCALE", "{refused}");
    }
    let (status, saved) = save_words(&printed.ctx, &scale(&[d, b, a, c])).await?;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["data"]["conductScale"], scale(&TODAYS_WORDS));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_update_replaces_words_that_never_reached_a_report(pool: PgPool) -> TestResult {
    sqlx::query(
        "INSERT INTO report_card_format_settings (key, print_place, conduct_scale) VALUES \
         ('school', 'Bandung', '[{\"minScore\": 90, \"letter\": \"A\", \"label\": \"Istimewa\"}]')",
    )
    .execute(&pool)
    .await?;
    let update = include_str!("../migrations/0009_report_words.sql")
        .replace("rapor_format_settings", "report_card_format_settings");
    sqlx::raw_sql(sqlx::AssertSqlSafe(update))
        .execute(&pool)
        .await?;
    let (place, words): (String, Value) =
        sqlx::query_as("SELECT print_place, conduct_scale FROM report_card_format_settings")
            .fetch_one(&pool)
            .await?;
    assert_eq!((place.as_str(), words), ("Bandung", scale(&TODAYS_WORDS)));
    Ok(())
}
