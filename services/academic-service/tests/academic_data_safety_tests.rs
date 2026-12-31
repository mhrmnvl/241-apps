mod common;
#[path = "academic_data_safety_tests/empty_assignments.rs"]
mod empty_assignments;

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
    let id = assignment(&pool, &f).await?;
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
    schedule(&pool, id).await?;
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

async fn schedule(pool: &PgPool, id: Uuid) -> TestResult {
    sqlx::query("WITH kind AS (INSERT INTO time_slot_types (code,name) VALUES ('LESSON','Regular') RETURNING id),
        slot AS (INSERT INTO time_slots (name,start_time,end_time,\"order\",type_id) SELECT '1','08:00','09:00',1,id FROM kind RETURNING id)
        INSERT INTO schedules (teaching_assignment_id,time_slot_id,day) SELECT $1,id,'MONDAY' FROM slot").bind(id).execute(pool).await?;
    Ok(())
}

async fn assignment(pool: &PgPool, f: &Fixture) -> Result<Uuid, sqlx::Error> {
    f.app
        .identity
        .grant(
            "editor",
            &["teaching-assignments.read", "teaching-assignments.update"],
        )
        .await;
    sqlx::query_scalar(
        "INSERT INTO teaching_assignments (employee_id,classroom_id,subject_id,semester_id)
         VALUES (gen_random_uuid(),$1,$2,$3) RETURNING id",
    )
    .bind(f.class)
    .bind(f.subject)
    .bind(f.semester)
    .fetch_one(pool)
    .await
}

async fn other_semester(pool: &PgPool, f: &Fixture) -> Result<Uuid, sqlx::Error> {
    let kind = insert_semester_type(pool, "Genap", 2).await?;
    sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id, type_id, start_date)
         SELECT academic_year_id, $2, DATE '2999-07-01' FROM semesters WHERE id = $1 RETURNING id",
    )
    .bind(f.semester)
    .bind(kind)
    .fetch_one(pool)
    .await
}

async fn assert_scope_conflict(app: &TestApp, id: Uuid, payload: serde_json::Value) -> TestResult {
    let path = format!("/teaching-assignments/{id}");
    let (status, body) = app
        .bearer(Method::PATCH, &path, "editor", Some(payload.clone()))
        .await?;
    assert_eq!(status, StatusCode::CONFLICT, "{payload}: {body}");
    assert_eq!(body["code"], "TEACHING_ASSIGNMENT_SCOPE_LOCKED");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn running_assignment_keeps_its_scope_but_accepts_a_new_teacher_and_score(
    pool: PgPool,
) -> TestResult {
    let f = setup(&pool).await?;
    let id = assignment(&pool, &f).await?;
    let next = other_semester(&pool, &f).await?;
    let class: Uuid = sqlx::query_scalar(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, capacity)
         SELECT academic_year_id, grade_id, 'VII B', 30 FROM classrooms WHERE id = $1 RETURNING id",
    )
    .bind(f.class)
    .fetch_one(&pool)
    .await?;
    let subject: Uuid =
        sqlx::query_scalar("INSERT INTO subjects (name) VALUES ('Kimia') RETURNING id")
            .fetch_one(&pool)
            .await?;
    sqlx::query(
        "UPDATE semesters SET is_active = true, start_date = DATE '2999-01-01' WHERE id = $1",
    )
    .bind(f.semester)
    .execute(&pool)
    .await?;
    let teacher = Uuid::new_v4();
    let same = json!({"employeeId":teacher,"passingScore":85,"semesterId":f.semester,"subjectId":f.subject,"classroomId":f.class});
    let path = format!("/teaching-assignments/{id}");
    let (status, response) = f
        .app
        .bearer(Method::PATCH, &path, "editor", Some(same))
        .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["data"]["employeeId"], json!(teacher));
    assert_eq!(response["data"]["passingScore"], 85);
    for change in [
        json!({"classroomId":class}),
        json!({"subjectId":subject,"passingScore":12}),
        json!({"semesterId":next}),
    ] {
        assert_scope_conflict(&f.app, id, change).await?;
    }
    let (_, body) = f.app.bearer(Method::GET, &path, "editor", None).await?;
    assert_eq!(body["data"]["passingScore"], 85);
    assert_eq!(body["data"]["canChangeScope"], false);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn changing_semester_requires_two_unstarted_semesters(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    let id = assignment(&pool, &f).await?;
    let target = other_semester(&pool, &f).await?;
    let change = json!({"semesterId":target});
    let today = service_kit::time::today_jakarta(&service_kit::time::jakarta_tz()).to_string();
    for (source, destination, active) in [
        (None, Some("2999-07-01"), false),
        (Some(today.as_str()), Some("2999-07-01"), false),
        (Some("2000-01-01"), Some("2999-07-01"), false),
        (Some("2999-01-01"), Some("2000-01-01"), false),
        (Some("2999-01-01"), Some("2999-07-01"), true),
        (Some("2999-01-01"), None, false),
    ] {
        sqlx::query(
            "UPDATE semesters SET start_date = (CASE WHEN id=$1 THEN $2 ELSE $3 END)::text::date,
            end_date = CASE WHEN id=$1 AND $2 = '2000-01-01' THEN DATE '2000-06-01' END,
            is_active = (id=$1 AND $4) WHERE id IN ($1,$5)",
        )
        .bind(target)
        .bind(destination)
        .bind(source)
        .bind(active)
        .bind(f.semester)
        .execute(&pool)
        .await?;
        assert_scope_conflict(&f.app, id, change.clone()).await?;
    }
    sqlx::query("UPDATE semesters SET start_date=DATE '2999-07-01' WHERE id=$1")
        .bind(target)
        .execute(&pool)
        .await?;
    let path = format!("/teaching-assignments/{id}");
    let (status, body) = f
        .app
        .bearer(Method::PATCH, &path, "editor", Some(change))
        .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["semesterId"], json!(target));
    assert_eq!(body["data"]["canChangeScope"], true);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn timetable_freezes_a_future_assignment_even_after_the_form_opened(
    pool: PgPool,
) -> TestResult {
    let f = setup(&pool).await?;
    let id = assignment(&pool, &f).await?;
    let target = other_semester(&pool, &f).await?;
    sqlx::query("UPDATE semesters SET start_date=DATE '2999-01-01' WHERE id=$1")
        .bind(f.semester)
        .execute(&pool)
        .await?;
    let path = format!("/teaching-assignments?semesterId={}", f.semester);
    let (_, before) = f.app.bearer(Method::GET, &path, "editor", None).await?;
    assert_eq!(before["data"][0]["canChangeScope"], true);
    schedule(&pool, id).await?;
    assert_scope_conflict(&f.app, id, json!({"semesterId":target})).await?;
    let (_, after) = f.app.bearer(Method::GET, &path, "editor", None).await?;
    assert_eq!(after["data"][0]["canChangeScope"], false);
    refused(&f.app, &format!("/teaching-assignments/{id}"), "SCHEDULES").await?;
    sqlx::query("UPDATE schedules SET deleted_at = now() WHERE teaching_assignment_id = $1")
        .bind(id)
        .execute(&pool)
        .await?;
    let subject: Uuid =
        sqlx::query_scalar("INSERT INTO subjects (name) VALUES ('Biologi') RETURNING id")
            .fetch_one(&pool)
            .await?;
    let (status, updated) = f
        .app
        .bearer(
            Method::PATCH,
            &format!("/teaching-assignments/{id}"),
            "editor",
            Some(json!({"subjectId":subject})),
        )
        .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["data"]["subjectId"], json!(subject));
    assert_eq!(updated["data"]["canChangeScope"], true);
    Ok(())
}
