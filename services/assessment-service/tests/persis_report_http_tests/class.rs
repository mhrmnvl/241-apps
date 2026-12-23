use assessment_service::platform::academic_lookup::AcademicSettingSummary;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt as _;
use uuid::Uuid;

use crate::common::MockIdentityPort;
use crate::world_helpers::{
    ReportWorld, TestCtx, make_assignment, make_classroom, make_enrollment, make_profile,
    register_semester, seed_submission, setup_app,
};

pub const OPERATOR: Option<&str> = Some("operator");

pub struct ClassSetup {
    pub ctx: TestCtx,
    pub url: String,
    pub last_student: Uuid,
}

async fn seed_levels(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
    levels: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO cocurricular_activities (classroom_id, semester_id, dimension, description, \
         created_by_user_id, submitted_at, submitted_by_id, submitted_scores) \
         VALUES ($1, $2, 'Kebersihan', 'Piket', gen_random_uuid(), NOW(), gen_random_uuid(), $3)",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .bind(levels)
    .execute(pool)
    .await?;
    Ok(())
}

struct ClassIds {
    year: Uuid,
    semester: Uuid,
    grade: Uuid,
    classroom: Uuid,
}

fn class_world(ids: &ClassIds) -> ReportWorld {
    let mut world = ReportWorld {
        setting: Some(AcademicSettingSummary {
            default_passing_score: Some(75),
            weekly_holidays: vec![5],
            school_name: None,
            school_address: None,
        }),
        ..ReportWorld::default()
    };
    register_semester(
        &mut world,
        ids.semester,
        ids.year,
        "Ganjil",
        "2026/2027",
        true,
    );
    world.classrooms.insert(
        ids.classroom,
        make_classroom(ids.classroom, "7A", "Kelas 7A", ids.grade, 7, "Kelas 7"),
    );
    world
}

fn add_student(world: &mut ReportWorld, ids: &ClassIds, name: &str, number: &str) -> Uuid {
    let [id, student, user] = std::array::from_fn(|_| Uuid::new_v4());
    let (classroom, semester) = (ids.classroom, ids.semester);
    let enrollment = make_enrollment(id, student, classroom, semester, user, name, number);
    world.enrollments.insert(id, enrollment);
    id
}

fn add_subject(world: &mut ReportWorld, ids: &ClassIds, name: &str, teacher: &str) -> Uuid {
    let [id, subject, user] = std::array::from_fn(|_| Uuid::new_v4());
    let grade_and_year = (ids.grade, ids.year);
    let (classroom, semester) = (ids.classroom, ids.semester);
    let mut assignment = make_assignment(
        id,
        classroom,
        subject,
        semester,
        grade_and_year,
        name,
        Some(75),
    );
    assignment.employee_user_id = Some(user);
    world.teaching_assignments.insert(id, assignment);
    let profile = make_profile(user, teacher, "MALE");
    world.profiles.insert(user, profile);
    id
}

pub async fn setup(pool: PgPool) -> Result<ClassSetup, Box<dyn std::error::Error>> {
    let [year, semester, grade, classroom] = std::array::from_fn(|_| Uuid::new_v4());
    let ids = ClassIds {
        year,
        semester,
        grade,
        classroom,
    };
    let mut world = class_world(&ids);
    let ahmad = add_student(&mut world, &ids, "Ahmad", "0012");
    let budi = add_student(&mut world, &ids, "Budi", "0045");
    let candra = add_student(&mut world, &ids, "Candra", "0078");
    let tafsir = add_subject(&mut world, &ids, "Tafsir Al-Qur'an", "Asep Hidayat, S.Pd.I");
    let tahfidz = add_subject(&mut world, &ids, "Tahfidz", "Lulu");
    let scores = [(ahmad, 72.0, None), (budi, 0.0, None)];
    seed_submission(&pool, tafsir, &scores).await?;
    let scores = [
        (ahmad, 90.0, None),
        (budi, 75.0, None),
        (candra, 60.0, None),
    ];
    seed_submission(&pool, tahfidz, &scores).await?;
    let levels = json!({ ahmad.to_string(): "SB", budi.to_string(): "C" });
    seed_levels(&pool, classroom, semester, &levels).await?;
    let identity = MockIdentityPort::new()
        .with_user("operator", Uuid::new_v4(), &["persis-reports.manage"])
        .with_user("teacher", Uuid::new_v4(), &["report-cards.read"]);
    Ok(ClassSetup {
        ctx: setup_app(pool, world, identity, None).await?,
        url: format!("/persis-reports/classrooms/{classroom}"),
        last_student: candra,
    })
}

pub async fn upload(
    app: &Router,
    url: &str,
    file_name: &str,
    file: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut body = format!(
        "--XX\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{file_name}\"\r\n\
         Content-Type: application/zip\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(file);
    body.extend_from_slice(b"\r\n--XX--\r\n");
    let request = Request::post(format!("{url}/package"))
        .header("authorization", "Bearer operator")
        .header("content-type", "multipart/form-data; boundary=XX")
        .body(Body::from(body))?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

pub async fn download(
    app: &Router,
    uri: &str,
) -> Result<(StatusCode, String, Vec<u8>), Box<dyn std::error::Error>> {
    let request = Request::get(uri)
        .header("authorization", "Bearer operator")
        .body(Body::empty())?;
    let response = app.clone().oneshot(request).await?;
    let status = response.status();
    let name = response
        .headers()
        .get("content-disposition")
        .map_or("", |value| value.to_str().unwrap_or(""))
        .to_owned();
    let bytes = to_bytes(response.into_body(), usize::MAX).await?;
    Ok((status, name, bytes.to_vec()))
}

pub async fn stored_packages(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT count(*) FROM persis_report_packages")
        .fetch_one(pool)
        .await
}
