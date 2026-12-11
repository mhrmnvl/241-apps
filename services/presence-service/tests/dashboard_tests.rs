mod common;

use axum::http::{Method, StatusCode};
use common::{TestHarness, TestResult, send_json};
use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::identity::Identity;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

fn d(y: i16, m: i8, day: i8) -> Result<Date, Box<dyn std::error::Error>> {
    Ok(Date::new(y, m, day)?)
}

fn utc(
    y: i16,
    m: i8,
    day: i8,
    h: i8,
    min: i8,
    s: i8,
) -> Result<Timestamp, Box<dyn std::error::Error>> {
    Ok(jiff::tz::TimeZone::UTC.to_timestamp(d(y, m, day)?.at(h, min, s, 0))?)
}

async fn insert_cred(pool: &PgPool, user_id: Uuid, subject_type: &str, status: &str) -> TestResult {
    sqlx::query(
        "INSERT INTO presence_credentials (user_id, subject_type, code, status) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(user_id)
    .bind(subject_type)
    .bind(format!("CODE-{user_id}"))
    .bind(status)
    .execute(pool)
    .await?;
    Ok(())
}

async fn insert_presence(
    pool: &PgPool,
    user_id: Uuid,
    subject_type: &str,
    date: Date,
    status: &str,
    deleted: bool,
) -> TestResult {
    let deleted_at = if deleted {
        Some(Timestamp::now())
    } else {
        None
    };
    sqlx::query(
        "INSERT INTO daily_presences (user_id, subject_type, date, status, deleted_at) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(user_id)
    .bind(subject_type)
    .bind(jiff_sqlx::Date::from(date))
    .bind(status)
    .bind((deleted_at).map(jiff_sqlx::Timestamp::from))
    .execute(pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn attendance_today_computes_counts_jakarta_date_and_not_scanned(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness.clock.set(utc(2026, 8, 17, 18, 0, 0)?);
    harness
        .identity
        .grant("reader", &["presence-records.read"])
        .await;
    harness
        .identity
        .grant("other", &["presence-records.read-own"])
        .await;

    let today = d(2026, 8, 18)?;
    let mut employees = Vec::new();
    for _ in 0..8 {
        let uid = Uuid::new_v4();
        insert_cred(&pool, uid, "EMPLOYEE", "ACTIVE").await?;
        employees.push(uid);
    }
    insert_cred(&pool, Uuid::new_v4(), "EMPLOYEE", "REVOKED").await?;
    let student_id = Uuid::new_v4();
    insert_cred(&pool, student_id, "STUDENT", "ACTIVE").await?;

    insert_presence(&pool, employees[0], "EMPLOYEE", today, "PRESENT", false).await?;
    insert_presence(&pool, employees[1], "EMPLOYEE", today, "PRESENT", false).await?;
    insert_presence(&pool, employees[2], "EMPLOYEE", today, "LATE", false).await?;
    insert_presence(&pool, employees[3], "EMPLOYEE", today, "ON_LEAVE", false).await?;
    insert_presence(
        &pool,
        employees[4],
        "EMPLOYEE",
        today,
        "OFFICIAL_DUTY",
        false,
    )
    .await?;
    insert_presence(
        &pool,
        employees[5],
        "EMPLOYEE",
        today,
        "NOT_EXPECTED",
        false,
    )
    .await?;
    insert_presence(&pool, employees[6], "EMPLOYEE", today, "PRESENT", true).await?;
    insert_presence(&pool, student_id, "STUDENT", today, "PRESENT", false).await?;

    let (st_401, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/dashboard/attendance-today",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(st_401, StatusCode::UNAUTHORIZED);

    let (st_403, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/dashboard/attendance-today",
        Some("other"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_403, StatusCode::FORBIDDEN);

    let (st_ok, body) = send_json(
        &harness.router,
        Method::GET,
        "/presence/dashboard/attendance-today",
        Some("reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_ok, StatusCode::OK);
    assert_eq!(
        body["data"],
        json!({
            "present": 2,
            "late": 1,
            "onLeave": 2,
            "notScanned": 2,
            "date": "2026-08-18"
        })
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn pending_leaves_counts_active_pending_requests(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness
        .identity
        .grant("reader", &["leave-requests.read"])
        .await;
    harness
        .identity
        .grant("other", &["presence-records.read"])
        .await;
    let leave_type_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM leave_types WHERE code = 'PERMIT' AND deleted_at IS NULL",
    )
    .fetch_one(&pool)
    .await?;

    for (status, deleted) in [
        ("PENDING", false),
        ("PENDING", false),
        ("PENDING", true),
        ("APPROVED", false),
        ("REJECTED", false),
        ("WITHDRAWN", false),
    ] {
        let deleted_at = if deleted {
            Some(Timestamp::now())
        } else {
            None
        };
        sqlx::query(
            "INSERT INTO leave_requests \
             (requester_id, leave_type_id, start_date, end_date, reason, status, working_day_count, deleted_at) \
             VALUES ($1, $2, $3, $3, 'Keperluan', $4, 1, $5)",
        )
        .bind(Uuid::new_v4())
        .bind(leave_type_id)
        .bind(jiff_sqlx::Date::from(d(2026, 8, 18)?))
        .bind(status)
        .bind((deleted_at).map(jiff_sqlx::Timestamp::from))
        .execute(&pool)
        .await?;
    }

    let (st_403, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/dashboard/pending-leaves",
        Some("other"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_403, StatusCode::FORBIDDEN);

    let (st_ok, body) = send_json(
        &harness.router,
        Method::GET,
        "/presence/dashboard/pending-leaves",
        Some("reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_ok, StatusCode::OK);
    assert_eq!(body["data"], json!({ "total": 2 }));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn dashboard_me_respects_leave_permission_and_super_admin(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness.clock.set(utc(2026, 8, 18, 2, 0, 0)?);

    let uid_rec_only = harness
        .identity
        .grant("rec-only", &["presence-records.read-own"])
        .await;
    let uid_both = harness
        .identity
        .grant(
            "rec-and-leave",
            &["presence-records.read-own", "leave-requests.read-own"],
        )
        .await;
    harness
        .identity
        .grant("leave-only", &["leave-requests.read-own"])
        .await;
    let uid_super = Uuid::new_v4();
    harness
        .identity
        .insert(
            "super",
            Identity {
                user_id: uid_super.to_string(),
                identifier: "super".to_owned(),
                session_id: "sess-super".to_owned(),
                roles: vec!["SUPER_ADMIN".to_owned()],
                permissions: Vec::new(),
            },
        )
        .await;

    let annual_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM leave_types WHERE code = 'ANNUAL' AND deleted_at IS NULL",
    )
    .fetch_one(&pool)
    .await?;
    let req_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO leave_requests \
         (id, requester_id, leave_type_id, start_date, end_date, reason, status, working_day_count) \
         VALUES ($1, $2, $3, $4, $5, 'Cuti tahunan', 'APPROVED', 2)",
    )
    .bind(req_id)
    .bind(uid_both)
    .bind(annual_id)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
    .bind(jiff_sqlx::Date::from(d(2026, 8, 11)?))
    .execute(&pool)
    .await?;
    sqlx::query("INSERT INTO leave_days (leave_request_id, date) VALUES ($1, $2), ($1, $3)")
        .bind(req_id)
        .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
        .bind(jiff_sqlx::Date::from(d(2026, 8, 11)?))
        .execute(&pool)
        .await?;

    let ci = utc(2026, 8, 18, 0, 5, 0)?;
    sqlx::query(
        "INSERT INTO daily_presences (user_id, subject_type, date, check_in_at, status) \
         VALUES ($1, 'EMPLOYEE', $2, $3, 'PRESENT')",
    )
    .bind(uid_rec_only)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 18)?))
    .bind(jiff_sqlx::Timestamp::from(ci))
    .execute(&pool)
    .await?;

    let (st_forbidden, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/dashboard/me",
        Some("leave-only"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_forbidden, StatusCode::FORBIDDEN);

    let (st_rec, rec_body) = send_json(
        &harness.router,
        Method::GET,
        "/presence/dashboard/me",
        Some("rec-only"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_rec, StatusCode::OK);
    assert_eq!(rec_body["data"]["today"]["status"], "PRESENT");
    assert_eq!(rec_body["data"]["today"]["clockOut"], Value::Null);
    assert_eq!(rec_body["data"]["leaveBalance"], json!([]));

    let (st_both, both_body) = send_json(
        &harness.router,
        Method::GET,
        "/presence/dashboard/me",
        Some("rec-and-leave"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_both, StatusCode::OK);
    assert_eq!(both_body["data"]["today"], Value::Null);
    assert_eq!(
        both_body["data"]["leaveBalance"],
        json!([{ "leaveTypeName": "Cuti Tahunan", "remainingDays": 10 }])
    );

    let (st_super, super_body) = send_json(
        &harness.router,
        Method::GET,
        "/presence/dashboard/me",
        Some("super"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_super, StatusCode::OK);
    assert_eq!(
        super_body["data"]["leaveBalance"],
        json!([{ "leaveTypeName": "Cuti Tahunan", "remainingDays": 12 }])
    );
    Ok(())
}
