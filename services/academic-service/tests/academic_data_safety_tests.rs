mod common;

use axum::http::{Method, StatusCode};
use common::semester_types::insert_semester_type;
use common::{TestApp, TestResult};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

#[sqlx::test(migrations = "./migrations")]
async fn member_changes_require_the_loaded_roster(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    app.identity
        .grant("admin", &["extracurriculars.manage"])
        .await;
    let club: Uuid =
        sqlx::query_scalar("INSERT INTO extracurriculars (name) VALUES ('KIR') RETURNING id")
            .fetch_one(&pool)
            .await?;
    let path = format!(
        "/extracurriculars/{club}/members?semesterId={}",
        Uuid::new_v4()
    );
    let change = |id: Uuid| Some(json!({"enrollmentIds":[id],"expectedEnrollmentIds":[]}));
    let (a, b) = tokio::join!(
        app.bearer(Method::PUT, &path, "admin", change(Uuid::new_v4())),
        app.bearer(Method::PUT, &path, "admin", change(Uuid::new_v4()))
    );
    let statuses = [a?.0, b?.0];
    assert!(statuses.contains(&StatusCode::OK));
    assert!(statuses.contains(&StatusCode::CONFLICT));
    let missing = Some(json!({"enrollmentIds":[]}));
    assert_eq!(
        app.bearer(Method::PUT, &path, "admin", missing).await?.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let stale = Some(json!({"enrollmentIds":[],"expectedEnrollmentIds":[]}));
    assert_eq!(
        app.bearer(Method::PUT, &path, "admin", stale).await?.0,
        StatusCode::CONFLICT
    );
    let members: Vec<Uuid> = sqlx::query_scalar(
        "SELECT enrollment_id FROM extracurricular_members WHERE extracurricular_id=$1",
    )
    .bind(club)
    .fetch_all(&pool)
    .await?;
    assert_eq!(members.len(), 1);
    let empty = Some(json!({"enrollmentIds":[],"expectedEnrollmentIds":members}));
    let (status, body) = app.bearer(Method::PUT, &path, "admin", empty).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"], json!([]));
    Ok(())
}

struct Fixture {
    app: TestApp,
    grade: Uuid,
    class: Uuid,
    curriculum: Uuid,
    subject: Uuid,
    semester: Uuid,
}

async fn setup(pool: &PgPool) -> Result<Fixture, sqlx::Error> {
    let app = TestApp::new(pool.clone());
    app.identity
        .grant(
            "admin",
            &[
                "classrooms.delete",
                "subjects.delete",
                "curricula.delete",
                "teaching-assignments.delete",
            ],
        )
        .await;
    let year: Uuid = sqlx::query_scalar(
        "INSERT INTO academic_years (name,start_year) VALUES ('2020/2021',2020) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let kind = insert_semester_type(pool, "Ganjil", 1).await?;
    let semester = sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id,type_id) VALUES ($1,$2) RETURNING id",
    )
    .bind(year)
    .bind(kind)
    .fetch_one(pool)
    .await?;
    let grade = sqlx::query_scalar("INSERT INTO grades (level,name) VALUES (7,'VII') RETURNING id")
        .fetch_one(pool)
        .await?;
    let class = sqlx::query_scalar("INSERT INTO classrooms (academic_year_id,grade_id,code,capacity) VALUES ($1,$2,'VII A',30) RETURNING id").bind(year).bind(grade).fetch_one(pool).await?;
    let curriculum = sqlx::query_scalar(
        "INSERT INTO curricula (academic_year_id,name) VALUES ($1,'K13') RETURNING id",
    )
    .bind(year)
    .fetch_one(pool)
    .await?;
    let subject = sqlx::query_scalar("INSERT INTO subjects (name) VALUES ('Fisika') RETURNING id")
        .fetch_one(pool)
        .await?;
    sqlx::query("INSERT INTO grade_academic_years (grade_id,academic_year_id,curriculum_id) VALUES ($1,$2,$3)").bind(grade).bind(year).bind(curriculum).execute(pool).await?;
    Ok(Fixture {
        app,
        grade,
        class,
        curriculum,
        subject,
        semester,
    })
}

async fn refused(app: &TestApp, path: &str, reason: &str) -> TestResult {
    let (status, body) = app.bearer(Method::DELETE, path, "admin", None).await?;
    assert_eq!(status, StatusCode::CONFLICT, "{path} {body}");
    assert_eq!(body["data"]["dependent"], reason);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn old_curriculum_links_protect_grades_and_subjects(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    sqlx::query("INSERT INTO curriculum_subjects (curriculum_id,subject_id) VALUES ($1,$2)")
        .bind(f.curriculum)
        .bind(f.subject)
        .execute(&pool)
        .await?;
    refused(&f.app, &format!("/grades/{}", f.grade), "CLASSROOMS").await?;
    refused(
        &f.app,
        &format!("/curricula/{}", f.curriculum),
        "GRADE_ACADEMIC_YEARS",
    )
    .await?;
    refused(
        &f.app,
        &format!("/subjects/{}", f.subject),
        "CURRICULUM_SUBJECTS",
    )
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn classroom_delete_needs_a_successful_empty_enrollment_check(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    let path = format!("/classrooms/{}", f.class);
    f.app
        .student_lookup
        .set_classroom_enrollments(f.class, 1)
        .await;
    refused(&f.app, &path, "ENROLLED_STUDENTS").await?;
    f.app.student_lookup.set_fail_503(true);
    assert_eq!(
        f.app.bearer(Method::DELETE, &path, "admin", None).await?.0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    f.app.student_lookup.set_fail_503(false);
    f.app
        .student_lookup
        .set_classroom_enrollments(f.class, 0)
        .await;
    assert_eq!(
        f.app.bearer(Method::DELETE, &path, "admin", None).await?.0,
        StatusCode::NO_CONTENT
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn only_unscheduled_future_assignments_can_be_deleted(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    let id: Uuid = sqlx::query_scalar("INSERT INTO teaching_assignments (employee_id,classroom_id,subject_id,semester_id) VALUES (gen_random_uuid(),$1,$2,$3) RETURNING id").bind(f.class).bind(f.subject).bind(f.semester).fetch_one(&pool).await?;
    let path = format!("/teaching-assignments/{id}");
    let blocked = || refused(&f.app, &path, "POSSIBLE_SCORES");
    blocked().await?;
    for (active, start) in [(false, "2000-07-01"), (true, "2999-07-01")] {
        sqlx::query(
            "UPDATE semesters SET is_active = $1, start_date = $2::text::date WHERE id = $3",
        )
        .bind(active)
        .bind(start)
        .bind(f.semester)
        .execute(&pool)
        .await?;
        blocked().await?;
    }
    refused(
        &f.app,
        &format!("/classrooms/{}", f.class),
        "TEACHING_ASSIGNMENTS",
    )
    .await?;
    refused(
        &f.app,
        &format!("/subjects/{}", f.subject),
        "TEACHING_ASSIGNMENTS",
    )
    .await?;
    sqlx::query("UPDATE semesters SET is_active=false WHERE id=$1")
        .bind(f.semester)
        .execute(&pool)
        .await?;
    sqlx::query("WITH kind AS (INSERT INTO time_slot_types (code,name) VALUES ('LESSON','Regular') RETURNING id),
        slot AS (INSERT INTO time_slots (name,start_time,end_time,\"order\",type_id) SELECT '1','08:00','09:00',1,id FROM kind RETURNING id)
        INSERT INTO schedules (teaching_assignment_id,time_slot_id,day) SELECT $1,id,'MONDAY' FROM slot").bind(id).execute(&pool).await?;
    refused(&f.app, &path, "SCHEDULES").await?;
    sqlx::query("UPDATE schedules SET deleted_at=now() WHERE teaching_assignment_id=$1")
        .bind(id)
        .execute(&pool)
        .await?;
    assert_eq!(
        f.app.bearer(Method::DELETE, &path, "admin", None).await?.0,
        StatusCode::NO_CONTENT
    );
    Ok(())
}
