mod common;

use axum::http::{Method, StatusCode};
use common::{
    TEST_PROVISIONING_TOKEN, TestHarness, TestResult, make_app, mock_profiles_batch, send_json,
};
use jiff::Timestamp;
use jiff::civil::Date;
use presence_service::modules::leave::{count_pending_requests, find_balances_for_user};
use presence_service::platform::profile_lookup::ProfileSummary;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request as WireRequest, ResponseTemplate};

#[derive(sqlx::FromRow)]
struct DailyCheckRow {
    status: String,
    status_source: String,
    late_minutes: i32,
    early_leave_minutes: i32,
    check_in_at: Option<jiff_sqlx::Timestamp>,
    check_out_at: Option<jiff_sqlx::Timestamp>,
}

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

async fn seed_profile(harness: &TestHarness, user_id: Uuid, name: &str, code: &str) {
    harness
        .profile_lookup
        .insert(ProfileSummary {
            user_id,
            username: code.to_owned(),
            is_active: true,
            name: name.to_owned(),
            avatar_storage_key: None,
        })
        .await;
}

async fn seed_default_mon_fri_pattern(pool: &PgPool) -> Result<Uuid, Box<dyn std::error::Error>> {
    let pid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO work_patterns (id, name, is_default, grace_minutes) VALUES ($1, 'Standar', true, 15)",
    )
    .bind(pid)
    .execute(pool)
    .await?;
    for wd in 0..=6 {
        let working = (1..=5).contains(&wd);
        sqlx::query(
            "INSERT INTO work_pattern_days (work_pattern_id, weekday, is_working_day, start_time, end_time) \
             VALUES ($1, $2, $3, '07:00', '14:00')",
        )
        .bind(pid)
        .bind(wd)
        .bind(working)
        .execute(pool)
        .await?;
    }
    Ok(pid)
}

async fn seed_mon_sat_pattern(pool: &PgPool) -> Result<Uuid, Box<dyn std::error::Error>> {
    let pid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO work_patterns (id, name, is_default, grace_minutes) VALUES ($1, 'Enam Hari', false, 15)",
    )
    .bind(pid)
    .execute(pool)
    .await?;
    for wd in 0..=6 {
        let working = (1..=6).contains(&wd);
        sqlx::query(
            "INSERT INTO work_pattern_days (work_pattern_id, weekday, is_working_day, start_time, end_time) \
             VALUES ($1, $2, $3, '07:00', '14:00')",
        )
        .bind(pid)
        .bind(wd)
        .bind(working)
        .execute(pool)
        .await?;
    }
    Ok(pid)
}

async fn leave_type_id_by_code(
    pool: &PgPool,
    code: &str,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let id: Uuid =
        sqlx::query_scalar("SELECT id FROM leave_types WHERE code = $1 AND deleted_at IS NULL")
            .bind(code)
            .fetch_one(pool)
            .await?;
    Ok(id)
}

async fn create_leave_request(
    harness: &TestHarness,
    token: &str,
    leave_type_id: Uuid,
    start: &str,
    end: &str,
    doc_id: Option<Uuid>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(
        &harness.router,
        Method::POST,
        "/presence/leave-requests",
        Some(token),
        None,
        Some(json!({
            "leaveTypeId": leave_type_id,
            "startDate": start,
            "endDate": end,
            "reason": "Keperluan penting keluarga",
            "documentFileId": doc_id
        })),
    )
    .await
}

fn data_str<'a>(body: &'a Value, field: &str) -> Result<&'a str, Box<dyn std::error::Error>> {
    body["data"][field]
        .as_str()
        .ok_or_else(|| format!("missing string field data.{field}").into())
}

#[sqlx::test(migrations = "./migrations")]
async fn leave_types_seeded_quota_coherence_and_delete_guard(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness
        .identity
        .grant(
            "admin",
            &[
                "leave-types.read",
                "leave-types.create",
                "leave-types.update",
                "leave-types.delete",
                "leave-requests.create",
            ],
        )
        .await;
    let uid = harness
        .identity
        .grant("staff", &["leave-requests.create"])
        .await;
    seed_profile(&harness, uid, "Staff Satu", "EMP-01").await;
    seed_default_mon_fri_pattern(&pool).await?;

    let (st, list_body) = send_json(
        &harness.router,
        Method::GET,
        "/presence/leave-types",
        Some("admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let types = list_body["data"].as_array().ok_or("expected array")?;
    assert_eq!(types.len(), 8);

    let (st_bad_code, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/leave-types",
        Some("admin"),
        None,
        Some(json!({
            "code": "bad-code",
            "name": "Cuti Khusus",
            "treatment": "ON_LEAVE",
            "consumesQuota": false,
            "requiresDocument": false,
            "appliesTo": "EMPLOYEE"
        })),
    )
    .await?;
    assert_eq!(st_bad_code, StatusCode::BAD_REQUEST);

    let (st_bad_quota1, b1) = send_json(
        &harness.router,
        Method::POST,
        "/presence/leave-types",
        Some("admin"),
        None,
        Some(json!({
            "code": "SPECIAL_1",
            "name": "Cuti Khusus",
            "treatment": "ON_LEAVE",
            "consumesQuota": true,
            "annualQuota": null,
            "requiresDocument": false,
            "appliesTo": "EMPLOYEE"
        })),
    )
    .await?;
    assert_eq!(st_bad_quota1, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(b1["code"], "QUOTA_CONFIG_INVALID");

    let (st_bad_quota2, b2) = send_json(
        &harness.router,
        Method::POST,
        "/presence/leave-types",
        Some("admin"),
        None,
        Some(json!({
            "code": "SPECIAL_2",
            "name": "Cuti Khusus",
            "treatment": "ON_LEAVE",
            "consumesQuota": false,
            "annualQuota": 5,
            "requiresDocument": false,
            "appliesTo": "EMPLOYEE"
        })),
    )
    .await?;
    assert_eq!(st_bad_quota2, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(b2["code"], "QUOTA_CONFIG_INVALID");

    let (st_ok, created) = send_json(
        &harness.router,
        Method::POST,
        "/presence/leave-types",
        Some("admin"),
        None,
        Some(json!({
            "code": "STUDY_LEAVE",
            "name": "Cuti Belajar",
            "treatment": "ON_LEAVE",
            "consumesQuota": true,
            "annualQuota": 10,
            "requiresDocument": false,
            "appliesTo": "EMPLOYEE"
        })),
    )
    .await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    let created_id = data_str(&created, "id")?.to_owned();

    let (st_dup, dup_body) = send_json(
        &harness.router,
        Method::POST,
        "/presence/leave-types",
        Some("admin"),
        None,
        Some(json!({
            "code": "STUDY_LEAVE",
            "name": "Duplikat",
            "treatment": "ON_LEAVE",
            "consumesQuota": false,
            "requiresDocument": false,
            "appliesTo": "EMPLOYEE"
        })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    assert_eq!(dup_body["code"], "DUPLICATE_RECORD");

    let (st_patch_bad, patch_bad) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/leave-types/{created_id}"),
        Some("admin"),
        None,
        Some(json!({ "consumesQuota": false })),
    )
    .await?;
    assert_eq!(st_patch_bad, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(patch_bad["code"], "QUOTA_CONFIG_INVALID");

    let (st_patch_ok, patched) = send_json(
        &harness.router,
        Method::PATCH,
        &format!("/presence/leave-types/{created_id}"),
        Some("admin"),
        None,
        Some(json!({
            "consumesQuota": false,
            "annualQuota": null,
            "isActive": false
        })),
    )
    .await?;
    assert_eq!(st_patch_ok, StatusCode::OK);
    assert_eq!(patched["data"]["consumesQuota"], false);
    assert_eq!(patched["data"]["annualQuota"], Value::Null);
    assert_eq!(patched["data"]["isActive"], false);

    let (_, active_only) = send_json(
        &harness.router,
        Method::GET,
        "/presence/leave-types",
        Some("admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(active_only["data"].as_array().ok_or("array")?.len(), 8);

    let (_, with_inactive) = send_json(
        &harness.router,
        Method::GET,
        "/presence/leave-types?includeInactive=true",
        Some("admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(with_inactive["data"].as_array().ok_or("array")?.len(), 9);

    let (st_del, _) = send_json(
        &harness.router,
        Method::DELETE,
        &format!("/presence/leave-types/{created_id}"),
        Some("admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::OK);

    let permit_id = leave_type_id_by_code(&pool, "PERMIT").await?;
    let (st_req, _) = create_leave_request(
        &harness,
        "staff",
        permit_id,
        "2026-08-10",
        "2026-08-10",
        None,
    )
    .await?;
    assert_eq!(st_req, StatusCode::CREATED);

    let (st_in_use, in_use_body) = send_json(
        &harness.router,
        Method::DELETE,
        &format!("/presence/leave-types/{permit_id}"),
        Some("admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_in_use, StatusCode::CONFLICT);
    assert_eq!(in_use_body["code"], "LEAVE_TYPE_IN_USE");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn submit_leave_request_expansion_validations_and_pre_tx_503(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let uid = harness
        .identity
        .grant("staff", &["leave-requests.create"])
        .await;
    seed_profile(&harness, uid, "Ahmad", "EMP-02").await;
    seed_default_mon_fri_pattern(&pool).await?;
    let sat_pat = seed_mon_sat_pattern(&pool).await?;

    sqlx::query(
        "INSERT INTO work_pattern_assignments (user_id, work_pattern_id, effective_from) \
         VALUES ($1, $2, $3)",
    )
    .bind(uid)
    .bind(sat_pat)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 15)?))
    .execute(&pool)
    .await?;
    sqlx::query("INSERT INTO non_working_days (date, name) VALUES ($1, 'Hari Kemerdekaan')")
        .bind(jiff_sqlx::Date::from(d(2026, 8, 17)?))
        .execute(&pool)
        .await?;

    let sick_id = leave_type_id_by_code(&pool, "SICK").await?;
    let permit_id = leave_type_id_by_code(&pool, "PERMIT").await?;

    let (st_doc, b_doc) =
        create_leave_request(&harness, "staff", sick_id, "2026-08-13", "2026-08-13", None).await?;
    assert_eq!(st_doc, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(b_doc["code"], "DOCUMENT_REQUIRED");

    let (st_rng, b_rng) = create_leave_request(
        &harness,
        "staff",
        permit_id,
        "2026-08-15",
        "2026-08-10",
        None,
    )
    .await?;
    assert_eq!(st_rng, StatusCode::BAD_REQUEST);
    assert_eq!(b_rng["code"], "END_DATE_BEFORE_START");

    let (st_large, b_large) = create_leave_request(
        &harness,
        "staff",
        permit_id,
        "2026-01-01",
        "2027-01-02",
        None,
    )
    .await?;
    assert_eq!(st_large, StatusCode::BAD_REQUEST);
    assert_eq!(b_large["code"], "DATE_RANGE_TOO_LARGE");

    let (st_empty, b_empty) = create_leave_request(
        &harness,
        "staff",
        permit_id,
        "2026-08-16",
        "2026-08-17",
        None,
    )
    .await?;
    assert_eq!(st_empty, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(b_empty["code"], "NO_WORKING_DAYS");

    harness.profile_lookup.set_fail_503(true);
    let (st_503, _) = create_leave_request(
        &harness,
        "staff",
        permit_id,
        "2026-08-13",
        "2026-08-14",
        None,
    )
    .await?;
    assert_eq!(st_503, StatusCode::SERVICE_UNAVAILABLE);
    let count_after_503: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM leave_requests")
        .fetch_one(&pool)
        .await?;
    assert_eq!(count_after_503, 0);
    harness.profile_lookup.set_fail_503(false);

    let (st_ok, created) = create_leave_request(
        &harness,
        "staff",
        permit_id,
        "2026-08-13",
        "2026-08-18",
        None,
    )
    .await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    assert_eq!(created["data"]["workingDayCount"], 4);
    assert_eq!(created["data"]["status"], "PENDING");
    assert_eq!(created["data"]["requester"]["displayName"], "Ahmad");
    assert_eq!(created["data"]["approver"], Value::Null);
    assert_eq!(
        created["data"]["days"],
        json!(["2026-08-13", "2026-08-14", "2026-08-15", "2026-08-18"])
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn approve_leave_checks_self_closed_period_override_quota_and_call_b2(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let req_uid = harness
        .identity
        .grant(
            "staff",
            &[
                "leave-requests.create",
                "leave-requests.approve",
                "leave-requests.read-own",
            ],
        )
        .await;
    let appr_uid = harness
        .identity
        .grant("approver", &["leave-requests.approve"])
        .await;
    seed_profile(&harness, req_uid, "Budi", "EMP-03").await;
    seed_profile(&harness, appr_uid, "Kepala", "EMP-00").await;
    seed_default_mon_fri_pattern(&pool).await?;

    let annual_id = leave_type_id_by_code(&pool, "ANNUAL").await?;
    let duty_id = leave_type_id_by_code(&pool, "OFFICIAL_DUTY").await?;

    sqlx::query(
        "INSERT INTO leave_balances (user_id, leave_type_id, year, quota) VALUES ($1, $2, 2026, 3)",
    )
    .bind(req_uid)
    .bind(annual_id)
    .execute(&pool)
    .await?;

    let ci = utc(2026, 8, 10, 0, 30, 0)?;
    let co = utc(2026, 8, 10, 7, 0, 0)?;
    sqlx::query(
        "INSERT INTO daily_presences \
         (user_id, subject_type, date, check_in_at, check_out_at, check_in_source, check_out_source, \
          status, status_source, late_minutes, early_leave_minutes) \
         VALUES ($1, 'EMPLOYEE', $2, $3, $4, 'SCAN', 'SCAN', 'LATE', 'SCAN', 25, 15)",
    )
    .bind(req_uid)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
    .bind(jiff_sqlx::Timestamp::from(ci))
    .bind(jiff_sqlx::Timestamp::from(co))
    .execute(&pool)
    .await?;

    let (_, r1) = create_leave_request(
        &harness,
        "staff",
        annual_id,
        "2026-08-10",
        "2026-08-11",
        None,
    )
    .await?;
    let r1_id = data_str(&r1, "id")?.to_owned();

    let (st_self, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{r1_id}/approve"),
        Some("staff"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_self, StatusCode::FORBIDDEN);

    let (st_ok, approved) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{r1_id}/approve"),
        Some("approver"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_ok, StatusCode::OK);
    assert_eq!(approved["data"]["status"], "APPROVED");
    assert_eq!(approved["data"]["approver"]["displayName"], "Kepala");

    let row_after: DailyCheckRow = sqlx::query_as(
        "SELECT status, status_source, late_minutes, early_leave_minutes, check_in_at, check_out_at \
         FROM daily_presences WHERE user_id = $1 AND date = $2",
    )
    .bind(req_uid)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
    .fetch_one(&pool)
    .await?;
    assert_eq!(row_after.status, "ON_LEAVE");
    assert_eq!(row_after.status_source, "MANUAL");
    assert_eq!(row_after.late_minutes, 0);
    assert_eq!(row_after.early_leave_minutes, 0);
    assert_eq!(
        row_after.check_in_at.map(jiff_sqlx::Timestamp::to_jiff),
        Some(ci)
    );
    assert_eq!(
        row_after.check_out_at.map(jiff_sqlx::Timestamp::to_jiff),
        Some(co)
    );

    let (st_again, b_again) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{r1_id}/approve"),
        Some("approver"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_again, StatusCode::CONFLICT);
    assert_eq!(b_again["code"], "REQUEST_ALREADY_DECIDED");

    let (_, r2) = create_leave_request(
        &harness,
        "staff",
        annual_id,
        "2026-08-12",
        "2026-08-13",
        None,
    )
    .await?;
    let r2_id = data_str(&r2, "id")?.to_owned();
    let (st_quota, b_quota) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{r2_id}/approve"),
        Some("approver"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_quota, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(b_quota["code"], "INSUFFICIENT_QUOTA");

    sqlx::query("INSERT INTO attendance_periods (year, month, status) VALUES (2026, 7, 'CLOSED')")
        .execute(&pool)
        .await?;
    let (_, r3) = create_leave_request(
        &harness,
        "staff",
        duty_id,
        "2026-07-31",
        "2026-08-03",
        Some(Uuid::new_v4()),
    )
    .await?;
    let r3_id = data_str(&r3, "id")?.to_owned();
    let (st_closed, b_closed) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{r3_id}/approve"),
        Some("approver"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_closed, StatusCode::CONFLICT);
    assert_eq!(b_closed["code"], "ATTENDANCE_PERIOD_CLOSED");

    let (_, r4) = create_leave_request(
        &harness,
        "staff",
        duty_id,
        "2026-08-19",
        "2026-08-19",
        Some(Uuid::new_v4()),
    )
    .await?;
    let r4_id = data_str(&r4, "id")?.to_owned();
    let (st_duty, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{r4_id}/approve"),
        Some("approver"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_duty, StatusCode::OK);
    let duty_status: String =
        sqlx::query_scalar("SELECT status FROM daily_presences WHERE user_id = $1 AND date = $2")
            .bind(req_uid)
            .bind(jiff_sqlx::Date::from(d(2026, 8, 19)?))
            .fetch_one(&pool)
            .await?;
    assert_eq!(duty_status, "OFFICIAL_DUTY");

    let (_, r_overlap) = create_leave_request(
        &harness,
        "staff",
        annual_id,
        "2026-08-11",
        "2026-08-11",
        None,
    )
    .await?;
    let ro_id = data_str(&r_overlap, "id")?.to_owned();
    let (st_ro, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{ro_id}/approve"),
        Some("approver"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_ro, StatusCode::OK);

    let balances = find_balances_for_user(&pool, req_uid, 2026).await?;
    assert_eq!(balances.len(), 1);
    assert_eq!(balances[0].quota, 3);
    assert_eq!(balances[0].used, 2);
    assert_eq!(balances[0].remaining, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_leave_approvals_respect_quota_advisory_lock(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let req_uid = harness
        .identity
        .grant("staff", &["leave-requests.create"])
        .await;
    harness
        .identity
        .grant("appr1", &["leave-requests.approve"])
        .await;
    harness
        .identity
        .grant("appr2", &["leave-requests.approve"])
        .await;
    seed_profile(&harness, req_uid, "Candra", "EMP-04").await;
    seed_default_mon_fri_pattern(&pool).await?;

    let annual_id = leave_type_id_by_code(&pool, "ANNUAL").await?;
    sqlx::query(
        "INSERT INTO leave_balances (user_id, leave_type_id, year, quota) VALUES ($1, $2, 2026, 3)",
    )
    .bind(req_uid)
    .bind(annual_id)
    .execute(&pool)
    .await?;

    let (_, r1) = create_leave_request(
        &harness,
        "staff",
        annual_id,
        "2026-10-05",
        "2026-10-06",
        None,
    )
    .await?;
    let (_, r2) = create_leave_request(
        &harness,
        "staff",
        annual_id,
        "2026-10-07",
        "2026-10-08",
        None,
    )
    .await?;
    let r1_id = data_str(&r1, "id")?.to_owned();
    let r2_id = data_str(&r2, "id")?.to_owned();

    let url1 = format!("/presence/leave-requests/{r1_id}/approve");
    let url2 = format!("/presence/leave-requests/{r2_id}/approve");
    let (res1, res2) = tokio::join!(
        send_json(
            &harness.router,
            Method::POST,
            &url1,
            Some("appr1"),
            None,
            None
        ),
        send_json(
            &harness.router,
            Method::POST,
            &url2,
            Some("appr2"),
            None,
            None
        ),
    );
    let (s1, b1) = res1?;
    let (s2, b2) = res2?;
    let statuses = [s1, s2];
    assert!(statuses.contains(&StatusCode::OK));
    assert!(statuses.contains(&StatusCode::UNPROCESSABLE_ENTITY));
    let failed_body = if s1 == StatusCode::UNPROCESSABLE_ENTITY {
        b1
    } else {
        b2
    };
    assert_eq!(failed_body["code"], "INSUFFICIENT_QUOTA");

    let approved_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM leave_requests WHERE requester_id = $1 AND status = 'APPROVED'",
    )
    .bind(req_uid)
    .fetch_one(&pool)
    .await?;
    assert_eq!(approved_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn reject_and_withdraw_workflows_and_balances(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let req_uid = harness
        .identity
        .grant(
            "staff",
            &[
                "leave-requests.create",
                "leave-requests.approve",
                "leave-requests.read-own",
            ],
        )
        .await;
    harness
        .identity
        .grant(
            "other",
            &["leave-requests.create", "leave-requests.approve"],
        )
        .await;
    seed_profile(&harness, req_uid, "Dina", "EMP-05").await;
    seed_default_mon_fri_pattern(&pool).await?;

    let annual_id = leave_type_id_by_code(&pool, "ANNUAL").await?;
    let (_, r1) = create_leave_request(
        &harness,
        "staff",
        annual_id,
        "2026-08-10",
        "2026-08-11",
        None,
    )
    .await?;
    let r1_id = data_str(&r1, "id")?.to_owned();

    let (st_self_rej, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{r1_id}/reject"),
        Some("staff"),
        None,
        Some(json!({ "reason": "Bentrok jadwal rapat" })),
    )
    .await?;
    assert_eq!(st_self_rej, StatusCode::FORBIDDEN);

    let (st_rej, rejected) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{r1_id}/reject"),
        Some("other"),
        None,
        Some(json!({ "reason": "Bentrok jadwal ujian" })),
    )
    .await?;
    assert_eq!(st_rej, StatusCode::OK);
    assert_eq!(rejected["data"]["status"], "REJECTED");
    assert_eq!(rejected["data"]["decisionReason"], "Bentrok jadwal ujian");

    let (_, r2) = create_leave_request(
        &harness,
        "staff",
        annual_id,
        "2026-08-12",
        "2026-08-13",
        None,
    )
    .await?;
    let r2_id = data_str(&r2, "id")?.to_owned();

    let (st_other_wd, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{r2_id}/withdraw"),
        Some("other"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_other_wd, StatusCode::FORBIDDEN);

    let (st_wd, withdrawn) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{r2_id}/withdraw"),
        Some("staff"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_wd, StatusCode::OK);
    assert_eq!(withdrawn["data"]["status"], "WITHDRAWN");

    let (st_wd2, b_wd2) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{r2_id}/withdraw"),
        Some("staff"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_wd2, StatusCode::CONFLICT);
    assert_eq!(b_wd2["code"], "REQUEST_ALREADY_DECIDED");

    let (st_bal, bal_body) = send_json(
        &harness.router,
        Method::GET,
        "/presence/leave-balances/me?year=2026",
        Some("staff"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_bal, StatusCode::OK);
    assert_eq!(bal_body["data"][0]["used"], 0);
    assert_eq!(bal_body["data"][0]["remaining"], 12);
    assert_eq!(count_pending_requests(&pool).await?, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn student_absences_validation_closed_period_and_materialization(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let teacher_uid = harness
        .identity
        .grant("teacher", &["attendances.manage"])
        .await;
    harness
        .identity
        .grant("nomanage", &["leave-requests.create"])
        .await;
    let student_uid = Uuid::new_v4();
    seed_profile(&harness, teacher_uid, "Ustadz Ali", "TCH-01").await;
    seed_profile(&harness, student_uid, "Santri Hasan", "STD-01").await;
    seed_default_mon_fri_pattern(&pool).await?;

    let emp_sick = leave_type_id_by_code(&pool, "SICK").await?;
    let stu_sick = leave_type_id_by_code(&pool, "STUDENT_SICK").await?;
    let stu_disp = leave_type_id_by_code(&pool, "STUDENT_DISPENSATION").await?;

    let (st_403, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/student-absences",
        Some("nomanage"),
        None,
        Some(json!({
            "studentUserId": student_uid,
            "leaveTypeId": stu_sick,
            "startDate": "2026-08-10",
            "reason": "Demam"
        })),
    )
    .await?;
    assert_eq!(st_403, StatusCode::FORBIDDEN);

    let (st_subj, b_subj) = send_json(
        &harness.router,
        Method::POST,
        "/presence/student-absences",
        Some("teacher"),
        None,
        Some(json!({
            "studentUserId": student_uid,
            "leaveTypeId": emp_sick,
            "startDate": "2026-08-10",
            "reason": "Demam"
        })),
    )
    .await?;
    assert_eq!(st_subj, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(b_subj["code"], "LEAVE_TYPE_NOT_FOR_STUDENTS");

    sqlx::query("INSERT INTO attendance_periods (year, month, status) VALUES (2026, 7, 'CLOSED')")
        .execute(&pool)
        .await?;
    let (st_closed, b_closed) = send_json(
        &harness.router,
        Method::POST,
        "/presence/student-absences",
        Some("teacher"),
        None,
        Some(json!({
            "studentUserId": student_uid,
            "leaveTypeId": stu_sick,
            "startDate": "2026-07-31",
            "endDate": "2026-08-03",
            "reason": "Demam"
        })),
    )
    .await?;
    assert_eq!(st_closed, StatusCode::CONFLICT);
    assert_eq!(b_closed["code"], "ATTENDANCE_PERIOD_CLOSED");

    let (st_ok, body) = send_json(
        &harness.router,
        Method::POST,
        "/presence/student-absences",
        Some("teacher"),
        None,
        Some(json!({
            "studentUserId": student_uid,
            "leaveTypeId": stu_disp,
            "startDate": "2026-08-10",
            "endDate": "2026-08-11",
            "reason": "Lomba MTQ tingkat kabupaten"
        })),
    )
    .await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    assert_eq!(body["data"]["status"], "APPROVED");
    assert_eq!(body["data"]["workingDayCount"], 2);
    assert_eq!(body["data"]["requester"]["displayName"], "Santri Hasan");
    assert_eq!(body["data"]["approver"]["displayName"], "Ustadz Ali");

    let dp: (String, String) = sqlx::query_as(
        "SELECT subject_type, status FROM daily_presences WHERE user_id = $1 AND date = $2",
    )
    .bind(student_uid)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
    .fetch_one(&pool)
    .await?;
    assert_eq!(dp.0, "STUDENT");
    assert_eq!(dp.1, "OFFICIAL_DUTY");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn query_isolation_balances_and_wiremock_identity_integration(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let u1 = Uuid::new_v4();
    let u2 = Uuid::new_v4();
    let admin = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(header("x-provisioning-token", TEST_PROVISIONING_TOKEN))
        .respond_with(move |req: &WireRequest| {
            let Ok(payload) = serde_json::from_slice::<Value>(&req.body) else {
                return ResponseTemplate::new(400);
            };
            let entry = match payload.get("token").and_then(Value::as_str) {
                Some("tok-u1") => {
                    Some((u1, vec!["leave-requests.create", "leave-requests.read-own"]))
                }
                Some("tok-u2") => {
                    Some((u2, vec!["leave-requests.create", "leave-requests.read-own"]))
                }
                Some("tok-admin") => Some((admin, vec!["leave-requests.read"])),
                _ => None,
            };
            if let Some((uid, perms)) = entry {
                ResponseTemplate::new(200).set_body_json(json!({
                    "data": {
                        "active": true,
                        "userId": uid.to_string(),
                        "username": format!("id-{uid}"),
                        "sessionId": "sess-test",
                        "roles": [],
                        "permissions": perms
                    }
                }))
            } else {
                ResponseTemplate::new(200).set_body_json(json!({ "data": { "active": false } }))
            }
        })
        .mount(&server)
        .await;
    mock_profiles_batch(&server).await;

    let app = make_app(pool.clone(), &server.uri())?;
    seed_default_mon_fri_pattern(&pool).await?;
    let permit_id = leave_type_id_by_code(&pool, "PERMIT").await?;

    let (s1, _) = send_json(
        &app,
        Method::POST,
        "/presence/leave-requests",
        Some("tok-u1"),
        None,
        Some(json!({
            "leaveTypeId": permit_id,
            "startDate": "2026-08-10",
            "endDate": "2026-08-10",
            "reason": "Urusan keluarga u1"
        })),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);

    let (s2, _) = send_json(
        &app,
        Method::POST,
        "/presence/leave-requests",
        Some("tok-u2"),
        None,
        Some(json!({
            "leaveTypeId": permit_id,
            "startDate": "2026-08-11",
            "endDate": "2026-08-11",
            "reason": "Urusan keluarga u2"
        })),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);

    let (st_me, me_body) = send_json(
        &app,
        Method::GET,
        "/presence/leave-requests/me?status=PENDING&year=2026",
        Some("tok-u1"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_me, StatusCode::OK);
    let me_rows = me_body["data"].as_array().ok_or("array")?;
    assert_eq!(me_rows.len(), 1);
    assert_eq!(me_rows[0]["requesterId"], u1.to_string());

    let (st_all, all_body) = send_json(
        &app,
        Method::GET,
        &format!("/presence/leave-requests?requesterId={u2}"),
        Some("tok-admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_all, StatusCode::OK);
    assert_eq!(all_body["data"].as_array().ok_or("array")?.len(), 1);

    let (st_bal_forbidden, _) = send_json(
        &app,
        Method::GET,
        &format!("/presence/leave-balances/{u2}"),
        Some("tok-u1"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_bal_forbidden, StatusCode::FORBIDDEN);

    let (st_bal_admin, bal_admin) = send_json(
        &app,
        Method::GET,
        &format!("/presence/leave-balances/{u1}?year=2026"),
        Some("tok-admin"),
        None,
        None,
    )
    .await?;
    assert_eq!(st_bal_admin, StatusCode::OK);
    assert_eq!(bal_admin["data"][0]["code"], "ANNUAL");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn pre_tx_503_on_decide_and_student_absences_commits_zero_rows(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let staff_uid = harness
        .identity
        .grant("staff", &["leave-requests.create"])
        .await;
    harness
        .identity
        .grant("boss", &["leave-requests.approve", "attendances.manage"])
        .await;
    seed_profile(&harness, staff_uid, "Eka", "EMP-06").await;
    seed_default_mon_fri_pattern(&pool).await?;

    let permit_id = leave_type_id_by_code(&pool, "PERMIT").await?;
    let stu_sick = leave_type_id_by_code(&pool, "STUDENT_SICK").await?;
    let (_, req_body) = create_leave_request(
        &harness,
        "staff",
        permit_id,
        "2026-08-10",
        "2026-08-10",
        None,
    )
    .await?;
    let req_id = data_str(&req_body, "id")?.to_owned();

    harness.profile_lookup.set_fail_503(true);
    let (s_app, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{req_id}/approve"),
        Some("boss"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_app, StatusCode::SERVICE_UNAVAILABLE);

    let (s_rej, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{req_id}/reject"),
        Some("boss"),
        None,
        Some(json!({ "reason": "Profil down" })),
    )
    .await?;
    assert_eq!(s_rej, StatusCode::SERVICE_UNAVAILABLE);

    let (s_wd, _) = send_json(
        &harness.router,
        Method::POST,
        &format!("/presence/leave-requests/{req_id}/withdraw"),
        Some("staff"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_wd, StatusCode::SERVICE_UNAVAILABLE);

    let (s_stu, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/student-absences",
        Some("boss"),
        None,
        Some(json!({
            "studentUserId": Uuid::new_v4(),
            "leaveTypeId": stu_sick,
            "startDate": "2026-08-10",
            "reason": "Sakit demam"
        })),
    )
    .await?;
    assert_eq!(s_stu, StatusCode::SERVICE_UNAVAILABLE);

    let status: String =
        sqlx::query_scalar("SELECT status FROM leave_requests WHERE id = $1::uuid")
            .bind(&req_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(status, "PENDING");
    let dp_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM daily_presences")
        .fetch_one(&pool)
        .await?;
    assert_eq!(dp_count, 0);
    Ok(())
}
