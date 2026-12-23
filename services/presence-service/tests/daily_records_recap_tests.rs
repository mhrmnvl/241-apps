mod common;

use axum::http::{Method, StatusCode};
use common::{TestHarness, TestResult, send_json};
use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::identity::Identity;
use platform_core::time::jakarta_tz;
use presence_service::modules::credentials::PresenceSubjectType;
use presence_service::modules::daily_records::{
    PresenceDayStatus, PresenceValueSource, UpsertScanCheckInInput, find_by_user_and_date,
    find_by_user_and_date_for_update_in_tx, judge_arrival, judge_departure,
    record_scan_check_out_in_tx, upsert_leave_day_in_tx, upsert_scan_check_in_in_tx,
};
use presence_service::platform::profile_lookup::ProfileSummary;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn d(y: i16, m: i8, day: i8) -> Result<Date, Box<dyn std::error::Error>> {
    Ok(Date::new(y, m, day)?)
}

fn jkt(
    y: i16,
    m: i8,
    day: i8,
    h: i8,
    min: i8,
    s: i8,
) -> Result<Timestamp, Box<dyn std::error::Error>> {
    Ok(jakarta_tz().to_timestamp(d(y, m, day)?.at(h, min, s, 0))?)
}

fn profile(user_id: Uuid, username: &str, name: &str) -> ProfileSummary {
    ProfileSummary {
        user_id,
        username: username.to_owned(),
        is_active: true,
        name: name.to_owned(),
        avatar_storage_key: None,
    }
}

async fn seed_default_pattern(
    pool: &PgPool,
    grace_minutes: i32,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let pid = Uuid::new_v4();
    sqlx::query("INSERT INTO work_patterns (id, name, is_default, grace_minutes) VALUES ($1, 'Reguler', true, $2)")
        .bind(pid)
        .bind(grace_minutes)
        .execute(pool)
        .await?;
    for wd in 0..=6_i32 {
        let is_working = (1..=5).contains(&wd);
        sqlx::query(
            "INSERT INTO work_pattern_days (work_pattern_id, weekday, is_working_day, start_time, end_time) \
             VALUES ($1, $2, $3, '07:00', '14:00')",
        )
        .bind(pid)
        .bind(wd)
        .bind(is_working)
        .execute(pool)
        .await?;
    }
    Ok(pid)
}

async fn seed_credential(
    pool: &PgPool,
    user_id: Uuid,
    subject_type: &str,
    status: &str,
    issued_at: Timestamp,
    revoked_at: Option<Timestamp>,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let cid = Uuid::new_v4();
    let code = format!("CARD-{}", &cid.to_string()[..8]);
    sqlx::query(
        "INSERT INTO presence_credentials (id, user_id, subject_type, code, status, issued_at, revoked_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(cid)
    .bind(user_id)
    .bind(subject_type)
    .bind(code)
    .bind(status)
    .bind(jiff_sqlx::Timestamp::from(issued_at))
    .bind((revoked_at).map(jiff_sqlx::Timestamp::from))
    .execute(pool)
    .await?;
    Ok(cid)
}

async fn seed_holiday(pool: &PgPool, date: Date, name: &str) -> TestResult {
    sqlx::query("INSERT INTO non_working_days (date, name) VALUES ($1, $2)")
        .bind(jiff_sqlx::Date::from(date))
        .bind(name)
        .execute(pool)
        .await?;
    Ok(())
}

async fn close_period(pool: &PgPool, year: i32, month: i32) -> TestResult {
    sqlx::query("INSERT INTO attendance_periods (year, month, status) VALUES ($1, $2, 'CLOSED')")
        .bind(year)
        .bind(month)
        .execute(pool)
        .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn facade_judge_arrival_and_departure_cover_grace_and_three_not_expected_causes(
    pool: PgPool,
) -> TestResult {
    let pid = seed_default_pattern(&pool, 15).await?;
    let user_id = Uuid::new_v4();
    seed_credential(
        &pool,
        user_id,
        "EMPLOYEE",
        "REVOKED",
        jkt(2026, 8, 10, 0, 0, 0)?,
        Some(jkt(2026, 8, 13, 12, 0, 0)?),
    )
    .await?;
    seed_holiday(&pool, d(2026, 8, 12)?, "Libur Madrasah").await?;

    let on_grace = judge_arrival(
        &pool,
        &jakarta_tz(),
        user_id,
        d(2026, 8, 10)?,
        jkt(2026, 8, 10, 7, 15, 30)?,
    )
    .await?;
    assert_eq!(on_grace.status, PresenceDayStatus::Present);
    assert_eq!(on_grace.late_minutes, 0);
    assert_eq!(on_grace.work_pattern_id, Some(pid));

    let late = judge_arrival(
        &pool,
        &jakarta_tz(),
        user_id,
        d(2026, 8, 10)?,
        jkt(2026, 8, 10, 7, 16, 0)?,
    )
    .await?;
    assert_eq!(late.status, PresenceDayStatus::Late);
    assert_eq!(late.late_minutes, 1);

    let weekend = judge_arrival(
        &pool,
        &jakarta_tz(),
        user_id,
        d(2026, 8, 9)?,
        jkt(2026, 8, 9, 7, 30, 0)?,
    )
    .await?;
    assert_eq!(weekend.status, PresenceDayStatus::NotExpected);
    assert_eq!(weekend.late_minutes, 0);

    let holiday = judge_arrival(
        &pool,
        &jakarta_tz(),
        user_id,
        d(2026, 8, 12)?,
        jkt(2026, 8, 12, 7, 30, 0)?,
    )
    .await?;
    assert_eq!(holiday.status, PresenceDayStatus::NotExpected);
    assert_eq!(holiday.late_minutes, 0);

    let before_issue = judge_arrival(
        &pool,
        &jakarta_tz(),
        user_id,
        d(2026, 8, 7)?,
        jkt(2026, 8, 7, 7, 30, 0)?,
    )
    .await?;
    assert_eq!(before_issue.status, PresenceDayStatus::NotExpected);

    let after_revoke = judge_arrival(
        &pool,
        &jakarta_tz(),
        user_id,
        d(2026, 8, 14)?,
        jkt(2026, 8, 14, 7, 30, 0)?,
    )
    .await?;
    assert_eq!(after_revoke.status, PresenceDayStatus::NotExpected);

    assert_eq!(
        judge_departure(
            &pool,
            &jakarta_tz(),
            user_id,
            d(2026, 8, 10)?,
            jkt(2026, 8, 10, 13, 30, 0)?
        )
        .await?,
        30
    );
    assert_eq!(
        judge_departure(
            &pool,
            &jakarta_tz(),
            user_id,
            d(2026, 8, 10)?,
            jkt(2026, 8, 10, 14, 5, 0)?
        )
        .await?,
        0
    );
    assert_eq!(
        judge_departure(
            &pool,
            &jakarta_tz(),
            user_id,
            d(2026, 8, 12)?,
            jkt(2026, 8, 12, 10, 0, 0)?
        )
        .await?,
        0
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn facade_tx_helpers_preserve_leave_and_update_scan_fields(pool: PgPool) -> TestResult {
    let pid = seed_default_pattern(&pool, 0).await?;
    let user_id = Uuid::new_v4();
    let date = d(2026, 8, 10)?;
    let leave_type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM leave_types WHERE code = 'ANNUAL'")
            .fetch_one(&pool)
            .await?;
    let leave_req_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO leave_requests (id, requester_id, leave_type_id, start_date, end_date, reason, status, working_day_count) \
         VALUES ($1, $2, $3, $4, $4, 'Cuti', 'APPROVED', 1)",
    )
    .bind(leave_req_id)
    .bind(user_id)
    .bind(leave_type_id)
    .bind(jiff_sqlx::Date::from(date))
    .execute(&pool)
    .await?;

    let mut tx = pool.begin().await?;
    assert!(
        find_by_user_and_date_for_update_in_tx(&mut tx, user_id, date)
            .await?
            .is_none()
    );
    let first = upsert_scan_check_in_in_tx(
        &mut tx,
        UpsertScanCheckInInput {
            user_id,
            subject_type: PresenceSubjectType::Employee,
            date,
            check_in_at: jkt(2026, 8, 10, 7, 25, 0)?,
            status: PresenceDayStatus::Late,
            late_minutes: 25,
            work_pattern_id: Some(pid),
        },
    )
    .await?;
    assert_eq!(first.status, PresenceDayStatus::Late);
    assert_eq!(first.late_minutes, 25);

    upsert_leave_day_in_tx(
        &mut tx,
        user_id,
        PresenceSubjectType::Employee,
        date,
        PresenceDayStatus::OnLeave,
        leave_req_id,
    )
    .await?;
    let locked = find_by_user_and_date_for_update_in_tx(&mut tx, user_id, date)
        .await?
        .ok_or("expected row")?;
    assert_eq!(locked.status, PresenceDayStatus::OnLeave);
    assert_eq!(locked.status_source, PresenceValueSource::Manual);
    assert_eq!(locked.leave_request_id, Some(leave_req_id));
    assert_eq!(locked.late_minutes, 0);
    assert_eq!(locked.check_in_at, Some(jkt(2026, 8, 10, 7, 25, 0)?));
    assert_eq!(locked.check_in_source, Some(PresenceValueSource::Scan));

    let rescan = upsert_scan_check_in_in_tx(
        &mut tx,
        UpsertScanCheckInInput {
            user_id,
            subject_type: PresenceSubjectType::Employee,
            date,
            check_in_at: jkt(2026, 8, 10, 7, 40, 0)?,
            status: PresenceDayStatus::Late,
            late_minutes: 40,
            work_pattern_id: Some(pid),
        },
    )
    .await?;
    assert_eq!(rescan.status, PresenceDayStatus::OnLeave);
    assert_eq!(rescan.status_source, PresenceValueSource::Manual);
    assert_eq!(rescan.late_minutes, 0);
    assert_eq!(rescan.check_in_at, Some(jkt(2026, 8, 10, 7, 40, 0)?));

    let checked_out =
        record_scan_check_out_in_tx(&mut tx, rescan.id, jkt(2026, 8, 10, 13, 45, 0)?, 15).await?;
    assert_eq!(
        checked_out.check_out_source,
        Some(PresenceValueSource::Scan)
    );
    assert_eq!(checked_out.early_leave_minutes, 15);
    tx.commit().await?;

    let persisted = find_by_user_and_date(&pool, user_id, date)
        .await?
        .ok_or("persisted row")?;
    assert_eq!(persisted.id, checked_out.id);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn post_daily_record_creates_allows_self_rejects_dup_closed_and_tolerates_audit_error(
    pool: PgPool,
) -> TestResult {
    let pid = seed_default_pattern(&pool, 10).await?;
    let harness = TestHarness::new(pool.clone());
    let actor = harness
        .identity
        .grant("creator", &["presence-records.create"])
        .await;
    let long_note = "N".repeat(500);

    let (st, created) = send_json(
        &harness.router,
        Method::POST,
        "/presence/daily-records",
        Some("creator"),
        None,
        Some(json!({
            "userId": actor,
            "subjectType": "EMPLOYEE",
            "date": "2026-08-10",
            "status": "PRESENT",
            "checkInAt": "2026-08-10T00:05:00Z",
            "note": long_note,
            "reason": "Input manual piket"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(created["data"]["userId"], actor.to_string());
    assert_eq!(created["data"]["date"], "2026-08-10");
    assert_eq!(created["data"]["statusSource"], "MANUAL");
    assert_eq!(created["data"]["checkInSource"], "MANUAL");
    assert!(created["data"]["checkOutSource"].is_null());
    assert_eq!(created["data"]["lateMinutes"], 0);
    assert_eq!(created["data"]["earlyLeaveMinutes"], 0);
    assert_eq!(created["data"]["workPatternId"], pid.to_string());
    assert_eq!(created["data"]["note"], long_note);

    let entries = harness.audit_log.entries().await;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "presence-record.create");
    assert_eq!(entries[0].resource, "presence-record");

    let (dup_st, dup_body) = send_json(
        &harness.router,
        Method::POST,
        "/presence/daily-records",
        Some("creator"),
        None,
        Some(json!({
            "userId": actor,
            "subjectType": "EMPLOYEE",
            "date": "2026-08-10",
            "status": "ABSENT",
            "reason": "Duplikat"
        })),
    )
    .await?;
    assert_eq!(dup_st, StatusCode::CONFLICT);
    assert_eq!(dup_body["code"], "DUPLICATE_DAILY_PRESENCE");

    let (too_long_st, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/daily-records",
        Some("creator"),
        None,
        Some(json!({
            "userId": Uuid::new_v4(),
            "subjectType": "EMPLOYEE",
            "date": "2026-08-11",
            "status": "PRESENT",
            "note": "X".repeat(501),
            "reason": "Alasan valid"
        })),
    )
    .await?;
    assert_eq!(too_long_st, StatusCode::BAD_REQUEST);

    close_period(&pool, 2026, 9).await?;
    let (closed_st, closed_body) = send_json(
        &harness.router,
        Method::POST,
        "/presence/daily-records",
        Some("creator"),
        None,
        Some(json!({
            "userId": actor,
            "subjectType": "EMPLOYEE",
            "date": "2026-09-01",
            "status": "PRESENT",
            "reason": "Periode tutup"
        })),
    )
    .await?;
    assert_eq!(closed_st, StatusCode::CONFLICT);
    assert_eq!(closed_body["code"], "ATTENDANCE_PERIOD_CLOSED");

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    common::mock_introspect(&server, "wire-tok", actor, &["presence-records.create"]).await;
    let wire_app = common::make_app(pool, &server.uri())?;
    let (ok_st, _) = send_json(
        &wire_app,
        Method::POST,
        "/presence/daily-records",
        Some("wire-tok"),
        None,
        Some(json!({
            "userId": Uuid::new_v4(),
            "subjectType": "STUDENT",
            "date": "2026-08-12T00:00:00.000Z",
            "status": "OFFICIAL_DUTY",
            "reason": "Lomba sains"
        })),
    )
    .await?;
    assert_eq!(ok_st, StatusCode::CREATED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_daily_record_enforces_rules_writes_corrections_and_applies_call_b2_resets(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let actor = harness
        .identity
        .grant(
            "editor",
            &["presence-records.update", "presence-records.read"],
        )
        .await;
    let subject = harness
        .identity
        .grant("subject", &["presence-records.update"])
        .await;
    let id1 = Uuid::new_v4();
    let id2 = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO daily_presences (id, user_id, subject_type, date, check_in_at, check_out_at, check_in_source, check_out_source, status, status_source, late_minutes, early_leave_minutes, note) \
         VALUES ($1, $2, 'EMPLOYEE', $3, $4, $5, 'SCAN', 'SCAN', 'LATE', 'SCAN', 20, 15, 'Awal')",
    )
    .bind(id1)
    .bind(subject)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
    .bind(jiff_sqlx::Timestamp::from(jkt(2026, 8, 10, 7, 20, 0)?))
    .bind(jiff_sqlx::Timestamp::from(jkt(2026, 8, 10, 13, 45, 0)?))
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO daily_presences (id, user_id, subject_type, date, check_in_at, check_out_at, status, late_minutes, early_leave_minutes) \
         VALUES ($1, $2, 'EMPLOYEE', $3, $4, $5, 'LATE', 10, 25)",
    )
    .bind(id2)
    .bind(subject)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 11)?))
    .bind(jiff_sqlx::Timestamp::from(jkt(2026, 8, 11, 7, 10, 0)?))
    .bind(jiff_sqlx::Timestamp::from(jkt(2026, 8, 11, 13, 35, 0)?))
    .execute(&pool)
    .await?;

    let (self_st, _) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/daily-records/{id1}"),
        Some("subject"),
        None,
        Some(json!({ "status": "PRESENT", "reason": "Ubah sendiri" })),
    )
    .await?;
    assert_eq!(self_st, StatusCode::FORBIDDEN);

    let (empty_st, empty_body) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/daily-records/{id1}"),
        Some("editor"),
        None,
        Some(json!({
            "status": "LATE",
            "checkInAt": jkt(2026, 8, 10, 7, 20, 0)?.to_string(),
            "note": "Awal",
            "reason": "Tidak ada ubah"
        })),
    )
    .await?;
    assert_eq!(empty_st, StatusCode::BAD_REQUEST);
    assert_eq!(empty_body["code"], "NOTHING_TO_CHANGE");

    let long_note = "K".repeat(500);
    let (p1_st, p1_body) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/daily-records/{id1}"),
        Some("editor"),
        None,
        Some(json!({
            "status": "PRESENT",
            "checkOutAt": Value::Null,
            "note": long_note,
            "reason": "Dispensasi macet"
        })),
    )
    .await?;
    assert_eq!(p1_st, StatusCode::OK);
    assert_eq!(p1_body["data"]["status"], "PRESENT");
    assert_eq!(p1_body["data"]["statusSource"], "MANUAL");
    assert!(p1_body["data"]["checkOutAt"].is_null());
    assert!(p1_body["data"]["checkOutSource"].is_null());
    assert_eq!(p1_body["data"]["lateMinutes"], 0);
    assert_eq!(p1_body["data"]["earlyLeaveMinutes"], 0);

    let audit = harness.audit_log.entries().await;
    assert_eq!(
        audit.last().map(|a| a.action.as_str()),
        Some("presence-record.correct")
    );
    assert_eq!(
        audit
            .last()
            .and_then(|a| a.metadata.as_ref())
            .and_then(|m| m.get("subjectUserId")),
        Some(&json!(subject.to_string()))
    );

    let (p2_st, p2_body) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/daily-records/{id2}"),
        Some("editor"),
        None,
        Some(json!({ "status": "ON_LEAVE", "reason": "Surat izin menyusul" })),
    )
    .await?;
    assert_eq!(p2_st, StatusCode::OK);
    assert_eq!(p2_body["data"]["lateMinutes"], 0);
    assert_eq!(p2_body["data"]["earlyLeaveMinutes"], 0);

    let corr_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM presence_corrections WHERE daily_presence_id = $1",
    )
    .bind(id1)
    .fetch_one(&pool)
    .await?;
    assert_eq!(corr_count, 3);

    close_period(&pool, 2026, 8).await?;
    let (closed_st, closed_body) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/daily-records/{id1}"),
        Some("editor"),
        None,
        Some(json!({ "note": "Tutup", "reason": "Periode tutup" })),
    )
    .await?;
    assert_eq!(closed_st, StatusCode::CONFLICT);
    assert_eq!(closed_body["code"], "ATTENDANCE_PERIOD_CLOSED");
    let _ = actor;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn list_and_detail_filter_sort_paginate_and_resolve_profiles(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let reader = harness
        .identity
        .grant(
            "reader",
            &["presence-records.read", "presence-records.update"],
        )
        .await;
    let u_missing = Uuid::new_v4();
    let u_b = Uuid::new_v4();
    let u_a = Uuid::new_v4();
    harness
        .profile_lookup
        .insert(profile(u_b, "EMP-002", "Budi"))
        .await;
    harness
        .profile_lookup
        .insert(profile(u_a, "EMP-001", "Ahmad"))
        .await;
    harness
        .profile_lookup
        .insert(profile(reader, "ADM-001", "Operator"))
        .await;

    let date = d(2026, 8, 10)?;
    let r_miss = Uuid::new_v4();
    let r_b = Uuid::new_v4();
    let r_a = Uuid::new_v4();
    for (rid, uid, st) in [
        (r_miss, u_missing, "PRESENT"),
        (r_b, u_b, "LATE"),
        (r_a, u_a, "PRESENT"),
    ] {
        sqlx::query(
            "INSERT INTO daily_presences (id, user_id, subject_type, date, status) VALUES ($1, $2, 'EMPLOYEE', $3, $4)",
        )
        .bind(rid)
        .bind(uid)
        .bind(jiff_sqlx::Date::from(date))
        .bind(st)
        .execute(&pool)
        .await?;
    }
    sqlx::query(
        "INSERT INTO presence_corrections (daily_presence_id, field, previous_value, new_value, reason, actor_id, created_at) \
         VALUES ($1, 'note', NULL, 'Satu', 'Pertama', $2, $3), ($1, 'status', 'PRESENT', 'LATE', 'Kedua', $2, $4)",
    )
    .bind(r_b)
    .bind(reader)
    .bind(jiff_sqlx::Timestamp::from(jkt(2026, 8, 10, 8, 0, 0)?))
    .bind(jiff_sqlx::Timestamp::from(jkt(2026, 8, 10, 9, 0, 0)?))
    .execute(&pool)
    .await?;

    let (st, list_body) = send_json(
        &harness.router,
        Method::GET,
        "/presence/daily-records?date=2026-08-10&subjectType=EMPLOYEE&page=1&limit=2",
        Some("reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(list_body["meta"]["total"], 3);
    assert_eq!(list_body["meta"]["limit"], 2);
    let rows = list_body["data"].as_array().ok_or("array")?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["id"], r_miss.to_string());
    assert_eq!(rows[0]["holder"]["username"], "");
    assert!(rows[0]["holder"]["displayName"].is_null());
    assert_eq!(rows[0]["corrected"], false);
    assert_eq!(rows[1]["id"], r_a.to_string());
    assert_eq!(rows[1]["holder"]["username"], "EMP-001");

    let (st_late, late_body) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/daily-records?date=2026-08-10&status=LATE&userId={u_b}"),
        Some("reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_late, StatusCode::OK);
    assert_eq!(late_body["meta"]["limit"], 50);
    assert_eq!(late_body["data"][0]["id"], r_b.to_string());
    assert_eq!(late_body["data"][0]["corrected"], true);

    let (det_st, det_body) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/daily-records/{r_b}"),
        Some("reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(det_st, StatusCode::OK);
    assert!(det_body["data"].get("holder").is_none());
    assert!(det_body["data"].get("corrected").is_none());
    let corrections = det_body["data"]["corrections"]
        .as_array()
        .ok_or("corrections")?;
    assert_eq!(corrections.len(), 2);
    assert_eq!(corrections[0]["field"], "status");
    assert_eq!(corrections[0]["actor"]["displayName"], "Operator");
    assert_eq!(corrections[1]["field"], "note");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn me_endpoint_defaults_jakarta_month_ignores_user_id_and_denies_wider_routes(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness.clock.set(jkt(2026, 8, 15, 9, 0, 0)?);
    let me_id = harness
        .identity
        .grant("own", &["presence-records.read-own"])
        .await;
    let other_id = Uuid::new_v4();
    let super_id = Uuid::new_v4();
    harness
        .identity
        .insert(
            "super",
            Identity {
                user_id: super_id.to_string(),
                username: "su".to_owned(),
                session_id: "s".to_owned(),
                roles: vec!["SUPER_ADMIN".to_owned()],
                permissions: Vec::new(),
            },
        )
        .await;

    let rec_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO daily_presences (id, user_id, subject_type, date, status) VALUES ($1, $2, 'EMPLOYEE', $3, 'PRESENT'), ($4, $5, 'EMPLOYEE', $3, 'ABSENT')",
    )
    .bind(rec_id)
    .bind(me_id)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
    .bind(Uuid::new_v4())
    .bind(other_id)
    .execute(&pool)
    .await?;

    let (st, body) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/daily-records/me?userId={other_id}"),
        Some("own"),
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["year"], 2026);
    assert_eq!(body["data"]["month"], 8);
    let days = body["data"]["days"].as_array().ok_or("days")?;
    assert_eq!(days.len(), 1);
    assert_eq!(days[0]["userId"], me_id.to_string());

    harness
        .clock
        .set(("2026-08-31T18:00:00Z").parse::<Timestamp>()?);
    let (roll_st, roll_body) = send_json(
        &harness.router,
        Method::GET,
        "/presence/daily-records/me",
        Some("own"),
        None,
        None,
    )
    .await?;
    assert_eq!(roll_st, StatusCode::OK);
    assert_eq!(roll_body["data"]["year"], 2026);
    assert_eq!(roll_body["data"]["month"], 9);

    for (method, path) in [
        (
            Method::GET,
            "/presence/daily-records?date=2026-08-10".to_owned(),
        ),
        (
            Method::GET,
            "/presence/daily-records/recap?year=2026&month=8".to_owned(),
        ),
        (
            Method::GET,
            "/presence/daily-records/recap/export?year=2026&month=8".to_owned(),
        ),
        (Method::GET, format!("/presence/daily-records/{rec_id}")),
    ] {
        let (denied, _) =
            send_json(&harness.router, method, &path, Some("own"), None, None).await?;
        assert_eq!(denied, StatusCode::FORBIDDEN);
    }

    let (su_st, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/daily-records?date=2026-08-10",
        Some("super"),
        None,
        None,
    )
    .await?;
    assert_eq!(su_st, StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn recap_and_export_compute_roster_working_days_and_indonesian_keys(
    pool: PgPool,
) -> TestResult {
    seed_default_pattern(&pool, 10).await?;
    seed_holiday(&pool, d(2026, 8, 17)?, "HUT RI").await?;
    close_period(&pool, 2026, 8).await?;

    let harness = TestHarness::new(pool.clone());
    harness
        .identity
        .grant("reader", &["presence-records.read"])
        .await;
    let u_missing = Uuid::new_v4();
    let u_zain = Uuid::new_v4();
    let u_revoked = Uuid::new_v4();
    harness
        .profile_lookup
        .insert(profile(u_zain, "EMP-1", "Zainab"))
        .await;

    seed_credential(
        &pool,
        u_missing,
        "EMPLOYEE",
        "ACTIVE",
        jkt(2026, 8, 1, 0, 0, 0)?,
        None,
    )
    .await?;
    seed_credential(
        &pool,
        u_zain,
        "EMPLOYEE",
        "ACTIVE",
        jkt(2026, 8, 1, 0, 0, 0)?,
        None,
    )
    .await?;
    seed_credential(
        &pool,
        u_revoked,
        "EMPLOYEE",
        "REVOKED",
        jkt(2026, 8, 1, 0, 0, 0)?,
        Some(jkt(2026, 8, 2, 0, 0, 0)?),
    )
    .await?;

    for day_num in 3..=23_i8 {
        let (status, late_min, early_min) = match day_num {
            3 => ("ABSENT", 0, 0),
            4 => ("LATE", 12, 10),
            5 => ("ON_LEAVE", 0, 0),
            6 => ("OFFICIAL_DUTY", 0, 0),
            _ => ("PRESENT", 0, 0),
        };
        sqlx::query(
            "INSERT INTO daily_presences (user_id, subject_type, date, status, late_minutes, early_leave_minutes) \
             VALUES ($1, 'EMPLOYEE', $2, $3, $4, $5)",
        )
        .bind(u_zain)
        .bind(jiff_sqlx::Date::from(d(2026, 8, day_num)?))
        .bind(status)
        .bind(late_min)
        .bind(early_min)
        .execute(&pool)
        .await?;
    }

    let (recap_st, recap) = send_json(
        &harness.router,
        Method::GET,
        "/presence/daily-records/recap?year=2026&month=8",
        Some("reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(recap_st, StatusCode::OK);
    assert_eq!(recap["data"]["period"]["status"], "CLOSED");
    assert_eq!(recap["data"]["period"]["workingDays"], 20);
    let rows = recap["data"]["rows"].as_array().ok_or("rows")?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["userId"], u_missing.to_string());
    assert_eq!(rows[0]["attendanceRate"], 0.0);
    assert_eq!(rows[1]["userId"], u_zain.to_string());
    assert_eq!(rows[1]["presentDays"], 18);
    assert_eq!(rows[1]["absentDays"], 1);
    assert_eq!(rows[1]["lateCount"], 1);
    assert_eq!(rows[1]["lateMinutes"], 12);
    assert_eq!(rows[1]["earlyLeaveCount"], 1);
    assert_eq!(rows[1]["leaveDays"], 1);
    assert_eq!(rows[1]["officialDutyDays"], 1);
    assert_eq!(rows[1]["attendanceRate"], 94.7);

    let (exp_st, export) = send_json(
        &harness.router,
        Method::GET,
        "/presence/daily-records/recap/export?year=2026&month=8",
        Some("reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(exp_st, StatusCode::OK);
    let exp_rows = export["data"].as_array().ok_or("exp rows")?;
    assert_eq!(exp_rows[0]["Nama"], "—");
    assert_eq!(exp_rows[0]["Persentase Kehadiran"], 0.0);
    assert_eq!(exp_rows[1]["Nama"], "Zainab");
    assert_eq!(exp_rows[1]["Hadir"], 18);
    assert_eq!(exp_rows[1]["Alpa"], 1);
    assert_eq!(exp_rows[1]["Terlambat"], 1);
    assert_eq!(exp_rows[1]["Menit Terlambat"], 12);
    assert_eq!(exp_rows[1]["Pulang Cepat"], 1);
    assert_eq!(exp_rows[1]["Izin"], 1);
    assert_eq!(exp_rows[1]["Dinas Luar"], 1);
    assert!(exp_rows[1]["Persentase Kehadiran"].is_f64());
    assert_eq!(exp_rows[1]["Persentase Kehadiran"], 94.7);

    let student_id = Uuid::new_v4();
    seed_credential(
        &pool,
        student_id,
        "STUDENT",
        "ACTIVE",
        jkt(2026, 8, 1, 0, 0, 0)?,
        None,
    )
    .await?;
    let (stu_st, stu_recap) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/daily-records/recap?year=2026&month=8&subjectType=STUDENT&userId={student_id}"),
        Some("reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(stu_st, StatusCode::OK);
    assert_eq!(stu_recap["data"]["rows"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        stu_recap["data"]["rows"][0]["userId"],
        student_id.to_string()
    );
    Ok(())
}
