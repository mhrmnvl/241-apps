mod common;
#[path = "report_cards_and_rapor_tests/helpers.rs"]
mod helpers;
#[path = "report_cards_and_rapor_tests/one_student.rs"]
mod one_student;

use assessment_service::clients::academic_lookup::SemesterTypeCode;
use axum::http::StatusCode;
use common::{MockIdentityPort, TestResult};
use helpers::{get, put, seed_submission, setup_app};
use one_student::one_student;
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrations = "./migrations")]
async fn a_semester_stored_as_even_is_printed_as_genap(pool: PgPool) -> TestResult {
    let mut one = one_student();
    let semester = one
        .world
        .semesters
        .get_mut(&one.semester)
        .ok_or("no semester")?;
    semester.type_code = SemesterTypeCode::Even;
    semester.type_name = Some("Genap".to_owned());
    let (classroom, term) = (one.classroom, format!("semesterId={}", one.semester));
    seed_submission(&pool, one.assignment, &[(one.enrollment, 90.0, None)]).await?;
    let identity = MockIdentityPort::new().with_user(
        "admin",
        one.user,
        &[
            "report-cards.read",
            "homeroom-records.read",
            "homeroom-records.read-all",
            "homeroom-records.manage",
            "homeroom-records.manage-all",
        ],
    );
    let ctx = setup_app(pool, one.world, identity).await?;

    let (status, saved) = put(
        &ctx.app,
        &format!("/homeroom/classrooms/{classroom}/data?{term}"),
        Some("admin"),
        json!({ "students": [{ "enrollmentId": one.enrollment, "promotionStatus": "PROMOTED", "promotionTarget": "VIII" }] }),
    )
    .await?;
    assert_eq!(status, StatusCode::OK, "{saved}");

    let path = format!("/report-card-formats/classrooms/{classroom}/data?{term}&part=rapor");
    let (status, print) = get(&ctx.app, &path, Some("admin")).await?;
    assert_eq!(status, StatusCode::OK, "{print}");
    let student = &print["data"]["students"][0];
    assert_eq!(student["semesterLabel"], "2 (Genap)");
    assert_eq!(student["semesterName"], "Genap");

    let path = format!("/homeroom/classrooms/{classroom}/legger?{term}");
    let (status, legger) = get(&ctx.app, &path, Some("admin")).await?;
    assert_eq!(status, StatusCode::OK, "{legger}");
    assert_eq!(legger["data"]["semesterName"], "Genap");
    Ok(())
}
