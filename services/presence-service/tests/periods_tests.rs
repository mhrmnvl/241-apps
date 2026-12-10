mod common;

use std::collections::HashSet;

use axum::http::{Method, StatusCode};
use chrono::{DateTime, NaiveDate, Utc};
use common::{
    TEST_PROVISIONING_TOKEN, TestHarness, TestResult, mock_introspect, mock_profiles_batch,
    send_json,
};
use platform_core::identity::Identity;
use presence_service::modules::attendance_periods::{
    AttendancePeriodStatus, any_period_closed, find_status, is_closed,
};
use presence_service::platform::profile_lookup::ProfileSummary;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request as WireRequest, Respond, ResponseTemplate};

fn utc_dt(raw: &str) -> Result<DateTime<Utc>, Box<dyn std::error::Error>> {
    Ok(DateTime::parse_from_rfc3339(raw)?.with_timezone(&Utc))
}

fn d(y: i32, m: u32, day: u32) -> Result<NaiveDate, Box<dyn std::error::Error>> {
    Ok(NaiveDate::from_ymd_opt(y, m, day).ok_or("invalid date")?)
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

struct DailyRowSeed {
    id: Uuid,
    user_id: Uuid,
    subject_type: &'static str,
    date: NaiveDate,
    check_in_at: Option<DateTime<Utc>>,
    check_out_at: Option<DateTime<Utc>>,
    status: &'static str,
    deleted_at: Option<DateTime<Utc>>,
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
    .bind(row.date)
    .bind(row.check_in_at)
    .bind(row.check_out_at)
    .bind(row.status)
    .bind(row.deleted_at)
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
                    "identifier": format!("NIP-{uid}"),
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
        "INSERT INTO attendance_periods (year, month, status, closed_at, closed_by) VALUES \
         (2025, 6, 'CLOSED', $1, $2), \
         (2025, 12, 'OPEN', NULL, NULL), \
         (2026, 1, 'CLOSED', $1, $2), \
         (2026, 8, 'OPEN', NULL, NULL)",
    )
    .bind(utc_dt("2026-02-01T00:00:00Z")?)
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
    assert!(rows[0]["closedBy"].is_null());
    assert!(rows[0]["createdAt"].as_str().is_some());
    assert!(rows[0]["updatedAt"].as_str().is_some());
    assert_eq!(rows[1]["closedBy"], actor.to_string());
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
    assert_eq!(close_body["data"]["closedBy"], closer_id.to_string());
    let parsed_closed_at: DateTime<Utc> =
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
        let day = u32::try_from((idx % 20) + 1)?;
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
    let expected_first_ten: Vec<(NaiveDate, Uuid)> = seeded
        .iter()
        .take(10)
        .map(|(date, _, user_id, _)| (*date, *user_id))
        .collect();
    let expected_ids: HashSet<Uuid> = expected_first_ten.iter().map(|(_, u)| *u).collect();

    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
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
    assert!(body["data"].is_null());
    assert_eq!(body["total"], 25);
    let incomplete = body["incomplete"].as_array().ok_or("incomplete array")?;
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
            identifier: "NIP-1".to_owned(),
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
    assert_eq!(b_partial["incomplete"][0]["displayName"], "Budi");
    assert!(b_partial["incomplete"][1]["displayName"].is_null());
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
async fn periods_internal_closed_check_enforces_token_and_matches_hr_contract(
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
                        "identifier": "super",
                        "sessionId": "sess-super",
                        "roles": ["SUPER_ADMIN"],
                        "permissions": []
                    }
                })),
                Some("denied-tok") => ResponseTemplate::new(200).set_body_json(json!({
                    "data": {
                        "active": true,
                        "userId": denied_id.to_string(),
                        "identifier": "denied",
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
