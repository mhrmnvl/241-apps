use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use finance_service::app::build_router;
use finance_service::clients::academic_lookup::HttpAcademicLookup;
use finance_service::clients::admission_lookup::HttpAdmissionLookup;
use finance_service::clients::admission_payments::HttpAdmissionPayments;
use finance_service::clients::identity_lookup::HttpIdentityLookup;
use finance_service::clients::payroll_runs::HttpPayrollRuns;
use finance_service::clients::student_lookup::HttpStudentLookup;
use finance_service::state::FinanceState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{header as wm_header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PROV_TOKEN: &str = "test-provisioning-token";
const ACTOR_TOKEN: &str = "actor-token";
const READ_ONLY_TOKEN: &str = "read-only-token";
const REPORTS_ONLY_TOKEN: &str = "reports-only-token";
const BUDGETS_ONLY_TOKEN: &str = "budgets-only-token";
const BILLS_ONLY_TOKEN: &str = "bills-only-token";

struct MapIdentity {
    tokens: HashMap<String, Identity>,
}

impl MapIdentity {
    fn default_set(actor_id: Uuid) -> Self {
        let make = |perms: &[&str]| Identity {
            user_id: actor_id.to_string(),
            username: "tester".to_owned(),
            roles: Vec::new(),
            permissions: perms.iter().map(|p| (*p).to_owned()).collect(),
            session_id: Uuid::new_v4().to_string(),
        };
        let entries = vec![
            (
                ACTOR_TOKEN.to_owned(),
                make(&[
                    "finance-integrations.read",
                    "finance-integrations.post",
                    "finance-journals.read",
                    "finance-journals.manage",
                    "finance-reports.read",
                    "finance-budgets.read",
                ]),
            ),
            (
                READ_ONLY_TOKEN.to_owned(),
                make(&["finance-integrations.read"]),
            ),
            (
                REPORTS_ONLY_TOKEN.to_owned(),
                make(&["finance-reports.read"]),
            ),
            (
                BUDGETS_ONLY_TOKEN.to_owned(),
                make(&["finance-budgets.read"]),
            ),
            (BILLS_ONLY_TOKEN.to_owned(), make(&["finance-bills.read"])),
        ];
        Self {
            tokens: entries.into_iter().collect(),
        }
    }
}

#[async_trait]
impl IdentityPort for MapIdentity {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        Ok(self.tokens.get(access_token).cloned())
    }
}

#[derive(Default)]
struct RecordingAudit {
    entries: Mutex<Vec<AuditLogEntry>>,
}

impl RecordingAudit {
    fn snapshot(&self) -> Result<Vec<AuditLogEntry>, Box<dyn std::error::Error>> {
        let guard = self.entries.lock().map_err(|_| "audit lock poisoned")?;
        Ok(guard.clone())
    }
}

#[async_trait]
impl AuditLogClient for RecordingAudit {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        let mut guard = self
            .entries
            .lock()
            .map_err(|_| AppError::internal("audit lock poisoned"))?;
        guard.push(entry);
        Ok(())
    }
}

struct NoopStorage;

#[async_trait]
impl ObjectStoragePort for NoopStorage {
    async fn put(&self, _key: &str, _bytes: Vec<u8>, _content_type: &str) -> Result<(), AppError> {
        Ok(())
    }

    async fn get(&self, _key: &str) -> Result<StoredObject, AppError> {
        Err(AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, _key: &str) -> Result<(), AppError> {
        Ok(())
    }
}

struct TestServers {
    identity: MockServer,
    academic: MockServer,
    student: MockServer,
    employee: MockServer,
    admission: Option<MockServer>,
}

impl TestServers {
    async fn start(with_admission: bool) -> Self {
        let admission = if with_admission {
            Some(MockServer::start().await)
        } else {
            None
        };
        Self {
            identity: MockServer::start().await,
            academic: MockServer::start().await,
            student: MockServer::start().await,
            employee: MockServer::start().await,
            admission,
        }
    }
}

struct Harness {
    app: Router,
    audit: Arc<RecordingAudit>,
    servers: TestServers,
}

async fn make_harness(
    pool: PgPool,
    with_admission: bool,
    bulk_timeout: Duration,
) -> Result<Harness, Box<dyn std::error::Error>> {
    let servers = TestServers::start(with_admission).await;
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http, PROV_TOKEN.to_owned(), Duration::from_secs(5));
    let identity_lookup = Arc::new(HttpIdentityLookup::new(
        client.clone(),
        servers.identity.uri(),
    ));
    let admission_url = servers.admission.as_ref().map(MockServer::uri);
    let audit = Arc::new(RecordingAudit::default());
    let state = FinanceState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: bulk_timeout,
        identity: Arc::new(MapIdentity::default_set(Uuid::new_v4())),
        audit_log: audit.clone(),
        storage: Arc::new(NoopStorage),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            client.clone(),
            servers.academic.uri(),
        )),
        student_lookup: Arc::new(HttpStudentLookup::new(
            client.clone(),
            servers.student.uri(),
            identity_lookup.clone(),
        )),
        identity_lookup,
        payroll_runs: Arc::new(HttpPayrollRuns::new(client.clone(), servers.employee.uri())),
        admission_lookup: Arc::new(HttpAdmissionLookup::new(
            client.clone(),
            admission_url.clone(),
        )),
        admission_payments: Arc::new(HttpAdmissionPayments::new(client, admission_url)),
    };
    Ok(Harness {
        app: build_router(state),
        audit,
        servers,
    })
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let req = if let Some(payload) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&payload)?))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    Ok((status, parsed))
}

struct SeedIds {
    cash_account_id: Uuid,
    cash_coa_id: Uuid,
    coa_4102: Uuid,
    coa_4109: Uuid,
    coa_5101: Uuid,
    fund_ppdb: Uuid,
    fund_spp: Uuid,
    fund_bos: Uuid,
    savings_fund: Uuid,
    cat_ppdb: Uuid,
    cat_tuition_salary: Uuid,
    cat_spp_lainnya: Uuid,
    cat_bos_honor: Uuid,
}

async fn scalar_uuid(pool: &PgPool, sql: &'static str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(sql).fetch_one(pool).await
}

async fn cat_uuid(pool: &PgPool, fund_id: Uuid, code: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM transaction_categories WHERE fund_id = $1 AND code = $2")
        .bind(fund_id)
        .bind(code)
        .fetch_one(pool)
        .await
}

async fn seed_ids(pool: &PgPool) -> Result<SeedIds, Box<dyn std::error::Error>> {
    let fund_ppdb = scalar_uuid(pool, "SELECT id FROM funds WHERE code = 'PPDB'").await?;
    let fund_spp = scalar_uuid(pool, "SELECT id FROM funds WHERE code = 'SPP'").await?;
    let fund_bos = scalar_uuid(pool, "SELECT id FROM funds WHERE code = 'BOS'").await?;
    Ok(SeedIds {
        cash_account_id: scalar_uuid(
            pool,
            "SELECT id FROM cash_accounts WHERE code = 'KAS_TUNAI'",
        )
        .await?,
        cash_coa_id: scalar_uuid(pool, "SELECT id FROM accounts WHERE code = '1101'").await?,
        coa_4102: scalar_uuid(pool, "SELECT id FROM accounts WHERE code = '4102'").await?,
        coa_4109: scalar_uuid(pool, "SELECT id FROM accounts WHERE code = '4109'").await?,
        coa_5101: scalar_uuid(pool, "SELECT id FROM accounts WHERE code = '5101'").await?,
        fund_ppdb,
        fund_spp,
        fund_bos,
        savings_fund: scalar_uuid(pool, "SELECT id FROM funds WHERE code = 'TABUNGAN'").await?,
        cat_ppdb: cat_uuid(pool, fund_ppdb, "PENDAFTARAN_PPDB").await?,
        cat_tuition_salary: cat_uuid(pool, fund_spp, "GAJI_HONOR_PEGAWAI").await?,
        cat_spp_lainnya: cat_uuid(pool, fund_spp, "PEMASUKAN_LAINNYA").await?,
        cat_bos_honor: cat_uuid(pool, fund_bos, "BELANJA_HONOR_BOS").await?,
    })
}

async fn fund_opening_balance(
    app: &Router,
    cash_coa_id: Uuid,
    fund_id: Uuid,
    amount: i64,
) -> TestResult {
    let (status, body) = send_json(
        app,
        Method::POST,
        "/finance-journals/opening-balance",
        Some(ACTOR_TOKEN),
        Some(json!({
            "entryDate": "2026-11-01",
            "description": "Saldo awal pengujian",
            "lines": [{
                "accountId": cash_coa_id,
                "fundId": fund_id,
                "debit": amount,
                "credit": 0
            }]
        })),
    )
    .await?;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "opening balance failed: {body}"
    );
    Ok(())
}

fn employee_run_json(
    id: Uuid,
    year: i32,
    month: i32,
    kind: &str,
    seq: i32,
    status: &str,
    net: i64,
) -> Value {
    json!({
        "id": id,
        "year": year,
        "month": month,
        "kind": kind,
        "sequence": seq,
        "status": status,
        "note": null,
        "approvedAt": if status == "APPROVED" { Value::String("2026-11-29T10:00:00Z".to_owned()) } else { Value::Null },
        "createdAt": "2026-11-28T09:00:00Z",
        "totals": {
            "employeeCount": 20,
            "gross": net + 100_000,
            "deductions": 100_000,
            "net": net
        }
    })
}

fn admission_payment_json(id: Uuid, app_id: Uuid, amount: i64, status: &str) -> Value {
    json!({
        "paymentId": id,
        "applicationId": app_id,
        "registrationNumber": "PPDB-2026-001",
        "applicantName": "Ahmad Siswa",
        "waveName": "Gelombang 1",
        "amount": amount,
        "status": status,
        "transferDate": "2026-12-01T00:00:00Z",
        "verifiedAt": if status == "VERIFIED" { Value::String("2026-12-02T08:00:00Z".to_owned()) } else { Value::Null },
        "bankAccount": null
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn admission_queue_validation_and_posting_lifecycle(pool: PgPool) -> TestResult {
    let h = make_harness(pool.clone(), true, Duration::from_secs(60)).await?;
    let ids = seed_ids(&pool).await?;
    let adm = h.servers.admission.as_ref().ok_or("missing admission")?;
    let (p_ok, p_pend, p_zero, app_id) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let rows = json!({
        "data": [
            admission_payment_json(p_ok, app_id, 250_000, "VERIFIED"),
            admission_payment_json(p_pend, app_id, 250_000, "PENDING"),
            admission_payment_json(p_zero, app_id, 0, "VERIFIED")
        ]
    });
    Mock::given(method("GET"))
        .and(path("/admissions/internal/payments"))
        .and(wm_header("x-provisioning-token", PROV_TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(rows))
        .mount(adm)
        .await;

    let (st_lim, _) = send_json(
        &h.app,
        Method::GET,
        "/finance-integrations/admission-payments?limit=0",
        Some(ACTOR_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_lim, StatusCode::BAD_REQUEST);

    let (st_q, q_body) = send_json(
        &h.app,
        Method::GET,
        "/finance-integrations/admission-payments",
        Some(ACTOR_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_q, StatusCode::OK);
    let items = q_body["data"].as_array().ok_or("missing array")?;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["paymentId"], p_ok.to_string());
    assert_eq!(items[0]["statusMismatch"], false);

    assert_admission_bad_posts(&h.app, ids.cash_account_id, p_ok, p_pend, p_zero).await?;
    assert_admission_post_and_audit(&h, &ids, p_ok).await
}

async fn assert_admission_bad_posts(
    app: &Router,
    cash_id: Uuid,
    p_ok: Uuid,
    p_pend: Uuid,
    p_zero: Uuid,
) -> TestResult {
    for (ids_payload, code) in [
        (json!([]), "NO_ADMISSION_PAYMENT_SELECTED"),
        (json!([p_ok, p_ok]), "DUPLICATE_ADMISSION_PAYMENT"),
        (json!([p_pend]), "ADMISSION_PAYMENT_NOT_VERIFIED"),
        (json!([p_zero]), "ADMISSION_PAYMENT_NOT_POSITIVE"),
    ] {
        let (st, body) = send_json(
            app,
            Method::POST,
            "/finance-integrations/admission-payments/post",
            Some(ACTOR_TOKEN),
            Some(json!({
                "paymentIds": ids_payload,
                "cashAccountId": cash_id,
                "transactionDate": "2026-12-04"
            })),
        )
        .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], code);
    }
    let (st_404, _) = send_json(
        app,
        Method::POST,
        "/finance-integrations/admission-payments/post",
        Some(ACTOR_TOKEN),
        Some(json!({
            "paymentIds": [Uuid::new_v4()],
            "cashAccountId": cash_id,
            "transactionDate": "2026-12-04"
        })),
    )
    .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);
    Ok(())
}

async fn assert_admission_post_and_audit(h: &Harness, ids: &SeedIds, p_ok: Uuid) -> TestResult {
    let payload = json!({
        "paymentIds": [p_ok],
        "cashAccountId": ids.cash_account_id,
        "transactionDate": "2026-12-04"
    });
    let (st, body) = send_json(
        &h.app,
        Method::POST,
        "/finance-integrations/admission-payments/post",
        Some(ACTOR_TOKEN),
        Some(payload.clone()),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "post failed: {body}");
    assert_eq!(body["data"]["importedCount"], 1);
    assert_eq!(body["data"]["totalAmount"], 250_000);
    assert_admission_journal_lines(&body["data"]["entries"][0], ids, p_ok)?;
    assert_admission_audit_and_dup(h, payload).await
}

fn assert_admission_journal_lines(entry: &Value, ids: &SeedIds, p_ok: Uuid) -> TestResult {
    assert!(
        entry["entryNumber"]
            .as_str()
            .ok_or("no num")?
            .starts_with("KM-")
    );
    assert_eq!(entry["sourceType"], "ADMISSION_IMPORT");
    assert_eq!(entry["sourceRef"], format!("ADMISSION_PAYMENT:{p_ok}"));
    assert_eq!(entry["lines"][0]["accountId"], ids.cash_coa_id.to_string());
    assert_eq!(entry["lines"][0]["fundId"], ids.fund_ppdb.to_string());
    assert_eq!(entry["lines"][1]["accountId"], ids.coa_4102.to_string());
    assert_eq!(entry["lines"][1]["categoryId"], ids.cat_ppdb.to_string());
    Ok(())
}

async fn assert_admission_audit_and_dup(h: &Harness, payload: Value) -> TestResult {
    let audits = h.audit.snapshot()?;
    assert_eq!(audits.len(), 1);
    assert_eq!(audits[0].action, "finance-integrations.post");
    assert_eq!(audits[0].resource, "finance-integrations");

    let (dup_st, dup_body) = send_json(
        &h.app,
        Method::POST,
        "/finance-integrations/admission-payments/post",
        Some(ACTOR_TOKEN),
        Some(payload),
    )
    .await?;
    assert_eq!(dup_st, StatusCode::CONFLICT);
    assert_eq!(dup_body["code"], "ADMISSION_PAYMENT_ALREADY_IMPORTED");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn admission_status_mismatch_and_repost_after_reversal(pool: PgPool) -> TestResult {
    let h = make_harness(pool.clone(), true, Duration::from_secs(60)).await?;
    let ids = seed_ids(&pool).await?;
    let adm = h.servers.admission.as_ref().ok_or("missing admission")?;
    let (p_id, app_id) = (Uuid::new_v4(), Uuid::new_v4());

    let verified_guard = Mock::given(method("GET"))
        .and(path("/admissions/internal/payments"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [admission_payment_json(p_id, app_id, 200_000, "VERIFIED")]
        })))
        .mount_as_scoped(adm)
        .await;

    let (st_post, post_body) = send_json(
        &h.app,
        Method::POST,
        "/finance-integrations/admission-payments/post",
        Some(ACTOR_TOKEN),
        Some(json!({
            "paymentIds": [p_id],
            "cashAccountId": ids.cash_account_id,
            "transactionDate": "2026-12-04"
        })),
    )
    .await?;
    assert_eq!(st_post, StatusCode::CREATED);
    let journal_id = post_body["data"]["entries"][0]["id"]
        .as_str()
        .ok_or("no id")?
        .to_owned();
    drop(verified_guard);

    let rejected_guard = Mock::given(method("GET"))
        .and(path("/admissions/internal/payments"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [admission_payment_json(p_id, app_id, 200_000, "REJECTED")]
        })))
        .mount_as_scoped(adm)
        .await;
    let (st_q, q_body) = send_json(
        &h.app,
        Method::GET,
        "/finance-integrations/admission-payments",
        Some(ACTOR_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_q, StatusCode::OK);
    assert_eq!(q_body["data"][0]["importedJournalId"], journal_id);
    assert_eq!(q_body["data"][0]["statusMismatch"], true);
    drop(rejected_guard);

    let (st_rev, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/finance-journals/{journal_id}/reverse"),
        Some(ACTOR_TOKEN),
        Some(json!({ "reason": "Koreksi" })),
    )
    .await?;
    assert_eq!(st_rev, StatusCode::OK);

    Mock::given(method("GET"))
        .and(path("/admissions/internal/payments"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [admission_payment_json(p_id, app_id, 200_000, "VERIFIED")]
        })))
        .mount(adm)
        .await;
    let (st_re, re_body) = send_json(
        &h.app,
        Method::POST,
        "/finance-integrations/admission-payments/post",
        Some(ACTOR_TOKEN),
        Some(json!({
            "paymentIds": [p_id],
            "cashAccountId": ids.cash_account_id,
            "transactionDate": "2026-12-05"
        })),
    )
    .await?;
    assert_eq!(st_re, StatusCode::CREATED);
    assert_ne!(re_body["data"]["entries"][0]["id"], journal_id);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn admission_unconfigured_503_permissions_and_race(pool: PgPool) -> TestResult {
    let h_none = make_harness(pool.clone(), false, Duration::from_secs(60)).await?;
    let ids = seed_ids(&pool).await?;
    let sample_post = json!({
        "paymentIds": [Uuid::new_v4()],
        "cashAccountId": ids.cash_account_id,
        "transactionDate": "2026-12-04"
    });
    assert_eq!(
        send_json(
            &h_none.app,
            Method::GET,
            "/finance-integrations/admission-payments",
            Some(ACTOR_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(
        send_json(
            &h_none.app,
            Method::POST,
            "/finance-integrations/admission-payments/post",
            Some(ACTOR_TOKEN),
            Some(sample_post.clone())
        )
        .await?
        .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(
        send_json(
            &h_none.app,
            Method::GET,
            "/finance-integrations/admission-payments",
            Some(BILLS_ONLY_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send_json(
            &h_none.app,
            Method::POST,
            "/finance-integrations/admission-payments/post",
            Some(READ_ONLY_TOKEN),
            Some(sample_post)
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );

    let h = make_harness(pool, true, Duration::from_secs(60)).await?;
    let adm = h.servers.admission.as_ref().ok_or("missing admission")?;
    let p_race = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/admissions/internal/payments"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [admission_payment_json(p_race, Uuid::new_v4(), 150_000, "VERIFIED")]
        })))
        .mount(adm)
        .await;
    let payload = json!({
        "paymentIds": [p_race],
        "cashAccountId": ids.cash_account_id,
        "transactionDate": "2026-12-06"
    });
    let (r1, r2) = tokio::join!(
        send_json(
            &h.app,
            Method::POST,
            "/finance-integrations/admission-payments/post",
            Some(ACTOR_TOKEN),
            Some(payload.clone())
        ),
        send_json(
            &h.app,
            Method::POST,
            "/finance-integrations/admission-payments/post",
            Some(ACTOR_TOKEN),
            Some(payload)
        ),
    );
    let ((s1, b1), (s2, b2)) = (r1?, r2?);
    assert_eq!(
        [s1, s2]
            .iter()
            .filter(|&&s| s == StatusCode::CREATED)
            .count(),
        1
    );
    assert_eq!(
        [s1, s2]
            .iter()
            .filter(|&&s| s == StatusCode::CONFLICT)
            .count(),
        1
    );
    assert_eq!(
        (if s1 == StatusCode::CONFLICT { b1 } else { b2 })["code"],
        "ADMISSION_PAYMENT_ALREADY_IMPORTED"
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payroll_positive_delta_superseded_and_validations(pool: PgPool) -> TestResult {
    let h = make_harness(pool.clone(), false, Duration::from_secs(60)).await?;
    let ids = seed_ids(&pool).await?;
    fund_opening_balance(&h.app, ids.cash_coa_id, ids.fund_spp, 900_000).await?;
    fund_opening_balance(&h.app, ids.cash_coa_id, ids.fund_bos, 500_000).await?;

    let (run_orig, run_adj1, run_draft) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let g1 = Mock::given(method("GET"))
        .and(path("/payroll/internal/runs"))
        .and(wm_header("x-provisioning-token", PROV_TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                employee_run_json(run_orig, 2026, 11, "ORIGINAL", 1, "APPROVED", 1_000_000),
                employee_run_json(run_draft, 2026, 11, "ADJUSTMENT", 1, "DRAFT", 1_100_000)
            ]
        })))
        .mount_as_scoped(&h.servers.employee)
        .await;

    assert_eq!(
        send_json(
            &h.app,
            Method::GET,
            "/finance-integrations/payroll-runs?year=1999",
            Some(ACTOR_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    let (q_st, q_body) = send_json(
        &h.app,
        Method::GET,
        "/finance-integrations/payroll-runs?year=2026",
        Some(ACTOR_TOKEN),
        None,
    )
    .await?;
    assert_eq!(q_st, StatusCode::OK);
    assert_eq!(q_body["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(q_body["data"][0]["deltaNet"], 1_000_000);

    assert_payroll_validation_errors(&h.app, &ids, run_orig, run_draft).await?;

    let (s_orig, orig_body) = send_json(
        &h.app,
        Method::POST,
        "/finance-integrations/payroll-runs/post",
        Some(ACTOR_TOKEN),
        Some(json!({
            "payrollRunId": run_orig,
            "cashAccountId": ids.cash_account_id,
            "transactionDate": "2026-12-04",
            "allocations": [
                { "fundId": ids.fund_spp, "amount": 600_000 },
                { "fundId": ids.fund_bos, "amount": 400_000 }
            ]
        })),
    )
    .await?;
    assert_eq!(s_orig, StatusCode::CREATED, "orig failed: {orig_body}");
    assert!(
        orig_body["data"]["journal"]["entryNumber"]
            .as_str()
            .ok_or("num")?
            .starts_with("KK-")
    );
    assert_eq!(
        orig_body["data"]["journal"]["lines"][0]["accountId"],
        ids.coa_5101.to_string()
    );
    assert_eq!(
        orig_body["data"]["journal"]["lines"][0]["categoryId"],
        ids.cat_tuition_salary.to_string()
    );
    assert_eq!(
        orig_body["data"]["journal"]["lines"][2]["categoryId"],
        ids.cat_bos_honor.to_string()
    );
    drop(g1);

    assert_payroll_adjustment_and_superseded(&h.app, &h.servers.employee, &ids, run_orig, run_adj1)
        .await
}

async fn post_payroll(
    app: &Router,
    body: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(
        app,
        Method::POST,
        "/finance-integrations/payroll-runs/post",
        Some(ACTOR_TOKEN),
        Some(body),
    )
    .await
}

async fn assert_payroll_validation_errors(
    app: &Router,
    ids: &SeedIds,
    run_orig: Uuid,
    run_draft: Uuid,
) -> TestResult {
    let draft_res = post_payroll(
        app,
        json!({
            "payrollRunId": run_draft,
            "cashAccountId": ids.cash_account_id,
            "transactionDate": "2026-12-04",
            "allocations": [{ "fundId": ids.fund_spp, "amount": 1_100_000 }]
        }),
    )
    .await?;
    assert_eq!(draft_res.0, StatusCode::CONFLICT);
    let (st_sav, b_sav) = post_payroll(
        app,
        json!({
            "payrollRunId": run_orig,
            "cashAccountId": ids.cash_account_id,
            "transactionDate": "2026-12-04",
            "allocations": [{ "fundId": ids.savings_fund, "amount": 1_000_000 }]
        }),
    )
    .await?;
    assert_eq!(st_sav, StatusCode::CONFLICT);
    assert_eq!(b_sav["code"], "PAYROLL_USES_SAVINGS_FUND");
    assert_payroll_balance_and_alloc_errors(app, ids, run_orig).await
}

async fn assert_payroll_balance_and_alloc_errors(
    app: &Router,
    ids: &SeedIds,
    run_orig: Uuid,
) -> TestResult {
    let (st_insuff, b_insuff) = post_payroll(
        app,
        json!({
            "payrollRunId": run_orig,
            "cashAccountId": ids.cash_account_id,
            "transactionDate": "2026-12-04",
            "allocations": [{ "fundId": ids.fund_spp, "amount": 1_000_000 }]
        }),
    )
    .await?;
    assert_eq!(st_insuff, StatusCode::CONFLICT);
    assert_eq!(b_insuff["code"], "FUND_BALANCE_INSUFFICIENT");
    let half = json!({ "fundId": ids.fund_spp, "amount": 500_000 });
    let one = |amount: i64| json!([{ "fundId": ids.fund_spp, "amount": amount }]);
    for (allocations, recovery, code) in [
        (json!([]), None, "NO_PAYROLL_ALLOCATION"),
        (one(0), None, "PAYROLL_ALLOCATION_NOT_POSITIVE"),
        (json!([half, half]), None, "DUPLICATE_PAYROLL_ALLOCATION"),
        (one(900_000), None, "PAYROLL_ALLOCATION_TOTAL_MISMATCH"),
        (one(1_000_000), Some("4109"), "RECOVERY_ACCOUNT_NOT_ALLOWED"),
    ] {
        let bad = json!({ "payrollRunId": run_orig, "cashAccountId": ids.cash_account_id, "transactionDate": "2026-12-04", "allocations": allocations, "recoveryAccountCode": recovery });
        let (st, body) = post_payroll(app, bad).await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], code);
    }
    Ok(())
}

async fn assert_payroll_adjustment_and_superseded(
    app: &Router,
    employee: &MockServer,
    ids: &SeedIds,
    run_orig: Uuid,
    run_adj1: Uuid,
) -> TestResult {
    let run_zero = Uuid::new_v4();
    let _g = Mock::given(method("GET"))
        .and(path("/payroll/internal/runs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                employee_run_json(run_orig, 2026, 11, "ORIGINAL", 1, "APPROVED", 1_000_000),
                employee_run_json(run_adj1, 2026, 11, "ADJUSTMENT", 1, "APPROVED", 1_200_000),
                employee_run_json(run_zero, 2026, 12, "ORIGINAL", 1, "APPROVED", 0)
            ]
        })))
        .mount_as_scoped(employee)
        .await;

    assert_november_payroll_queue(app, run_adj1).await?;
    assert_superseded_and_zero_delta(app, ids, run_orig, run_zero).await?;
    assert_adjustment_post_and_replay(app, ids, run_adj1).await
}

async fn assert_november_payroll_queue(app: &Router, run_adj1: Uuid) -> TestResult {
    let (st_q, q_body) = send_json(
        app,
        Method::GET,
        "/finance-integrations/payroll-runs",
        Some(ACTOR_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_q, StatusCode::OK);
    let nov: Vec<_> = q_body["data"]
        .as_array()
        .ok_or("array")?
        .iter()
        .filter(|r| r["month"] == 11)
        .collect();
    assert_eq!(nov[0]["id"], run_adj1.to_string());
    assert_eq!(nov[0]["postedNet"], 1_000_000);
    assert_eq!(nov[0]["deltaNet"], 200_000);
    assert_eq!(nov[0]["superseded"], false);
    assert_eq!(nov[1]["superseded"], true);
    Ok(())
}

async fn assert_superseded_and_zero_delta(
    app: &Router,
    ids: &SeedIds,
    run_orig: Uuid,
    run_zero: Uuid,
) -> TestResult {
    let (st_sup, b_sup) = post_payroll(
        app,
        json!({
            "payrollRunId": run_orig,
            "cashAccountId": ids.cash_account_id,
            "transactionDate": "2026-12-05",
            "allocations": [{ "fundId": ids.fund_spp, "amount": 1_000_000 }]
        }),
    )
    .await?;
    assert_eq!(st_sup, StatusCode::CONFLICT);
    assert_eq!(b_sup["code"], "SUPERSEDED_PAYROLL_RUN");

    let (st_z, b_z) = post_payroll(
        app,
        json!({
            "payrollRunId": run_zero,
            "cashAccountId": ids.cash_account_id,
            "transactionDate": "2026-12-05",
            "allocations": [{ "fundId": ids.fund_spp, "amount": 1 }]
        }),
    )
    .await?;
    assert_eq!(st_z, StatusCode::BAD_REQUEST);
    assert_eq!(b_z["code"], "PAYROLL_HAS_NO_DIFFERENCE");
    Ok(())
}

async fn assert_adjustment_post_and_replay(
    app: &Router,
    ids: &SeedIds,
    run_adj1: Uuid,
) -> TestResult {
    let adj_body = json!({
        "payrollRunId": run_adj1,
        "cashAccountId": ids.cash_account_id,
        "transactionDate": "2026-12-05",
        "allocations": [{ "fundId": ids.fund_spp, "amount": 200_000 }]
    });
    let (st_ok, b_ok) = post_payroll(app, adj_body.clone()).await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    assert_eq!(b_ok["data"]["postedNetBefore"], 1_000_000);
    assert_eq!(b_ok["data"]["deltaNet"], 200_000);
    assert_eq!(b_ok["data"]["postedNetAfter"], 1_200_000);

    let (st_replay, b_replay) = post_payroll(app, adj_body).await?;
    assert_eq!(st_replay, StatusCode::CONFLICT);
    assert_eq!(b_replay["code"], "PAYROLL_RUN_ALREADY_IMPORTED");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payroll_negative_delta_default_5101_and_revenue_recovery(pool: PgPool) -> TestResult {
    let h = make_harness(pool.clone(), false, Duration::from_secs(60)).await?;
    let ids = seed_ids(&pool).await?;
    fund_opening_balance(&h.app, ids.cash_coa_id, ids.fund_spp, 1_000_000).await?;

    let (run_orig, run_neg1, run_neg2) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let g1 = Mock::given(method("GET"))
        .and(path("/payroll/internal/runs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [employee_run_json(run_orig, 2026, 11, "ORIGINAL", 1, "APPROVED", 1_000_000)]
        })))
        .mount_as_scoped(&h.servers.employee)
        .await;
    assert_eq!(
        send_json(
            &h.app,
            Method::POST,
            "/finance-integrations/payroll-runs/post",
            Some(ACTOR_TOKEN),
            Some(json!({
                "payrollRunId": run_orig,
                "cashAccountId": ids.cash_account_id,
                "transactionDate": "2026-12-04",
                "allocations": [{ "fundId": ids.fund_spp, "amount": 1_000_000 }]
            })),
        )
        .await?
        .0,
        StatusCode::CREATED
    );
    drop(g1);

    let g2 = Mock::given(method("GET"))
        .and(path("/payroll/internal/runs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                employee_run_json(run_orig, 2026, 11, "ORIGINAL", 1, "APPROVED", 1_000_000),
                employee_run_json(run_neg1, 2026, 11, "ADJUSTMENT", 1, "APPROVED", 900_000)
            ]
        })))
        .mount_as_scoped(&h.servers.employee)
        .await;
    let (st_d, b_d) = send_json(
        &h.app,
        Method::POST,
        "/finance-integrations/payroll-runs/post",
        Some(ACTOR_TOKEN),
        Some(json!({
            "payrollRunId": run_neg1,
            "cashAccountId": ids.cash_account_id,
            "transactionDate": "2026-12-05",
            "allocations": [{ "fundId": ids.fund_spp, "amount": 100_000 }]
        })),
    )
    .await?;
    assert_eq!(
        st_d,
        StatusCode::CREATED,
        "default 5101 recovery failed: {b_d}"
    );
    assert_eq!(b_d["data"]["deltaNet"], -100_000);
    assert!(
        b_d["data"]["journal"]["entryNumber"]
            .as_str()
            .ok_or("num")?
            .starts_with("KM-")
    );
    assert_eq!(
        b_d["data"]["journal"]["lines"][1]["accountId"],
        ids.coa_5101.to_string()
    );
    assert_eq!(
        b_d["data"]["journal"]["lines"][1]["categoryId"],
        ids.cat_tuition_salary.to_string()
    );
    drop(g2);

    assert_revenue_recovery_and_invalid_contra(&h, &ids, run_orig, run_neg1, run_neg2).await
}

async fn assert_revenue_recovery_and_invalid_contra(
    h: &Harness,
    ids: &SeedIds,
    run_orig: Uuid,
    run_neg1: Uuid,
    run_neg2: Uuid,
) -> TestResult {
    Mock::given(method("GET"))
        .and(path("/payroll/internal/runs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                employee_run_json(run_orig, 2026, 11, "ORIGINAL", 1, "APPROVED", 1_000_000),
                employee_run_json(run_neg1, 2026, 11, "ADJUSTMENT", 1, "APPROVED", 900_000),
                employee_run_json(run_neg2, 2026, 11, "ADJUSTMENT", 2, "APPROVED", 750_000)
            ]
        })))
        .mount(&h.servers.employee)
        .await;

    assert_invalid_recovery_contras(&h.app, ids, run_neg2).await?;
    assert_valid_revenue_recovery(h, ids, run_neg2).await
}

async fn assert_invalid_recovery_contras(
    app: &Router,
    ids: &SeedIds,
    run_neg2: Uuid,
) -> TestResult {
    let (bad, missing) = (StatusCode::BAD_REQUEST, StatusCode::NOT_FOUND);
    for (fund_id, account, status, code) in [
        (ids.fund_spp, "1201", bad, "RECOVERY_ACCOUNT_NOT_POSTABLE"),
        (ids.fund_bos, "4109", bad, "PAYROLL_FUND_HAS_NO_CATEGORY"),
        (ids.fund_spp, "9999", missing, "RECOVERY_ACCOUNT_NOT_FOUND"),
    ] {
        let (st, body) = post_payroll(
            app,
            json!({
                "payrollRunId": run_neg2,
                "cashAccountId": ids.cash_account_id,
                "transactionDate": "2026-12-06",
                "allocations": [{ "fundId": fund_id, "amount": 150_000 }],
                "recoveryAccountCode": account
            }),
        )
        .await?;
        assert_eq!(st, status);
        assert_eq!(body["code"], code);
    }
    Ok(())
}

async fn assert_valid_revenue_recovery(h: &Harness, ids: &SeedIds, run_neg2: Uuid) -> TestResult {
    let (st_ok, b_ok) = post_payroll(
        &h.app,
        json!({
            "payrollRunId": run_neg2,
            "cashAccountId": ids.cash_account_id,
            "transactionDate": "2026-12-06",
            "allocations": [{ "fundId": ids.fund_spp, "amount": 150_000 }],
            "recoveryAccountCode": "4109"
        }),
    )
    .await?;
    assert_eq!(st_ok, StatusCode::CREATED);
    assert_eq!(b_ok["data"]["deltaNet"], -150_000);
    assert_eq!(b_ok["data"]["postedNetAfter"], 750_000);
    assert_eq!(
        b_ok["data"]["journal"]["lines"][1]["accountId"],
        ids.coa_4109.to_string()
    );
    assert_eq!(
        b_ok["data"]["journal"]["lines"][1]["categoryId"],
        ids.cat_spp_lainnya.to_string()
    );
    let audits = h.audit.snapshot()?;
    let last = audits.last().ok_or("no audit")?;
    assert_eq!(
        last.metadata
            .as_ref()
            .and_then(|m| m.get("recoveryAccountCode")),
        Some(&json!("4109"))
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payroll_permissions_concurrency_race_and_bulk_timeout(pool: PgPool) -> TestResult {
    let h = make_harness(pool.clone(), false, Duration::from_secs(60)).await?;
    let ids = seed_ids(&pool).await?;
    fund_opening_balance(&h.app, ids.cash_coa_id, ids.fund_spp, 5_000_000).await?;

    assert_eq!(
        send_json(
            &h.app,
            Method::GET,
            "/finance-integrations/payroll-runs",
            Some(BILLS_ONLY_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send_json(
            &h.app,
            Method::POST,
            "/finance-integrations/payroll-runs/post",
            Some(READ_ONLY_TOKEN),
            Some(json!({
                "payrollRunId": Uuid::new_v4(),
                "cashAccountId": ids.cash_account_id,
                "transactionDate": "2026-12-04",
                "allocations": [{ "fundId": ids.fund_spp, "amount": 500_000 }]
            })),
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );

    let run_race = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/payroll/internal/runs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [employee_run_json(run_race, 2026, 12, "ORIGINAL", 1, "APPROVED", 500_000)]
        })))
        .mount(&h.servers.employee)
        .await;
    let payload = json!({
        "payrollRunId": run_race,
        "cashAccountId": ids.cash_account_id,
        "transactionDate": "2026-12-04",
        "allocations": [{ "fundId": ids.fund_spp, "amount": 500_000 }]
    });
    let (r1, r2) = tokio::join!(
        send_json(
            &h.app,
            Method::POST,
            "/finance-integrations/payroll-runs/post",
            Some(ACTOR_TOKEN),
            Some(payload.clone())
        ),
        send_json(
            &h.app,
            Method::POST,
            "/finance-integrations/payroll-runs/post",
            Some(ACTOR_TOKEN),
            Some(payload)
        ),
    );
    let ((s1, b1), (s2, b2)) = (r1?, r2?);
    assert_eq!(
        [s1, s2]
            .iter()
            .filter(|&&s| s == StatusCode::CREATED)
            .count(),
        1
    );
    assert_eq!(
        [s1, s2]
            .iter()
            .filter(|&&s| s == StatusCode::CONFLICT)
            .count(),
        1
    );
    assert_eq!(
        (if s1 == StatusCode::CONFLICT { b1 } else { b2 })["code"],
        "PAYROLL_RUN_ALREADY_IMPORTED"
    );

    assert_bulk_router_timeout(pool, &ids).await
}

async fn assert_bulk_router_timeout(pool: PgPool, ids: &SeedIds) -> TestResult {
    let h = make_harness(pool, true, Duration::from_millis(60)).await?;
    let adm = h.servers.admission.as_ref().ok_or("missing admission")?;
    let slow = ResponseTemplate::new(200)
        .set_delay(Duration::from_millis(180))
        .set_body_json(json!({ "data": [] }));
    Mock::given(method("GET"))
        .and(path("/admissions/internal/payments"))
        .respond_with(slow.clone())
        .mount(adm)
        .await;
    Mock::given(method("GET"))
        .and(path("/payroll/internal/runs"))
        .respond_with(slow)
        .mount(&h.servers.employee)
        .await;

    let adm_payload = json!({
        "paymentIds": [Uuid::new_v4()],
        "cashAccountId": ids.cash_account_id,
        "transactionDate": "2026-12-04"
    });
    let (adm_status, _) = send_json(
        &h.app,
        Method::POST,
        "/finance-integrations/admission-payments/post",
        Some(ACTOR_TOKEN),
        Some(adm_payload),
    )
    .await?;
    assert_eq!(adm_status, StatusCode::REQUEST_TIMEOUT);

    let pay_res = post_payroll(
        &h.app,
        json!({
            "payrollRunId": Uuid::new_v4(),
            "cashAccountId": ids.cash_account_id,
            "transactionDate": "2026-12-04",
            "allocations": [{ "fundId": ids.fund_spp, "amount": 100_000 }]
        }),
    )
    .await?;
    assert_eq!(pay_res.0, StatusCode::REQUEST_TIMEOUT);
    Ok(())
}

struct RefMockIds {
    ay1: Uuid,
    ay2: Uuid,
    sem1: Uuid,
    grade1: Uuid,
    class1: Uuid,
    student1: Uuid,
    user1: Uuid,
    app1: Uuid,
    wave1: Uuid,
}

async fn mount_reference_mocks(
    servers: &TestServers,
) -> Result<RefMockIds, Box<dyn std::error::Error>> {
    let ids = RefMockIds {
        ay1: Uuid::new_v4(),
        ay2: Uuid::new_v4(),
        sem1: Uuid::new_v4(),
        grade1: Uuid::new_v4(),
        class1: Uuid::new_v4(),
        student1: Uuid::new_v4(),
        user1: Uuid::new_v4(),
        app1: Uuid::new_v4(),
        wave1: Uuid::new_v4(),
    };
    mount_academic_ref_mocks(&servers.academic, &ids).await;
    mount_student_admission_ref_mocks(servers, &ids).await?;
    Ok(ids)
}

async fn mount_academic_ref_mocks(academic: &MockServer, ids: &RefMockIds) {
    let mocks = [
        (
            "/academic-years/list",
            json!({ "data": [{ "id": ids.ay1, "name": "2026/2027" }, { "id": ids.ay2, "name": "2027/2028" }] }),
        ),
        (
            "/academic-years/active",
            json!({ "data": { "id": ids.ay1, "name": "2026/2027" } }),
        ),
        (
            "/semesters/list",
            json!({ "data": [{ "id": ids.sem1, "academicYearId": ids.ay1, "typeCode": "ODD", "isActive": true, "sequence": 1 }] }),
        ),
        (
            "/grades/active",
            json!({ "data": [{ "id": ids.grade1, "level": 7, "name": "Kelas VII" }] }),
        ),
        (
            "/classrooms/list",
            json!({ "data": [{ "id": ids.class1, "code": "7A", "gradeId": ids.grade1, "academicYearId": ids.ay1, "capacity": 32 }] }),
        ),
    ];
    for (route, body) in mocks {
        Mock::given(method("GET"))
            .and(path(route))
            .and(wm_header("x-provisioning-token", PROV_TOKEN))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .mount(academic)
            .await;
    }
}

async fn mount_student_admission_ref_mocks(servers: &TestServers, ids: &RefMockIds) -> TestResult {
    let adm = servers.admission.as_ref().ok_or("missing admission")?;
    Mock::given(method("GET"))
        .and(path("/students/options"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.student1, "userId": ids.user1, "nis": "241001", "nisn": "0011223344", "status": "ACTIVE", "name": null }],
            "meta": { "total": 1, "page": 1, "limit": 20 }
        })))
        .mount(&servers.student)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "userId": ids.user1, "name": "Ahmad Fauzi" }]
        })))
        .mount(&servers.identity)
        .await;
    Mock::given(method("GET"))
        .and(path("/admissions/internal/applications"))
        .and(query_param("waveId", ids.wave1.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.app1, "userId": ids.user1, "registrationNumber": "PPDB-2026-001", "fullName": "Budi", "status": "ACCEPTED", "waveId": ids.wave1 }],
            "meta": { "total": 1, "page": 1, "limit": 20 }
        })))
        .mount(adm)
        .await;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn references_proxy_all_six_routes_and_permissions(pool: PgPool) -> TestResult {
    let h = make_harness(pool, true, Duration::from_secs(60)).await?;
    let ids = mount_reference_mocks(&h.servers).await?;

    let (st_r, b_r) = send_json(
        &h.app,
        Method::GET,
        "/finance-references/academic-years",
        Some(REPORTS_ONLY_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_r, StatusCode::OK);
    assert_eq!(b_r["data"][0]["isActive"], true);
    assert_eq!(b_r["data"][1]["isActive"], false);
    assert_eq!(
        send_json(
            &h.app,
            Method::GET,
            "/finance-references/academic-years",
            Some(BUDGETS_ONLY_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &h.app,
            Method::GET,
            "/finance-references/academic-years",
            Some(BILLS_ONLY_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send_json(
            &h.app,
            Method::GET,
            "/finance-references/semesters",
            Some(BUDGETS_ONLY_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        send_json(
            &h.app,
            Method::GET,
            "/finance-references/semesters",
            Some(REPORTS_ONLY_TOKEN),
            None
        )
        .await?
        .1["data"][0]["id"],
        ids.sem1.to_string()
    );
    assert_eq!(
        send_json(
            &h.app,
            Method::GET,
            "/finance-references/grades",
            Some(REPORTS_ONLY_TOKEN),
            None
        )
        .await?
        .1["data"][0]["level"],
        7
    );
    let (st_cls, b_cls) = send_json(
        &h.app,
        Method::GET,
        &format!(
            "/finance-references/classrooms?academicYearId={}&gradeId={}",
            ids.ay1, ids.grade1
        ),
        Some(REPORTS_ONLY_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_cls, StatusCode::OK);
    assert_eq!(b_cls["data"][0]["code"], "7A");
    let (st_stu, b_stu) = send_json(
        &h.app,
        Method::GET,
        "/finance-references/students?search=Ahmad&status=ACTIVE&limit=20",
        Some(REPORTS_ONLY_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_stu, StatusCode::OK);
    assert_eq!(b_stu["data"][0]["fullName"], "Ahmad Fauzi");
    let (st_app, b_app) = send_json(
        &h.app,
        Method::GET,
        &format!(
            "/finance-references/applicants?search=Budi&status=ACCEPTED&waveId={}&limit=15",
            ids.wave1
        ),
        Some(REPORTS_ONLY_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_app, StatusCode::OK);
    assert_eq!(b_app["data"][0]["registrationNumber"], "PPDB-2026-001");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn references_blank_queries_fail_soft_active_year_and_503_guards(pool: PgPool) -> TestResult {
    let h = make_harness(pool.clone(), true, Duration::from_secs(60)).await?;
    let adm = h.servers.admission.as_ref().ok_or("missing admission")?;
    let ay1 = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/academic-years/list"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "id": ay1, "name": "2026/2027" }] })),
        )
        .mount(&h.servers.academic)
        .await;
    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&h.servers.academic)
        .await;
    Mock::given(method("GET"))
        .and(path("/classrooms/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&h.servers.academic)
        .await;
    let nothing = json!({ "data": [], "meta": { "total": 0, "page": 1, "limit": 20 } });
    Mock::given(method("GET"))
        .and(path("/students/options"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&nothing))
        .mount(&h.servers.student)
        .await;
    Mock::given(method("GET"))
        .and(path("/admissions/internal/applications"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&nothing))
        .mount(adm)
        .await;

    let (st_ay, b_ay) = send_json(
        &h.app,
        Method::GET,
        "/finance-references/academic-years",
        Some(REPORTS_ONLY_TOKEN),
        None,
    )
    .await?;
    assert_eq!(st_ay, StatusCode::OK);
    assert_eq!(b_ay["data"][0]["isActive"], false);

    assert_eq!(
        send_json(
            &h.app,
            Method::GET,
            "/finance-references/classrooms?academicYearId=&gradeId=",
            Some(REPORTS_ONLY_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &h.app,
            Method::GET,
            "/finance-references/students?search=&status=&gradeId=&classroomId=&limit=%20",
            Some(REPORTS_ONLY_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &h.app,
            Method::GET,
            "/finance-references/applicants?search=&status=&waveId=&limit=%20",
            Some(REPORTS_ONLY_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &h.app,
            Method::GET,
            "/finance-references/students?limit=0",
            Some(REPORTS_ONLY_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        send_json(
            &h.app,
            Method::GET,
            "/finance-references/classrooms?unknown=1",
            Some(REPORTS_ONLY_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );

    let h_none = make_harness(pool, false, Duration::from_secs(60)).await?;
    Mock::given(method("GET"))
        .and(path("/grades/active"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&h_none.servers.academic)
        .await;
    assert_eq!(
        send_json(
            &h_none.app,
            Method::GET,
            "/finance-references/grades",
            Some(REPORTS_ONLY_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    assert_eq!(
        send_json(
            &h_none.app,
            Method::GET,
            "/finance-references/applicants",
            Some(REPORTS_ONLY_TOKEN),
            None
        )
        .await?
        .0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    Ok(())
}
