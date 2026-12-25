mod common;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use async_trait::async_trait;
use axum::http::header::AUTHORIZATION;
use axum::http::{Method, StatusCode};
use common::{
    TEST_PROVISIONING_TOKEN, TestHarness, TestResult, mock_introspect, mock_profiles_batch,
    send_json, send_request,
};
use jiff::civil::{Date, Weekday};
use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use platform_core::identity::Identity;
use platform_core::time::jakarta_tz;
use presence_service::app::build_router;
use presence_service::modules::attendance_periods::{
    AttendancePeriodStatus, any_period_closed, find_status, is_closed,
};
use presence_service::modules::daily_records::find_by_user_and_date;
use presence_service::platform::profile_lookup::{ProfileLookupPort, ProfileSummary};
use presence_service::shared::device_auth::issue_device_token;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Notify;
use uuid::Uuid;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request as WireRequest, Respond, ResponseTemplate};

fn utc_dt(raw: &str) -> Result<Timestamp, Box<dyn std::error::Error>> {
    Ok((raw).parse::<Timestamp>()?)
}

fn d(y: i16, m: i8, day: i8) -> Result<Date, Box<dyn std::error::Error>> {
    Ok(Date::new(y, m, day)?)
}

fn make_super_admin_identity(user_id: Uuid) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        username: "super-admin".to_owned(),
        session_id: "sess-super".to_owned(),
        roles: vec!["SUPER_ADMIN".to_owned()],
        permissions: Vec::new(),
    }
}

struct DailyRowSeed {
    id: Uuid,
    user_id: Uuid,
    subject_type: &'static str,
    date: Date,
    check_in_at: Option<Timestamp>,
    check_out_at: Option<Timestamp>,
    status: &'static str,
    deleted_at: Option<Timestamp>,
}

async fn insert_daily_presence(pool: &PgPool, row: DailyRowSeed) -> TestResult {
    sqlx::query(
        "INSERT INTO daily_presences \
         (id, user_id, subject_type, date, check_in_at, check_out_at, status, deleted_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(row.id)
    .bind(row.user_id)
    .bind(row.subject_type)
    .bind(jiff_sqlx::Date::from(row.date))
    .bind((row.check_in_at).map(jiff_sqlx::Timestamp::from))
    .bind((row.check_out_at).map(jiff_sqlx::Timestamp::from))
    .bind(row.status)
    .bind((row.deleted_at).map(jiff_sqlx::Timestamp::from))
    .execute(pool)
    .await?;
    Ok(())
}

struct StrictCapProfileResponder {
    expected_ids: HashSet<Uuid>,
}

impl Respond for StrictCapProfileResponder {
    fn respond(&self, req: &WireRequest) -> ResponseTemplate {
        let Ok(payload) = serde_json::from_slice::<Value>(&req.body) else {
            return ResponseTemplate::new(400);
        };
        let Some(ids) = payload.get("userIds").and_then(Value::as_array) else {
            return ResponseTemplate::new(400);
        };
        if ids.len() > 10 {
            return ResponseTemplate::new(400);
        }
        let rows: Vec<Value> = ids
            .iter()
            .filter_map(|val| {
                let uid = val.as_str().and_then(|s| Uuid::parse_str(s).ok())?;
                if !self.expected_ids.contains(&uid) {
                    return None;
                }
                Some(json!({
                    "userId": uid,
                    "username": format!("NIP-{uid}"),
                    "isActive": true,
                    "name": format!("Pegawai {uid}"),
                    "avatarStorageKey": Value::Null
                }))
            })
            .collect();
        ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn periods_list_orders_desc_filters_by_year_and_exposes_facade(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let actor = harness
        .identity
        .grant("reader", &["presence-records.read"])
        .await;

    assert_eq!(
        find_status(&pool, 2026, 8).await?,
        AttendancePeriodStatus::Open
    );
    assert!(!is_closed(&pool, 2026, 8).await?);
    assert!(!any_period_closed(&pool, &[]).await?);

    sqlx::query(
        "INSERT INTO attendance_periods (year, month, status, closed_at, closed_by_id) VALUES \
         (2025, 6, 'CLOSED', $1, $2), \
         (2025, 12, 'OPEN', NULL, NULL), \
         (2026, 1, 'CLOSED', $1, $2), \
         (2026, 8, 'OPEN', NULL, NULL)",
    )
    .bind(jiff_sqlx::Timestamp::from(utc_dt("2026-02-01T00:00:00Z")?))
    .bind(actor)
    .execute(&pool)
    .await?;

    assert_eq!(
        find_status(&pool, 2026, 1).await?,
        AttendancePeriodStatus::Closed
    );
    assert!(is_closed(&pool, 2026, 1).await?);
    assert_eq!(
        find_status(&pool, 2026, 8).await?,
        AttendancePeriodStatus::Open
    );
    assert!(!is_closed(&pool, 2026, 8).await?);
    assert!(!any_period_closed(&pool, &[(2026, 8), (2025, 12), (2026, 9)]).await?);
    assert!(any_period_closed(&pool, &[(2026, 8), (2026, 1), (2026, 1)]).await?);

    let (bad_low, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/periods?year=1999",
        Some("reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(bad_low, StatusCode::BAD_REQUEST);

    let (bad_high, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/periods?year=2101",
        Some("reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(bad_high, StatusCode::BAD_REQUEST);

    let (status_all, body_all) = send_json(
        &harness.router,
        Method::GET,
        "/presence/periods",
        Some("reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(status_all, StatusCode::OK);
    let rows = body_all["data"].as_array().ok_or("periods array")?;
    let order: Vec<(i64, i64, &str)> = rows
        .iter()
        .filter_map(|r| {
            Some((
                r["year"].as_i64()?,
                r["month"].as_i64()?,
                r["status"].as_str()?,
            ))
        })
        .collect();
    assert_eq!(
        order,
        vec![
            (2026, 8, "OPEN"),
            (2026, 1, "CLOSED"),
            (2025, 12, "OPEN"),
            (2025, 6, "CLOSED"),
        ]
    );
    assert!(rows[0]["id"].as_str().is_some());
    assert!(rows[0]["closedAt"].is_null());
    assert!(rows[0]["closedById"].is_null());
    assert!(rows[0]["createdAt"].as_str().is_some());
    assert!(rows[0]["updatedAt"].as_str().is_some());
    assert_eq!(rows[1]["closedById"], actor.to_string());
    assert!(rows[1]["closedAt"].as_str().is_some());

    let (status_2025, body_2025) = send_json(
        &harness.router,
        Method::GET,
        "/presence/periods?year=2025",
        Some("reader"),
        None,
        None,
    )
    .await?;
    assert_eq!(status_2025, StatusCode::OK);
    let rows_2025 = body_2025["data"].as_array().ok_or("2025 array")?;
    let order_2025: Vec<(i64, i64)> = rows_2025
        .iter()
        .filter_map(|r| Some((r["year"].as_i64()?, r["month"].as_i64()?)))
        .collect();
    assert_eq!(order_2025, vec![(2025, 12), (2025, 6)]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn periods_close_succeeds_on_complete_month_ignores_non_blocking_rows_and_refuses_reclose(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    let closed_at = utc_dt("2026-09-01T02:30:00Z")?;
    harness.clock.set(closed_at);
    let closer_id = harness
        .identity
        .grant("closer", &["presence-periods.close"])
        .await;

    for invalid_uri in [
        "/presence/periods/1999/8/close",
        "/presence/periods/2101/8/close",
        "/presence/periods/2026/0/close",
        "/presence/periods/2026/13/close",
        "/presence/periods/2026/-1/close",
    ] {
        let (s, _) = send_json(
            &harness.router,
            Method::POST,
            invalid_uri,
            Some("closer"),
            None,
            None,
        )
        .await?;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{invalid_uri}");
    }

    let check_in = utc_dt("2026-08-10T00:05:00Z")?;
    let check_out = utc_dt("2026-08-10T08:00:00Z")?;
    let non_blocking = [
        (
            d(2026, 8, 1)?,
            Some(check_in),
            Some(check_out),
            "PRESENT",
            None,
        ),
        (
            d(2026, 8, 2)?,
            Some(check_in),
            Some(check_out),
            "LATE",
            None,
        ),
        (d(2026, 8, 3)?, None, None, "ABSENT", None),
        (d(2026, 8, 4)?, Some(check_in), None, "ON_LEAVE", None),
        (d(2026, 8, 5)?, Some(check_in), None, "OFFICIAL_DUTY", None),
        (d(2026, 8, 6)?, Some(check_in), None, "NOT_EXPECTED", None),
        (
            d(2026, 8, 7)?,
            Some(check_in),
            None,
            "PRESENT",
            Some(utc_dt("2026-08-08T00:00:00Z")?),
        ),
        (d(2026, 7, 31)?, Some(check_in), None, "PRESENT", None),
        (d(2026, 9, 1)?, Some(check_in), None, "LATE", None),
    ];
    for (date, cin, cout, status, deleted_at) in non_blocking {
        insert_daily_presence(
            &pool,
            DailyRowSeed {
                id: Uuid::new_v4(),
                user_id: Uuid::new_v4(),
                subject_type: "EMPLOYEE",
                date,
                check_in_at: cin,
                check_out_at: cout,
                status,
                deleted_at,
            },
        )
        .await?;
    }

    let (close_status, close_body) = send_json(
        &harness.router,
        Method::POST,
        "/presence/periods/2026/8/close",
        Some("closer"),
        None,
        None,
    )
    .await?;
    assert_eq!(close_status, StatusCode::OK);
    assert_eq!(close_body["statusCode"], 200);
    assert_eq!(close_body["message"], "Success");
    assert_eq!(close_body["data"]["year"], 2026);
    assert_eq!(close_body["data"]["month"], 8);
    assert_eq!(close_body["data"]["status"], "CLOSED");
    assert_eq!(close_body["data"]["closedById"], closer_id.to_string());
    let parsed_closed_at: Timestamp =
        serde_json::from_value(close_body["data"]["closedAt"].clone())?;
    assert_eq!(parsed_closed_at, closed_at);
    assert_eq!(harness.profile_lookup.call_count(), 0);

    let (reclose_status, reclose_body) = send_json(
        &harness.router,
        Method::POST,
        "/presence/periods/2026/8/close",
        Some("closer"),
        None,
        None,
    )
    .await?;
    assert_eq!(reclose_status, StatusCode::CONFLICT);
    assert_eq!(reclose_body["code"], "PERIOD_ALREADY_CLOSED");

    let open_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO attendance_periods (id, year, month, status) VALUES ($1, 2026, 10, 'OPEN')",
    )
    .bind(open_id)
    .execute(&pool)
    .await?;
    let (promote_status, promote_body) = send_json(
        &harness.router,
        Method::POST,
        "/presence/periods/2026/10/close",
        Some("closer"),
        None,
        None,
    )
    .await?;
    assert_eq!(promote_status, StatusCode::OK);
    assert_eq!(promote_body["data"]["id"], open_id.to_string());
    assert_eq!(promote_body["data"]["status"], "CLOSED");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn periods_close_rejects_incomplete_capped_at_10_with_true_total_and_wiremock(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let closer_id = Uuid::new_v4();
    mock_introspect(&mock, "closer-tok", closer_id, &["presence-periods.close"]).await;

    let mut seeded = Vec::with_capacity(25);
    for idx in 0..25 {
        let id = Uuid::from_u128(0x1000 + u128::try_from(idx)?);
        let user_id = Uuid::new_v4();
        let day = i8::try_from((idx % 20) + 1)?;
        let date = d(2026, 8, day)?;
        let status = if idx % 2 == 0 { "PRESENT" } else { "LATE" };
        seeded.push((date, id, user_id, status));
    }
    for (date, id, user_id, status) in seeded.iter().rev() {
        insert_daily_presence(
            &pool,
            DailyRowSeed {
                id: *id,
                user_id: *user_id,
                subject_type: "EMPLOYEE",
                date: *date,
                check_in_at: Some(utc_dt("2026-08-01T00:05:00Z")?),
                check_out_at: None,
                status,
                deleted_at: None,
            },
        )
        .await?;
    }
    insert_daily_presence(
        &pool,
        DailyRowSeed {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            subject_type: "EMPLOYEE",
            date: d(2026, 8, 1)?,
            check_in_at: Some(utc_dt("2026-08-01T00:05:00Z")?),
            check_out_at: None,
            status: "ON_LEAVE",
            deleted_at: None,
        },
    )
    .await?;
    insert_daily_presence(
        &pool,
        DailyRowSeed {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            subject_type: "EMPLOYEE",
            date: d(2026, 7, 31)?,
            check_in_at: Some(utc_dt("2026-07-31T00:05:00Z")?),
            check_out_at: None,
            status: "PRESENT",
            deleted_at: None,
        },
    )
    .await?;

    seeded.sort_by_key(|(date, id, _, _)| (*date, *id));
    let expected_first_ten: Vec<(Date, Uuid)> = seeded
        .iter()
        .take(10)
        .map(|(date, _, user_id, _)| (*date, *user_id))
        .collect();
    let expected_ids: HashSet<Uuid> = expected_first_ten.iter().map(|(_, u)| *u).collect();

    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .and(header("x-provisioning-token", TEST_PROVISIONING_TOKEN))
        .respond_with(StrictCapProfileResponder { expected_ids })
        .mount(&mock)
        .await;

    let app = common::make_app(pool.clone(), &mock.uri())?;
    let (status, body) = send_json(
        &app,
        Method::POST,
        "/presence/periods/2026/8/close",
        Some("closer-tok"),
        None,
        None,
    )
    .await?;

    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["statusCode"], 409);
    assert_eq!(body["code"], "INCOMPLETE_RECORDS");
    assert_eq!(body["data"]["total"], 25);
    let incomplete = body["data"]["incomplete"].as_array().ok_or("incomplete")?;
    assert_eq!(incomplete.len(), 10);
    for (idx, item) in incomplete.iter().enumerate() {
        let (exp_date, exp_user) = expected_first_ten[idx];
        assert_eq!(item["userId"], exp_user.to_string());
        assert_eq!(item["displayName"], format!("Pegawai {exp_user}"));
        assert_eq!(item["date"], exp_date.to_string());
    }
    assert!(!is_closed(&pool, 2026, 8).await?);

    let harness = TestHarness::new(pool.clone());
    harness
        .identity
        .grant("closer", &["presence-periods.close"])
        .await;
    harness.profile_lookup.set_fail_503(true);
    let (s503, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/periods/2026/8/close",
        Some("closer"),
        None,
        None,
    )
    .await?;
    assert_eq!(s503, StatusCode::SERVICE_UNAVAILABLE);
    assert!(!is_closed(&pool, 2026, 8).await?);

    harness.profile_lookup.set_fail_503(false);
    let first_user = expected_first_ten[0].1;
    harness
        .profile_lookup
        .insert(ProfileSummary {
            user_id: first_user,
            username: "NIP-1".to_owned(),
            is_active: true,
            name: "Budi".to_owned(),
            avatar_storage_key: None,
        })
        .await;
    let (s_partial, b_partial) = send_json(
        &harness.router,
        Method::POST,
        "/presence/periods/2026/8/close",
        Some("closer"),
        None,
        None,
    )
    .await?;
    assert_eq!(s_partial, StatusCode::CONFLICT);
    assert_eq!(b_partial["data"]["incomplete"][0]["displayName"], "Budi");
    assert!(b_partial["data"]["incomplete"][1]["displayName"].is_null());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn periods_close_serializes_concurrent_requests(pool: PgPool) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    harness
        .identity
        .grant("closer", &["presence-periods.close"])
        .await;

    let (r1, r2) = tokio::join!(
        send_json(
            &harness.router,
            Method::POST,
            "/presence/periods/2026/8/close",
            Some("closer"),
            None,
            None,
        ),
        send_json(
            &harness.router,
            Method::POST,
            "/presence/periods/2026/8/close",
            Some("closer"),
            None,
            None,
        ),
    );
    let (s1, b1) = r1?;
    let (s2, b2) = r2?;
    let mut statuses = vec![s1, s2];
    statuses.sort_by_key(StatusCode::as_u16);
    assert_eq!(statuses, vec![StatusCode::OK, StatusCode::CONFLICT]);

    let conflict_body = if s1 == StatusCode::CONFLICT { b1 } else { b2 };
    assert_eq!(conflict_body["code"], "PERIOD_ALREADY_CLOSED");
    assert!(is_closed(&pool, 2026, 8).await?);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn periods_internal_closed_check_enforces_token_and_matches_employee_contract(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool);
    harness
        .identity
        .grant("closer", &["presence-periods.close"])
        .await;

    let (missing_tok, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/periods/2026/8/closed",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(missing_tok, StatusCode::UNAUTHORIZED);

    let (wrong_tok, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/periods/2026/8/closed",
        None,
        Some("wrong-token"),
        None,
    )
    .await?;
    assert_eq!(wrong_tok, StatusCode::UNAUTHORIZED);

    let (bad_bounds, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/periods/2026/13/closed",
        None,
        Some(TEST_PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(bad_bounds, StatusCode::BAD_REQUEST);

    let (before_s, before_b) = send_json(
        &harness.router,
        Method::GET,
        "/presence/periods/2026/8/closed",
        None,
        Some(TEST_PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(before_s, StatusCode::OK);
    assert_eq!(
        before_b,
        json!({
            "statusCode": 200,
            "message": "Success",
            "data": { "closed": false }
        })
    );

    let (close_s, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/periods/2026/8/close",
        Some("closer"),
        None,
        None,
    )
    .await?;
    assert_eq!(close_s, StatusCode::OK);

    let (after_s, after_b) = send_json(
        &harness.router,
        Method::GET,
        "/presence/periods/2026/8/closed",
        None,
        Some(TEST_PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(after_s, StatusCode::OK);
    assert_eq!(
        after_b,
        json!({
            "statusCode": 200,
            "message": "Success",
            "data": { "closed": true }
        })
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn periods_enforce_rbac_401_403_and_super_admin(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let super_id = Uuid::new_v4();
    let denied_id = Uuid::new_v4();
    mock_profiles_batch(&mock).await;
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(header("x-provisioning-token", TEST_PROVISIONING_TOKEN))
        .respond_with(move |req: &WireRequest| {
            let Ok(payload) = serde_json::from_slice::<Value>(&req.body) else {
                return ResponseTemplate::new(400);
            };
            match payload.get("token").and_then(Value::as_str) {
                Some("super-tok") => ResponseTemplate::new(200).set_body_json(json!({
                    "data": {
                        "active": true,
                        "userId": super_id.to_string(),
                        "username": "super",
                        "sessionId": "sess-super",
                        "roles": ["SUPER_ADMIN"],
                        "permissions": []
                    }
                })),
                Some("denied-tok") => ResponseTemplate::new(200).set_body_json(json!({
                    "data": {
                        "active": true,
                        "userId": denied_id.to_string(),
                        "username": "denied",
                        "sessionId": "sess-denied",
                        "roles": [],
                        "permissions": []
                    }
                })),
                _ => ResponseTemplate::new(200).set_body_json(json!({
                    "data": { "active": false }
                })),
            }
        })
        .mount(&mock)
        .await;

    let app = common::make_app(pool.clone(), &mock.uri())?;
    for (m, uri) in [
        (Method::GET, "/presence/periods"),
        (Method::POST, "/presence/periods/2026/8/close"),
    ] {
        let (unauth, _) = send_json(&app, m.clone(), uri, None, None, None).await?;
        assert_eq!(unauth, StatusCode::UNAUTHORIZED, "{m} {uri}");
        let (forb, _) = send_json(&app, m.clone(), uri, Some("denied-tok"), None, None).await?;
        assert_eq!(forb, StatusCode::FORBIDDEN, "{m} {uri}");
    }

    let (sup_close, _) = send_json(
        &app,
        Method::POST,
        "/presence/periods/2026/8/close",
        Some("super-tok"),
        None,
        None,
    )
    .await?;
    assert_eq!(sup_close, StatusCode::OK);

    let (sup_list, _) = send_json(
        &app,
        Method::GET,
        "/presence/periods",
        Some("super-tok"),
        None,
        None,
    )
    .await?;
    assert_eq!(sup_list, StatusCode::OK);

    let harness = TestHarness::new(pool);
    harness
        .identity
        .grant("read-only", &["presence-records.read"])
        .await;
    harness
        .identity
        .grant("close-only", &["presence-periods.close"])
        .await;
    harness
        .identity
        .insert("super-stub", make_super_admin_identity(Uuid::new_v4()))
        .await;

    let (read_cant_close, _) = send_json(
        &harness.router,
        Method::POST,
        "/presence/periods/2026/9/close",
        Some("read-only"),
        None,
        None,
    )
    .await?;
    assert_eq!(read_cant_close, StatusCode::FORBIDDEN);

    let (close_cant_read, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/periods",
        Some("close-only"),
        None,
        None,
    )
    .await?;
    assert_eq!(close_cant_read, StatusCode::FORBIDDEN);

    let (stub_ok, _) = send_json(
        &harness.router,
        Method::GET,
        "/presence/periods",
        Some("super-stub"),
        None,
        None,
    )
    .await?;
    assert_eq!(stub_ok, StatusCode::OK);
    Ok(())
}

struct BarrierProfileLookup {
    profile: ProfileSummary,
    entered: Arc<Notify>,
    release: Arc<Notify>,
}

#[async_trait]
impl ProfileLookupPort for BarrierProfileLookup {
    async fn resolve_profiles(
        &self,
        user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, ProfileSummary>, AppError> {
        if user_ids == [self.profile.user_id] {
            self.entered.notify_one();
            self.release.notified().await;
        }
        let mut out = HashMap::new();
        for &id in user_ids {
            if id == self.profile.user_id {
                out.insert(id, self.profile.clone());
            }
        }
        Ok(out)
    }
}

fn first_monday(year: i16, month: i8) -> Result<Date, Box<dyn std::error::Error>> {
    for day in 1..=7 {
        let candidate = d(year, month, day)?;
        if candidate.weekday() == Weekday::Monday {
            return Ok(candidate);
        }
    }
    Err("no monday found".into())
}

fn jkt_dt(
    y: i16,
    m: i8,
    day: i8,
    h: i8,
    min: i8,
    s: i8,
) -> Result<Timestamp, Box<dyn std::error::Error>> {
    Ok(jakarta_tz().to_timestamp(d(y, m, day)?.at(h, min, s, 0))?)
}

async fn seed_default_work_pattern(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    let pid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO work_patterns (id, name, is_default, grace_minutes) \
         VALUES ($1, 'Reguler', true, 15)",
    )
    .bind(pid)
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

async fn seed_active_device_and_credential(
    pool: &PgPool,
    user_id: Uuid,
    code: &str,
    issued_at: Timestamp,
) -> Result<String, sqlx::Error> {
    let (token, token_hash) = issue_device_token();
    sqlx::query(
        "INSERT INTO presence_devices (name, token_hash, is_active) VALUES ('Gerbang Race', $1, true)",
    )
    .bind(token_hash)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO presence_credentials \
         (id, user_id, subject_type, code, status, issued_at) \
         VALUES ($1, $2, 'EMPLOYEE', $3, 'ACTIVE', $4)",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(code)
    .bind(jiff_sqlx::Timestamp::from(issued_at))
    .execute(pool)
    .await?;
    Ok(token)
}

#[sqlx::test(migrations = "./migrations")]
async fn periods_close_and_manual_create_never_leave_incomplete_in_closed_period(
    pool: PgPool,
) -> TestResult {
    let harness = TestHarness::new(pool.clone());
    seed_default_work_pattern(&pool).await?;
    harness
        .identity
        .grant(
            "operator",
            &["presence-periods.close", "presence-records.create"],
        )
        .await;

    let mut months: Vec<(i16, i8)> = (1..=12_i8).map(|m| (2025, m)).collect();
    months.extend((1..=8_i8).map(|m| (2026, m)));

    for (idx, (year, month)) in months.into_iter().enumerate() {
        let user_id = Uuid::new_v4();
        let date = first_monday(year, month)?;
        let check_in = format!("{year}-{month:02}-{:02}T00:05:00Z", date.day());
        let close_uri = format!("/presence/periods/{year}/{month}/close");
        let create_body = json!({
            "userId": user_id,
            "subjectType": "EMPLOYEE",
            "date": date.to_string(),
            "status": "PRESENT",
            "checkInAt": check_in,
            "reason": "Input manual piket"
        });

        let (close_res, create_res) = if idx % 2 == 0 {
            tokio::join!(
                send_json(
                    &harness.router,
                    Method::POST,
                    &close_uri,
                    Some("operator"),
                    None,
                    None,
                ),
                send_json(
                    &harness.router,
                    Method::POST,
                    "/presence/daily-records",
                    Some("operator"),
                    None,
                    Some(create_body),
                ),
            )
        } else {
            let (create_res, close_res) = tokio::join!(
                send_json(
                    &harness.router,
                    Method::POST,
                    "/presence/daily-records",
                    Some("operator"),
                    None,
                    Some(create_body),
                ),
                send_json(
                    &harness.router,
                    Method::POST,
                    &close_uri,
                    Some("operator"),
                    None,
                    None,
                ),
            );
            (close_res, create_res)
        };
        let (close_status, close_body) = close_res?;
        let (create_status, create_body) = create_res?;

        let period_closed = is_closed(&pool, i32::from(year), i32::from(month)).await?;
        let stored = find_by_user_and_date(&pool, user_id, date).await?;

        match (close_status, create_status) {
            (StatusCode::OK, StatusCode::CONFLICT) => {
                assert_eq!(create_body["code"], "ATTENDANCE_PERIOD_CLOSED");
                assert!(period_closed);
                assert!(stored.is_none());
            }
            (StatusCode::CONFLICT, StatusCode::CREATED) => {
                assert_eq!(close_body["code"], "INCOMPLETE_RECORDS");
                assert!(!period_closed);
                let row = stored.ok_or("expected incomplete row when create won")?;
                assert!(row.check_in_at.is_some());
                assert!(row.check_out_at.is_none());
            }
            other => {
                return Err(format!(
                    "unexpected outcome for {year}-{month:02}: {other:?} close={close_body} create={create_body}"
                )
                .into());
            }
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn periods_close_and_scan_checkin_never_leave_incomplete_in_closed_period(
    pool: PgPool,
) -> TestResult {
    seed_default_work_pattern(&pool).await?;
    let user_id = Uuid::new_v4();
    let scan_time = jkt_dt(2026, 8, 10, 6, 55, 0)?;
    let dev_token = seed_active_device_and_credential(
        &pool,
        user_id,
        "CARD-RACE",
        scan_time - SignedDuration::from_hours(24),
    )
    .await?;

    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let harness = TestHarness::new(pool.clone());
    harness.clock.set(scan_time);
    harness
        .identity
        .grant("closer", &["presence-periods.close"])
        .await;
    let mut state = harness.state.clone();
    state.profile_lookup = Arc::new(BarrierProfileLookup {
        profile: ProfileSummary {
            user_id,
            username: "EMP-RACE".to_owned(),
            is_active: true,
            name: "Budi".to_owned(),
            avatar_storage_key: None,
        },
        entered: Arc::clone(&entered),
        release: Arc::clone(&release),
    });
    let router = build_router(state);

    let scan_headers = vec![(AUTHORIZATION, format!("Bearer {dev_token}"))];
    let scan_payload = json!({
        "code": "CARD-RACE",
        "clientEventId": Uuid::new_v4()
    });
    let scan_fut = send_request(
        &router,
        Method::POST,
        "/presence/scans",
        &scan_headers,
        Some(scan_payload),
    );
    let close_fut = async {
        entered.notified().await;
        let res = send_json(
            &router,
            Method::POST,
            "/presence/periods/2026/8/close",
            Some("closer"),
            None,
            None,
        )
        .await;
        release.notify_one();
        res
    };

    let (scan_res, close_res) = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        tokio::join!(scan_fut, close_fut)
    })
    .await?;
    let (scan_status, scan_body) = scan_res?;
    let (close_status, _) = close_res?;

    assert_eq!(close_status, StatusCode::OK);
    assert!(is_closed(&pool, 2026, 8).await?);
    assert_eq!(scan_status, StatusCode::CREATED);
    assert_eq!(scan_body["data"]["outcome"], "REJECTED_STALE");
    assert!(scan_body["data"].get("person").is_none());
    assert!(
        find_by_user_and_date(&pool, user_id, d(2026, 8, 10)?)
            .await?
            .is_none()
    );

    let conc_harness = TestHarness::new(pool.clone());
    conc_harness
        .identity
        .grant("closer", &["presence-periods.close"])
        .await;
    for month in 1..=6_i8 {
        let uid = Uuid::new_v4();
        let code = format!("CARD-CONC-{month}");
        let mon = first_monday(2025, month)?;
        let ts = jkt_dt(2025, month, mon.day(), 6, 55, 0)?;
        conc_harness.clock.set(ts);
        conc_harness
            .profile_lookup
            .insert(ProfileSummary {
                user_id: uid,
                username: format!("EMP-{month}"),
                is_active: true,
                name: "Pegawai".to_owned(),
                avatar_storage_key: None,
            })
            .await;
        let tok = seed_active_device_and_credential(
            &pool,
            uid,
            &code,
            ts - SignedDuration::from_hours(24),
        )
        .await?;
        let hdrs = vec![(AUTHORIZATION, format!("Bearer {tok}"))];
        let close_uri = format!("/presence/periods/2025/{month}/close");
        let (c_res, s_res) = if month % 2 == 0 {
            tokio::join!(
                send_json(
                    &conc_harness.router,
                    Method::POST,
                    &close_uri,
                    Some("closer"),
                    None,
                    None,
                ),
                send_request(
                    &conc_harness.router,
                    Method::POST,
                    "/presence/scans",
                    &hdrs,
                    Some(json!({ "code": code, "clientEventId": Uuid::new_v4() })),
                ),
            )
        } else {
            let (s_res, c_res) = tokio::join!(
                send_request(
                    &conc_harness.router,
                    Method::POST,
                    "/presence/scans",
                    &hdrs,
                    Some(json!({ "code": code, "clientEventId": Uuid::new_v4() })),
                ),
                send_json(
                    &conc_harness.router,
                    Method::POST,
                    &close_uri,
                    Some("closer"),
                    None,
                    None,
                ),
            );
            (c_res, s_res)
        };
        let (c_status, c_body) = c_res?;
        let (s_status, s_body) = s_res?;
        assert_eq!(s_status, StatusCode::CREATED);

        let closed = is_closed(&pool, 2025, i32::from(month)).await?;
        let row = find_by_user_and_date(&pool, uid, mon).await?;
        match (c_status, s_body["data"]["outcome"].as_str()) {
            (StatusCode::OK, Some("REJECTED_STALE")) => {
                assert!(s_body["data"].get("person").is_none());
                assert!(closed);
                assert!(row.is_none());
            }
            (StatusCode::CONFLICT, Some("ACCEPTED")) => {
                assert_eq!(c_body["code"], "INCOMPLETE_RECORDS");
                assert_eq!(s_body["data"]["direction"], "CHECK_IN");
                assert!(!closed);
                let found = row.ok_or("expected check-in row when scan won")?;
                assert!(found.check_in_at.is_some());
                assert!(found.check_out_at.is_none());
            }
            other => {
                return Err(format!(
                    "unexpected outcome for 2025-{month:02}: {other:?} close={c_body} scan={s_body}"
                )
                .into());
            }
        }
    }
    Ok(())
}
