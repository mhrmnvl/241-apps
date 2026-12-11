mod common;

use axum::Router;
use axum::http::header::{AUTHORIZATION, COOKIE, SET_COOKIE};
use axum::http::{HeaderName, Method, StatusCode};
use common::{
    TestHarness, TestResult, mock_introspect, mock_profiles_batch, send_json, send_request,
    send_request_raw,
};
use jiff::civil::Date;
use jiff::{SignedDuration, Timestamp};
use platform_core::identity::Identity;
use platform_core::time::jakarta_tz;
use presence_service::app::build_router;
use presence_service::platform::profile_lookup::ProfileSummary;
use presence_service::shared::device_auth::{DEVICE_TOKEN_COOKIE, issue_device_token};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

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

fn d(y: i16, m: i8, day: i8) -> Result<Date, Box<dyn std::error::Error>> {
    Ok(Date::new(y, m, day)?)
}

fn make_super_admin_identity(user_id: Uuid) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        identifier: "super-admin".to_owned(),
        session_id: "sess-super".to_owned(),
        roles: vec!["SUPER_ADMIN".to_owned()],
        permissions: Vec::new(),
    }
}

fn active_profile(
    user_id: Uuid,
    identifier: &str,
    name: &str,
    avatar: Option<&str>,
) -> ProfileSummary {
    ProfileSummary {
        user_id,
        identifier: identifier.to_owned(),
        is_active: true,
        name: name.to_owned(),
        avatar_storage_key: avatar.map(str::to_owned),
    }
}

async fn seed_device(
    pool: &PgPool,
    name: &str,
    is_active: bool,
) -> Result<(Uuid, String), Box<dyn std::error::Error>> {
    let (token, token_hash) = issue_device_token();
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO presence_devices (name, token_hash, is_active) \
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(name)
    .bind(token_hash)
    .bind(is_active)
    .fetch_one(pool)
    .await?;
    Ok((id, token))
}

async fn seed_default_pattern(pool: &PgPool, grace_minutes: i32) -> Result<Uuid, sqlx::Error> {
    let pid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO work_patterns (id, name, is_default, grace_minutes) \
         VALUES ($1, 'Reguler', true, $2)",
    )
    .bind(pid)
    .bind(grace_minutes)
    .execute(pool)
    .await?;
    for wd in 0..=6_i32 {
        let is_working = (1..=5).contains(&wd);
        sqlx::query(
            "INSERT INTO work_pattern_days \
             (work_pattern_id, weekday, is_working_day, start_time, end_time) \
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
    code: &str,
    status: &str,
    issued_at: Timestamp,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    let revoked_at = if status == "ACTIVE" {
        None
    } else {
        Some(issued_at + SignedDuration::from_hours(1))
    };
    sqlx::query(
        "INSERT INTO presence_credentials \
         (id, user_id, subject_type, code, status, issued_at, revoked_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(id)
    .bind(user_id)
    .bind(subject_type)
    .bind(code)
    .bind(status)
    .bind(jiff_sqlx::Timestamp::from(issued_at))
    .bind((revoked_at).map(jiff_sqlx::Timestamp::from))
    .execute(pool)
    .await?;
    Ok(id)
}

fn bearer_headers(token: &str) -> Vec<(HeaderName, String)> {
    vec![(AUTHORIZATION, format!("Bearer {token}"))]
}

fn cookie_headers(token: &str) -> Vec<(HeaderName, String)> {
    vec![(COOKIE, format!("{DEVICE_TOKEN_COOKIE}={token}"))]
}

fn extract_cookie_value(set_cookie: &str) -> Option<String> {
    let pair = set_cookie.split(';').next()?.trim();
    pair.strip_prefix(&format!("{DEVICE_TOKEN_COOKIE}="))
        .map(str::to_owned)
}

async fn post_scan(
    router: &Router,
    headers: &[(HeaderName, String)],
    payload: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_request(
        router,
        Method::POST,
        "/presence/scans",
        headers,
        Some(payload),
    )
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn kiosk_pairing_cookie_lifecycle_and_unpair_work(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness.clock.set(jkt(2026, 8, 10, 6, 55, 0)?);
    let (_dev_id, dev_token) = seed_device(&pool, "Gerbang Utama", true).await?;

    let (unauth_pair, _) = send_request(
        &harness.router,
        Method::POST,
        "/presence/scans/pair",
        &[],
        None,
    )
    .await?;
    assert_eq!(unauth_pair, StatusCode::UNAUTHORIZED);

    let (pair_status, pair_headers, pair_bytes) = send_request_raw(
        &harness.router,
        Method::POST,
        "/presence/scans/pair",
        &bearer_headers(&dev_token),
        None,
    )
    .await?;
    assert_eq!(pair_status, StatusCode::NO_CONTENT);
    assert_eq!(pair_bytes, [] as [u8; 0]);
    let set_cookie = pair_headers
        .get(SET_COOKIE)
        .ok_or("missing Set-Cookie header")?
        .to_str()?;
    assert!(set_cookie.contains(&format!("{DEVICE_TOKEN_COOKIE}={dev_token}")));
    assert!(set_cookie.contains("HttpOnly"));
    assert!(set_cookie.contains("SameSite=Strict"));
    assert!(set_cookie.contains("Path=/presence/scans"));
    assert!(set_cookie.contains("Max-Age=34560000"));
    assert!(!set_cookie.contains("Secure"));
    let cookie_val = extract_cookie_value(set_cookie).ok_or("cookie value")?;
    assert_eq!(cookie_val, dev_token);

    let (clock_status, clock_body) = send_request(
        &harness.router,
        Method::GET,
        "/presence/scans/clock",
        &cookie_headers(&cookie_val),
        None,
    )
    .await?;
    assert_eq!(clock_status, StatusCode::OK);
    assert_eq!(clock_body["data"]["maxOfflineWindowHours"], 8);
    assert_eq!(clock_body["data"]["serverTime"], "2026-08-09T23:55:00Z");
    assert!(
        clock_body["data"]["anchorId"]
            .as_str()
            .and_then(|s| Uuid::parse_str(s).ok())
            .is_some()
    );

    let (scan_status, scan_body) = post_scan(
        &harness.router,
        &cookie_headers(&cookie_val),
        json!({
            "code": "UNKNOWN-CARD",
            "clientEventId": Uuid::new_v4()
        }),
    )
    .await?;
    assert_eq!(scan_status, StatusCode::CREATED);
    assert_eq!(scan_body["data"]["outcome"], "REJECTED_UNKNOWN");

    let (batch_status, batch_body) = send_request(
        &harness.router,
        Method::POST,
        "/presence/scans/batch",
        &cookie_headers(&cookie_val),
        Some(json!({ "scans": [] })),
    )
    .await?;
    assert_eq!(batch_status, StatusCode::CREATED);
    assert_eq!(batch_body["data"], json!([]));

    let (unpair_status, unpair_headers, _) = send_request_raw(
        &harness.router,
        Method::POST,
        "/presence/scans/unpair",
        &[],
        None,
    )
    .await?;
    assert_eq!(unpair_status, StatusCode::NO_CONTENT);
    let clear_cookie = unpair_headers
        .get(SET_COOKIE)
        .ok_or("missing clear Set-Cookie")?
        .to_str()?;
    assert!(clear_cookie.contains(&format!("{DEVICE_TOKEN_COOKIE}=")));
    assert!(clear_cookie.contains("Max-Age=0"));
    assert!(clear_cookie.contains("Path=/presence/scans"));
    assert!(!clear_cookie.contains("Secure"));

    let mut secure_state = harness.state.clone();
    secure_state.cookie_secure = true;
    let secure_router = build_router(secure_state);
    let (sec_pair_status, sec_pair_headers, _) = send_request_raw(
        &secure_router,
        Method::POST,
        "/presence/scans/pair",
        &bearer_headers(&dev_token),
        None,
    )
    .await?;
    assert_eq!(sec_pair_status, StatusCode::NO_CONTENT);
    assert!(
        sec_pair_headers
            .get(SET_COOKIE)
            .ok_or("missing secure pair cookie")?
            .to_str()?
            .contains("; Secure")
    );
    let (sec_unpair_status, sec_unpair_headers, _) = send_request_raw(
        &secure_router,
        Method::POST,
        "/presence/scans/unpair",
        &[],
        None,
    )
    .await?;
    assert_eq!(sec_unpair_status, StatusCode::NO_CONTENT);
    assert!(
        sec_unpair_headers
            .get(SET_COOKIE)
            .ok_or("missing secure unpair cookie")?
            .to_str()?
            .contains("; Secure")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn kiosk_rejects_deactivated_rotated_and_deleted_devices(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let (deactivated_id, deactivated_tok) = seed_device(&pool, "Gerbang Nonaktif", true).await?;
    sqlx::query("UPDATE presence_devices SET is_active = false WHERE id = $1")
        .bind(deactivated_id)
        .execute(&pool)
        .await?;

    let (rotated_id, old_tok) = seed_device(&pool, "Gerbang Rotasi", true).await?;
    let (_new_tok, new_hash) = issue_device_token();
    sqlx::query("UPDATE presence_devices SET token_hash = $2 WHERE id = $1")
        .bind(rotated_id)
        .bind(new_hash)
        .execute(&pool)
        .await?;

    let (deleted_id, deleted_tok) = seed_device(&pool, "Gerbang Hapus", true).await?;
    sqlx::query("UPDATE presence_devices SET deleted_at = now(), is_active = false WHERE id = $1")
        .bind(deleted_id)
        .execute(&pool)
        .await?;

    for tok in [&deactivated_tok, &old_tok, &deleted_tok] {
        for hdrs in [bearer_headers(tok), cookie_headers(tok)] {
            let (s_clock, _) = send_request(
                &harness.router,
                Method::GET,
                "/presence/scans/clock",
                &hdrs,
                None,
            )
            .await?;
            assert_eq!(s_clock, StatusCode::UNAUTHORIZED);
            let (s_scan, _) = post_scan(
                &harness.router,
                &hdrs,
                json!({ "code": "CARD-1", "clientEventId": Uuid::new_v4() }),
            )
            .await?;
            assert_eq!(s_scan, StatusCode::UNAUTHORIZED);
            let (s_batch, _) = send_request(
                &harness.router,
                Method::POST,
                "/presence/scans/batch",
                &hdrs,
                Some(json!({ "scans": [] })),
            )
            .await?;
            assert_eq!(s_batch, StatusCode::UNAUTHORIZED);
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn scan_maps_jakarta_midnight_and_early_morning_to_local_date(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    seed_default_pattern(&pool, 15).await?;
    let (_dev_id, dev_tok) = seed_device(&pool, "Gerbang Pagi", true).await?;

    let user1 = Uuid::new_v4();
    let user2 = Uuid::new_v4();
    let t_midnight = jkt(2026, 8, 10, 0, 0, 0)?;
    let t_early = jkt(2026, 8, 10, 6, 45, 0)?;
    seed_credential(
        &pool,
        user1,
        "EMPLOYEE",
        "CARD-MIDNIGHT",
        "ACTIVE",
        t_midnight - SignedDuration::from_hours(120),
    )
    .await?;
    seed_credential(
        &pool,
        user2,
        "STUDENT",
        "CARD-EARLY",
        "ACTIVE",
        t_early - SignedDuration::from_hours(120),
    )
    .await?;
    harness
        .profile_lookup
        .insert(active_profile(user1, "EMP-1", "Dini", None))
        .await;
    harness
        .profile_lookup
        .insert(active_profile(user2, "STU-1", "Fajar", None))
        .await;

    harness.clock.set(t_midnight);
    let (s1, b1) = post_scan(
        &harness.router,
        &bearer_headers(&dev_tok),
        json!({ "code": "CARD-MIDNIGHT", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    assert_eq!(b1["data"]["outcome"], "ACCEPTED");

    harness.clock.set(t_early);
    let (s2, b2) = post_scan(
        &harness.router,
        &bearer_headers(&dev_tok),
        json!({ "code": "CARD-EARLY", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);
    assert_eq!(b2["data"]["outcome"], "ACCEPTED");

    let date1: jiff_sqlx::Date =
        sqlx::query_scalar("SELECT date FROM daily_presences WHERE user_id = $1")
            .bind(user1)
            .fetch_one(&pool)
            .await?;
    let date2: jiff_sqlx::Date =
        sqlx::query_scalar("SELECT date FROM daily_presences WHERE user_id = $1")
            .bind(user2)
            .fetch_one(&pool)
            .await?;
    assert_eq!(date1.to_jiff(), d(2026, 8, 10)?);
    assert_eq!(date2.to_jiff(), d(2026, 8, 10)?);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn scan_check_in_duplicate_and_check_out_follow_pipeline(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let pat_id = seed_default_pattern(&pool, 15).await?;
    let (dev_id, dev_tok) = seed_device(&pool, "Gerbang Barat", true).await?;
    let user_id = Uuid::new_v4();
    let t_checkin = jkt(2026, 8, 10, 7, 20, 0)?;
    seed_credential(
        &pool,
        user_id,
        "EMPLOYEE",
        "CARD-BUDI",
        "ACTIVE",
        t_checkin - SignedDuration::from_hours(48),
    )
    .await?;
    harness
        .profile_lookup
        .insert(active_profile(
            user_id,
            "EMP-01",
            "Budi Santoso",
            Some("avatars/budi.png"),
        ))
        .await;

    harness.clock.set(t_checkin);
    let (s_in, b_in) = post_scan(
        &harness.router,
        &bearer_headers(&dev_tok),
        json!({
            "code": "CARD-BUDI",
            "clientEventId": Uuid::new_v4(),
            "clockAnchorId": Uuid::new_v4()
        }),
    )
    .await?;
    assert_eq!(s_in, StatusCode::CREATED);
    assert_eq!(b_in["data"]["outcome"], "ACCEPTED");
    assert_eq!(b_in["data"]["direction"], "CHECK_IN");
    assert_eq!(b_in["data"]["dayStatus"], "LATE");
    assert_eq!(b_in["data"]["lateMinutes"], 5);
    assert_eq!(b_in["data"]["recordedAt"], "2026-08-10T00:20:00Z");
    assert_eq!(b_in["data"]["person"]["displayName"], "Budi Santoso");
    assert_eq!(b_in["data"]["person"]["subjectType"], "EMPLOYEE");
    assert_eq!(
        b_in["data"]["person"]["photoUrl"],
        "/files/avatars/budi.png"
    );
    assert!(b_in["data"].get("leaveConflict").is_none());
    assert!(b_in["data"].get("rejectionReason").is_none());

    let last_seen: Option<jiff_sqlx::Timestamp> =
        sqlx::query_scalar("SELECT last_seen_at FROM presence_devices WHERE id = $1")
            .bind(dev_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(
        last_seen.map(jiff_sqlx::Timestamp::to_jiff),
        Some(t_checkin)
    );

    harness.clock.set(t_checkin + SignedDuration::from_secs(45));
    let (s_dup, b_dup) = post_scan(
        &harness.router,
        &bearer_headers(&dev_tok),
        json!({ "code": "CARD-BUDI", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(s_dup, StatusCode::CREATED);
    assert_eq!(b_dup["data"]["outcome"], "DUPLICATE");
    assert_eq!(b_dup["data"]["direction"], "NONE");
    assert_eq!(b_dup["data"]["dayStatus"], "PRESENT");
    assert_eq!(b_dup["data"]["lateMinutes"], 0);
    assert_eq!(b_dup["data"]["person"]["displayName"], "Budi Santoso");
    assert!(b_dup["data"].get("leaveConflict").is_none());
    assert!(b_dup["data"].get("rejectionReason").is_none());

    let dp_before_out: (Option<jiff_sqlx::Timestamp>, Option<Uuid>) = sqlx::query_as(
        "SELECT check_out_at, work_pattern_id FROM daily_presences WHERE user_id = $1 AND date = $2",
    )
    .bind(user_id)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
    .fetch_one(&pool)
    .await?;
    assert_eq!(dp_before_out, (None, Some(pat_id)));

    let t_checkout = jkt(2026, 8, 10, 13, 30, 0)?;
    harness.clock.set(t_checkout);
    let (s_out, b_out) = post_scan(
        &harness.router,
        &bearer_headers(&dev_tok),
        json!({ "code": "CARD-BUDI", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(s_out, StatusCode::CREATED);
    assert_eq!(b_out["data"]["outcome"], "ACCEPTED");
    assert_eq!(b_out["data"]["direction"], "CHECK_OUT");
    assert_eq!(b_out["data"]["dayStatus"], "LATE");
    assert_eq!(b_out["data"]["lateMinutes"], 5);
    assert_eq!(b_out["data"]["recordedAt"], "2026-08-10T06:30:00Z");
    assert!(b_out["data"].get("leaveConflict").is_none());

    let (check_out_at, check_out_src, early_leave): (
        Option<jiff_sqlx::Timestamp>,
        Option<String>,
        i32,
    ) = sqlx::query_as(
        "SELECT check_out_at, check_out_source, early_leave_minutes \
             FROM daily_presences WHERE user_id = $1 AND date = $2",
    )
    .bind(user_id)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
    .fetch_one(&pool)
    .await?;
    assert_eq!(
        check_out_at.map(jiff_sqlx::Timestamp::to_jiff),
        Some(t_checkout)
    );
    assert_eq!(check_out_src.as_deref(), Some("SCAN"));
    assert_eq!(early_leave, 30);

    let dup_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM presence_scans WHERE device_id = $1 AND outcome = 'DUPLICATE'",
    )
    .bind(dev_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(dup_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn scan_exact_60s_boundary_is_not_duplicate(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    seed_default_pattern(&pool, 15).await?;
    let (_dev_id, dev_tok) = seed_device(&pool, "Gerbang 60s", true).await?;
    let user_id = Uuid::new_v4();
    let t0 = jkt(2026, 8, 10, 6, 55, 0)?;
    seed_credential(
        &pool,
        user_id,
        "EMPLOYEE",
        "CARD-60S",
        "ACTIVE",
        t0 - SignedDuration::from_hours(24),
    )
    .await?;
    harness
        .profile_lookup
        .insert(active_profile(user_id, "EMP-60", "Siti", None))
        .await;

    harness.clock.set(t0);
    let (s1, b1) = post_scan(
        &harness.router,
        &bearer_headers(&dev_tok),
        json!({ "code": "CARD-60S", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    assert_eq!(b1["data"]["direction"], "CHECK_IN");

    harness.clock.set(t0 + SignedDuration::from_secs(60));
    let (s2, b2) = post_scan(
        &harness.router,
        &bearer_headers(&dev_tok),
        json!({ "code": "CARD-60S", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);
    assert_eq!(b2["data"]["outcome"], "ACCEPTED");
    assert_eq!(b2["data"]["direction"], "CHECK_OUT");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn scan_idempotent_replay_and_concurrent_race_return_201_cleanly(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    seed_default_pattern(&pool, 15).await?;
    let (dev_id, dev_tok) = seed_device(&pool, "Gerbang Balap", true).await?;
    let user_id = Uuid::new_v4();
    let t_scan = jkt(2026, 8, 10, 6, 50, 0)?;
    seed_credential(
        &pool,
        user_id,
        "STUDENT",
        "CARD-RACE",
        "ACTIVE",
        t_scan - SignedDuration::from_hours(24),
    )
    .await?;
    harness
        .profile_lookup
        .insert(active_profile(user_id, "STU-9", "Ahmad", None))
        .await;

    harness.clock.set(t_scan);
    let event_1 = Uuid::new_v4();
    let payload_1 = json!({ "code": "CARD-RACE", "clientEventId": event_1 });
    let (s1, b1) = post_scan(
        &harness.router,
        &bearer_headers(&dev_tok),
        payload_1.clone(),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    assert_eq!(b1["data"]["outcome"], "ACCEPTED");
    assert_eq!(b1["data"]["direction"], "CHECK_IN");
    let calls_before_replay = harness.profile_lookup.call_count();

    let (s_rep, b_rep) = post_scan(&harness.router, &bearer_headers(&dev_tok), payload_1).await?;
    assert_eq!(s_rep, StatusCode::CREATED);
    assert_eq!(b_rep["data"]["outcome"], "ACCEPTED");
    assert!(b_rep["data"].get("person").is_none());
    assert!(b_rep["data"].get("rejectionReason").is_none());
    assert!(b_rep["data"].get("leaveConflict").is_none());
    assert_eq!(b_rep["data"]["direction"], "NONE");
    assert_eq!(b_rep["data"]["dayStatus"], "NOT_EXPECTED");
    assert_eq!(b_rep["data"]["lateMinutes"], 0);
    assert_eq!(b_rep["data"]["recordedAt"], "2026-08-09T23:50:00Z");
    assert_eq!(harness.profile_lookup.call_count(), calls_before_replay);

    let race_user = Uuid::new_v4();
    seed_credential(
        &pool,
        race_user,
        "EMPLOYEE",
        "CARD-CONCURRENT",
        "ACTIVE",
        t_scan - SignedDuration::from_hours(24),
    )
    .await?;
    harness
        .profile_lookup
        .insert(active_profile(race_user, "EMP-9", "Zain", None))
        .await;

    let race_event = Uuid::new_v4();
    let race_payload = json!({ "code": "CARD-CONCURRENT", "clientEventId": race_event });
    let hdrs = bearer_headers(&dev_tok);
    let (r1, r2) = tokio::join!(
        post_scan(&harness.router, &hdrs, race_payload.clone()),
        post_scan(&harness.router, &hdrs, race_payload)
    );
    let (rs1, rb1) = r1?;
    let (rs2, rb2) = r2?;
    assert_eq!(rs1, StatusCode::CREATED);
    assert_eq!(rs2, StatusCode::CREATED);
    assert_eq!(rb1["data"]["outcome"], "ACCEPTED");
    assert_eq!(rb2["data"]["outcome"], "ACCEPTED");

    let race_rows: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM presence_scans WHERE device_id = $1 AND client_event_id = $2",
    )
    .bind(dev_id)
    .bind(race_event)
    .fetch_one(&pool)
    .await?;
    assert_eq!(race_rows, 1);

    let rej_event = Uuid::new_v4();
    let rej_payload = json!({ "code": "UNKNOWN-RACE", "clientEventId": rej_event });
    let (rj1, rj2) = tokio::join!(
        post_scan(&harness.router, &hdrs, rej_payload.clone()),
        post_scan(&harness.router, &hdrs, rej_payload)
    );
    let (rjs1, rjb1) = rj1?;
    let (rjs2, rjb2) = rj2?;
    assert_eq!(rjs1, StatusCode::CREATED);
    assert_eq!(rjs2, StatusCode::CREATED);
    assert_eq!(rjb1["data"]["outcome"], "REJECTED_UNKNOWN");
    assert_eq!(rjb2["data"]["outcome"], "REJECTED_UNKNOWN");

    let rej_rows: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM presence_scans WHERE device_id = $1 AND client_event_id = $2",
    )
    .bind(dev_id)
    .bind(rej_event)
    .fetch_one(&pool)
    .await?;
    assert_eq!(rej_rows, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn scan_rejections_omit_person_and_record_evidence(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let now = jkt(2026, 8, 10, 7, 0, 0)?;
    harness.clock.set(now);
    let (dev_id, dev_tok) = seed_device(&pool, "Gerbang Tolak", true).await?;
    let hdrs = bearer_headers(&dev_tok);

    let rev_user = Uuid::new_v4();
    let rev_cred = seed_credential(
        &pool,
        rev_user,
        "EMPLOYEE",
        "CARD-REV",
        "REVOKED",
        now - SignedDuration::from_hours(72),
    )
    .await?;

    let inact_user = Uuid::new_v4();
    let inact_cred = seed_credential(
        &pool,
        inact_user,
        "EMPLOYEE",
        "CARD-INACT",
        "ACTIVE",
        now - SignedDuration::from_hours(72),
    )
    .await?;
    harness
        .profile_lookup
        .insert(ProfileSummary {
            user_id: inact_user,
            identifier: "EMP-OFF".to_owned(),
            is_active: false,
            name: "Nonaktif".to_owned(),
            avatar_storage_key: None,
        })
        .await;

    let (su, bu) = post_scan(
        &harness.router,
        &hdrs,
        json!({ "code": "CARD-NOPE", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(su, StatusCode::CREATED);
    assert_eq!(bu["data"]["outcome"], "REJECTED_UNKNOWN");
    assert!(bu["data"].get("person").is_none());
    assert!(
        bu["data"]["rejectionReason"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );
    assert_eq!(bu["data"]["direction"], "NONE");
    assert_eq!(bu["data"]["dayStatus"], "NOT_EXPECTED");
    assert_eq!(bu["data"]["lateMinutes"], 0);

    let (sr, br) = post_scan(
        &harness.router,
        &hdrs,
        json!({ "code": "CARD-REV", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(sr, StatusCode::CREATED);
    assert_eq!(br["data"]["outcome"], "REJECTED_REVOKED");
    assert!(br["data"].get("person").is_none());
    assert!(
        br["data"]["rejectionReason"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );

    let (si, bi) = post_scan(
        &harness.router,
        &hdrs,
        json!({ "code": "CARD-INACT", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(si, StatusCode::CREATED);
    assert_eq!(bi["data"]["outcome"], "REJECTED_INACTIVE");
    assert!(bi["data"].get("person").is_none());

    let too_old = now - SignedDuration::from_hours(8) - SignedDuration::from_secs(1);
    let (so, bo) = post_scan(
        &harness.router,
        &hdrs,
        json!({
            "code": "CARD-INACT",
            "clientEventId": Uuid::new_v4(),
            "occurredAt": too_old
        }),
    )
    .await?;
    assert_eq!(so, StatusCode::CREATED);
    assert_eq!(bo["data"]["outcome"], "REJECTED_STALE");
    assert!(bo["data"].get("person").is_none());
    assert_eq!(bo["data"]["recordedAt"], "2026-08-10T00:00:00Z");

    let too_future = now + SignedDuration::from_secs(31);
    let (sf, bf) = post_scan(
        &harness.router,
        &hdrs,
        json!({
            "code": "CARD-INACT",
            "clientEventId": Uuid::new_v4(),
            "occurredAt": too_future
        }),
    )
    .await?;
    assert_eq!(sf, StatusCode::CREATED);
    assert_eq!(bf["data"]["outcome"], "REJECTED_STALE");
    assert!(bf["data"].get("person").is_none());
    assert_eq!(bf["data"]["recordedAt"], "2026-08-10T00:00:00Z");

    sqlx::query(
        "INSERT INTO attendance_periods (year, month, status, closed_at, closed_by) \
         VALUES (2026, 8, 'CLOSED', now(), $1)",
    )
    .bind(Uuid::new_v4())
    .execute(&pool)
    .await?;
    let active_user = Uuid::new_v4();
    seed_credential(
        &pool,
        active_user,
        "EMPLOYEE",
        "CARD-CLOSED",
        "ACTIVE",
        now - SignedDuration::from_hours(72),
    )
    .await?;
    harness
        .profile_lookup
        .insert(active_profile(active_user, "EMP-CLS", "Tutup", None))
        .await;
    let (sc, bc) = post_scan(
        &harness.router,
        &hdrs,
        json!({ "code": "CARD-CLOSED", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(sc, StatusCode::CREATED);
    assert_eq!(bc["data"]["outcome"], "REJECTED_STALE");
    assert!(bc["data"].get("person").is_none());
    assert!(
        bc["data"]["rejectionReason"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );

    let stored: Vec<(Option<Uuid>, String)> = sqlx::query_as(
        "SELECT credential_id, outcome FROM presence_scans WHERE device_id = $1 ORDER BY received_at ASC",
    )
    .bind(dev_id)
    .fetch_all(&pool)
    .await?;
    assert_eq!(stored.len(), 6);
    assert_eq!(stored[0], (None, "REJECTED_UNKNOWN".to_owned()));
    assert_eq!(stored[1], (Some(rev_cred), "REJECTED_REVOKED".to_owned()));
    assert_eq!(
        stored[2],
        (Some(inact_cred), "REJECTED_INACTIVE".to_owned())
    );
    assert_eq!(stored[3], (None, "REJECTED_STALE".to_owned()));
    assert_eq!(stored[4], (None, "REJECTED_STALE".to_owned()));
    assert_eq!(stored[5], (None, "REJECTED_STALE".to_owned()));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn scan_on_approved_leave_row_preserves_status_and_sets_leave_conflict(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    seed_default_pattern(&pool, 15).await?;
    let (_dev_id, dev_tok) = seed_device(&pool, "Gerbang Cuti", true).await?;
    let user_id = Uuid::new_v4();
    let t_checkin = jkt(2026, 8, 10, 7, 45, 0)?;
    seed_credential(
        &pool,
        user_id,
        "EMPLOYEE",
        "CARD-LEAVE",
        "ACTIVE",
        t_checkin - SignedDuration::from_hours(72),
    )
    .await?;
    harness
        .profile_lookup
        .insert(active_profile(user_id, "EMP-LV", "Rina", None))
        .await;

    let leave_type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM leave_types WHERE code = 'PERMIT' LIMIT 1")
            .fetch_one(&pool)
            .await?;
    let leave_req_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO leave_requests \
         (id, requester_id, leave_type_id, start_date, end_date, reason, status, working_day_count) \
         VALUES ($1, $2, $3, $4, $4, 'Keperluan keluarga', 'APPROVED', 1)",
    )
    .bind(leave_req_id)
    .bind(user_id)
    .bind(leave_type_id)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO daily_presences \
         (user_id, subject_type, date, status, status_source, leave_request_id, late_minutes, early_leave_minutes) \
         VALUES ($1, 'EMPLOYEE', $2, 'ON_LEAVE', 'MANUAL', $3, 0, 0)",
    )
    .bind(user_id)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
    .bind(leave_req_id)
    .execute(&pool)
    .await?;

    harness.clock.set(t_checkin);
    let (status, body) = post_scan(
        &harness.router,
        &bearer_headers(&dev_tok),
        json!({ "code": "CARD-LEAVE", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["outcome"], "ACCEPTED");
    assert_eq!(body["data"]["direction"], "CHECK_IN");
    assert_eq!(body["data"]["leaveConflict"], true);
    assert_eq!(body["data"]["dayStatus"], "ON_LEAVE");
    assert_eq!(body["data"]["lateMinutes"], 0);

    let row: (Option<jiff_sqlx::Timestamp>, String, String, i32) = sqlx::query_as(
        "SELECT check_in_at, status, status_source, late_minutes \
         FROM daily_presences WHERE user_id = $1 AND date = $2",
    )
    .bind(user_id)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
    .fetch_one(&pool)
    .await?;
    assert_eq!(
        (
            row.0.map(jiff_sqlx::Timestamp::to_jiff),
            row.1,
            row.2,
            row.3
        ),
        (
            Some(t_checkin),
            "ON_LEAVE".to_owned(),
            "MANUAL".to_owned(),
            0
        )
    );

    harness.clock.set(jkt(2026, 8, 10, 14, 0, 0)?);
    let (out_status, out_body) = post_scan(
        &harness.router,
        &bearer_headers(&dev_tok),
        json!({ "code": "CARD-LEAVE", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(out_status, StatusCode::CREATED);
    assert_eq!(out_body["data"]["direction"], "CHECK_OUT");
    assert!(out_body["data"].get("leaveConflict").is_none());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn scan_profile_lookup_outage_returns_503_fail_closed(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    let harness = TestHarness::with_wiremock(pool.clone(), &server.uri())?;
    let now = jkt(2026, 8, 10, 7, 0, 0)?;
    harness.clock.set(now);
    let (dev_id, dev_tok) = seed_device(&pool, "Gerbang 503", true).await?;
    let user_id = Uuid::new_v4();
    seed_credential(
        &pool,
        user_id,
        "EMPLOYEE",
        "CARD-503",
        "ACTIVE",
        now - SignedDuration::from_hours(24),
    )
    .await?;

    let (status, _) = post_scan(
        &harness.router,
        &bearer_headers(&dev_tok),
        json!({ "code": "CARD-503", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);

    let scan_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM presence_scans WHERE device_id = $1")
            .bind(dev_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(scan_count, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn batch_flush_sorts_chronologically_settles_rejections_and_limits_500(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    seed_default_pattern(&pool, 15).await?;
    let (_dev_id, dev_tok) = seed_device(&pool, "Gerbang Batch", true).await?;
    let now = jkt(2026, 8, 10, 15, 0, 0)?;
    harness.clock.set(now);

    let user_id = Uuid::new_v4();
    seed_credential(
        &pool,
        user_id,
        "EMPLOYEE",
        "CARD-BATCH",
        "ACTIVE",
        now - SignedDuration::from_hours(72),
    )
    .await?;
    harness
        .profile_lookup
        .insert(active_profile(user_id, "EMP-B", "Hendra", None))
        .await;

    let over_scans: Vec<Value> = (0..501)
        .map(|i| json!({ "code": format!("C-{i}"), "clientEventId": Uuid::new_v4() }))
        .collect();
    let (over_status, _) = send_request(
        &harness.router,
        Method::POST,
        "/presence/scans/batch",
        &bearer_headers(&dev_tok),
        Some(json!({ "scans": over_scans })),
    )
    .await?;
    assert_eq!(over_status, StatusCode::BAD_REQUEST);

    let ev_checkout = Uuid::new_v4();
    let ev_unknown = Uuid::new_v4();
    let ev_stale = Uuid::new_v4();
    let ev_checkin = Uuid::new_v4();
    let ev_none = Uuid::new_v4();
    let t_in = jkt(2026, 8, 10, 7, 10, 0)?;
    let t_out = jkt(2026, 8, 10, 14, 15, 0)?;
    let t_stale = now - SignedDuration::from_hours(9);

    let (batch_status, batch_body) = send_request(
        &harness.router,
        Method::POST,
        "/presence/scans/batch",
        &cookie_headers(&dev_tok),
        Some(json!({
            "scans": [
                { "code": "CARD-BATCH", "clientEventId": ev_checkout, "occurredAt": t_out },
                { "code": "CARD-MISSING", "clientEventId": ev_unknown, "occurredAt": t_in + SignedDuration::from_mins(1) },
                { "code": "CARD-BATCH", "clientEventId": ev_stale, "occurredAt": t_stale },
                { "code": "CARD-BATCH", "clientEventId": ev_checkin, "occurredAt": t_in },
                { "code": "CARD-BATCH", "clientEventId": ev_none }
            ]
        })),
    )
    .await?;
    assert_eq!(batch_status, StatusCode::CREATED);
    let items = batch_body["data"].as_array().ok_or("batch array")?;
    assert_eq!(items.len(), 5);
    assert_eq!(items[0]["clientEventId"], ev_stale.to_string());
    assert_eq!(items[0]["outcome"], "REJECTED_STALE");
    assert_eq!(items[0]["accepted"], true);
    assert_eq!(items[1]["clientEventId"], ev_checkin.to_string());
    assert_eq!(items[1]["outcome"], "ACCEPTED");
    assert_eq!(items[1]["accepted"], true);
    assert_eq!(items[2]["clientEventId"], ev_unknown.to_string());
    assert_eq!(items[2]["outcome"], "REJECTED_UNKNOWN");
    assert_eq!(items[2]["accepted"], true);
    assert_eq!(items[3]["clientEventId"], ev_checkout.to_string());
    assert_eq!(items[3]["outcome"], "ACCEPTED");
    assert_eq!(items[3]["accepted"], true);
    assert_eq!(items[4]["clientEventId"], ev_none.to_string());
    assert_eq!(items[4]["outcome"], "ACCEPTED");
    assert_eq!(items[4]["accepted"], true);

    let (db_in, db_out): (Option<jiff_sqlx::Timestamp>, Option<jiff_sqlx::Timestamp>) = sqlx::query_as(
        "SELECT check_in_at, check_out_at FROM daily_presences WHERE user_id = $1 AND date = $2",
    )
    .bind(user_id)
    .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
    .fetch_one(&pool)
    .await?;
    assert_eq!(db_in.map(jiff_sqlx::Timestamp::to_jiff), Some(t_in));
    assert_eq!(db_out.map(jiff_sqlx::Timestamp::to_jiff), Some(now));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn scan_log_enforces_permissions_jakarta_bounds_filters_and_tie_breaker(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness
        .identity
        .grant("scan-reader", &["presence-scans.read"])
        .await;
    harness
        .identity
        .grant("no-perm", &["presence-devices.read"])
        .await;
    harness
        .identity
        .insert("super-tok", make_super_admin_identity(Uuid::new_v4()))
        .await;

    let (unauth, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/scans",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);
    let (forbid, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/scans",
        Some("no-perm"),
        None,
        None,
    )
    .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);

    let (super_ok, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/scans",
        Some("super-tok"),
        None,
        None,
    )
    .await?;
    assert_eq!(super_ok, StatusCode::OK);

    let (dev_a, _) = seed_device(&pool, "Gerbang A", true).await?;
    let (dev_b, _) = seed_device(&pool, "Gerbang B", false).await?;
    let cred_a = seed_credential(
        &pool,
        Uuid::new_v4(),
        "EMPLOYEE",
        "CODE-A",
        "ACTIVE",
        jkt(2026, 8, 1, 0, 0, 0)?,
    )
    .await?;
    let cred_b = seed_credential(
        &pool,
        Uuid::new_v4(),
        "STUDENT",
        "CODE-B",
        "REVOKED",
        jkt(2026, 8, 1, 0, 0, 0)?,
    )
    .await?;

    let prev_day_end = jkt(2026, 8, 9, 23, 59, 59)?;
    let same_ts = jkt(2026, 8, 10, 8, 0, 0)?;
    let day_end = jkt(2026, 8, 10, 23, 59, 59)?;
    let next_day_start = jkt(2026, 8, 11, 0, 0, 0)?;

    let id_tie_lo = Uuid::parse_str("00000000-0000-0000-0000-000000000001")?;
    let id_tie_hi = Uuid::parse_str("00000000-0000-0000-0000-000000000002")?;
    let id_end = Uuid::new_v4();

    for (id, dev, cred, code, ts, outcome) in [
        (
            Uuid::new_v4(),
            dev_a,
            Some(cred_a),
            "CODE-A",
            prev_day_end,
            "ACCEPTED",
        ),
        (
            id_tie_hi,
            dev_a,
            Some(cred_a),
            "CODE-A",
            same_ts,
            "ACCEPTED",
        ),
        (
            id_tie_lo,
            dev_b,
            Some(cred_b),
            "CODE-B",
            same_ts,
            "REJECTED_REVOKED",
        ),
        (id_end, dev_a, None, "CODE-X", day_end, "REJECTED_UNKNOWN"),
        (
            Uuid::new_v4(),
            dev_b,
            Some(cred_a),
            "CODE-A",
            next_day_start,
            "DUPLICATE",
        ),
    ] {
        sqlx::query(
            "INSERT INTO presence_scans \
             (id, device_id, credential_id, presented_code, client_event_id, occurred_at, outcome) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(id)
        .bind(dev)
        .bind(cred)
        .bind(code)
        .bind(Uuid::new_v4())
        .bind(jiff_sqlx::Timestamp::from(ts))
        .bind(outcome)
        .execute(&pool)
        .await?;
    }

    let (ok_bounds, b_bounds) = send_json(
        &harness.router,
        Method::GET,
        "/presence/scans?dateFrom=2026-08-10&dateTo=2026-08-10",
        Some("scan-reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(ok_bounds, StatusCode::OK);
    assert_eq!(b_bounds["meta"]["total"], 3);
    let rows = b_bounds["data"].as_array().ok_or("rows")?;
    assert_eq!(rows[0]["id"], id_end.to_string());
    assert_eq!(rows[0]["presentedCode"], "CODE-X");
    assert_eq!(rows[0]["device"]["id"], dev_a.to_string());
    assert_eq!(rows[0]["device"]["name"], "Gerbang A");
    assert_eq!(rows[1]["id"], id_tie_lo.to_string());
    assert_eq!(rows[1]["device"]["name"], "Gerbang B");
    assert_eq!(rows[2]["id"], id_tie_hi.to_string());

    let (ok_filt, b_filt) = send_json(
        &harness.router,
        Method::GET,
        &format!(
            "/presence/scans?deviceId={dev_a}&credentialId={cred_a}&outcome=ACCEPTED&dateFrom=2026-08-10T01:00:00Z"
        ),
        Some("scan-reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(ok_filt, StatusCode::OK);
    assert_eq!(b_filt["meta"]["total"], 1);
    assert_eq!(b_filt["data"][0]["id"], id_tie_hi.to_string());

    let (bad_date, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/scans?dateFrom=not-a-date",
        Some("scan-reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(bad_date, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn scan_validation_boundaries_and_wiremock_flow_work(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    mock_profiles_batch(&server).await;
    let admin_id = Uuid::new_v4();
    mock_introspect(&server, "wire-reader", admin_id, &["presence-scans.read"]).await;
    let harness = TestHarness::with_wiremock(pool.clone(), &server.uri())?;
    let now = jkt(2026, 8, 10, 9, 0, 0)?;
    harness.clock.set(now);
    seed_default_pattern(&pool, 15).await?;
    let (dev_id, dev_tok) = seed_device(&pool, "Gerbang Wiremock", true).await?;
    let hdrs = bearer_headers(&dev_tok);

    let (empty_code_s, _) = post_scan(
        &harness.router,
        &hdrs,
        json!({ "code": "   ", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(empty_code_s, StatusCode::BAD_REQUEST);

    let (long_code_s, _) = post_scan(
        &harness.router,
        &hdrs,
        json!({ "code": "x".repeat(65), "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(long_code_s, StatusCode::BAD_REQUEST);

    let (bad_anchor_s, _) = post_scan(
        &harness.router,
        &hdrs,
        json!({ "code": "CARD-OK", "clientEventId": Uuid::new_v4(), "clockAnchorId": "not-uuid" }),
    )
    .await?;
    assert!(bad_anchor_s.is_client_error());

    let (cookie_pair_s, cookie_pair_hdrs, _) = send_request_raw(
        &harness.router,
        Method::POST,
        "/presence/scans/pair",
        &cookie_headers(&dev_tok),
        None,
    )
    .await?;
    assert_eq!(cookie_pair_s, StatusCode::NO_CONTENT);
    assert!(cookie_pair_hdrs.get(SET_COOKIE).is_none());

    let user_id = Uuid::new_v4();
    seed_credential(
        &pool,
        user_id,
        "EMPLOYEE",
        "CARD-EDGE",
        "ACTIVE",
        now - SignedDuration::from_hours(72),
    )
    .await?;
    seed_credential(
        &pool,
        Uuid::new_v4(),
        "EMPLOYEE",
        "CARD-REPLACED",
        "REPLACED",
        now - SignedDuration::from_hours(72),
    )
    .await?;

    let (rep_s, rep_b) = post_scan(
        &harness.router,
        &hdrs,
        json!({ "code": "CARD-REPLACED", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(rep_s, StatusCode::CREATED);
    assert_eq!(rep_b["data"]["outcome"], "REJECTED_REVOKED");

    let (edge_old_s, edge_old_b) = post_scan(
        &harness.router,
        &hdrs,
        json!({
            "code": "CARD-EDGE",
            "clientEventId": Uuid::new_v4(),
            "occurredAt": now - SignedDuration::from_hours(8)
        }),
    )
    .await?;
    assert_eq!(edge_old_s, StatusCode::CREATED);
    assert_eq!(edge_old_b["data"]["outcome"], "ACCEPTED");

    let (edge_fut_s, edge_fut_b) = post_scan(
        &harness.router,
        &hdrs,
        json!({
            "code": "CARD-EDGE",
            "clientEventId": Uuid::new_v4(),
            "occurredAt": now + SignedDuration::from_secs(30)
        }),
    )
    .await?;
    assert_eq!(edge_fut_s, StatusCode::CREATED);
    assert_eq!(edge_fut_b["data"]["outcome"], "ACCEPTED");
    assert_eq!(edge_fut_b["data"]["direction"], "CHECK_OUT");

    let missing_user = Uuid::new_v4();
    seed_credential(
        &pool,
        missing_user,
        "STUDENT",
        "CARD-MISSING-PROF",
        "ACTIVE",
        now - SignedDuration::from_hours(72),
    )
    .await?;
    let empty_prof_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&empty_prof_server)
        .await;
    let empty_prof_harness = TestHarness::with_wiremock(pool.clone(), &empty_prof_server.uri())?;
    empty_prof_harness.clock.set(now);
    let (miss_s, miss_b) = post_scan(
        &empty_prof_harness.router,
        &hdrs,
        json!({ "code": "CARD-MISSING-PROF", "clientEventId": Uuid::new_v4() }),
    )
    .await?;
    assert_eq!(miss_s, StatusCode::CREATED);
    assert_eq!(miss_b["data"]["outcome"], "REJECTED_INACTIVE");

    let (bad_batch_s, _) = send_request(
        &harness.router,
        Method::POST,
        "/presence/scans/batch",
        &hdrs,
        Some(json!({
            "scans": [
                { "code": "CARD-EDGE", "clientEventId": Uuid::new_v4() },
                { "code": "   ", "clientEventId": Uuid::new_v4() }
            ]
        })),
    )
    .await?;
    assert_eq!(bad_batch_s, StatusCode::BAD_REQUEST);

    let (list_s, list_b) = send_json(
        &harness.router,
        Method::GET,
        &format!("/presence/scans?deviceId={dev_id}"),
        Some("wire-reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(list_s, StatusCode::OK);
    assert_eq!(list_b["meta"]["total"], 4);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn scan_concurrent_distinct_event_double_tap_suppresses_second_as_duplicate(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    seed_default_pattern(&pool, 15).await?;
    let (_dev_id, dev_tok) = seed_device(&pool, "Gerbang DoubleTap", true).await?;
    let now = jkt(2026, 8, 10, 6, 55, 0)?;
    harness.clock.set(now);
    let hdrs = bearer_headers(&dev_tok);

    for idx in 0..5 {
        let user_id = Uuid::new_v4();
        let code = format!("CARD-DTAP-{idx}");
        let cred_id = seed_credential(
            &pool,
            user_id,
            "EMPLOYEE",
            &code,
            "ACTIVE",
            now - SignedDuration::from_hours(24),
        )
        .await?;
        harness
            .profile_lookup
            .insert(active_profile(
                user_id,
                &format!("EMP-DT-{idx}"),
                "Dwi",
                None,
            ))
            .await;

        let p1 = json!({ "code": code, "clientEventId": Uuid::new_v4() });
        let p2 = json!({ "code": code, "clientEventId": Uuid::new_v4() });
        let (r1, r2) = tokio::join!(
            post_scan(&harness.router, &hdrs, p1),
            post_scan(&harness.router, &hdrs, p2)
        );
        let (s1, b1) = r1?;
        let (s2, b2) = r2?;
        assert_eq!(s1, StatusCode::CREATED);
        assert_eq!(s2, StatusCode::CREATED);

        let mut pair = vec![
            (
                b1["data"]["outcome"].as_str().ok_or("o1")?.to_owned(),
                b1["data"]["direction"].as_str().ok_or("d1")?.to_owned(),
            ),
            (
                b2["data"]["outcome"].as_str().ok_or("o2")?.to_owned(),
                b2["data"]["direction"].as_str().ok_or("d2")?.to_owned(),
            ),
        ];
        pair.sort();
        assert_eq!(
            pair,
            vec![
                ("ACCEPTED".to_owned(), "CHECK_IN".to_owned()),
                ("DUPLICATE".to_owned(), "NONE".to_owned()),
            ]
        );

        let (check_in, check_out): (Option<jiff_sqlx::Timestamp>, Option<jiff_sqlx::Timestamp>) =
            sqlx::query_as(
                "SELECT check_in_at, check_out_at FROM daily_presences WHERE user_id = $1 AND date = $2",
            )
            .bind(user_id)
            .bind(jiff_sqlx::Date::from(d(2026, 8, 10)?))
            .fetch_one(&pool)
            .await?;
        assert!(check_in.is_some());
        assert_eq!(check_out, None);

        let mut outcomes: Vec<String> = sqlx::query_scalar(
            "SELECT outcome FROM presence_scans WHERE credential_id = $1 ORDER BY outcome ASC",
        )
        .bind(cred_id)
        .fetch_all(&pool)
        .await?;
        outcomes.sort();
        assert_eq!(
            outcomes,
            vec!["ACCEPTED".to_owned(), "DUPLICATE".to_owned()]
        );
    }
    Ok(())
}
