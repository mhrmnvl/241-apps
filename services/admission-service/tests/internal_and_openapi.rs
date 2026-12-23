use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use admission_service::app::build_router;
use admission_service::openapi::build_openapi_document;
use admission_service::platform::account_provisioning::HttpAccountProvisioning;
use admission_service::platform::reference_lookup::HttpReferenceLookup;
use admission_service::platform::region_lookup::HttpRegionLookup;
use admission_service::platform::student_enrollment::HttpStudentEnrollment;
use admission_service::shared::rate_limit::RegisterRateLimiter;
use admission_service::state::AdmissionState;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use jiff::civil::Date;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::password::PasswordHasher;
use platform_core::provisioning::PROVISIONING_HEADER;
use platform_core::service_client::ServiceClient;
use platform_core::storage::{HttpS3Storage, ObjectStoragePort, S3StorageConfig};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PROV_TOKEN: &str = "prov-secret";

struct NoopIdentity;

impl IdentityPort for NoopIdentity {
    fn resolve<'life0, 'life1, 'async_trait>(
        &'life0 self,
        _access_token: &'life1 str,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<Output = Result<Option<Identity>, AppError>>
                + Send
                + 'async_trait,
        >,
    >
    where
        'life0: 'async_trait,
        'life1: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async { Ok(None) })
    }
}

#[derive(Default)]
struct NoopAudit {
    _entries: Mutex<Vec<AuditLogEntry>>,
}

impl AuditLogClient for NoopAudit {
    fn create<'life0, 'async_trait>(
        &'life0 self,
        _entry: AuditLogEntry,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<(), AppError>> + Send + 'async_trait>,
    >
    where
        'life0: 'async_trait,
        Self: 'async_trait,
    {
        Box::pin(async { Ok(()) })
    }
}

fn make_storage() -> Arc<dyn ObjectStoragePort> {
    Arc::new(HttpS3Storage::new(
        reqwest::Client::new(),
        S3StorageConfig {
            endpoint: "http://127.0.0.1:9".to_owned(),
            region: "us-east-1".to_owned(),
            bucket: "admission-test".to_owned(),
            access_key_id: "ak-test".to_owned(),
            secret_access_key: "sk-test".to_owned(),
        },
        Duration::from_secs(2),
    ))
}

fn build_test_router(pool: PgPool) -> Router {
    let client = ServiceClient::new(
        reqwest::Client::new(),
        PROV_TOKEN.to_owned(),
        Duration::from_secs(2),
    );
    let state = AdmissionState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        provisioning_token: PROV_TOKEN.to_owned(),
        identity: Arc::new(NoopIdentity),
        audit_log: Arc::new(NoopAudit::default()),
        storage: make_storage(),
        account_provisioning: Arc::new(HttpAccountProvisioning::new(
            reqwest::Client::new(),
            "http://127.0.0.1:9",
            PROV_TOKEN,
            Duration::from_secs(2),
        )),
        reference_lookup: Arc::new(HttpReferenceLookup::new(
            client.clone(),
            "http://127.0.0.1:9",
            "http://127.0.0.1:9",
        )),
        region_lookup: Arc::new(HttpRegionLookup::new(client, "http://127.0.0.1:9")),
        student_enrollment: Arc::new(HttpStudentEnrollment::new(
            reqwest::Client::new(),
            None,
            Duration::from_secs(2),
        )),
        password_hasher: PasswordHasher::new(2),
        register_rate_limiter: RegisterRateLimiter::new(Duration::from_secs(60), 20, 0),
    };
    build_router(state)
}

async fn send_internal_raw(
    router: &Router,
    method: Method,
    uri: &str,
    prov_token: Option<&str>,
    raw_body: Option<Vec<u8>>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = prov_token {
        builder = builder.header(PROVISIONING_HEADER, tok);
    }
    let req = if let Some(payload) = raw_body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(payload))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = router.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, parsed))
}

async fn send_internal(
    router: &Router,
    method: Method,
    uri: &str,
    prov_token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let payload = body.map(|v| serde_json::to_vec(&v)).transpose()?;
    send_internal_raw(router, method, uri, prov_token, payload).await
}

async fn seed_wave(pool: &PgPool, code: &str, name: &str) -> Result<Uuid, sqlx::Error> {
    let wave_id = Uuid::new_v4();
    let start = jiff::civil::date(2026, 1, 1);
    let end = jiff::civil::date(2026, 12, 31);
    sqlx::query(
        "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
         VALUES ($1, $2, $3, $4, $5, $6, 50, 150000)",
    )
    .bind(wave_id)
    .bind(name)
    .bind(code)
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Date::from(start))
    .bind(jiff_sqlx::Date::from(end))
    .execute(pool)
    .await?;
    Ok(wave_id)
}

async fn seed_bank_account(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_bank_accounts (id, bank_name, account_number, account_holder, sort_order) \
         VALUES ($1, 'BSI', '7123456789', 'MTs Persis 241', 1)",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(id)
}

struct AppSeed<'a> {
    wave_id: Uuid,
    reg: &'a str,
    full_name: &'a str,
    email: &'a str,
    status: &'a str,
    target_grade_id: Option<Uuid>,
    deleted: bool,
}

async fn seed_app(pool: &PgPool, seed: AppSeed<'_>) -> Result<(Uuid, Uuid), sqlx::Error> {
    let app_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO admission_applications \
         (id, user_id, wave_id, registration_number, full_name, email, status, target_grade_id, deleted_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, CASE WHEN $9 THEN NOW() ELSE NULL END)",
    )
    .bind(app_id)
    .bind(user_id)
    .bind(seed.wave_id)
    .bind(seed.reg)
    .bind(seed.full_name)
    .bind(seed.email)
    .bind(seed.status)
    .bind(seed.target_grade_id)
    .bind(seed.deleted)
    .execute(pool)
    .await?;
    Ok((app_id, user_id))
}

async fn seed_payment(
    pool: &PgPool,
    app_id: Uuid,
    amount: i64,
    status: &str,
    bank_account_id: Option<Uuid>,
    transfer_date: Option<&str>,
    verified: bool,
) -> Result<Uuid, sqlx::Error> {
    let payment_id = Uuid::new_v4();
    let parsed_date = transfer_date.and_then(|d| (d).parse::<Date>().ok());
    sqlx::query(
        "INSERT INTO admission_payments \
         (id, application_id, amount, status, bank_account_id, transfer_date, verified_at) \
         VALUES ($1, $2, $3, $4, $5, $6, CASE WHEN $7 THEN NOW() ELSE NULL END)",
    )
    .bind(payment_id)
    .bind(app_id)
    .bind(amount)
    .bind(status)
    .bind(bank_account_id)
    .bind((parsed_date).map(jiff_sqlx::Date::from))
    .bind(verified)
    .execute(pool)
    .await?;
    Ok(payment_id)
}

#[sqlx::test(migrations = "./migrations")]
async fn internal_endpoints_reject_missing_or_invalid_provisioning_token(
    pool: PgPool,
) -> TestResult {
    let router = build_test_router(pool);
    let targets = [
        (Method::GET, "/admissions/internal/applications", None),
        (
            Method::POST,
            "/admissions/internal/applications/by-users",
            Some(json!({ "userIds": [] })),
        ),
        (Method::GET, "/admissions/internal/payments", None),
    ];
    for (m, uri, payload) in targets {
        let (s_missing, _) = send_internal(&router, m.clone(), uri, None, payload.clone()).await?;
        let (s_wrong, _) = send_internal(&router, m, uri, Some("wrong-token"), payload).await?;
        assert_eq!(
            s_missing,
            StatusCode::UNAUTHORIZED,
            "missing token on {uri}"
        );
        assert_eq!(s_wrong, StatusCode::UNAUTHORIZED, "wrong token on {uri}");
    }
    Ok(())
}

async fn seed_two_active_and_one_deleted(
    pool: &PgPool,
) -> Result<(Uuid, Uuid, Uuid, Uuid), sqlx::Error> {
    let w1 = seed_wave(pool, "INT1", "Gelombang 1").await?;
    let w2 = seed_wave(pool, "INT2", "Gelombang 2").await?;
    let g7 = Uuid::new_v4();
    let (a1, u1) = seed_app(
        pool,
        AppSeed {
            wave_id: w1,
            reg: "INT1-0001",
            full_name: "Budi Santoso",
            email: "budi@example.com",
            status: "ACCEPTED",
            target_grade_id: Some(g7),
            deleted: false,
        },
    )
    .await?;
    seed_app(
        pool,
        AppSeed {
            wave_id: w2,
            reg: "INT2-0001",
            full_name: "Siti Aminah",
            email: "siti@example.com",
            status: "VERIFIED",
            target_grade_id: None,
            deleted: false,
        },
    )
    .await?;
    seed_app(
        pool,
        AppSeed {
            wave_id: w1,
            reg: "INT1-0002",
            full_name: "Budi Terhapus",
            email: "del@example.com",
            status: "ACCEPTED",
            target_grade_id: Some(g7),
            deleted: true,
        },
    )
    .await?;
    Ok((w1, g7, a1, u1))
}

#[sqlx::test(migrations = "./migrations")]
async fn internal_applications_filters_limits_and_returns_exact_wire_shape(
    pool: PgPool,
) -> TestResult {
    let (w1, g7, a1, u1) = seed_two_active_and_one_deleted(&pool).await?;
    let router = build_test_router(pool);

    let uri = format!(
        "/admissions/internal/applications?search=Budi&status=ACCEPTED&waveId={w1}&limit=20"
    );
    let (st, body) = send_internal(&router, Method::GET, &uri, Some(PROV_TOKEN), None).await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["statusCode"], 200);
    assert_eq!(body["message"], "Success");
    let rows = body["data"].as_array().ok_or("data must be array")?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].as_object().ok_or("row object")?.len(), 8);
    assert_eq!(rows[0]["id"], a1.to_string());
    assert_eq!(rows[0]["userId"], u1.to_string());
    assert_eq!(rows[0]["registrationNumber"], "INT1-0001");
    assert_eq!(rows[0]["fullName"], "Budi Santoso");
    assert_eq!(rows[0]["status"], "ACCEPTED");
    assert_eq!(rows[0]["waveId"], w1.to_string());
    assert_eq!(rows[0]["waveName"], "Gelombang 1");
    assert_eq!(rows[0]["targetGradeId"], g7.to_string());

    let (st_empty, empty_q) = send_internal(
        &router,
        Method::GET,
        "/admissions/internal/applications?search=&status=&waveId=&limit=",
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(empty_q["data"].as_array().ok_or("array")?.len(), 2);

    let (st_lim, lim_body) = send_internal(
        &router,
        Method::GET,
        "/admissions/internal/applications?page=2&limit=1",
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    let second = &lim_body["data"];
    assert_eq!((st_lim, second[1].is_null()), (StatusCode::OK, true));
    assert_ne!(second[0]["id"], empty_q["data"][0]["id"]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn internal_applications_rejects_invalid_query_parameters(pool: PgPool) -> TestResult {
    let router = build_test_router(pool);
    let bad_queries = [
        "/admissions/internal/applications?status=BOGUS",
        "/admissions/internal/applications?waveId=invalid-uuid",
        "/admissions/internal/applications?limit=0",
        "/admissions/internal/applications?limit=101",
        "/admissions/internal/applications?limit=abc",
        "/admissions/internal/applications?limit[]=10",
        "/admissions/internal/applications?limit=10&limit=20",
    ];
    for uri in bad_queries {
        let (st, _) = send_internal(&router, Method::GET, uri, Some(PROV_TOKEN), None).await?;
        assert_eq!(st, StatusCode::BAD_REQUEST, "expected 400 for {uri}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn internal_by_users_handles_empty_matches_invalid_and_501_limit(pool: PgPool) -> TestResult {
    let w1 = seed_wave(&pool, "BYU1", "Gelombang ByUsers").await?;
    let (a1, u1) = seed_app(
        &pool,
        AppSeed {
            wave_id: w1,
            reg: "BYU1-0001",
            full_name: "Siti Aminah",
            email: "siti@example.com",
            status: "ENROLLED",
            target_grade_id: None,
            deleted: false,
        },
    )
    .await?;
    let (_, u_del) = seed_app(
        &pool,
        AppSeed {
            wave_id: w1,
            reg: "BYU1-0002",
            full_name: "Dihapus",
            email: "del2@example.com",
            status: "ENROLLED",
            target_grade_id: None,
            deleted: true,
        },
    )
    .await?;

    let router = build_test_router(pool);
    let uri = "/admissions/internal/applications/by-users";
    let (st_empty, body_empty) = send_internal(
        &router,
        Method::POST,
        uri,
        Some(PROV_TOKEN),
        Some(json!({ "userIds": [] })),
    )
    .await?;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(body_empty["data"], json!([]));

    let (st_ok, body_ok) = send_internal(
        &router,
        Method::POST,
        uri,
        Some(PROV_TOKEN),
        Some(json!({ "userIds": [u1, u_del, Uuid::new_v4()] })),
    )
    .await?;
    assert_eq!(st_ok, StatusCode::OK);
    let rows = body_ok["data"].as_array().ok_or("array")?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["id"], a1.to_string());

    let (st_bad_uuid, _) = send_internal(
        &router,
        Method::POST,
        uri,
        Some(PROV_TOKEN),
        Some(json!({ "userIds": ["not-a-uuid"] })),
    )
    .await?;
    assert_eq!(st_bad_uuid, StatusCode::BAD_REQUEST);

    let (st_bad_json, _) = send_internal_raw(
        &router,
        Method::POST,
        uri,
        Some(PROV_TOKEN),
        Some(b"{not-json".to_vec()),
    )
    .await?;
    assert_eq!(st_bad_json, StatusCode::BAD_REQUEST);

    let too_many: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    let (st_501, _) = send_internal(
        &router,
        Method::POST,
        uri,
        Some(PROV_TOKEN),
        Some(json!({ "userIds": too_many })),
    )
    .await?;
    assert_eq!(st_501, StatusCode::BAD_REQUEST);
    Ok(())
}

struct PaymentSeedIds {
    bank_id: Uuid,
    a_ver: Uuid,
    p_ver: Uuid,
    p_pen: Uuid,
}

async fn seed_pay_app(
    pool: &PgPool,
    wave_id: Uuid,
    reg: &str,
    full_name: &str,
    pay_status: &str,
    bank_account_id: Option<Uuid>,
    transfer_date: Option<&str>,
) -> Result<(Uuid, Uuid), sqlx::Error> {
    let deleted = reg == "PAY1-0004";
    let status = if pay_status == "VERIFIED" {
        "VERIFIED"
    } else {
        "SUBMITTED"
    };
    let (app_id, _) = seed_app(
        pool,
        AppSeed {
            wave_id,
            reg,
            full_name,
            email: "pay@example.com",
            status,
            target_grade_id: None,
            deleted,
        },
    )
    .await?;
    let amount = if deleted {
        300_000
    } else if pay_status == "VERIFIED" {
        250_000
    } else {
        150_000
    };
    let pid = seed_payment(
        pool,
        app_id,
        amount,
        pay_status,
        bank_account_id,
        transfer_date,
        pay_status == "VERIFIED",
    )
    .await?;
    Ok((app_id, pid))
}

async fn seed_payments_fixture(pool: &PgPool) -> Result<PaymentSeedIds, sqlx::Error> {
    let w1 = seed_wave(pool, "PAY1", "Gelombang Pembayaran").await?;
    let bank_id = seed_bank_account(pool).await?;
    let (a_ver, p_ver) = seed_pay_app(
        pool,
        w1,
        "PAY1-0001",
        "Ahmad Fauzi",
        "VERIFIED",
        Some(bank_id),
        Some("2026-10-01"),
    )
    .await?;
    let (_, p_pen) =
        seed_pay_app(pool, w1, "PAY1-0002", "Nadia Putri", "PENDING", None, None).await?;
    seed_pay_app(
        pool,
        w1,
        "PAY1-0003",
        "Rudi Hartono",
        "REJECTED",
        None,
        None,
    )
    .await?;
    seed_pay_app(
        pool,
        w1,
        "PAY1-0004",
        "Deleted App",
        "VERIFIED",
        Some(bank_id),
        Some("2026-10-02"),
    )
    .await?;
    Ok(PaymentSeedIds {
        bank_id,
        a_ver,
        p_ver,
        p_pen,
    })
}

fn assert_verified_and_pending_payment_rows(rows: &[Value], ids: &PaymentSeedIds) -> TestResult {
    let ver_row = rows
        .iter()
        .find(|row| row["paymentId"] == ids.p_ver.to_string())
        .ok_or("verified payment missing")?;
    assert_eq!(ver_row["applicationId"], ids.a_ver.to_string());
    assert_eq!(ver_row["registrationNumber"], "PAY1-0001");
    assert_eq!(ver_row["applicantName"], "Ahmad Fauzi");
    assert_eq!(ver_row["waveName"], "Gelombang Pembayaran");
    assert!(ver_row["amount"].is_i64(), "amount must be exact integer");
    assert_eq!(ver_row["amount"].as_i64(), Some(250_000));
    assert_eq!(ver_row["status"], "VERIFIED");
    assert_eq!(ver_row["transferDate"], "2026-10-01T00:00:00Z");
    let verified_dt = ver_row["verifiedAt"]
        .as_str()
        .ok_or("verifiedAt must be string")?;
    let _parsed: jiff::Timestamp = verified_dt.parse()?;
    assert_eq!(ver_row["bankAccount"]["id"], ids.bank_id.to_string());
    assert_eq!(ver_row["bankAccount"]["accountNumber"], "7123456789");

    let pen_row = rows
        .iter()
        .find(|row| row["paymentId"] == ids.p_pen.to_string())
        .ok_or("pending payment missing")?;
    assert_eq!(pen_row["transferDate"], Value::Null);
    assert_eq!(pen_row["verifiedAt"], Value::Null);
    assert_eq!(pen_row["bankAccount"], Value::Null);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn internal_payments_parses_statuses_validates_limit_and_exact_wire_types(
    pool: PgPool,
) -> TestResult {
    let ids = seed_payments_fixture(&pool).await?;
    let router = build_test_router(pool);

    let (st_comma, comma_body) = send_internal(
        &router,
        Method::GET,
        "/admissions/internal/payments?statuses=VERIFIED,%20PENDING,REJECTED&limit=200",
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_comma, StatusCode::OK);
    assert_eq!(comma_body["data"].as_array().ok_or("array")?.len(), 3);

    let (st_rep, rep_body) = send_internal(
        &router,
        Method::GET,
        "/admissions/internal/payments?statuses=VERIFIED&statuses=PENDING",
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_rep, StatusCode::OK);
    let rep_rows = rep_body["data"].as_array().ok_or("array")?;
    assert_eq!(rep_rows.len(), 2);
    assert_verified_and_pending_payment_rows(rep_rows, &ids)?;

    let (st_ws, ws_body) = send_internal(
        &router,
        Method::GET,
        "/admissions/internal/payments?statuses=%20%20&limit=%20",
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_ws, StatusCode::OK);
    assert_eq!(ws_body["data"].as_array().ok_or("array")?.len(), 3);

    let (st_lim, lim_body) = send_internal(
        &router,
        Method::GET,
        "/admissions/internal/payments?limit=1",
        Some(PROV_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_lim, StatusCode::OK);
    assert_eq!(lim_body["data"].as_array().ok_or("array")?.len(), 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn internal_payments_rejects_invalid_statuses_and_limits(pool: PgPool) -> TestResult {
    let router = build_test_router(pool);
    let bad_queries = [
        "/admissions/internal/payments?statuses=VERIFIED,BOGUS",
        "/admissions/internal/payments?limit=0",
        "/admissions/internal/payments?limit=1001",
        "/admissions/internal/payments?limit=abc",
        "/admissions/internal/payments?limit[]=10",
        "/admissions/internal/payments?limit=10&limit=20",
    ];
    for uri in bad_queries {
        let (st, _) = send_internal(&router, Method::GET, uri, Some(PROV_TOKEN), None).await?;
        assert_eq!(st, StatusCode::BAD_REQUEST, "expected 400 for {uri}");
    }
    Ok(())
}

fn collect_refs(value: &Value, refs: &mut HashSet<String>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                if k == "$ref"
                    && let Some(raw) = v.as_str()
                {
                    refs.insert(raw.to_owned());
                } else {
                    collect_refs(v, refs);
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_refs(item, refs);
            }
        }
        _ => {}
    }
}

fn count_path_ops(paths: &serde_json::Map<String, Value>) -> HashMap<&'static str, usize> {
    let mut counts = HashMap::from([("total_ops", 0usize), ("admission_ops", 0usize)]);
    let methods = ["get", "post", "put", "patch", "delete"];
    for (path, item) in paths {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let ops = methods.iter().filter(|m| obj.contains_key(**m)).count();
        if let Some(total) = counts.get_mut("total_ops") {
            *total += ops;
        }
        if path.starts_with("/admissions")
            && let Some(adm) = counts.get_mut("admission_ops")
        {
            *adm += ops;
        }
    }
    counts
}

fn assert_unique_operation_ids(paths: &serde_json::Map<String, Value>) -> TestResult {
    let methods = ["get", "post", "put", "patch", "delete"];
    let mut ids = HashSet::new();
    for (path, item) in paths {
        let Some(obj) = item.as_object() else {
            continue;
        };
        for m in methods {
            let Some(op) = obj.get(m) else {
                continue;
            };
            let op_id = op["operationId"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| format!("missing operationId on {m} {path}"))?;
            assert!(
                ids.insert(op_id.to_owned()),
                "duplicate operationId {op_id} on {m} {path}"
            );
        }
    }
    assert_eq!(ids.len(), 93);
    Ok(())
}

#[test]
fn openapi_document_is_complete_and_has_no_broken_schema_refs() -> TestResult {
    let doc = build_openapi_document();
    assert_eq!(doc.info.version, env!("CARGO_PKG_VERSION"));

    let json = serde_json::to_value(&doc)?;
    let paths = json["paths"]
        .as_object()
        .ok_or("paths must be JSON object")?;
    assert!(paths.contains_key("/health"), "missing /health");
    assert!(paths["/health"].get("get").is_some(), "missing GET /health");

    let admission_paths = paths
        .keys()
        .filter(|p| p.starts_with("/admissions"))
        .count();
    let op_counts = count_path_ops(paths);
    assert_eq!(admission_paths, 78);
    assert_eq!(op_counts.get("admission_ops").copied(), Some(92));
    assert_eq!(paths.len(), 79);
    assert_eq!(op_counts.get("total_ops").copied(), Some(93));
    assert_unique_operation_ids(paths)?;

    for (p, m) in [
        ("/admissions/internal/applications", "get"),
        ("/admissions/internal/applications/by-users", "post"),
        ("/admissions/internal/payments", "get"),
    ] {
        assert!(
            paths.get(p).and_then(|v| v.get(m)).is_some(),
            "missing {m} on {p}"
        );
    }

    let schemas = json["components"]["schemas"]
        .as_object()
        .ok_or("components.schemas missing")?;
    let mut refs = HashSet::new();
    collect_refs(&json, &mut refs);
    for r in refs {
        let name = r
            .strip_prefix("#/components/schemas/")
            .ok_or_else(|| format!("unexpected schema ref {r}"))?;
        assert!(schemas.contains_key(name), "missing schema for ref {r}");
    }
    Ok(())
}
