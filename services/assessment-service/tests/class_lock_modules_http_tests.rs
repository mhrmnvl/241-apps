mod common;
mod extra_cocurricular_http_tests {
    pub mod helpers;
}
mod rdm_http_tests {
    pub mod helpers;
}
mod report_cards_and_rapor_tests {
    pub mod helpers;
}

use std::time::Duration;

use assessment_service::platform::academic_lookup::ExtracurricularRoster;
use axum::http::StatusCode;
use common::{MockIdentityPort, TestResult};
use extra_cocurricular_http_tests::helpers as extra;
use rdm_http_tests::helpers as rdm;
use report_cards_and_rapor_tests::helpers as cards;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

async fn publish_card(pool: &PgPool, enrollment_id: Uuid) -> TestResult {
    sqlx::query("INSERT INTO report_cards (enrollment_id, is_published) VALUES ($1, TRUE)")
        .bind(enrollment_id)
        .execute(pool)
        .await?;
    Ok(())
}

struct ExtraClubs {
    ctx: extra::TestCtx,
    club: Uuid,
    locked_member: Uuid,
    open_member: Uuid,
    locked_classmate: Uuid,
}

async fn setup_two_class_club(pool: PgPool) -> Result<ExtraClubs, Box<dyn std::error::Error>> {
    let (year, semester, grade) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (locked_room, open_room, club) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (locked_member, open_member, locked_classmate) =
        (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let mut world = extra::ExtraCocurrWorld::default();
    extra::register_semester(&mut world, semester, year, "Ganjil", true);
    for (room, code) in [(locked_room, "VII-1"), (open_room, "VII-2")] {
        let (summary, _) = extra::make_classroom(room, code, grade, "Kelas 7", 7);
        world.classrooms.insert(room, summary);
    }
    for (id, room, name) in [
        (locked_member, locked_room, "Ahmad"),
        (locked_classmate, locked_room, "Budi"),
        (open_member, open_room, "Zaki"),
    ] {
        world.enrollments.insert(
            id,
            extra::make_enrollment(id, room, semester, name, "001", "9001", "MALE"),
        );
    }
    world.rosters_by_semester.insert(
        semester,
        vec![ExtracurricularRoster {
            id: club,
            name: "Pramuka".to_owned(),
            supervisor_employee_id: None,
            enrollment_ids: vec![locked_member, open_member],
        }],
    );
    let identity = MockIdentityPort::new().with_user(
        "admin",
        Uuid::new_v4(),
        &[
            "extracurricular-scores.manage",
            "extracurricular-scores.manage-all",
        ],
    );
    Ok(ExtraClubs {
        ctx: extra::setup_app(pool, world, identity).await?,
        club,
        locked_member,
        open_member,
        locked_classmate,
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn extracurricular_scores_reject_changes_in_a_locked_class_only(pool: PgPool) -> TestResult {
    let clubs = setup_two_class_club(pool.clone()).await?;
    publish_card(&pool, clubs.locked_classmate).await?;
    let url = format!("/extracurricular-scores/{}", clubs.club);
    let body = |locked_grade: Option<&str>| {
        json!({ "scores": [
            { "enrollmentId": clubs.open_member, "grade": "A" },
            { "enrollmentId": clubs.locked_member, "grade": locked_grade }
        ] })
    };
    let (status, rejected) =
        extra::put(&clubs.ctx.app, &url, Some("admin"), body(Some("B"))).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(rejected["code"], "CLASSROOM_LOCKED");
    let saved = "SELECT enrollment_id FROM extracurricular_scores";
    let rows: Vec<Uuid> = sqlx::query_scalar(saved).fetch_all(&pool).await?;
    assert_eq!(rows, [] as [uuid::Uuid; 0]);

    let (status, _) = extra::put(&clubs.ctx.app, &url, Some("admin"), body(None)).await?;
    assert_eq!(status, StatusCode::OK);
    let rows: Vec<Uuid> = sqlx::query_scalar(saved).fetch_all(&pool).await?;
    assert_eq!(rows, vec![clubs.open_member]);
    let homeroom: Vec<Uuid> = sqlx::query_scalar("SELECT enrollment_id FROM homeroom_records")
        .fetch_all(&pool)
        .await?;
    assert_eq!(homeroom, vec![clubs.open_member]);
    Ok(())
}

fn rdm_workbook() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let template = rdm::build_styled_template(
        "sumatif",
        "IX.A/Informatika",
        &[("260001", "0143909888", "Ahmad")],
    )?;
    let sheet = "<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>\
        <row r=\"2\"><c r=\"B2\" t=\"inlineStr\"><is><t>UH 1</t></is></c><c r=\"E2\" t=\"inlineStr\"><is><t>IX.A/Informatika</t></is></c></row>\
        <row r=\"7\"><c r=\"C7\" t=\"inlineStr\"><is><t>260001</t></is></c><c r=\"F7\"><v>85</v></c></row>\
        </sheetData></worksheet>";
    rdm::replace_zip_entry(&template, "xl/worksheets/sheet1.xml", sheet.as_bytes())
}

#[sqlx::test(migrations = "./migrations")]
async fn rdm_import_after_preview_writes_nothing_once_the_class_is_locked(
    pool: PgPool,
) -> TestResult {
    let (room, semester) = (Uuid::new_v4(), Uuid::new_v4());
    let pupil = rdm::make_enrollment(room, semester, Some("260001"), None, "Ahmad", "ACTIVE");
    let classmate = rdm::make_enrollment(room, semester, Some("260002"), None, "Budi", "ACTIVE");
    let env = rdm::setup_rdm_env(
        pool.clone(),
        "IX.A",
        "Informatika",
        &[pupil, classmate.clone()],
    )
    .await?;
    let item = rdm::seed_item(&pool, env.ta_id, "UH 1", "DAILY", 100.0, None, None).await?;
    let workbook = rdm_workbook()?;
    let ta_id = env.ta_id.to_string();
    let fields = [("teachingAssignmentId", ta_id.as_str())];
    let send = |uri: &'static str| {
        rdm::send_multipart(
            &env.app,
            uri,
            rdm::TEACHER_TOKEN,
            &fields,
            Some(("file", "import.xlsx", rdm::XLSX_MIME, workbook.as_slice())),
        )
    };
    let (status, preview) = send("/assessment-items/rdm/import/preview").await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(preview["data"]["sheets"][0]["scoresToWrite"], 1);
    publish_card(&pool, classmate.id).await?;
    let (status, rejected) = send("/assessment-items/rdm/import").await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(rejected["code"], "CLASSROOM_LOCKED");
    let written: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM student_scores WHERE assessment_item_id = $1")
            .bind(item)
            .fetch_one(&pool)
            .await?;
    assert_eq!(written, 0);
    Ok(())
}

fn publish_world(
    classroom: Uuid,
    semester: Uuid,
    assignment: Uuid,
    enrollment: Uuid,
) -> cards::RaporWorld {
    let (year, grade, subject, user) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let mut world = cards::RaporWorld::default();
    cards::register_semester(&mut world, semester, year, "Ganjil", "2026/2027", true);
    world.classrooms.insert(
        classroom,
        cards::make_classroom(classroom, "7A", "Kelas 7A", grade, 7, "Kelas 7"),
    );
    world.teaching_assignments.insert(
        assignment,
        cards::make_assignment(
            assignment,
            classroom,
            subject,
            semester,
            (grade, year),
            "Fikih",
            Some(75),
        ),
    );
    world.enrollments.insert(
        enrollment,
        cards::make_enrollment(
            enrollment,
            Uuid::new_v4(),
            classroom,
            semester,
            user,
            "Ahmad",
            "1001",
        ),
    );
    world
        .profiles
        .insert(user, cards::make_profile(user, "Ahmad", "MALE"));
    world
}

async fn assert_waits_for_class_guard(
    pool: &PgPool,
    app: &axum::Router,
    uri: &str,
    classroom: Uuid,
    semester: Uuid,
) -> TestResult {
    let mut guard = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("score-class:{classroom}:{semester}"))
        .execute(&mut *guard)
        .await?;
    let request = cards::post(
        app,
        uri,
        Some("admin"),
        json!({ "classroomId": classroom, "semesterId": semester }),
    );
    tokio::pin!(request);
    let early = tokio::time::timeout(Duration::from_secs(2), &mut request).await;
    assert!(early.is_err(), "{uri} did not wait for the class guard");
    guard.commit().await?;
    let (status, _) = request.await?;
    assert_eq!(status, StatusCode::CREATED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn publish_and_unpublish_wait_for_the_class_guard(pool: PgPool) -> TestResult {
    let (classroom, semester) = (Uuid::new_v4(), Uuid::new_v4());
    let (assignment, enrollment) = (Uuid::new_v4(), Uuid::new_v4());
    cards::seed_submission(&pool, assignment, &[(enrollment, 80.0, None)]).await?;
    let world = publish_world(classroom, semester, assignment, enrollment);
    let identity = MockIdentityPort::new().with_user(
        "admin",
        Uuid::new_v4(),
        &["report-cards.read", "report-cards.publish"],
    );
    let ctx = cards::setup_app(pool.clone(), world, identity, None).await?;
    for (uri, published) in [
        ("/student-report-cards/publish/bulk", true),
        ("/student-report-cards/unpublish/bulk", false),
    ] {
        assert_waits_for_class_guard(&pool, &ctx.app, uri, classroom, semester).await?;
        let stored: bool = sqlx::query_scalar("SELECT is_published FROM report_cards")
            .fetch_one(&pool)
            .await?;
        assert_eq!(stored, published);
    }
    Ok(())
}
