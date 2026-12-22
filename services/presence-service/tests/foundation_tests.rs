mod common;

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use axum::Json;
use axum::Router;
use axum::body::to_bytes;
use axum::http::header::{AUTHORIZATION, COOKIE};
use axum::http::{HeaderMap, HeaderValue, Method, Request, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use common::{
    FixedClock, TEST_PROVISIONING_TOKEN, TestHarness, TestResult, mock_profiles_batch, send_request,
};
use jiff::civil::Date;
use jiff::{SignedDuration, Timestamp};
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use presence_service::config::{DEFAULT_PORT, PresenceConfig};
use presence_service::platform::profile_lookup::{
    HttpProfileLookup, ProfileLookupPort, ProfileSummary,
};
use presence_service::shared::clock::{
    ClockAnchor, ClockPort, ScanTimeVerdict, resolve_occurred_at,
};
use presence_service::shared::date::{
    jakarta_day_range, minutes_of_day_in_tz, month_bounds, parse_flexible_date,
    parse_flexible_timestamp_bound, parse_hhmm, weekday_sunday_zero,
};
use presence_service::shared::device_auth::{
    AuthenticatedDevice, DEVICE_TOKEN_COOKIE, build_clear_device_cookie, build_device_cookie,
    extract_bearer_token, hash_device_token, issue_device_token, verify_device_token,
};
use presence_service::shared::error::{IncompleteRecordDto, PresenceHttpError};
use presence_service::shared::sql::escape_ilike;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn utc_dt(raw: &str) -> Result<Timestamp, Box<dyn std::error::Error>> {
    Ok((raw).parse::<Timestamp>()?)
}

fn d(y: i16, m: i8, day: i8) -> Result<Date, Box<dyn std::error::Error>> {
    Ok(Date::new(y, m, day)?)
}

fn base_env() -> HashMap<String, String> {
    HashMap::from([
        (
            "DATABASE_URL".to_owned(),
            "postgresql://mts241:mts241@127.0.0.1:5433/postgres".to_owned(),
        ),
        (
            "IDENTITY_SERVICE_URL".to_owned(),
            "http://127.0.0.1:3100".to_owned(),
        ),
        (
            "PROVISIONING_SERVICE_TOKEN".to_owned(),
            "synthetic-presence-provisioning-token-for-tests".to_owned(),
        ),
    ])
}

#[test]
fn resolve_occurred_at_enforces_offline_and_future_windows() -> TestResult {
    let now = utc_dt("2026-08-10T05:00:00Z")?;
    assert_eq!(
        resolve_occurred_at(now, None),
        ScanTimeVerdict::Accepted(now)
    );

    let three_h_ago = now - SignedDuration::from_hours(3);
    assert_eq!(
        resolve_occurred_at(now, Some(three_h_ago)),
        ScanTimeVerdict::Accepted(three_h_ago)
    );

    let eight_h_exact = now - SignedDuration::from_hours(8);
    assert_eq!(
        resolve_occurred_at(now, Some(eight_h_exact)),
        ScanTimeVerdict::Accepted(eight_h_exact)
    );

    let eight_h_plus_1s = now - SignedDuration::from_hours(8) - SignedDuration::from_secs(1);
    assert!(matches!(
        resolve_occurred_at(now, Some(eight_h_plus_1s)),
        ScanTimeVerdict::Rejected { .. }
    ));

    let plus_25s = now + SignedDuration::from_secs(25);
    assert_eq!(
        resolve_occurred_at(now, Some(plus_25s)),
        ScanTimeVerdict::Accepted(plus_25s)
    );

    let plus_30s = now + SignedDuration::from_secs(30);
    assert_eq!(
        resolve_occurred_at(now, Some(plus_30s)),
        ScanTimeVerdict::Accepted(plus_30s)
    );

    let plus_31s = now + SignedDuration::from_secs(31);
    assert!(matches!(
        resolve_occurred_at(now, Some(plus_31s)),
        ScanTimeVerdict::Rejected { .. }
    ));
    Ok(())
}

#[test]
fn fixed_clock_and_clock_anchor_serialize_expected_shape() -> TestResult {
    let initial = utc_dt("2026-08-10T01:00:00Z")?;
    let clock = FixedClock::new(initial);
    assert_eq!(clock.now(), initial);
    clock.advance(SignedDuration::from_mins(15));
    let expected = utc_dt("2026-08-10T01:15:00Z")?;
    assert_eq!(clock.now(), expected);

    let anchor = ClockAnchor::new(clock.now());
    let serialized = serde_json::to_value(anchor)?;
    assert_eq!(serialized["serverTime"], "2026-08-10T01:15:00Z");
    assert_eq!(serialized["maxOfflineWindowHours"], 8);
    assert!(
        serialized["anchorId"]
            .as_str()
            .and_then(|s| Uuid::parse_str(s).ok())
            .is_some()
    );
    Ok(())
}

#[test]
fn parse_flexible_date_accepts_expected_formats_and_rejects_invalid() -> TestResult {
    assert_eq!(parse_flexible_date("2026-08-10")?, d(2026, 8, 10)?);
    assert_eq!(
        parse_flexible_date("2026-08-10T17:00:00Z")?,
        d(2026, 8, 10)?
    );
    assert_eq!(
        parse_flexible_date("2026-08-10T23:30:00+07:00")?,
        d(2026, 8, 10)?
    );
    assert_eq!(
        parse_flexible_date("2026-08-10T09:15:00.123")?,
        d(2026, 8, 10)?
    );
    assert!(parse_flexible_date("2026-02-30").is_err());
    assert!(parse_flexible_date("not-a-date").is_err());
    Ok(())
}

#[test]
fn date_bounds_and_jakarta_helpers_handle_boundaries() -> TestResult {
    let tz = jakarta_tz();
    let (start, end) = jakarta_day_range(d(2026, 8, 10)?, &tz);
    assert_eq!(start, utc_dt("2026-08-09T17:00:00Z")?);
    assert_eq!(end, utc_dt("2026-08-10T16:59:59.999999Z")?);

    assert_eq!(
        parse_flexible_timestamp_bound("2026-08-10", &tz, false)?,
        start
    );
    assert_eq!(
        parse_flexible_timestamp_bound("2026-08-10", &tz, true)?,
        end
    );
    assert_eq!(
        parse_flexible_timestamp_bound("2026-08-10T01:02:03+07:00", &tz, true)?,
        utc_dt("2026-08-09T18:02:03Z")?
    );
    assert!(parse_flexible_timestamp_bound("bad", &tz, false).is_err());

    assert_eq!(month_bounds(2024, 2)?, (d(2024, 2, 1)?, d(2024, 2, 29)?));
    assert_eq!(month_bounds(2026, 2)?, (d(2026, 2, 1)?, d(2026, 2, 28)?));
    assert_eq!(month_bounds(2026, 12)?, (d(2026, 12, 1)?, d(2026, 12, 31)?));
    assert!(month_bounds(2026, 0).is_err());
    assert!(month_bounds(2026, 13).is_err());
    assert!(month_bounds(1999, 1).is_err());
    assert!(month_bounds(2101, 1).is_err());
    Ok(())
}

#[test]
fn parse_hhmm_minutes_and_weekday_match_jakarta_clock() -> TestResult {
    assert_eq!(parse_hhmm("00:00")?, 0);
    assert_eq!(parse_hhmm("07:00")?, 420);
    assert_eq!(parse_hhmm("23:59")?, 1439);
    assert!(parse_hhmm("24:00").is_err());
    assert!(parse_hhmm("07:60").is_err());
    assert!(parse_hhmm("7:00").is_err());

    let tz = jakarta_tz();
    assert_eq!(
        minutes_of_day_in_tz(utc_dt("2026-08-09T17:00:00Z")?, &tz),
        0
    );
    assert_eq!(
        minutes_of_day_in_tz(utc_dt("2026-08-10T00:15:00Z")?, &tz),
        435
    );
    assert_eq!(weekday_sunday_zero(d(2026, 8, 9)?), 0);
    assert_eq!(weekday_sunday_zero(d(2026, 8, 10)?), 1);
    assert_eq!(weekday_sunday_zero(d(2026, 8, 15)?), 6);
    Ok(())
}

#[test]
fn device_token_and_bearer_extraction_verify_constant_time() {
    let (token, hash) = issue_device_token();
    assert_eq!(token.len(), 43);
    assert_eq!(hash.len(), 64);
    assert_eq!(hash_device_token(&token), hash);
    assert!(verify_device_token(&token, &hash));
    assert!(!verify_device_token("wrong-token", &hash));
    assert!(!verify_device_token(&token, "short"));

    let mut headers = HeaderMap::new();
    assert_eq!(extract_bearer_token(&headers), None);
    headers.insert(AUTHORIZATION, HeaderValue::from_static("Basic abc"));
    assert_eq!(extract_bearer_token(&headers), None);
    headers.insert(AUTHORIZATION, HeaderValue::from_static("bearer  my-tok "));
    assert_eq!(extract_bearer_token(&headers), Some("my-tok".to_owned()));
}

#[test]
fn device_cookies_set_expected_attributes_and_secure_flag() -> TestResult {
    let insecure = build_device_cookie(false, "dev-tok")?.to_str()?.to_owned();
    assert!(insecure.contains(&format!("{DEVICE_TOKEN_COOKIE}=dev-tok")));
    assert!(insecure.contains("HttpOnly"));
    assert!(insecure.contains("SameSite=Strict"));
    assert!(insecure.contains("Path=/presence/scans"));
    assert!(insecure.contains("Max-Age=34560000"));
    assert!(!insecure.contains("Secure"));

    let secure = build_device_cookie(true, "dev-tok")?.to_str()?.to_owned();
    assert!(secure.contains("; Secure"));

    let cleared_secure = build_clear_device_cookie(true)?.to_str()?.to_owned();
    assert!(cleared_secure.contains(&format!("{DEVICE_TOKEN_COOKIE}=")));
    assert!(cleared_secure.contains("Max-Age=0"));
    assert!(cleared_secure.contains("Path=/presence/scans"));
    assert!(cleared_secure.contains("; Secure"));
    Ok(())
}

#[tokio::test]
async fn presence_http_error_renders_422_and_409_envelopes() -> TestResult {
    let err_422 = PresenceHttpError::unprocessable("NO_WORKING_DAYS", "Tidak ada hari kerja");
    assert_eq!(err_422.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
    let resp_422 = err_422.into_response();
    assert_eq!(resp_422.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body_422: Value =
        serde_json::from_slice(&to_bytes(resp_422.into_body(), 64 * 1024).await?)?;
    assert_eq!(
        body_422,
        json!({
            "statusCode": 422,
            "code": "NO_WORKING_DAYS",
            "message": "Tidak ada hari kerja",
            "data": null
        })
    );

    let uid = Uuid::new_v4();
    let err_409 = PresenceHttpError::period_incomplete(
        "Ada catatan belum lengkap",
        vec![IncompleteRecordDto {
            user_id: uid,
            display_name: Some("Budi".to_owned()),
            date: d(2026, 8, 10)?,
        }],
        25,
    );
    let resp_409 = err_409.into_response();
    assert_eq!(resp_409.status(), StatusCode::CONFLICT);
    let body_409: Value =
        serde_json::from_slice(&to_bytes(resp_409.into_body(), 64 * 1024).await?)?;
    assert_eq!(
        body_409,
        json!({
            "statusCode": 409,
            "code": "INCOMPLETE_RECORDS",
            "message": "Ada catatan belum lengkap",
            "incomplete": [{
                "userId": uid,
                "displayName": "Budi",
                "date": "2026-08-10"
            }],
            "total": 25,
            "data": null
        })
    );

    let from_app = PresenceHttpError::from(AppError::not_found("missing"));
    assert_eq!(from_app.status_code(), StatusCode::NOT_FOUND);
    let from_sqlx = PresenceHttpError::from(sqlx::Error::RowNotFound);
    assert_eq!(from_sqlx.status_code(), StatusCode::NOT_FOUND);
    Ok(())
}

#[test]
fn escape_ilike_escapes_wildcards_and_backslash() {
    assert_eq!(escape_ilike(r"a\b%c_d"), r"a\\b\%c\_d");
    assert_eq!(escape_ilike("normal"), "normal");
}

#[test]
fn presence_config_parses_defaults_clamps_and_cookie_secure() -> TestResult {
    assert_eq!(DEFAULT_PORT, 3400);
    let env = base_env();
    let cfg = PresenceConfig::from_env_with(|k| env.get(k).cloned())?;
    assert_eq!(cfg.platform.port, 3400);
    assert_eq!(cfg.profile_cache_ttl, Duration::from_millis(60_000));
    assert_eq!(cfg.profile_cache_max_entries, 2_000);
    assert_eq!(cfg.upstream_timeout, Duration::from_millis(10_000));
    assert_eq!(cfg.bulk_request_timeout, Duration::from_secs(60));
    assert!(!cfg.cookie_secure);

    let mut prod = base_env();
    prod.insert("APP_ENV".to_owned(), "Production".to_owned());
    prod.insert("BULK_REQUEST_TIMEOUT_SECS".to_owned(), "999".to_owned());
    let prod_cfg = PresenceConfig::from_env_with(|k| prod.get(k).cloned())?;
    assert!(prod_cfg.cookie_secure);
    assert_eq!(prod_cfg.bulk_request_timeout, Duration::from_secs(300));

    prod.insert("COOKIE_SECURE".to_owned(), "false".to_owned());
    prod.insert("BULK_REQUEST_TIMEOUT_SECS".to_owned(), "1".to_owned());
    let overridden = PresenceConfig::from_env_with(|k| prod.get(k).cloned())?;
    assert!(!overridden.cookie_secure);
    assert_eq!(overridden.bulk_request_timeout, Duration::from_secs(15));

    prod.insert("COOKIE_SECURE".to_owned(), "bogus".to_owned());
    assert!(PresenceConfig::from_env_with(|k| prod.get(k).cloned()).is_err());
    Ok(())
}

#[derive(Debug, PartialEq, Eq, sqlx::FromRow)]
struct LeaveTypeSeedRow {
    code: String,
    name: String,
    treatment: String,
    consumes_quota: bool,
    annual_quota: Option<i32>,
    requires_document: bool,
    applies_to: String,
}

fn seed_row(
    code: &str,
    name: &str,
    treatment: &str,
    consumes_quota: bool,
    annual_quota: Option<i32>,
    requires_document: bool,
    applies_to: &str,
) -> LeaveTypeSeedRow {
    LeaveTypeSeedRow {
        code: code.to_owned(),
        name: name.to_owned(),
        treatment: treatment.to_owned(),
        consumes_quota,
        annual_quota,
        requires_document,
        applies_to: applies_to.to_owned(),
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn migration_creates_all_14_tables_and_correction_width(pool: PgPool) -> TestResult {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables \
         WHERE table_schema = 'public' AND table_name <> '_sqlx_migrations' \
         ORDER BY table_name",
    )
    .fetch_all(&pool)
    .await?;
    let expected = [
        "attendance_periods",
        "daily_presences",
        "leave_balances",
        "leave_days",
        "leave_requests",
        "leave_types",
        "non_working_days",
        "presence_corrections",
        "presence_credentials",
        "presence_devices",
        "presence_scans",
        "work_pattern_assignments",
        "work_pattern_days",
        "work_patterns",
    ];
    let got: Vec<&str> = tables.iter().map(String::as_str).collect();
    assert_eq!(got, expected);

    let widths: Vec<Option<i32>> = sqlx::query_scalar(
        "SELECT character_maximum_length FROM information_schema.columns \
         WHERE table_name = 'presence_corrections' \
         AND column_name IN ('previous_value', 'new_value')",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(widths, vec![Some(500), Some(500)]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn migration_seeds_8_leave_types_idempotently(pool: PgPool) -> TestResult {
    let rows: Vec<LeaveTypeSeedRow> = sqlx::query_as(
        "SELECT code, name, treatment, consumes_quota, annual_quota, requires_document, applies_to \
         FROM leave_types WHERE deleted_at IS NULL ORDER BY code",
    )
    .fetch_all(&pool)
    .await?;
    let expected = vec![
        seed_row(
            "ANNUAL",
            "Cuti Tahunan",
            "ON_LEAVE",
            true,
            Some(12),
            false,
            "EMPLOYEE",
        ),
        seed_row(
            "MATERNITY",
            "Cuti Melahirkan",
            "ON_LEAVE",
            false,
            None,
            true,
            "EMPLOYEE",
        ),
        seed_row(
            "OFFICIAL_DUTY",
            "Dinas Luar",
            "OFFICIAL_DUTY",
            false,
            None,
            true,
            "EMPLOYEE",
        ),
        seed_row("PERMIT", "Izin", "ON_LEAVE", false, None, false, "EMPLOYEE"),
        seed_row("SICK", "Sakit", "ON_LEAVE", false, None, true, "EMPLOYEE"),
        seed_row(
            "STUDENT_DISPENSATION",
            "Dispensasi",
            "OFFICIAL_DUTY",
            false,
            None,
            false,
            "STUDENT",
        ),
        seed_row(
            "STUDENT_PERMIT",
            "Izin",
            "ON_LEAVE",
            false,
            None,
            false,
            "STUDENT",
        ),
        seed_row(
            "STUDENT_SICK",
            "Sakit",
            "ON_LEAVE",
            false,
            None,
            false,
            "STUDENT",
        ),
    ];
    assert_eq!(rows, expected);

    sqlx::query(
        "INSERT INTO leave_types (code, name, treatment, consumes_quota, annual_quota, requires_document, applies_to, is_active) \
         SELECT v.code, v.name, v.treatment, v.consumes_quota, v.annual_quota, v.requires_document, v.applies_to, true \
         FROM (VALUES ('ANNUAL', 'Cuti Tahunan', 'ON_LEAVE', true, 12, false, 'EMPLOYEE')) \
         AS v(code, name, treatment, consumes_quota, annual_quota, requires_document, applies_to) \
         WHERE NOT EXISTS (SELECT 1 FROM leave_types lt WHERE lt.code = v.code AND lt.deleted_at IS NULL)",
    )
    .execute(&pool)
    .await?;
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM leave_types")
        .fetch_one(&pool)
        .await?;
    assert_eq!(count, 8);
    Ok(())
}

#[tokio::test]
async fn http_profile_lookup_chunks_batches_over_200_and_deduplicates() -> TestResult {
    let server = MockServer::start().await;
    mock_profiles_batch(&server).await;
    let client = ServiceClient::new(
        ServiceClient::build_http_client()?,
        TEST_PROVISIONING_TOKEN.to_owned(),
        Duration::from_secs(3),
    );
    let lookup = HttpProfileLookup::new(client, server.uri(), Duration::from_secs(60));

    let ids: Vec<Uuid> = (0..205).map(|_| Uuid::new_v4()).collect();
    let mut with_dups = ids.clone();
    with_dups.push(ids[0]);
    with_dups.push(ids[1]);

    let resolved = lookup.resolve_profiles(&with_dups).await?;
    assert_eq!(resolved.len(), 205);

    let requests = server.received_requests().await.ok_or("no requests")?;
    assert_eq!(requests.len(), 2);
    let mut batch_sizes: Vec<usize> = requests
        .iter()
        .map(|req| {
            let v: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            v["userIds"].as_array().map_or(0, Vec::len)
        })
        .collect();
    batch_sizes.sort_unstable();
    assert_eq!(batch_sizes, vec![5, 200]);
    let seen: HashSet<Uuid> = resolved.keys().copied().collect();
    assert_eq!(seen.len(), 205);
    Ok(())
}

#[tokio::test]
async fn http_profile_lookup_caches_within_ttl_and_evicts_oldest() -> TestResult {
    let server = MockServer::start().await;
    mock_profiles_batch(&server).await;
    let client = ServiceClient::new(
        ServiceClient::build_http_client()?,
        TEST_PROVISIONING_TOKEN.to_owned(),
        Duration::from_secs(3),
    );
    let lookup =
        HttpProfileLookup::with_max_entries(client, server.uri(), Duration::from_secs(60), 2);

    let u1 = Uuid::new_v4();
    let u2 = Uuid::new_v4();
    let u3 = Uuid::new_v4();

    let first: HashMap<Uuid, ProfileSummary> = lookup.resolve_profiles(&[u1]).await?;
    assert!(first.contains_key(&u1));
    assert_eq!(server.received_requests().await.ok_or("reqs")?.len(), 1);

    let hit = lookup.resolve_profiles(&[u1]).await?;
    assert_eq!(hit[&u1].name, first[&u1].name);
    assert_eq!(server.received_requests().await.ok_or("reqs")?.len(), 1);

    lookup.resolve_profiles(&[u2]).await?;
    lookup.resolve_profiles(&[u3]).await?;
    assert_eq!(server.received_requests().await.ok_or("reqs")?.len(), 3);

    lookup.resolve_profiles(&[u2, u3]).await?;
    assert_eq!(server.received_requests().await.ok_or("reqs")?.len(), 3);

    lookup.resolve_profiles(&[u1]).await?;
    assert_eq!(server.received_requests().await.ok_or("reqs")?.len(), 4);
    Ok(())
}

#[tokio::test]
async fn http_profile_lookup_fails_closed_503_on_upstream_error_and_bad_json() -> TestResult {
    let server_500 = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server_500)
        .await;
    let client = ServiceClient::new(
        ServiceClient::build_http_client()?,
        TEST_PROVISIONING_TOKEN.to_owned(),
        Duration::from_secs(3),
    );
    let lookup_500 =
        HttpProfileLookup::new(client.clone(), server_500.uri(), Duration::from_secs(60));
    let err_500 = lookup_500
        .resolve_profiles(&[Uuid::new_v4()])
        .await
        .err()
        .ok_or("expected 503 on 500")?;
    assert_eq!(err_500.status_code(), StatusCode::SERVICE_UNAVAILABLE);

    let server_bad = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{not-json"))
        .mount(&server_bad)
        .await;
    let lookup_bad = HttpProfileLookup::new(client, server_bad.uri(), Duration::from_secs(60));
    let err_bad = lookup_bad
        .resolve_profiles(&[Uuid::new_v4()])
        .await
        .err()
        .ok_or("expected 503 on invalid json")?;
    assert_eq!(err_bad.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn router_health_returns_200_with_request_id(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let harness = TestHarness::with_wiremock(pool, &server.uri())?;
    let req = Request::builder()
        .method(Method::GET)
        .uri("/health")
        .body(axum::body::Body::empty())?;
    let resp = harness.router.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.headers().contains_key("x-request-id"));
    let body: Value = serde_json::from_slice(&to_bytes(resp.into_body(), 64 * 1024).await?)?;
    assert_eq!(body["status"], "ok");
    assert_eq!(body["info"]["database"]["status"], "up");
    Ok(())
}

async fn device_probe(device: AuthenticatedDevice) -> Json<Value> {
    Json(json!({ "id": device.id, "name": device.name }))
}

async fn insert_device(
    pool: &PgPool,
    name: &str,
    token_hash: &str,
    is_active: bool,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO presence_devices (name, token_hash, is_active, deleted_at) \
         VALUES ($1, $2, $3, CASE WHEN $4 THEN now() ELSE NULL END) RETURNING id",
    )
    .bind(name)
    .bind(token_hash)
    .bind(is_active)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn authenticated_device_accepts_active_bearer_and_cookie(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let harness = TestHarness::with_wiremock(pool.clone(), &server.uri())?;
    let probe_router = Router::new()
        .route("/probe", get(device_probe))
        .with_state(harness.state);

    let (active_tok, active_hash) = issue_device_token();
    let active_id = insert_device(&pool, "Gerbang Utama", &active_hash, true, false).await?;

    let (status_bearer, body_bearer) = send_request(
        &probe_router,
        Method::GET,
        "/probe",
        &[(AUTHORIZATION, format!("bearer {active_tok}"))],
        None,
    )
    .await?;
    assert_eq!(status_bearer, StatusCode::OK);
    assert_eq!(body_bearer["id"], active_id.to_string());
    assert_eq!(body_bearer["name"], "Gerbang Utama");

    let (status_cookie, body_cookie) = send_request(
        &probe_router,
        Method::GET,
        "/probe",
        &[(COOKIE, format!("{DEVICE_TOKEN_COOKIE}={active_tok}"))],
        None,
    )
    .await?;
    assert_eq!(status_cookie, StatusCode::OK);
    assert_eq!(body_cookie["id"], active_id.to_string());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn authenticated_device_rejects_missing_unknown_inactive_and_deleted(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let harness = TestHarness::with_wiremock(pool.clone(), &server.uri())?;
    let probe_router = Router::new()
        .route("/probe", get(device_probe))
        .with_state(harness.state);

    let (inactive_tok, inactive_hash) = issue_device_token();
    insert_device(&pool, "Gerbang Mati", &inactive_hash, false, false).await?;
    let (deleted_tok, deleted_hash) = issue_device_token();
    insert_device(&pool, "Gerbang Hapus", &deleted_hash, true, true).await?;

    let (s_missing, _) = send_request(&probe_router, Method::GET, "/probe", &[], None).await?;
    assert_eq!(s_missing, StatusCode::UNAUTHORIZED);
    let (s_unknown, _) = send_request(
        &probe_router,
        Method::GET,
        "/probe",
        &[(AUTHORIZATION, "Bearer unknown-token".to_owned())],
        None,
    )
    .await?;
    assert_eq!(s_unknown, StatusCode::UNAUTHORIZED);
    let (s_inactive, _) = send_request(
        &probe_router,
        Method::GET,
        "/probe",
        &[(AUTHORIZATION, format!("Bearer {inactive_tok}"))],
        None,
    )
    .await?;
    assert_eq!(s_inactive, StatusCode::UNAUTHORIZED);
    let (s_deleted, _) = send_request(
        &probe_router,
        Method::GET,
        "/probe",
        &[(COOKIE, format!("{DEVICE_TOKEN_COOKIE}={deleted_tok}"))],
        None,
    )
    .await?;
    assert_eq!(s_deleted, StatusCode::UNAUTHORIZED);
    Ok(())
}
