mod common;
#[path = "report_card_print_tests/helpers.rs"]
mod helpers;
#[path = "report_card_print_tests/one_student.rs"]
mod one_student;

use assessment_service::clients::academic_lookup::SubjectPlacementRef;
use axum::http::StatusCode;
use common::{MockIdentityPort, TestResult};
use helpers::{TestCtx, get, make_assignment, seed_submission, setup_app};
use one_student::{OneStudent, one_student};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const READER: [&str; 5] = [
    "report-cards.read",
    "homeroom-records.read",
    "homeroom-records.read-all",
    "student-scores.read",
    "student-scores.read-all",
];

fn place(subject_id: Uuid, label: &str, sort_order: i32) -> SubjectPlacementRef {
    SubjectPlacementRef {
        subject_id,
        parent_label: Some(label.to_owned()),
        sort_order,
    }
}

async fn start(pool: PgPool, class: OneStudent) -> Result<(TestCtx, String), sqlx::Error> {
    seed_submission(&pool, class.assignment, &[(class.enrollment, 90.0, None)]).await?;
    let print = format!(
        "/report-card-formats/classrooms/{}/data?semesterId={}&part=scores",
        class.classroom, class.semester
    );
    let identity = MockIdentityPort::new()
        .with_user("admin", Uuid::new_v4(), &READER)
        .with_user("student", class.user, &["report-cards.read-own"]);
    let ctx = setup_app(pool, class.world, identity).await;
    Ok((
        ctx.map_err(|err| sqlx::Error::Configuration(err.to_string().into()))?,
        print,
    ))
}

#[sqlx::test(migrations = "./migrations")]
async fn nothing_is_printed_when_academic_does_not_tell_the_places(pool: PgPool) -> TestResult {
    let mut class = one_student();
    class.world.academic_knows_no_places = true;
    let (classroom, semester) = (class.classroom, class.semester);
    let (ctx, print) = start(pool, class).await?;
    let ledger = format!("/homeroom/classrooms/{classroom}/ledger?semesterId={semester}");
    let scores = format!("/final-scores/classrooms/{classroom}?semesterId={semester}");
    for path in [print, ledger, scores] {
        let (status, body) = get(&ctx.app, &path, Some("admin")).await?;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{path} {body}");
        assert_eq!(body["code"], "SUBJECT_ORDER_UNAVAILABLE");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_taught_subject_without_a_score_is_listed_once(pool: PgPool) -> TestResult {
    let mut class = one_student();
    let taught = class.world.teaching_assignments[&class.assignment].clone();
    let years = (taught.classroom_grade_id, taught.classroom_academic_year_id);
    let boarding = Uuid::new_v4();
    for _teacher in ["first", "second"] {
        let id = Uuid::new_v4();
        let assignment = make_assignment(
            id,
            class.classroom,
            boarding,
            class.semester,
            years,
            "Nahwu",
            Some(75),
        );
        class.world.teaching_assignments.insert(id, assignment);
    }
    let math = taught.subject_id;
    class.world.subject_places.extend([
        (math, place(math, "Umum", 1)),
        (boarding, place(boarding, "Mapel Kepesantrenan", 2)),
    ]);
    let (ctx, print) = start(pool, class).await?;
    let (status, _) = get(&ctx.app, &print, Some("student")).await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, body) = get(&ctx.app, &print, Some("admin")).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["data"]["students"][0]["unscoredSubjects"],
        json!([{ "subjectId": boarding, "name": "Nahwu" }])
    );
    assert_eq!(
        body["data"]["subjectPlacements"],
        json!([
            { "subjectId": math, "parentLabel": "Umum", "sortOrder": 1 },
            { "subjectId": boarding, "parentLabel": "Mapel Kepesantrenan", "sortOrder": 2 },
        ])
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_published_card_takes_the_places_of_subjects_no_longer_taught(
    pool: PgPool,
) -> TestResult {
    let mut class = one_student();
    let math = class.world.teaching_assignments[&class.assignment].subject_id;
    let [old_scored, old_empty] = [(); 2].map(|()| Uuid::new_v4());
    class.world.subject_places.extend([
        (old_scored, place(old_scored, "Mapel Kepesantrenan", 8)),
        (old_empty, place(old_empty, "Mapel Kepesantrenan", 7)),
        (math, place(math, "Umum", 1)),
    ]);
    let enrollment = class.enrollment;
    let (ctx, print) = start(pool.clone(), class).await?;
    let (_, live) = get(&ctx.app, &print, Some("admin")).await?;
    let mut stored: Value = live["data"]["students"][0].clone();
    stored["subjects"][0]["parentLabel"] = json!("Al-Quran");
    stored["subjects"][0]["subject"]["subjectId"] = json!(old_scored);
    stored["unscoredSubjects"] = json!([{ "subjectId": old_empty, "name": "Seni Budaya" }]);
    sqlx::query(
        "INSERT INTO report_cards (enrollment_id, total_average, is_published, print_snapshot) \
         VALUES ($1, 90, TRUE, $2)",
    )
    .bind(enrollment)
    .bind(&stored)
    .execute(&pool)
    .await?;

    let (status, body) = get(&ctx.app, &print, Some("admin")).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["data"]["students"][0]["subjects"], stored["subjects"],
        "the stored card stays as it was published"
    );
    let ids: Vec<&Value> = body["data"]["subjectPlacements"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|place| &place["subjectId"])
        .collect();
    assert_eq!(ids, [&json!(math), &json!(old_empty), &json!(old_scored)]);
    Ok(())
}
