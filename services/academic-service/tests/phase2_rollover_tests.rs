mod common;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use academic_service::app::build_router;
use academic_service::platform::hr_lookup::HrLookupPort;
use academic_service::platform::profile_lookup::ProfileLookupPort;
use academic_service::platform::student_lookup::{RolloverCounts, StudentLookupPort, StudentRef};
use academic_service::state::AcademicState;
use async_trait::async_trait;
use axum::http::{Method, StatusCode};
use common::{
    MockHrLookup, MockProfileLookup, RolloverCall, StubIdentityPort, TEST_PROV_TOKEN, TestApp,
    TestResult, send_json,
};
use platform_core::error::AppError;
use platform_core::identity::IdentityPort;
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use utoipa::OpenApi;
use uuid::Uuid;

struct RolloverFixture {
    year1: Uuid,
    sem_odd: Uuid,
    sem_even: Uuid,
    sem_other_year: Uuid,
    sem_deleted: Uuid,
    sem_deleted_year: Uuid,
    c1: Uuid,
    c2: Uuid,
    emp1: Uuid,
    emp_existing: Uuid,
    subj1: Uuid,
    slot1: Uuid,
    slot2: Uuid,
    target_ta2: Uuid,
}

async fn grant_rollover_tokens(app: &TestApp) {
    app.identity.grant("read_only", &["semesters.read"]).await;
    app.identity.grant("admin", &["semesters.create"]).await;
}

async fn insert_year(
    pool: &PgPool,
    name: &str,
    start_year: i32,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO academic_years (name, start_year, is_active, deleted_at)
         VALUES ($1, $2, false, CASE WHEN $3 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(name)
    .bind(start_year)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_sem_type(pool: &PgPool, name: &str, sequence: i32) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO semester_types (name, sequence) VALUES ($1, $2) RETURNING id")
        .bind(name)
        .bind(sequence)
        .fetch_one(pool)
        .await
}

async fn insert_semester(
    pool: &PgPool,
    year_id: Uuid,
    type_id: Uuid,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id, type_id, is_active, deleted_at)
         VALUES ($1, $2, false, CASE WHEN $3 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(year_id)
    .bind(type_id)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_classroom(
    pool: &PgPool,
    year_id: Uuid,
    grade_id: Uuid,
    code: &str,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO classrooms (academic_year_id, grade_id, code, capacity, deleted_at)
         VALUES ($1, $2, $3, 30, CASE WHEN $4 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(year_id)
    .bind(grade_id)
    .bind(code)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_subject(pool: &PgPool, name: &str, deleted: bool) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO subjects (name, deleted_at)
         VALUES ($1, CASE WHEN $2 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(name)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_supervisor(
    pool: &PgPool,
    classroom_id: Uuid,
    employee_id: Uuid,
    semester_id: Uuid,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO classroom_supervisors (classroom_id, employee_id, semester_id, deleted_at)
         VALUES ($1, $2, $3, CASE WHEN $4 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(classroom_id)
    .bind(employee_id)
    .bind(semester_id)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_ta(
    pool: &PgPool,
    employee_id: Uuid,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
    passing_score: Option<i32>,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO teaching_assignments
            (employee_id, classroom_id, subject_id, semester_id, passing_score, deleted_at)
         VALUES ($1, $2, $3, $4, $5, CASE WHEN $6 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(employee_id)
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .bind(passing_score)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_slot(
    pool: &PgPool,
    type_id: Uuid,
    name: &str,
    start: &str,
    end: &str,
    order: i32,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO time_slots (type_id, name, start_time, end_time, \"order\", deleted_at)
         VALUES ($1, $2, $3::time, $4::time, $5, CASE WHEN $6 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(type_id)
    .bind(name)
    .bind(start)
    .bind(end)
    .bind(order)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_schedule(
    pool: &PgPool,
    ta_id: Uuid,
    slot_id: Uuid,
    day: &str,
    room: Option<&str>,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO schedules (teaching_assignment_id, time_slot_id, day, room, deleted_at)
         VALUES ($1, $2, $3, $4, CASE WHEN $5 THEN now() ELSE NULL END)
         RETURNING id",
    )
    .bind(ta_id)
    .bind(slot_id)
    .bind(day)
    .bind(room)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn seed_rollover_schedules(
    pool: &PgPool,
    ta1: Uuid,
    ta2: Uuid,
    target_ta2: Uuid,
) -> Result<(Uuid, Uuid), sqlx::Error> {
    let slot_type: Uuid = sqlx::query_scalar(
        "INSERT INTO time_slot_types (code, name) VALUES ('LESSON', 'Pelajaran') RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let slot1 = insert_slot(pool, slot_type, "Jam 1", "07:00", "07:40", 1, false).await?;
    let slot2 = insert_slot(pool, slot_type, "Jam 2", "07:40", "08:20", 2, false).await?;
    let slot_del = insert_slot(pool, slot_type, "Jam Del", "08:20", "09:00", 3, true).await?;

    insert_schedule(pool, ta1, slot1, "MONDAY", Some("R-101"), false).await?;
    insert_schedule(pool, ta1, slot2, "TUESDAY", None, false).await?;
    insert_schedule(pool, ta1, slot_del, "WEDNESDAY", None, false).await?;
    insert_schedule(pool, ta1, slot1, "THURSDAY", None, true).await?;

    insert_schedule(pool, ta2, slot1, "MONDAY", Some("R-102"), false).await?;
    insert_schedule(pool, ta2, slot2, "FRIDAY", Some("R-105"), false).await?;
    insert_schedule(pool, target_ta2, slot1, "MONDAY", Some("OLD"), true).await?;
    insert_schedule(pool, target_ta2, slot2, "FRIDAY", Some("R-105"), false).await?;
    Ok((slot1, slot2))
}

struct BaseEntities {
    year1: Uuid,
    sem_odd: Uuid,
    sem_even: Uuid,
    sem_other_year: Uuid,
    sem_deleted: Uuid,
    sem_deleted_year: Uuid,
    c1: Uuid,
    c2: Uuid,
    c_del: Uuid,
}

struct SeededClassrooms {
    c1: Uuid,
    c2: Uuid,
    c_del: Uuid,
}

async fn seed_classrooms(pool: &PgPool, year1: Uuid) -> Result<SeededClassrooms, sqlx::Error> {
    let grade: Uuid =
        sqlx::query_scalar("INSERT INTO grades (level, name) VALUES (7, 'Kelas VII') RETURNING id")
            .fetch_one(pool)
            .await?;
    let c1 = insert_classroom(pool, year1, grade, "VII-A", false).await?;
    let c2 = insert_classroom(pool, year1, grade, "VII-B", false).await?;
    let c_del = insert_classroom(pool, year1, grade, "VII-C", true).await?;
    Ok(SeededClassrooms { c1, c2, c_del })
}

async fn seed_semesters_and_classrooms(pool: &PgPool) -> Result<BaseEntities, sqlx::Error> {
    let year1 = insert_year(pool, "2025/2026", 2025, false).await?;
    let year2 = insert_year(pool, "2026/2027", 2026, false).await?;
    let year_del = insert_year(pool, "2024/2025", 2024, true).await?;
    let t_odd = insert_sem_type(pool, "Ganjil", 1).await?;
    let t_even = insert_sem_type(pool, "Genap", 2).await?;
    let t_del = insert_sem_type(pool, "Deleted", 3).await?;
    let sem_odd = insert_semester(pool, year1, t_odd, false).await?;
    let sem_even = insert_semester(pool, year1, t_even, false).await?;
    let sem_other_year = insert_semester(pool, year2, t_even, false).await?;
    let sem_deleted = insert_semester(pool, year1, t_del, true).await?;
    let sem_deleted_year = insert_semester(pool, year_del, t_odd, false).await?;
    let cls = seed_classrooms(pool, year1).await?;
    Ok(BaseEntities {
        year1,
        sem_odd,
        sem_even,
        sem_other_year,
        sem_deleted,
        sem_deleted_year,
        c1: cls.c1,
        c2: cls.c2,
        c_del: cls.c_del,
    })
}

async fn seed_supervisors(
    pool: &PgPool,
    base: &BaseEntities,
) -> Result<(Uuid, Uuid, Uuid), sqlx::Error> {
    let (emp1, emp2, emp3, emp_existing) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    insert_supervisor(pool, base.c1, emp1, base.sem_odd, false).await?;
    insert_supervisor(pool, base.c2, emp2, base.sem_odd, false).await?;
    insert_supervisor(pool, base.c_del, emp3, base.sem_odd, false).await?;
    insert_supervisor(pool, base.c1, emp3, base.sem_odd, true).await?;
    insert_supervisor(pool, base.c1, emp3, base.sem_even, true).await?;
    insert_supervisor(pool, base.c2, emp_existing, base.sem_even, false).await?;
    Ok((emp1, emp2, emp_existing))
}

async fn seed_rollover_fixture(pool: &PgPool) -> Result<RolloverFixture, sqlx::Error> {
    let base = seed_semesters_and_classrooms(pool).await?;
    let (emp1, emp2, emp_existing) = seed_supervisors(pool, &base).await?;
    let subj1 = insert_subject(pool, "Matematika", false).await?;
    let subj2 = insert_subject(pool, "IPA", false).await?;
    let subj_del = insert_subject(pool, "Mapel Hapus", true).await?;
    let ta1 = insert_ta(pool, emp1, base.c1, subj1, base.sem_odd, Some(88), false).await?;
    let ta2 = insert_ta(pool, emp2, base.c2, subj2, base.sem_odd, Some(80), false).await?;
    insert_ta(pool, emp1, base.c1, subj_del, base.sem_odd, Some(75), false).await?;
    insert_ta(pool, emp2, base.c1, subj2, base.sem_odd, Some(75), true).await?;
    let target_ta2 = insert_ta(pool, emp2, base.c2, subj2, base.sem_even, Some(70), false).await?;
    let (slot1, slot2) = seed_rollover_schedules(pool, ta1, ta2, target_ta2).await?;

    Ok(RolloverFixture {
        year1: base.year1,
        sem_odd: base.sem_odd,
        sem_even: base.sem_even,
        sem_other_year: base.sem_other_year,
        sem_deleted: base.sem_deleted,
        sem_deleted_year: base.sem_deleted_year,
        c1: base.c1,
        c2: base.c2,
        emp1,
        emp_existing,
        subj1,
        slot1,
        slot2,
        target_ta2,
    })
}

async fn post_rollover(
    app: &TestApp,
    token: Option<&str>,
    source: Uuid,
    target: Uuid,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(
        &app.router,
        Method::POST,
        "/semester-rollovers",
        token,
        None,
        Some(json!({ "sourceSemesterId": source, "targetSemesterId": target })),
    )
    .await
}

async fn assert_not_found_validations(app: &TestApp, fx: &RolloverFixture) -> TestResult {
    let missing = Uuid::new_v4();
    let (st_missing_src, _) = post_rollover(app, Some("admin"), missing, fx.sem_even).await?;
    let (st_missing_tgt, _) = post_rollover(app, Some("admin"), fx.sem_odd, missing).await?;
    let (st_deleted_sem, _) =
        post_rollover(app, Some("admin"), fx.sem_deleted, fx.sem_even).await?;
    let (st_deleted_year, _) =
        post_rollover(app, Some("admin"), fx.sem_deleted_year, fx.sem_even).await?;
    assert_eq!(
        (
            st_missing_src,
            st_missing_tgt,
            st_deleted_sem,
            st_deleted_year
        ),
        (
            StatusCode::NOT_FOUND,
            StatusCode::NOT_FOUND,
            StatusCode::NOT_FOUND,
            StatusCode::NOT_FOUND
        )
    );
    Ok(())
}

async fn assert_auth_and_validations(app: &TestApp, fx: &RolloverFixture) -> TestResult {
    let (st_unauth, _) = post_rollover(app, None, fx.sem_odd, fx.sem_even).await?;
    let (st_forbid, _) = post_rollover(app, Some("read_only"), fx.sem_odd, fx.sem_even).await?;
    assert_eq!(
        (st_unauth, st_forbid),
        (StatusCode::UNAUTHORIZED, StatusCode::FORBIDDEN)
    );

    let (st_same, b_same) = post_rollover(app, Some("admin"), fx.sem_odd, fx.sem_odd).await?;
    assert_eq!(st_same, StatusCode::BAD_REQUEST);
    assert!(
        b_same["message"]
            .as_str()
            .unwrap_or("")
            .contains("Semester asal dan semester tujuan harus berbeda")
    );

    assert_not_found_validations(app, fx).await?;

    let (st_yr, b_yr) = post_rollover(app, Some("admin"), fx.sem_odd, fx.sem_other_year).await?;
    assert_eq!(st_yr, StatusCode::BAD_REQUEST);
    assert!(
        b_yr["message"]
            .as_str()
            .unwrap_or("")
            .contains("Pindah semester hanya untuk tahun ajaran yang sama")
    );
    assert_eq!(app.student_lookup.call_count(), 0);
    Ok(())
}

async fn assert_target_supervisors(pool: &PgPool, fx: &RolloverFixture) -> TestResult {
    let sup_c1: Uuid = sqlx::query_scalar(
        "SELECT employee_id FROM classroom_supervisors
         WHERE classroom_id = $1 AND semester_id = $2 AND deleted_at IS NULL",
    )
    .bind(fx.c1)
    .bind(fx.sem_even)
    .fetch_one(pool)
    .await?;
    let sup_c2: Uuid = sqlx::query_scalar(
        "SELECT employee_id FROM classroom_supervisors
         WHERE classroom_id = $1 AND semester_id = $2 AND deleted_at IS NULL",
    )
    .bind(fx.c2)
    .bind(fx.sem_even)
    .fetch_one(pool)
    .await?;
    assert_eq!((sup_c1, sup_c2), (fx.emp1, fx.emp_existing));
    Ok(())
}

async fn assert_target_db_state(pool: &PgPool, fx: &RolloverFixture) -> TestResult {
    assert_target_supervisors(pool, fx).await?;
    let (ta1_id, passing): (Uuid, Option<i32>) = sqlx::query_as(
        "SELECT id, passing_score FROM teaching_assignments
         WHERE employee_id = $1 AND classroom_id = $2 AND subject_id = $3
           AND semester_id = $4 AND deleted_at IS NULL",
    )
    .bind(fx.emp1)
    .bind(fx.c1)
    .bind(fx.subj1)
    .bind(fx.sem_even)
    .fetch_one(pool)
    .await?;
    assert_eq!(passing, None);

    let copied_ta1_scheds: Vec<(Uuid, String, Option<String>)> = sqlx::query_as(
        "SELECT time_slot_id, day, room FROM schedules
         WHERE teaching_assignment_id = $1 AND deleted_at IS NULL
         ORDER BY day ASC",
    )
    .bind(ta1_id)
    .fetch_all(pool)
    .await?;
    assert_eq!(
        copied_ta1_scheds,
        vec![
            (fx.slot1, "MONDAY".to_owned(), Some("R-101".to_owned())),
            (fx.slot2, "TUESDAY".to_owned(), None),
        ]
    );

    let target_ta2_mon_room: Option<String> = sqlx::query_scalar(
        "SELECT room FROM schedules
         WHERE teaching_assignment_id = $1 AND time_slot_id = $2
           AND day = 'MONDAY' AND deleted_at IS NULL",
    )
    .bind(fx.target_ta2)
    .bind(fx.slot1)
    .fetch_one(pool)
    .await?;
    assert_eq!(target_ta2_mon_room, Some("R-102".to_owned()));
    Ok(())
}

async fn assert_503_then_idempotent_retry(
    app: &TestApp,
    pool: &PgPool,
    fx: &RolloverFixture,
) -> TestResult {
    let t_short = insert_sem_type(pool, "Pendek", 4).await?;
    let sem_short = insert_semester(pool, fx.year1, t_short, false).await?;

    app.student_lookup.set_fail_503(true);
    let (st_503, _) = post_rollover(app, Some("admin"), fx.sem_odd, sem_short).await?;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);

    let committed_tas: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM teaching_assignments
         WHERE semester_id = $1 AND deleted_at IS NULL",
    )
    .bind(sem_short)
    .fetch_one(pool)
    .await?;
    assert_eq!(committed_tas, 2);

    app.student_lookup.set_fail_503(false);
    app.student_lookup
        .set_rollover_counts(RolloverCounts {
            created: 17,
            skipped: 0,
        })
        .await;
    let (st_retry, b_retry) = post_rollover(app, Some("admin"), fx.sem_odd, sem_short).await?;
    assert_eq!(
        (st_retry, &b_retry["data"]),
        (
            StatusCode::CREATED,
            &json!({
                "classrooms": { "created": 0, "skipped": 2 },
                "enrollments": { "created": 17, "skipped": 0 },
                "supervisors": { "created": 0, "skipped": 2 },
                "teachingAssignments": { "created": 0, "skipped": 2 },
                "schedules": { "created": 0, "skipped": 4 }
            })
        )
    );
    Ok(())
}

async fn assert_same_type_rejected(
    app: &TestApp,
    pool: &PgPool,
    fx: &RolloverFixture,
) -> TestResult {
    sqlx::query("DROP INDEX semesters_year_type_active_key")
        .execute(pool)
        .await?;
    let odd_type: Uuid = sqlx::query_scalar("SELECT type_id FROM semesters WHERE id = $1")
        .bind(fx.sem_odd)
        .fetch_one(pool)
        .await?;
    let sem_dup_type = insert_semester(pool, fx.year1, odd_type, false).await?;
    let calls_before = app.student_lookup.call_count();
    let (st, body) = post_rollover(app, Some("admin"), fx.sem_odd, sem_dup_type).await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert!(
        body["message"]
            .as_str()
            .unwrap_or("")
            .contains("Semester asal dan semester tujuan harus berbeda jenis")
    );
    assert_eq!(app.student_lookup.call_count(), calls_before);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn semester_rollover_validation_idempotency_and_soft_deleted_supervisor_safety(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_rollover_tokens(&app).await;
    let fx = seed_rollover_fixture(&pool).await?;

    assert_auth_and_validations(&app, &fx).await?;

    app.student_lookup
        .set_rollover_counts(RolloverCounts {
            created: 15,
            skipped: 2,
        })
        .await;
    let (st1, b1) = post_rollover(&app, Some("admin"), fx.sem_odd, fx.sem_even).await?;
    assert_eq!(
        (st1, &b1["data"]),
        (
            StatusCode::CREATED,
            &json!({
                "classrooms": { "created": 0, "skipped": 2 },
                "enrollments": { "created": 15, "skipped": 2 },
                "supervisors": { "created": 1, "skipped": 1 },
                "teachingAssignments": { "created": 1, "skipped": 1 },
                "schedules": { "created": 3, "skipped": 1 }
            })
        )
    );
    assert_target_db_state(&pool, &fx).await?;

    let expected_map = HashMap::from([(fx.c1, fx.c1), (fx.c2, fx.c2)]);
    assert_eq!(
        app.student_lookup.rollover_calls().await,
        vec![RolloverCall {
            source_semester_id: fx.sem_odd,
            target_semester_id: fx.sem_even,
            classroom_id_map: expected_map,
        }]
    );

    app.student_lookup
        .set_rollover_counts(RolloverCounts {
            created: 0,
            skipped: 17,
        })
        .await;
    let (st2, b2) = post_rollover(&app, Some("admin"), fx.sem_odd, fx.sem_even).await?;
    assert_eq!(
        (st2, &b2["data"]),
        (
            StatusCode::CREATED,
            &json!({
                "classrooms": { "created": 0, "skipped": 2 },
                "enrollments": { "created": 0, "skipped": 17 },
                "supervisors": { "created": 0, "skipped": 2 },
                "teachingAssignments": { "created": 0, "skipped": 2 },
                "schedules": { "created": 0, "skipped": 4 }
            })
        )
    );

    assert_503_then_idempotent_retry(&app, &pool, &fx).await?;
    assert_same_type_rejected(&app, &pool, &fx).await
}

#[sqlx::test(migrations = "./migrations")]
async fn semester_rollover_parallel_calls_serialize_without_conflict(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    grant_rollover_tokens(&app).await;
    let fx = seed_rollover_fixture(&pool).await?;
    let t_parallel = insert_sem_type(&pool, "Parallel", 5).await?;
    let sem_target = insert_semester(&pool, fx.year1, t_parallel, false).await?;

    let (r1, r2) = tokio::join!(
        post_rollover(&app, Some("admin"), fx.sem_odd, sem_target),
        post_rollover(&app, Some("admin"), fx.sem_odd, sem_target),
    );
    let (st1, b1) = r1?;
    let (st2, b2) = r2?;
    assert_eq!((st1, st2), (StatusCode::CREATED, StatusCode::CREATED));
    let sup_created = b1["data"]["supervisors"]["created"].as_i64().unwrap_or(0)
        + b2["data"]["supervisors"]["created"].as_i64().unwrap_or(0);
    let ta_created = b1["data"]["teachingAssignments"]["created"]
        .as_i64()
        .unwrap_or(0)
        + b2["data"]["teachingAssignments"]["created"]
            .as_i64()
            .unwrap_or(0);
    let sch_created = b1["data"]["schedules"]["created"].as_i64().unwrap_or(0)
        + b2["data"]["schedules"]["created"].as_i64().unwrap_or(0);
    assert_eq!((sup_created, ta_created, sch_created), (2, 2, 4));
    Ok(())
}

struct SlowRolloverStudentLookup {
    delay: Duration,
}

#[async_trait]
impl StudentLookupPort for SlowRolloverStudentLookup {
    async fn find_student_id_by_user_id(&self, _user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        Ok(None)
    }

    async fn list_students_by_ids(&self, _ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        Ok(Vec::new())
    }

    async fn find_active_classroom_id(&self, _student_id: Uuid) -> Result<Option<Uuid>, AppError> {
        Ok(None)
    }

    async fn count_enrollments_by_classroom(&self, _classroom_id: Uuid) -> Result<i64, AppError> {
        Ok(0)
    }

    async fn count_enrollments_by_semester(&self, _semester_id: Uuid) -> Result<i64, AppError> {
        Ok(0)
    }

    async fn count_enrollments_by_semesters(
        &self,
        _semester_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, i64>, AppError> {
        Ok(HashMap::new())
    }

    async fn rollover_enrollments(
        &self,
        _source_semester_id: Uuid,
        _target_semester_id: Uuid,
        _classroom_id_map: &HashMap<Uuid, Uuid>,
    ) -> Result<RolloverCounts, AppError> {
        tokio::time::sleep(self.delay).await;
        Ok(RolloverCounts {
            created: 0,
            skipped: 0,
        })
    }

    async fn count_parents_by_occupation(&self, _occupation_id: Uuid) -> Result<i64, AppError> {
        Ok(0)
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn semester_rollover_uses_rollover_timeout_subrouter(pool: PgPool) -> TestResult {
    let year = insert_year(&pool, "2025/2026", 2025, false).await?;
    let t_odd = insert_sem_type(&pool, "Ganjil", 1).await?;
    let t_even = insert_sem_type(&pool, "Genap", 2).await?;
    let sem_odd = insert_semester(&pool, year, t_odd, false).await?;
    let sem_even = insert_semester(&pool, year, t_even, false).await?;

    let identity = Arc::new(StubIdentityPort::new());
    identity.grant("admin", &["semesters.create"]).await;
    let state = AcademicState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: TEST_PROV_TOKEN.to_owned(),
        rollover_request_timeout: Duration::from_millis(50),
        identity: identity as Arc<dyn IdentityPort>,
        profile_lookup: Arc::new(MockProfileLookup::new()) as Arc<dyn ProfileLookupPort>,
        hr_lookup: Arc::new(MockHrLookup::new()) as Arc<dyn HrLookupPort>,
        student_lookup: Arc::new(SlowRolloverStudentLookup {
            delay: Duration::from_millis(200),
        }) as Arc<dyn StudentLookupPort>,
    };
    let router = build_router(state);
    let (status, _) = send_json(
        &router,
        Method::POST,
        "/semester-rollovers",
        Some("admin"),
        None,
        Some(json!({ "sourceSemesterId": sem_odd, "targetSemesterId": sem_even })),
    )
    .await?;
    assert_eq!(status, StatusCode::REQUEST_TIMEOUT);
    Ok(())
}

#[test]
fn semester_rollover_openapi_registered() {
    #[derive(OpenApi)]
    #[openapi()]
    struct Base;

    let mut doc = Base::openapi();
    academic_service::modules::merge_openapi(&mut doc);
    let path_item = doc.paths.paths.get("/semester-rollovers");
    assert!(path_item.and_then(|p| p.post.as_ref()).is_some());
    let schemas = doc.components.as_ref().map(|c| &c.schemas);
    assert!(schemas.is_some_and(|s| s.contains_key("RolloverSemesterInput")));
    assert!(schemas.is_some_and(|s| s.contains_key("RolloverCountsDto")));
    assert!(schemas.is_some_and(|s| s.contains_key("RolloverSummaryDto")));
}
