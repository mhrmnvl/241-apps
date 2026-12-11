use std::collections::BTreeSet;

use jiff::{SignedDuration, Timestamp};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EXPECTED_TABLES: [&str; 27] = [
    "exam_access_attempts",
    "exam_activities",
    "exam_activity_audit_logs",
    "exam_answers",
    "exam_attendance_files",
    "exam_events",
    "exam_files",
    "exam_offline_results",
    "exam_package_items",
    "exam_package_reviews",
    "exam_packages",
    "exam_policy_presets",
    "exam_room_field_notes",
    "exam_room_report_absences",
    "exam_room_reports",
    "exam_room_seats",
    "exam_room_supervisors",
    "exam_rooms",
    "exam_schedule_participants",
    "exam_schedules",
    "exam_session_audit_logs",
    "exam_session_events",
    "exam_sessions",
    "question_versions",
    "questions",
    "score_publications",
    "seb_configs",
];

const EXPECTED_POLICY_KEYS: [&str; 14] = [
    "allowWeb",
    "autoCloseGraceMinutes",
    "autoOpenLeadMinutes",
    "focusThresholdMs",
    "gapRecordedMs",
    "gapTokenMs",
    "gapViolationFrom",
    "heartbeatIntervalMs",
    "lateToleranceMinutes",
    "minSubmitMinutes",
    "shuffleChoices",
    "shuffleQuestions",
    "tokenSlotSeconds",
    "violationLimit",
];

fn assert_pg_code(err: &sqlx::Error, expected: &str) {
    let code = match err {
        sqlx::Error::Database(db_err) => db_err.code().map(std::borrow::Cow::into_owned),
        _ => None,
    };
    assert_eq!(code.as_deref(), Some(expected));
}

async fn insert_package(pool: &PgPool, id: Uuid, actor: Uuid) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO exam_packages (id, title, subject_id, grade_id, created_by_id) \
         VALUES ($1, 'Paket Uji', $2, $3, $4)",
    )
    .bind(id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(actor)
    .execute(pool)
    .await?;
    Ok(())
}

async fn insert_activity(
    pool: &PgPool,
    package_id: Option<Uuid>,
    delivery_mode: &str,
    offline_kind: Option<&str>,
) -> Result<(), sqlx::Error> {
    let now = Timestamp::now();
    sqlx::query(
        "INSERT INTO exam_activities \
         (semester_id, grade_id, subject_id, package_id, type, policy, starts_at, ends_at, \
          duration_minutes, delivery_mode, offline_kind, created_by_id) \
         VALUES ($1, $2, $3, $4, 'DAILY', $5, $6, $7, 60, $8, $9, $10)",
    )
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(package_id)
    .bind(serde_json::json!({"violationLimit": 3}))
    .bind(jiff_sqlx::Timestamp::from(now))
    .bind(jiff_sqlx::Timestamp::from(
        now + SignedDuration::from_hours(2),
    ))
    .bind(delivery_mode)
    .bind(offline_kind)
    .bind(Uuid::new_v4())
    .execute(pool)
    .await?;
    Ok(())
}

async fn insert_schedule(
    pool: &PgPool,
    id: Uuid,
    package_id: Option<Uuid>,
    delivery_mode: &str,
    kind: &str,
    makeup_of_id: Option<Uuid>,
    actor: Uuid,
) -> Result<(), sqlx::Error> {
    let now = Timestamp::now();
    sqlx::query(
        "INSERT INTO exam_schedules \
         (id, package_id, delivery_mode, classroom_id, semester_id, starts_at, ends_at, \
          duration_minutes, kind, makeup_of_id, created_by_id) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 60, $8, $9, $10)",
    )
    .bind(id)
    .bind(package_id)
    .bind(delivery_mode)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(now))
    .bind(jiff_sqlx::Timestamp::from(
        now + SignedDuration::from_hours(2),
    ))
    .bind(kind)
    .bind(makeup_of_id)
    .bind(actor)
    .execute(pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn schema_creates_all_27_tables(pool: PgPool) -> TestResult {
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables \
         WHERE table_schema = 'public' AND table_type = 'BASE TABLE' \
         AND table_name <> '_sqlx_migrations' \
         ORDER BY table_name",
    )
    .fetch_all(&pool)
    .await?;
    let actual: BTreeSet<String> = rows.into_iter().collect();
    let expected: BTreeSet<String> = EXPECTED_TABLES.into_iter().map(str::to_owned).collect();
    assert_eq!(actual, expected);
    assert_eq!(actual.len(), 27);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn schema_seeds_four_policy_presets_with_14_keys(pool: PgPool) -> TestResult {
    let rows: Vec<(String, Value)> =
        sqlx::query_as("SELECT name, policy FROM exam_policy_presets ORDER BY name")
            .fetch_all(&pool)
            .await?;
    let names: Vec<&str> = rows.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, vec!["ASSIGNMENT", "DAILY", "FINAL", "MIDTERM"]);
    let expected_keys: BTreeSet<&str> = EXPECTED_POLICY_KEYS.into_iter().collect();
    for (name, policy) in &rows {
        let obj = policy.as_object().ok_or("policy must be JSON object")?;
        let actual_keys: BTreeSet<&str> = obj.keys().map(String::as_str).collect();
        assert_eq!(actual_keys, expected_keys, "preset {name} keys mismatch");
        let expected_gap = if name == "ASSIGNMENT" {
            300_000
        } else {
            60_000
        };
        assert_eq!(obj["gapRecordedMs"], expected_gap);
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn offline_activity_check_constraints_enforce_invariants(pool: PgPool) -> TestResult {
    let e1 = insert_activity(&pool, None, "OFFLINE", None)
        .await
        .err()
        .ok_or("expected check failure for OFFLINE without offline_kind")?;
    assert_pg_code(&e1, "23514");

    let e2 = insert_activity(&pool, Some(Uuid::new_v4()), "OFFLINE", Some("WRITTEN"))
        .await
        .err()
        .ok_or("expected check failure for OFFLINE with package_id")?;
    assert_pg_code(&e2, "23514");

    let e3 = insert_activity(&pool, None, "ONLINE", Some("PRACTICAL"))
        .await
        .err()
        .ok_or("expected check failure for ONLINE with offline_kind")?;
    assert_pg_code(&e3, "23514");

    insert_activity(&pool, None, "OFFLINE", Some("WRITTEN")).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn schedule_offline_and_makeup_checks_enforce_invariants(pool: PgPool) -> TestResult {
    let actor = Uuid::new_v4();
    let pkg = Uuid::new_v4();
    insert_package(&pool, pkg, actor).await?;

    let e1 = insert_schedule(
        &pool,
        Uuid::new_v4(),
        Some(pkg),
        "OFFLINE",
        "REGULAR",
        None,
        actor,
    )
    .await
    .err()
    .ok_or("expected OFFLINE schedule with package_id check failure")?;
    assert_pg_code(&e1, "23514");

    let e2 = insert_schedule(
        &pool,
        Uuid::new_v4(),
        Some(pkg),
        "ONLINE",
        "MAKEUP",
        None,
        actor,
    )
    .await
    .err()
    .ok_or("expected MAKEUP without makeup_of_id check failure")?;
    assert_pg_code(&e2, "23514");

    let regular_id = Uuid::new_v4();
    insert_schedule(
        &pool,
        regular_id,
        Some(pkg),
        "ONLINE",
        "REGULAR",
        None,
        actor,
    )
    .await?;

    let e3 = insert_schedule(
        &pool,
        Uuid::new_v4(),
        Some(pkg),
        "ONLINE",
        "REGULAR",
        Some(regular_id),
        actor,
    )
    .await
    .err()
    .ok_or("expected REGULAR with makeup_of_id check failure")?;
    assert_pg_code(&e3, "23514");

    insert_schedule(
        &pool,
        Uuid::new_v4(),
        Some(pkg),
        "ONLINE",
        "MAKEUP",
        Some(regular_id),
        actor,
    )
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn attendance_scope_key_unique_constraint_rejects_duplicates(pool: PgPool) -> TestResult {
    let now = Timestamp::now();
    let actor = Uuid::new_v4();
    let event_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_events (id, semester_id, name, type, starts_at, ends_at, created_by_id) \
         VALUES ($1, $2, 'UTS', 'MIDTERM', $3, $4, $5)",
    )
    .bind(event_id)
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(now))
    .bind(jiff_sqlx::Timestamp::from(
        now + SignedDuration::from_hours(2),
    ))
    .bind(actor)
    .execute(&pool)
    .await?;

    let sql = "INSERT INTO exam_attendance_files \
               (event_id, kind, day, scope_key, storage_key, mime_type, size_bytes, original_name, uploaded_by_id, uploaded_at) \
               VALUES ($1, 'STUDENT', '2026-11-02', 'scope-1', $2, 'application/pdf', 100, 'a.pdf', $3, $4)";
    sqlx::query(sql)
        .bind(event_id)
        .bind("exam/attendance/1")
        .bind(actor)
        .bind(jiff_sqlx::Timestamp::from(now))
        .execute(&pool)
        .await?;
    let dup = sqlx::query(sql)
        .bind(event_id)
        .bind("exam/attendance/2")
        .bind(actor)
        .bind(jiff_sqlx::Timestamp::from(now))
        .execute(&pool)
        .await
        .err()
        .ok_or("expected duplicate scope_key error")?;
    assert_pg_code(&dup, "23505");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn session_and_answer_unique_constraints_reject_duplicates(pool: PgPool) -> TestResult {
    let now = Timestamp::now();
    let ends = now + SignedDuration::from_hours(2);
    let actor = Uuid::new_v4();
    let pkg = Uuid::new_v4();
    let sched = Uuid::new_v4();
    let student = Uuid::new_v4();
    let session = Uuid::new_v4();
    let qa = Uuid::new_v4();
    let qb = Uuid::new_v4();

    insert_package(&pool, pkg, actor).await?;
    insert_schedule(&pool, sched, Some(pkg), "ONLINE", "REGULAR", None, actor).await?;
    let sess_sql = "INSERT INTO exam_sessions \
                    (id, schedule_id, student_id, user_id, shuffle_seed, started_at, deadline, finalize_at) \
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $7)";
    sqlx::query(sess_sql)
        .bind(session)
        .bind(sched)
        .bind(student)
        .bind(Uuid::new_v4())
        .bind("seed-1")
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(jiff_sqlx::Timestamp::from(ends))
        .execute(&pool)
        .await?;
    let dup_sess = sqlx::query(sess_sql)
        .bind(Uuid::new_v4())
        .bind(sched)
        .bind(student)
        .bind(Uuid::new_v4())
        .bind("seed-2")
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(jiff_sqlx::Timestamp::from(ends))
        .execute(&pool)
        .await
        .err()
        .ok_or("expected duplicate session error")?;
    assert_pg_code(&dup_sess, "23505");

    for qid in [qa, qb] {
        sqlx::query(
            "INSERT INTO questions (id, package_id, subject_id, grade_id, author_employee_id, type, created_by_id) \
             VALUES ($1, $2, $3, $4, $5, 'MULTIPLE_CHOICE', $6)",
        )
        .bind(qid)
        .bind(pkg)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(actor)
        .execute(&pool)
        .await?;
    }
    let ans_sql = "INSERT INTO exam_answers (session_id, question_id, answer, client_id) \
                   VALUES ($1, $2, '{}'::jsonb, 'cid-1')";
    sqlx::query(ans_sql)
        .bind(session)
        .bind(qa)
        .execute(&pool)
        .await?;
    let dup_cid = sqlx::query(ans_sql)
        .bind(session)
        .bind(qb)
        .execute(&pool)
        .await
        .err()
        .ok_or("expected duplicate (session_id, client_id) error")?;
    assert_pg_code(&dup_cid, "23505");
    Ok(())
}
