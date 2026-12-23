use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use finance_service::app::build_router;
use finance_service::platform::academic_lookup::{
    AcademicLookupPort, AcademicYearRef, ClassroomListQuery, ClassroomRef, GradeRef, SemesterRef,
};
use finance_service::platform::admission_lookup::HttpAdmissionLookup;
use finance_service::platform::admission_payments::HttpAdmissionPayments;
use finance_service::platform::identity_lookup::{
    IdentityLookupPort, PersonProfileRef, SchoolProfileRef,
};
use finance_service::platform::payroll_runs::HttpPayrollRuns;
use finance_service::platform::student_lookup::{
    EnrollmentSearchQuery, StudentEnrollmentRef, StudentLookupPort, StudentLookupRef, StudentRef,
    StudentSearchQuery, StudentStatusFilter,
};
use finance_service::shared::proof_upload::MAX_PROOF_BYTES;
use finance_service::state::FinanceState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::pagination::NormalizedPagination;
use platform_core::service_client::{Page, ServiceClient};
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct MapIdentity {
    tokens: HashMap<String, Identity>,
}

impl MapIdentity {
    fn with_entries(entries: Vec<(String, Identity)>) -> Self {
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
        let guard = self.entries.lock().map_err(|_| "audit mutex poisoned")?;
        Ok(guard.clone())
    }
}

#[async_trait]
impl AuditLogClient for RecordingAudit {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        let mut guard = self
            .entries
            .lock()
            .map_err(|_| AppError::internal("audit mutex poisoned"))?;
        guard.push(entry);
        Ok(())
    }
}

#[derive(Default)]
struct MemoryStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
    deleted_keys: Mutex<Vec<String>>,
    on_put_delete_cash_account: Mutex<Option<(PgPool, Uuid)>>,
}

impl MemoryStorage {
    fn keys(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let guard = self.objects.lock().map_err(|_| "storage mutex poisoned")?;
        Ok(guard.keys().cloned().collect())
    }

    fn deleted(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let guard = self
            .deleted_keys
            .lock()
            .map_err(|_| "deleted mutex poisoned")?;
        Ok(guard.clone())
    }

    fn arm_delete_cash_account_on_next_put(
        &self,
        pool: PgPool,
        cash_account_id: Uuid,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut guard = self
            .on_put_delete_cash_account
            .lock()
            .map_err(|_| "hook mutex poisoned")?;
        *guard = Some((pool, cash_account_id));
        Ok(())
    }
}

#[async_trait]
impl ObjectStoragePort for MemoryStorage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        {
            let mut guard = self
                .objects
                .lock()
                .map_err(|_| AppError::internal("storage mutex poisoned"))?;
            guard.insert(
                key.to_owned(),
                StoredObject {
                    bytes,
                    content_type: content_type.to_owned(),
                },
            );
        }
        let maybe_hook = {
            let mut guard = self
                .on_put_delete_cash_account
                .lock()
                .map_err(|_| AppError::internal("hook mutex poisoned"))?;
            guard.take()
        };
        if let Some((pool, cash_account_id)) = maybe_hook {
            sqlx::query("DELETE FROM cash_accounts WHERE id = $1")
                .bind(cash_account_id)
                .execute(&pool)
                .await?;
        }
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<StoredObject, AppError> {
        let guard = self
            .objects
            .lock()
            .map_err(|_| AppError::internal("storage mutex poisoned"))?;
        guard
            .get(key)
            .cloned()
            .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        {
            let mut guard = self
                .objects
                .lock()
                .map_err(|_| AppError::internal("storage mutex poisoned"))?;
            guard.remove(key);
        }
        let mut deleted = self
            .deleted_keys
            .lock()
            .map_err(|_| AppError::internal("deleted mutex poisoned"))?;
        deleted.push(key.to_owned());
        Ok(())
    }
}

struct StubAcademicLookup;

#[async_trait]
impl AcademicLookupPort for StubAcademicLookup {
    async fn active_academic_year(&self) -> Result<Option<AcademicYearRef>, AppError> {
        Ok(None)
    }

    async fn list_academic_years(&self) -> Result<Vec<AcademicYearRef>, AppError> {
        Ok(Vec::new())
    }

    async fn list_semesters(&self) -> Result<Vec<SemesterRef>, AppError> {
        Ok(Vec::new())
    }

    async fn list_grades(&self) -> Result<Vec<GradeRef>, AppError> {
        Ok(Vec::new())
    }

    async fn list_classrooms(
        &self,
        _query: &ClassroomListQuery,
    ) -> Result<Vec<ClassroomRef>, AppError> {
        Ok(Vec::new())
    }
}

enum FakeSchoolProfileMode {
    Some(SchoolProfileRef),
    Failing,
}

struct FakeIdentityLookup {
    mode: FakeSchoolProfileMode,
}

#[async_trait]
impl IdentityLookupPort for FakeIdentityLookup {
    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError> {
        match &self.mode {
            FakeSchoolProfileMode::Some(profile) => Ok(Some(profile.clone())),
            FakeSchoolProfileMode::Failing => {
                Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
            }
        }
    }

    async fn resolve_profiles(
        &self,
        _user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, PersonProfileRef>, AppError> {
        Ok(HashMap::new())
    }
}

struct FakeStudentLookup {
    students: Vec<StudentLookupRef>,
    fail_reads: Arc<AtomicBool>,
}

#[async_trait]
impl StudentLookupPort for FakeStudentLookup {
    async fn search_students(
        &self,
        query: &StudentSearchQuery,
    ) -> Result<Vec<StudentLookupRef>, AppError> {
        if self.fail_reads.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        let needle = query.search.as_deref().map(str::to_ascii_lowercase);
        Ok(self
            .students
            .iter()
            .filter(|s| {
                needle.as_ref().is_none_or(|n| {
                    s.nis.to_ascii_lowercase().contains(n)
                        || s.full_name
                            .as_deref()
                            .unwrap_or("")
                            .to_ascii_lowercase()
                            .contains(n)
                })
            })
            .cloned()
            .collect())
    }

    async fn list_students(
        &self,
        _query: &StudentSearchQuery,
        _page: NormalizedPagination,
    ) -> Result<Page<StudentLookupRef>, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }

    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        if self.fail_reads.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self
            .students
            .iter()
            .find(|s| s.user_id == user_id)
            .map(|s| s.id))
    }

    async fn list_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        if self.fail_reads.load(Ordering::SeqCst) {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self
            .students
            .iter()
            .filter(|s| ids.contains(&s.id))
            .map(|s| StudentRef {
                id: s.id,
                user_id: s.user_id,
                nis: s.nis.clone(),
                full_name: s.full_name.clone(),
            })
            .collect())
    }

    async fn search_enrollments(
        &self,
        _query: &EnrollmentSearchQuery,
    ) -> Result<Vec<StudentEnrollmentRef>, AppError> {
        Ok(Vec::new())
    }
}

fn identity_with_perms(user_id: Uuid, perms: &[&str]) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        username: format!("user-{user_id}@mts241.sch.id"),
        session_id: Uuid::new_v4().to_string(),
        roles: Vec::new(),
        permissions: perms.iter().map(|p| (*p).to_owned()).collect(),
    }
}

fn make_student(user_id: Uuid, nis: &str, name: &str) -> StudentLookupRef {
    StudentLookupRef {
        id: Uuid::new_v4(),
        user_id,
        nis: nis.to_owned(),
        nisn: format!("00{nis}"),
        full_name: Some(name.to_owned()),
        status: StudentStatusFilter::Active,
        grade_id: None,
        grade_name: None,
    }
}

struct TestActors {
    staff: Uuid,
    approver: Uuid,
    student_a: Uuid,
    student_b: Uuid,
}

fn build_identity_map(actors: &TestActors) -> Arc<dyn IdentityPort> {
    let staff_perms = [
        "finance-accounts.read",
        "finance-accounts.manage",
        "finance-bills.read",
        "finance-bills.create",
        "finance-bills.void",
        "finance-payments.read",
        "finance-payments.create",
        "finance-payments.void",
        "finance-savings.read",
        "finance-savings.transact",
        "finance-savings.void",
        "finance-transactions.read",
        "finance-transactions.create",
        "finance-transactions.void",
    ];
    let approver_perms = [
        "finance-payments.read",
        "finance-transactions.read",
        "finance-transactions.approve",
    ];
    let reader_only = ["finance-payments.read"];
    Arc::new(MapIdentity::with_entries(vec![
        (
            "staff".to_owned(),
            identity_with_perms(actors.staff, &staff_perms),
        ),
        (
            "approver".to_owned(),
            identity_with_perms(actors.approver, &approver_perms),
        ),
        (
            "reader-only".to_owned(),
            identity_with_perms(actors.staff, &reader_only),
        ),
        (
            "no-perms".to_owned(),
            identity_with_perms(actors.staff, &[]),
        ),
        (
            "student-a".to_owned(),
            identity_with_perms(actors.student_a, &["finance-bills.read-own"]),
        ),
        (
            "student-b".to_owned(),
            identity_with_perms(actors.student_b, &["finance-bills.read-own"]),
        ),
    ]))
}

struct TestCtx {
    app: axum::Router,
    audit: Arc<RecordingAudit>,
    storage: Arc<MemoryStorage>,
    fail_student_reads: Arc<AtomicBool>,
    actors: TestActors,
}

fn build_ctx(
    pool: PgPool,
    school_mode: FakeSchoolProfileMode,
) -> Result<TestCtx, Box<dyn std::error::Error>> {
    let actors = TestActors {
        staff: Uuid::new_v4(),
        approver: Uuid::new_v4(),
        student_a: Uuid::new_v4(),
        student_b: Uuid::new_v4(),
    };
    let students = vec![
        make_student(actors.student_a, "241001", "Ahmad Fauzi"),
        make_student(actors.student_b, "241002", "Siti Rahma"),
    ];
    let audit = Arc::new(RecordingAudit::default());
    let storage = Arc::new(MemoryStorage::default());
    let fail_student_reads = Arc::new(AtomicBool::new(false));
    let http = ServiceClient::build_http_client()?;
    let svc = ServiceClient::new(http, "test-token".to_owned(), Duration::from_secs(2));
    let state = FinanceState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: build_identity_map(&actors),
        audit_log: audit.clone(),
        storage: storage.clone(),
        academic_lookup: Arc::new(StubAcademicLookup),
        student_lookup: Arc::new(FakeStudentLookup {
            students,
            fail_reads: fail_student_reads.clone(),
        }),
        identity_lookup: Arc::new(FakeIdentityLookup { mode: school_mode }),
        payroll_runs: Arc::new(HttpPayrollRuns::new(svc.clone(), "http://127.0.0.1:1")),
        admission_lookup: Arc::new(HttpAdmissionLookup::new(svc.clone(), None)),
        admission_payments: Arc::new(HttpAdmissionPayments::new(svc, None)),
    };
    Ok(TestCtx {
        app: build_router(state),
        audit,
        storage,
        fail_student_reads,
        actors,
    })
}

fn default_school() -> FakeSchoolProfileMode {
    FakeSchoolProfileMode::Some(SchoolProfileRef {
        name: "MTs Persis 241 Test".to_owned(),
        email: Some("info@mts241.sch.id".to_owned()),
        phone: Some("022-123456".to_owned()),
        nsm: Some("121232040001".to_owned()),
        npsn: Some("20200001".to_owned()),
        address: Some("Jl. Raya Bandung".to_owned()),
    })
}

async fn send_json(
    app: &axum::Router,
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
            .body(Body::from(payload.to_string()))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, val))
}

async fn send_raw(
    app: &axum::Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
) -> Result<(StatusCode, axum::http::HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let resp = app.clone().oneshot(builder.body(Body::empty())?).await?;
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?.to_vec();
    Ok((status, headers, bytes))
}

fn push_text_part(buf: &mut Vec<u8>, boundary: &str, name: &str, value: &str) {
    buf.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
        )
        .as_bytes(),
    );
}

async fn send_transfer_confirmation_multipart(
    app: &axum::Router,
    token: &str,
    fields: &[(&str, &str)],
    file: Option<(&str, &[u8])>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "----FinanceTransferBoundary8";
    let mut payload = Vec::new();
    for (name, val) in fields {
        push_text_part(&mut payload, boundary, name, val);
    }
    if let Some((filename, file_bytes)) = file {
        payload.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            )
            .as_bytes(),
        );
        payload.extend_from_slice(file_bytes);
        payload.extend_from_slice(b"\r\n");
    }
    payload.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    let req = Request::builder()
        .method(Method::POST)
        .uri("/me/finance/transfer-confirmations")
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(payload))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, val))
}

async fn send_put_payment_proof(
    app: &axum::Router,
    payment_id: Uuid,
    token: &str,
    filename: &str,
    file_bytes: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "----FinancePaymentProofBoundary8";
    let mut payload = Vec::new();
    payload.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
        )
        .as_bytes(),
    );
    payload.extend_from_slice(file_bytes);
    payload.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    let req = Request::builder()
        .method(Method::PUT)
        .uri(format!("/finance-payments/{payment_id}/proof"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(payload))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, val))
}

async fn create_bank_account(
    app: &axum::Router,
    code: &str,
    name: &str,
    is_default: bool,
    is_active: bool,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (st, body) = send_json(
        app,
        Method::POST,
        "/finance-cash-accounts",
        Some("staff"),
        Some(json!({
            "code": code,
            "name": name,
            "type": "BANK",
            "bankName": "BSI",
            "accountNumber": "7001234567",
            "accountHolder": "MTs Persis 241",
            "isDefault": is_default,
            "isActive": is_active,
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "create bank failed: {body}");
    Ok(body["data"]["id"].as_str().ok_or("bank id")?.parse()?)
}

async fn fetch_seeded_cash_id(pool: &PgPool) -> Result<Uuid, Box<dyn std::error::Error>> {
    Ok(
        sqlx::query_scalar("SELECT id FROM cash_accounts WHERE code = 'KAS_TUNAI'")
            .fetch_one(pool)
            .await?,
    )
}

async fn fetch_fee_type_id(pool: &PgPool, code: &str) -> Result<Uuid, Box<dyn std::error::Error>> {
    Ok(
        sqlx::query_scalar("SELECT id FROM fee_types WHERE code = $1")
            .bind(code)
            .fetch_one(pool)
            .await?,
    )
}

async fn fetch_inflow_fund_and_category(
    pool: &PgPool,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    Ok(sqlx::query_as(
        "SELECT f.id, tc.id FROM funds f \
         JOIN transaction_categories tc ON tc.fund_id = f.id \
         WHERE f.code = 'INFAQ' AND tc.code = 'PENERIMAAN_INFAQ'",
    )
    .fetch_one(pool)
    .await?)
}

async fn issue_student_bill(
    app: &axum::Router,
    payer_user_id: Uuid,
    fee_type_id: Uuid,
    amount: i64,
    issue_date: &str,
    period: Option<(i32, i32)>,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let (st, body) = send_json(
        app,
        Method::POST,
        "/finance-bills",
        Some("staff"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": payer_user_id,
            "feeTypeId": fee_type_id,
            "academicYearId": Uuid::new_v4(),
            "periodYear": period.map(|p| p.0),
            "periodMonth": period.map(|p| p.1),
            "issueDate": issue_date,
            "amount": amount,
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "issue bill failed: {body}");
    let bill_id: Uuid = body["data"]["id"].as_str().ok_or("bill id")?.parse()?;
    let item_id: Uuid = body["data"]["items"][0]["id"]
        .as_str()
        .ok_or("item id")?
        .parse()?;
    Ok((bill_id, item_id))
}

async fn post_payment(
    app: &axum::Router,
    payer_user_id: Uuid,
    cash_id: Uuid,
    method: &str,
    date: &str,
    bill_item: (Uuid, Uuid),
    amount: i64,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (st, body) = send_json(
        app,
        Method::POST,
        "/finance-payments",
        Some("staff"),
        Some(json!({
            "payerUserId": payer_user_id,
            "paymentDate": date,
            "cashAccountId": cash_id,
            "paymentMethod": method,
            "allocations": [{ "billId": bill_item.0, "billItemId": bill_item.1, "amount": amount }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "post payment failed: {body}");
    Ok(body["data"]["id"].as_str().ok_or("payment id")?.parse()?)
}

async fn post_savings_deposit(
    app: &axum::Router,
    user_id: Uuid,
    cash_id: Uuid,
    date: &str,
    amount: i64,
    is_opening: bool,
    note: Option<&str>,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (st, body) = send_json(
        app,
        Method::POST,
        "/finance-savings/deposit",
        Some("staff"),
        Some(json!({
            "userId": user_id,
            "transactionDate": date,
            "cashAccountId": cash_id,
            "amount": amount,
            "isOpeningBalance": is_opening,
            "note": note,
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "savings deposit failed: {body}");
    Ok(body["data"]["id"].as_str().ok_or("savings id")?.parse()?)
}

async fn post_cash_inflow(
    app: &axum::Router,
    cash_id: Uuid,
    fund_cat: (Uuid, Uuid),
    date: &str,
    amount: i64,
    description: &str,
    counterparty: Option<&str>,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (st, body) = send_json(
        app,
        Method::POST,
        "/finance-transactions",
        Some("staff"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": date,
            "cashAccountId": cash_id,
            "fundId": fund_cat.0,
            "categoryId": fund_cat.1,
            "amount": amount,
            "description": description,
            "counterparty": counterparty,
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "cash inflow failed: {body}");
    Ok(body["data"]["id"].as_str().ok_or("cash tx id")?.parse()?)
}

struct CashTriple {
    payment: Uuid,
    savings: Uuid,
    inflow: Uuid,
}

async fn seed_cash_triple(
    pool: &PgPool,
    ctx: &TestCtx,
    date: &str,
    period_month: i32,
) -> Result<CashTriple, Box<dyn std::error::Error>> {
    let cash_id = fetch_seeded_cash_id(pool).await?;
    let spp_id = fetch_fee_type_id(pool, "SPP_BULANAN").await?;
    let fund_cat = fetch_inflow_fund_and_category(pool).await?;
    let bill_item = issue_student_bill(
        &ctx.app,
        ctx.actors.student_a,
        spp_id,
        150_000,
        date,
        Some((2026, period_month)),
    )
    .await?;
    let payment = post_payment(
        &ctx.app,
        ctx.actors.student_a,
        cash_id,
        "CASH",
        date,
        bill_item,
        150_000,
    )
    .await?;
    let savings = post_savings_deposit(
        &ctx.app,
        ctx.actors.student_a,
        cash_id,
        date,
        75_000,
        false,
        Some("Setoran mingguan"),
    )
    .await?;
    let inflow = post_cash_inflow(
        &ctx.app,
        cash_id,
        fund_cat,
        date,
        50_000,
        "Infaq Jumat",
        Some("Donatur A"),
    )
    .await?;
    Ok(CashTriple {
        payment,
        savings,
        inflow,
    })
}

async fn submit_sample_confirmation(
    app: &axum::Router,
    token: &str,
    bank_id: Uuid,
    bill_id: Uuid,
    item_id: Uuid,
    amount: i64,
    bytes: &[u8],
) -> Result<Value, Box<dyn std::error::Error>> {
    let items_json = json!([{
        "billId": bill_id,
        "billItemId": item_id,
        "amount": amount,
    }])
    .to_string();
    let bank_str = bank_id.to_string();
    let (st, body) = send_transfer_confirmation_multipart(
        app,
        token,
        &[
            ("targetCashAccountId", &bank_str),
            ("transferDate", "2026-12-07"),
            ("items", &items_json),
            ("note", "Transfer via m-banking"),
        ],
        Some(("bukti-transfer.png", bytes)),
    )
    .await?;
    assert_eq!(
        st,
        StatusCode::CREATED,
        "create confirmation failed: {body}"
    );
    Ok(body["data"].clone())
}

#[sqlx::test(migrations = "./migrations")]
async fn me_bank_accounts_returns_only_active_bank_accounts_and_enforces_permission(
    pool: PgPool,
) -> TestResult {
    let ctx = build_ctx(pool, default_school())?;
    let _z = create_bank_account(&ctx.app, "BANK_Z", "Bank Z Syariah", false, true).await?;
    let _a = create_bank_account(&ctx.app, "BANK_A", "Bank A Utama", true, true).await?;
    let _b = create_bank_account(&ctx.app, "BANK_B", "Bank B Syariah", false, true).await?;
    let _inactive =
        create_bank_account(&ctx.app, "BANK_OFF", "Bank Nonaktif", false, false).await?;

    let (unauth, _) = send_json(
        &ctx.app,
        Method::GET,
        "/me/finance/bank-accounts",
        None,
        None,
    )
    .await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);
    let (forbid, _) = send_json(
        &ctx.app,
        Method::GET,
        "/me/finance/bank-accounts",
        Some("no-perms"),
        None,
    )
    .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);

    let (st, body) = send_json(
        &ctx.app,
        Method::GET,
        "/me/finance/bank-accounts",
        Some("student-a"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "bank accounts: {body}");
    let arr = body["data"].as_array().ok_or("bank array")?;
    assert_eq!(arr.len(), 3);
    assert_eq!(arr[0]["code"], "BANK_A");
    assert_eq!(arr[0]["isDefault"], true);
    assert_eq!(arr[1]["code"], "BANK_B");
    assert_eq!(arr[2]["code"], "BANK_Z");
    assert_eq!(arr[0]["bankName"], "BSI");
    assert_eq!(arr[0]["accountNumber"], "7001234567");
    assert_eq!(arr[0]["accountHolder"], "MTs Persis 241");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn me_transfer_confirmation_validation_413_idor_and_s3_cleanup(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school())?;
    let cash_id = fetch_seeded_cash_id(&pool).await?;
    let bank_id = create_bank_account(&ctx.app, "BANK_BSI", "Bank BSI", true, true).await?;
    let disposable_bank =
        create_bank_account(&ctx.app, "BANK_TMP", "Bank Temp", false, true).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    let (bill_a, item_a) = issue_student_bill(
        &ctx.app,
        ctx.actors.student_a,
        spp_id,
        150_000,
        "2026-12-01",
        Some((2026, 12)),
    )
    .await?;
    let (bill_b, item_b) = issue_student_bill(
        &ctx.app,
        ctx.actors.student_b,
        spp_id,
        150_000,
        "2026-12-01",
        Some((2026, 12)),
    )
    .await?;

    let valid_png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    let items_a = json!([{"billId": bill_a, "billItemId": item_a, "amount": 150_000}]).to_string();
    let items_b = json!([{"billId": bill_b, "billItemId": item_b, "amount": 150_000}]).to_string();
    let items_over =
        json!([{"billId": bill_a, "billItemId": item_a, "amount": 200_000}]).to_string();
    let bank_s = bank_id.to_string();
    let cash_s = cash_id.to_string();

    let (st_cash, _) = send_transfer_confirmation_multipart(
        &ctx.app,
        "student-a",
        &[
            ("targetCashAccountId", &cash_s),
            ("transferDate", "2026-12-07"),
            ("items", &items_a),
        ],
        Some(("proof.png", &valid_png)),
    )
    .await?;
    assert_eq!(st_cash, StatusCode::BAD_REQUEST);

    let (st_foreign, _) = send_transfer_confirmation_multipart(
        &ctx.app,
        "student-a",
        &[
            ("targetCashAccountId", &bank_s),
            ("transferDate", "2026-12-07"),
            ("items", &items_b),
        ],
        Some(("proof.png", &valid_png)),
    )
    .await?;
    assert_eq!(st_foreign, StatusCode::NOT_FOUND);

    let (st_over, _) = send_transfer_confirmation_multipart(
        &ctx.app,
        "student-a",
        &[
            ("targetCashAccountId", &bank_s),
            ("transferDate", "2026-12-07"),
            ("items", &items_over),
        ],
        Some(("proof.png", &valid_png)),
    )
    .await?;
    assert_eq!(st_over, StatusCode::CONFLICT);

    let mut oversized = b"%PDF-1.7\n".to_vec();
    oversized.resize(MAX_PROOF_BYTES + 1, b'A');
    let (st_big, _) = send_transfer_confirmation_multipart(
        &ctx.app,
        "student-a",
        &[
            ("targetCashAccountId", &bank_s),
            ("transferDate", "2026-12-07"),
            ("items", &items_a),
        ],
        Some(("huge.pdf", &oversized)),
    )
    .await?;
    assert_eq!(st_big, StatusCode::PAYLOAD_TOO_LARGE);

    let (st_bad_magic, body_magic) = send_transfer_confirmation_multipart(
        &ctx.app,
        "student-a",
        &[
            ("targetCashAccountId", &bank_s),
            ("transferDate", "2026-12-07"),
            ("items", &items_a),
        ],
        Some(("bad.webp", b"RIFF\x24\x00\x00\x00WEBPVP8 ")),
    )
    .await?;
    assert_eq!(st_bad_magic, StatusCode::BAD_REQUEST);
    assert_eq!(body_magic["code"], "INVALID_FILE_TYPE");

    let disp_s = disposable_bank.to_string();
    ctx.storage
        .arm_delete_cash_account_on_next_put(pool.clone(), disposable_bank)?;
    let (st_db_fail, _) = send_transfer_confirmation_multipart(
        &ctx.app,
        "student-a",
        &[
            ("targetCashAccountId", &disp_s),
            ("transferDate", "2026-12-07"),
            ("items", &items_a),
        ],
        Some(("cleanup.png", &valid_png)),
    )
    .await?;
    assert!(!st_db_fail.is_success());
    assert_eq!(ctx.storage.keys()?, Vec::<String>::new());
    assert_eq!(ctx.storage.deleted()?.len(), 1);

    let created = submit_sample_confirmation(
        &ctx.app,
        "student-a",
        bank_id,
        bill_a,
        item_a,
        150_000,
        &valid_png,
    )
    .await?;
    let conf_id: Uuid = created["id"].as_str().ok_or("conf id")?.parse()?;
    assert!(
        created["confirmationNumber"]
            .as_str()
            .is_some_and(|s| s.starts_with("TRF-202612-"))
    );
    assert_eq!(created["status"], "PENDING");
    assert_eq!(created["amount"], 150_000);
    assert_eq!(created["transferDate"], "2026-12-07");

    let (list_st, list_body) = send_json(
        &ctx.app,
        Method::GET,
        "/me/finance/transfer-confirmations?status=PENDING",
        Some("student-a"),
        None,
    )
    .await?;
    assert_eq!(list_st, StatusCode::OK);
    assert_eq!(list_body["meta"]["total"], 1);

    let (other_list_st, other_list) = send_json(
        &ctx.app,
        Method::GET,
        "/me/finance/transfer-confirmations",
        Some("student-b"),
        None,
    )
    .await?;
    assert_eq!(other_list_st, StatusCode::OK);
    assert_eq!(other_list["meta"]["total"], 0);

    let (own_st, own_headers, own_bytes) = send_raw(
        &ctx.app,
        Method::GET,
        &format!("/me/finance/transfer-confirmations/{conf_id}/proof"),
        Some("student-a"),
    )
    .await?;
    assert_eq!(own_st, StatusCode::OK);
    assert_eq!(own_bytes, valid_png);
    assert_eq!(
        own_headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("image/png")
    );
    assert_eq!(
        own_headers
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        own_headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );

    let (idor_st, _, _) = send_raw(
        &ctx.app,
        Method::GET,
        &format!("/me/finance/transfer-confirmations/{conf_id}/proof"),
        Some("student-b"),
    )
    .await?;
    assert_eq!(idor_st, StatusCode::NOT_FOUND);

    let audit_actions: Vec<String> = ctx
        .audit
        .snapshot()?
        .into_iter()
        .map(|e| e.action)
        .collect();
    assert!(
        audit_actions
            .iter()
            .any(|a| a == "finance-transfer-confirmations.create")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn admin_approve_overrides_reject_permissions_and_shared_proof_refcount(
    pool: PgPool,
) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school())?;
    let bank1 = create_bank_account(&ctx.app, "BANK_1", "Bank Satu", true, true).await?;
    let bank2 = create_bank_account(&ctx.app, "BANK_2", "Bank Dua", false, true).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    let (bill1, item1) = issue_student_bill(
        &ctx.app,
        ctx.actors.student_a,
        spp_id,
        150_000,
        "2026-12-01",
        Some((2026, 11)),
    )
    .await?;
    let (bill2, item2) = issue_student_bill(
        &ctx.app,
        ctx.actors.student_a,
        spp_id,
        200_000,
        "2026-12-01",
        Some((2026, 12)),
    )
    .await?;

    let orig_pdf = b"%PDF-1.7\noriginal-transfer-proof".to_vec();
    let conf1 = submit_sample_confirmation(
        &ctx.app,
        "student-a",
        bank1,
        bill1,
        item1,
        150_000,
        &orig_pdf,
    )
    .await?;
    let conf2 = submit_sample_confirmation(
        &ctx.app,
        "student-a",
        bank1,
        bill2,
        item2,
        200_000,
        &orig_pdf,
    )
    .await?;
    let conf1_id: Uuid = conf1["id"].as_str().ok_or("conf1 id")?.parse()?;
    let conf2_id: Uuid = conf2["id"].as_str().ok_or("conf2 id")?.parse()?;
    let orig_proof_id: Uuid = conf1["proofFileId"].as_str().ok_or("proof id")?.parse()?;

    let (list_st, list_body) = send_json(
        &ctx.app,
        Method::GET,
        &format!(
            "/finance-payments/transfer-confirmations?status=PENDING&targetCashAccountId={bank1}&search=Ahmad"
        ),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(list_st, StatusCode::OK, "admin list: {list_body}");
    assert_eq!(list_body["meta"]["total"], 2);

    let (proof_st, _, proof_bytes) = send_raw(
        &ctx.app,
        Method::GET,
        &format!("/finance-payments/transfer-confirmations/{conf1_id}/proof"),
        Some("staff"),
    )
    .await?;
    assert_eq!(proof_st, StatusCode::OK);
    assert_eq!(proof_bytes, orig_pdf);

    let (forbid_approve, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/transfer-confirmations/{conf1_id}/approve"),
        Some("reader-only"),
        Some(json!({})),
    )
    .await?;
    assert_eq!(forbid_approve, StatusCode::FORBIDDEN);

    let (app_st, app_body) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/transfer-confirmations/{conf1_id}/approve"),
        Some("staff"),
        Some(json!({
            "cashAccountId": bank2,
            "paymentDate": "2026-12-08",
            "allocations": [{ "billId": bill1, "billItemId": item1, "amount": 120_000 }],
            "note": "Koreksi nominal sesuai mutasi bank",
        })),
    )
    .await?;
    assert_eq!(app_st, StatusCode::OK, "approve failed: {app_body}");
    assert_eq!(app_body["data"]["status"], "APPROVED");
    let payment_id: Uuid = app_body["data"]["studentPaymentId"]
        .as_str()
        .ok_or("studentPaymentId")?
        .parse()?;
    assert!(
        app_body["data"]["studentPaymentReceiptNumber"]
            .as_str()
            .is_some_and(|s| s.starts_with("KWT-"))
    );

    let (pay_st, pay_body) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/finance-payments/{payment_id}"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(pay_st, StatusCode::OK);
    assert_eq!(pay_body["data"]["totalAmount"], 120_000);
    assert_eq!(pay_body["data"]["cashAccountId"], bank2.to_string());
    assert_eq!(pay_body["data"]["paymentDate"], "2026-12-08");
    assert_eq!(pay_body["data"]["paymentMethod"], "TRANSFER");
    assert_eq!(pay_body["data"]["proofFileId"], orig_proof_id.to_string());

    let replacement_pdf = b"%PDF-1.7\nreplaced-payment-proof".to_vec();
    let (rep_st, rep_body) = send_put_payment_proof(
        &ctx.app,
        payment_id,
        "staff",
        "replacement.pdf",
        &replacement_pdf,
    )
    .await?;
    assert_eq!(rep_st, StatusCode::OK, "replace proof: {rep_body}");
    assert_ne!(rep_body["data"]["proofFileId"], orig_proof_id.to_string());

    let orig_exists: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM finance_proof_files WHERE id = $1)")
            .bind(orig_proof_id)
            .fetch_one(&pool)
            .await?;
    assert!(orig_exists);
    let (still_ok, _, still_bytes) = send_raw(
        &ctx.app,
        Method::GET,
        &format!("/finance-payments/transfer-confirmations/{conf1_id}/proof"),
        Some("staff"),
    )
    .await?;
    assert_eq!(still_ok, StatusCode::OK);
    assert_eq!(still_bytes, orig_pdf);

    let (blank_rej, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/transfer-confirmations/{conf2_id}/reject"),
        Some("staff"),
        Some(json!({ "rejectionReason": "   " })),
    )
    .await?;
    assert_eq!(blank_rej, StatusCode::BAD_REQUEST);

    let (rej_st, rej_body) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/transfer-confirmations/{conf2_id}/reject"),
        Some("staff"),
        Some(json!({ "rejectionReason": "Mutasi tidak ditemukan" })),
    )
    .await?;
    assert_eq!(rej_st, StatusCode::OK, "reject: {rej_body}");
    assert_eq!(rej_body["data"]["status"], "REJECTED");
    assert_eq!(
        rej_body["data"]["rejectionReason"],
        "Mutasi tidak ditemukan"
    );

    let (re_approve, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/transfer-confirmations/{conf2_id}/approve"),
        Some("staff"),
        Some(json!({})),
    )
    .await?;
    assert_eq!(re_approve, StatusCode::CONFLICT);

    let audits = ctx.audit.snapshot()?;
    let approve_audit = audits
        .iter()
        .find(|e| e.action == "finance-transfer-confirmations.approve")
        .ok_or("missing approve audit")?;
    let meta = approve_audit
        .metadata
        .as_ref()
        .ok_or("missing audit metadata")?;
    assert_eq!(meta["claimedAmount"], 150_000);
    assert_eq!(meta["postedAmount"], 120_000);
    assert!(
        audits
            .iter()
            .any(|e| e.action == "finance-transfer-confirmations.reject")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn transfer_confirmation_concurrent_double_approve_race(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school())?;
    let bank_id = create_bank_account(&ctx.app, "BANK_RACE", "Bank Race", true, true).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    let (bill_id, item_id) = issue_student_bill(
        &ctx.app,
        ctx.actors.student_a,
        spp_id,
        150_000,
        "2026-12-01",
        Some((2026, 12)),
    )
    .await?;
    let conf = submit_sample_confirmation(
        &ctx.app,
        "student-a",
        bank_id,
        bill_id,
        item_id,
        150_000,
        b"%PDF-1.7\nrace",
    )
    .await?;
    let conf_id: Uuid = conf["id"].as_str().ok_or("conf id")?.parse()?;
    let path = format!("/finance-payments/transfer-confirmations/{conf_id}/approve");

    let (r1, r2) = tokio::join!(
        send_json(
            &ctx.app,
            Method::POST,
            &path,
            Some("staff"),
            Some(json!({}))
        ),
        send_json(
            &ctx.app,
            Method::POST,
            &path,
            Some("staff"),
            Some(json!({}))
        ),
    );
    let mut statuses = [r1?.0, r2?.0];
    statuses.sort_by_key(StatusCode::as_u16);
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CONFLICT]);

    let payment_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM student_payments")
        .fetch_one(&pool)
        .await?;
    assert_eq!(payment_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cashier_deposits_unremitted_multi_source_filters_and_exclusions(
    pool: PgPool,
) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school())?;
    let cash_id = fetch_seeded_cash_id(&pool).await?;
    let bank_id = create_bank_account(&ctx.app, "BANK_DEP", "Bank Dep", false, true).await?;
    let spp_id = fetch_fee_type_id(&pool, "SPP_BULANAN").await?;
    let fund_cat = fetch_inflow_fund_and_category(&pool).await?;

    let triple = seed_cash_triple(&pool, &ctx, "2026-12-07", 12).await?;

    let trf_bill = issue_student_bill(
        &ctx.app,
        ctx.actors.student_b,
        spp_id,
        150_000,
        "2026-12-01",
        Some((2026, 12)),
    )
    .await?;
    let _trf_payment = post_payment(
        &ctx.app,
        ctx.actors.student_b,
        bank_id,
        "TRANSFER",
        "2026-12-07",
        trf_bill,
        150_000,
    )
    .await?;
    let _opening_sav = post_savings_deposit(
        &ctx.app,
        ctx.actors.student_b,
        cash_id,
        "2026-12-07",
        90_000,
        true,
        Some("Saldo awal"),
    )
    .await?;
    let _bank_inflow = post_cash_inflow(
        &ctx.app,
        bank_id,
        fund_cat,
        "2026-12-07",
        60_000,
        "Infaq Bank",
        None,
    )
    .await?;

    let (st, body) = send_json(
        &ctx.app,
        Method::GET,
        "/finance-payments/deposits/unremitted",
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "unremitted: {body}");
    let items = body["data"].as_array().ok_or("unremitted array")?;
    assert_eq!(items.len(), 3);
    let ids: Vec<String> = items
        .iter()
        .filter_map(|v| v["sourceId"].as_str().map(str::to_owned))
        .collect();
    assert!(ids.contains(&triple.payment.to_string()));
    assert!(ids.contains(&triple.savings.to_string()));
    assert!(ids.contains(&triple.inflow.to_string()));

    let sav_item = items
        .iter()
        .find(|v| v["sourceType"] == "SAVINGS_DEPOSIT")
        .ok_or("missing savings item")?;
    assert_eq!(sav_item["counterpartyName"], "Ahmad Fauzi");
    assert_eq!(sav_item["counterpartyCode"], "241001");

    let (flt_st, flt_body) = send_json(
        &ctx.app,
        Method::GET,
        "/finance-payments/deposits/unremitted?sourceType=SAVINGS_DEPOSIT&search=Ahmad",
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(flt_st, StatusCode::OK);
    assert_eq!(flt_body["data"].as_array().map(Vec::len), Some(1));
    Ok(())
}

fn assert_savings_counterparty(
    deposit: &Value,
    expected_name: &str,
    expected_code: &str,
) -> TestResult {
    let items = deposit["items"].as_array().ok_or("deposit items array")?;
    let savings_item = items
        .iter()
        .find(|item| item["sourceType"] == "SAVINGS_DEPOSIT")
        .ok_or("missing SAVINGS_DEPOSIT item")?;
    assert_eq!(savings_item["counterpartyName"], expected_name);
    assert_eq!(savings_item["counterpartyCode"], expected_code);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cashier_deposits_full_lifecycles_and_permissions(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school())?;
    let triple1 = seed_cash_triple(&pool, &ctx, "2026-12-07", 11).await?;

    let (st_create, created) = send_json(
        &ctx.app,
        Method::POST,
        "/finance-payments/deposits",
        Some("staff"),
        Some(json!({
            "depositDate": "2026-12-07",
            "items": [
                { "sourceType": "BILL_PAYMENT", "sourceId": triple1.payment },
                { "sourceType": "SAVINGS_DEPOSIT", "sourceId": triple1.savings }
            ],
            "note": "Setoran sesi pagi"
        })),
    )
    .await?;
    assert_eq!(st_create, StatusCode::CREATED, "create deposit: {created}");
    let dep1_id: Uuid = created["data"]["id"].as_str().ok_or("dep1 id")?.parse()?;
    assert!(
        created["data"]["depositNumber"]
            .as_str()
            .is_some_and(|s| s.starts_with("STR-202612-"))
    );
    assert_eq!(created["data"]["status"], "DRAFT");
    assert_eq!(created["data"]["totalAmount"], 225_000);
    assert_savings_counterparty(&created["data"], "Ahmad Fauzi", "241001")?;

    let (st_upd, updated) = send_json(
        &ctx.app,
        Method::PATCH,
        &format!("/finance-payments/deposits/{dep1_id}"),
        Some("staff"),
        Some(json!({
            "depositDate": "2026-12-08",
            "items": [
                { "sourceType": "BILL_PAYMENT", "sourceId": triple1.payment },
                { "sourceType": "SAVINGS_DEPOSIT", "sourceId": triple1.savings },
                { "sourceType": "CASH_INFLOW", "sourceId": triple1.inflow }
            ],
            "note": "Setoran lengkap"
        })),
    )
    .await?;
    assert_eq!(st_upd, StatusCode::OK, "update deposit: {updated}");
    assert_eq!(updated["data"]["totalAmount"], 275_000);
    assert_savings_counterparty(&updated["data"], "Ahmad Fauzi", "241001")?;

    let (st_get, detail) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/finance-payments/deposits/{dep1_id}"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(st_get, StatusCode::OK, "get deposit: {detail}");
    assert_eq!(detail["data"]["school"]["name"], "MTs Persis 241 Test");
    assert_eq!(detail["data"]["deposit"]["id"], dep1_id.to_string());
    assert_savings_counterparty(&detail["data"]["deposit"], "Ahmad Fauzi", "241001")?;

    let (st_sub, sub_body) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/deposits/{dep1_id}/submit"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(st_sub, StatusCode::OK, "submit deposit: {sub_body}");
    assert_eq!(sub_body["data"]["status"], "SUBMITTED");
    assert_savings_counterparty(&sub_body["data"], "Ahmad Fauzi", "241001")?;

    let (st_forbid_rcv, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/deposits/{dep1_id}/receive"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(st_forbid_rcv, StatusCode::FORBIDDEN);

    let (st_rcv, rcv_body) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/deposits/{dep1_id}/receive"),
        Some("approver"),
        None,
    )
    .await?;
    assert_eq!(st_rcv, StatusCode::OK, "receive deposit: {rcv_body}");
    assert_eq!(rcv_body["data"]["status"], "RECEIVED");
    assert_savings_counterparty(&rcv_body["data"], "Ahmad Fauzi", "241001")?;

    let triple2 = seed_cash_triple(&pool, &ctx, "2026-12-09", 12).await?;
    let (_, c2) = send_json(
        &ctx.app,
        Method::POST,
        "/finance-payments/deposits",
        Some("staff"),
        Some(json!({
            "depositDate": "2026-12-09",
            "items": [
                { "sourceType": "BILL_PAYMENT", "sourceId": triple2.payment },
                { "sourceType": "SAVINGS_DEPOSIT", "sourceId": triple2.savings }
            ]
        })),
    )
    .await?;
    let dep2_id: Uuid = c2["data"]["id"].as_str().ok_or("dep2 id")?.parse()?;
    let (s2, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/deposits/{dep2_id}/submit"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(s2, StatusCode::OK);

    let (rej_st, rej_body) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/deposits/{dep2_id}/reject"),
        Some("approver"),
        Some(json!({ "rejectionReason": "Selisih uang fisik" })),
    )
    .await?;
    assert_eq!(rej_st, StatusCode::OK, "reject deposit: {rej_body}");
    assert_eq!(rej_body["data"]["status"], "REJECTED");
    assert_eq!(rej_body["data"]["items"][0]["isActive"], false);
    assert_savings_counterparty(&rej_body["data"], "Ahmad Fauzi", "241001")?;

    let (unrem_st, unrem_body) = send_json(
        &ctx.app,
        Method::GET,
        "/finance-payments/deposits/unremitted?sourceType=BILL_PAYMENT",
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(unrem_st, StatusCode::OK);
    assert!(unrem_body["data"].as_array().is_some_and(|arr| {
        arr.iter()
            .any(|v| v["sourceId"] == triple2.payment.to_string())
    }));

    let (reset_st, reset_body) = send_json(
        &ctx.app,
        Method::PATCH,
        &format!("/finance-payments/deposits/{dep2_id}"),
        Some("staff"),
        Some(json!({
            "depositDate": "2026-12-09",
            "items": [
                { "sourceType": "BILL_PAYMENT", "sourceId": triple2.payment },
                { "sourceType": "CASH_INFLOW", "sourceId": triple2.inflow }
            ]
        })),
    )
    .await?;
    assert_eq!(reset_st, StatusCode::OK, "reset to draft: {reset_body}");
    assert_eq!(reset_body["data"]["status"], "DRAFT");
    assert!(reset_body["data"]["rejectionReason"].is_null());

    let (resub_st, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/deposits/{dep2_id}/submit"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(resub_st, StatusCode::OK);
    let (rercv_st, rercv_body) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/deposits/{dep2_id}/receive"),
        Some("approver"),
        None,
    )
    .await?;
    assert_eq!(rercv_st, StatusCode::OK);
    assert_eq!(rercv_body["data"]["status"], "RECEIVED");

    let (list_st, list_body) = send_json(
        &ctx.app,
        Method::GET,
        "/finance-payments/deposits?status=RECEIVED",
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(list_st, StatusCode::OK);
    assert_eq!(list_body["meta"]["total"], 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cashier_deposits_concurrent_double_claim_race(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school())?;
    let triple = seed_cash_triple(&pool, &ctx, "2026-12-07", 12).await?;
    let payload = json!({
        "depositDate": "2026-12-07",
        "items": [{ "sourceType": "BILL_PAYMENT", "sourceId": triple.payment }]
    });

    let (r1, r2) = tokio::join!(
        send_json(
            &ctx.app,
            Method::POST,
            "/finance-payments/deposits",
            Some("staff"),
            Some(payload.clone()),
        ),
        send_json(
            &ctx.app,
            Method::POST,
            "/finance-payments/deposits",
            Some("staff"),
            Some(payload),
        ),
    );
    let mut statuses = [r1?.0, r2?.0];
    statuses.sort_by_key(StatusCode::as_u16);
    assert_eq!(statuses, [StatusCode::CREATED, StatusCode::CONFLICT]);

    let active_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM cashier_deposit_items WHERE payment_id = $1 AND is_active = true",
    )
    .bind(triple.payment)
    .fetch_one(&pool)
    .await?;
    assert_eq!(active_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cashier_deposits_void_lock_behavior_across_all_three_sources(pool: PgPool) -> TestResult {
    let ctx = build_ctx(pool.clone(), default_school())?;
    let draft_triple = seed_cash_triple(&pool, &ctx, "2026-12-07", 10).await?;
    let (_, draft_dep) = send_json(
        &ctx.app,
        Method::POST,
        "/finance-payments/deposits",
        Some("staff"),
        Some(json!({
            "depositDate": "2026-12-07",
            "items": [
                { "sourceType": "BILL_PAYMENT", "sourceId": draft_triple.payment },
                { "sourceType": "SAVINGS_DEPOSIT", "sourceId": draft_triple.savings },
                { "sourceType": "CASH_INFLOW", "sourceId": draft_triple.inflow }
            ]
        })),
    )
    .await?;
    let draft_dep_id: Uuid = draft_dep["data"]["id"]
        .as_str()
        .ok_or("draft id")?
        .parse()?;

    let (vp, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/{}/void", draft_triple.payment),
        Some("staff"),
        Some(json!({ "voidReason": "Salah nominal" })),
    )
    .await?;
    assert_eq!(vp, StatusCode::OK);
    let (vs, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!(
            "/finance-savings/transactions/{}/void",
            draft_triple.savings
        ),
        Some("staff"),
        Some(json!({ "voidReason": "Salah nominal" })),
    )
    .await?;
    assert_eq!(vs, StatusCode::OK);
    let (vc, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-transactions/{}/void", draft_triple.inflow),
        Some("staff"),
        Some(json!({ "voidReason": "Salah nominal" })),
    )
    .await?;
    assert_eq!(vc, StatusCode::OK);

    let (sub_after_void, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/deposits/{draft_dep_id}/submit"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(sub_after_void, StatusCode::CONFLICT);

    let locked_triple = seed_cash_triple(&pool, &ctx, "2026-12-08", 11).await?;
    let (_, locked_dep) = send_json(
        &ctx.app,
        Method::POST,
        "/finance-payments/deposits",
        Some("staff"),
        Some(json!({
            "depositDate": "2026-12-08",
            "items": [
                { "sourceType": "BILL_PAYMENT", "sourceId": locked_triple.payment },
                { "sourceType": "SAVINGS_DEPOSIT", "sourceId": locked_triple.savings },
                { "sourceType": "CASH_INFLOW", "sourceId": locked_triple.inflow }
            ]
        })),
    )
    .await?;
    let locked_dep_id: Uuid = locked_dep["data"]["id"]
        .as_str()
        .ok_or("locked id")?
        .parse()?;
    let (sub_st, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/deposits/{locked_dep_id}/submit"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(sub_st, StatusCode::OK);

    assert_voids_blocked(&ctx.app, &locked_triple).await?;
    let (rcv_st, _) = send_json(
        &ctx.app,
        Method::POST,
        &format!("/finance-payments/deposits/{locked_dep_id}/receive"),
        Some("approver"),
        None,
    )
    .await?;
    assert_eq!(rcv_st, StatusCode::OK);
    assert_voids_blocked(&ctx.app, &locked_triple).await?;
    Ok(())
}

async fn assert_voids_blocked(app: &axum::Router, triple: &CashTriple) -> TestResult {
    let reason = json!({ "voidReason": "Blocked test" });
    let (p, _) = send_json(
        app,
        Method::POST,
        &format!("/finance-payments/{}/void", triple.payment),
        Some("staff"),
        Some(reason.clone()),
    )
    .await?;
    assert_eq!(p, StatusCode::CONFLICT);
    let (s, _) = send_json(
        app,
        Method::POST,
        &format!("/finance-savings/transactions/{}/void", triple.savings),
        Some("staff"),
        Some(reason.clone()),
    )
    .await?;
    assert_eq!(s, StatusCode::CONFLICT);
    let (c, _) = send_json(
        app,
        Method::POST,
        &format!("/finance-transactions/{}/void", triple.inflow),
        Some("staff"),
        Some(reason),
    )
    .await?;
    assert_eq!(c, StatusCode::CONFLICT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn static_routes_do_not_collide_with_payment_id_and_fail_soft_enrichment(
    pool: PgPool,
) -> TestResult {
    let ctx = build_ctx(pool.clone(), FakeSchoolProfileMode::Failing)?;
    let triple = seed_cash_triple(&pool, &ctx, "2026-12-07", 12).await?;
    ctx.fail_student_reads.store(true, Ordering::SeqCst);

    let (st_unrem, unrem_body) = send_json(
        &ctx.app,
        Method::GET,
        "/finance-payments/deposits/unremitted",
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(st_unrem, StatusCode::OK);
    let sav = unrem_body["data"]
        .as_array()
        .and_then(|arr| arr.iter().find(|v| v["sourceType"] == "SAVINGS_DEPOSIT"))
        .ok_or("missing savings fallback")?;
    assert_eq!(sav["counterpartyName"], "");

    let (st_trf, _) = send_json(
        &ctx.app,
        Method::GET,
        "/finance-payments/transfer-confirmations",
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(st_trf, StatusCode::OK);

    let (st_dep_list, _) = send_json(
        &ctx.app,
        Method::GET,
        "/finance-payments/deposits",
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(st_dep_list, StatusCode::OK);

    let (st_pay, _) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/finance-payments/{}", triple.payment),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(st_pay, StatusCode::OK);

    let (_, dep) = send_json(
        &ctx.app,
        Method::POST,
        "/finance-payments/deposits",
        Some("staff"),
        Some(json!({
            "depositDate": "2026-12-07",
            "items": [{ "sourceType": "SAVINGS_DEPOSIT", "sourceId": triple.savings }]
        })),
    )
    .await?;
    let dep_id: Uuid = dep["data"]["id"].as_str().ok_or("dep id")?.parse()?;
    assert_savings_counterparty(&dep["data"], "", "")?;
    let (st_det, det_body) = send_json(
        &ctx.app,
        Method::GET,
        &format!("/finance-payments/deposits/{dep_id}"),
        Some("staff"),
        None,
    )
    .await?;
    assert_eq!(st_det, StatusCode::OK);
    assert_eq!(
        det_body["data"]["school"]["name"],
        "MTs Persis 241 Al-Ikhlash"
    );
    assert_eq!(
        det_body["data"]["deposit"]["items"][0]["counterpartyName"],
        ""
    );
    Ok(())
}
