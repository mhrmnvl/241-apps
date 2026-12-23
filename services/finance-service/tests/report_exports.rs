use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use calamine::{Data, Range, Reader, Xlsx};
use finance_service::app::build_router;
use finance_service::modules::ledger::{
    BalanceCheckMode, PostJournalInput, PostJournalLineInput, ReverseJournalInput, post_journal_tx,
    reverse_journal_tx,
};
use finance_service::platform::academic_lookup::{
    AcademicLookupPort, AcademicYearRef, ClassroomListQuery, ClassroomRef, GradeRef, SemesterRef,
};
use finance_service::platform::admission_lookup::{
    AdmissionApplicationRef, AdmissionLookupPort, AdmissionSearchQuery, AdmissionStatusFilter,
};
use finance_service::platform::admission_payments::HttpAdmissionPayments;
use finance_service::platform::identity_lookup::{
    IdentityLookupPort, PersonProfileRef, SchoolProfileRef,
};
use finance_service::platform::payroll_runs::HttpPayrollRuns;
use finance_service::platform::student_lookup::{
    EnrollmentSearchQuery, StudentEnrollmentRef, StudentLookupPort, StudentLookupRef, StudentRef,
    StudentSearchQuery, StudentStatusFilter,
};
use finance_service::shared::enums::{DocPrefix, JournalSourceType};
use finance_service::shared::excel::{DEFAULT_SCHOOL_NAME, XLSX_CONTENT_TYPE};
use finance_service::state::FinanceState;
use jiff::civil::Date;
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
    fn count(&self) -> Result<usize, Box<dyn std::error::Error>> {
        let guard = self.entries.lock().map_err(|_| "audit mutex poisoned")?;
        Ok(guard.len())
    }

    fn clear(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut guard = self.entries.lock().map_err(|_| "audit mutex poisoned")?;
        guard.clear();
        Ok(())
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

struct StubStorage;

#[async_trait]
impl ObjectStoragePort for StubStorage {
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

struct StubIdentityLookup {
    profile: Result<Option<SchoolProfileRef>, AppError>,
    delay: Duration,
}

#[async_trait]
impl IdentityLookupPort for StubIdentityLookup {
    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError> {
        if !self.delay.is_zero() {
            tokio::time::sleep(self.delay).await;
        }
        self.profile.clone()
    }

    async fn resolve_profiles(
        &self,
        _user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, PersonProfileRef>, AppError> {
        Ok(HashMap::new())
    }
}

struct StubAcademicLookup {
    active_year: Option<AcademicYearRef>,
}

#[async_trait]
impl AcademicLookupPort for StubAcademicLookup {
    async fn active_academic_year(&self) -> Result<Option<AcademicYearRef>, AppError> {
        Ok(self.active_year.clone())
    }

    async fn list_academic_years(&self) -> Result<Vec<AcademicYearRef>, AppError> {
        Ok(self.active_year.clone().into_iter().collect())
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

struct StubStudentLookup {
    students: Vec<StudentLookupRef>,
}

#[async_trait]
impl StudentLookupPort for StubStudentLookup {
    async fn search_students(
        &self,
        query: &StudentSearchQuery,
    ) -> Result<Vec<StudentLookupRef>, AppError> {
        Ok(self
            .students
            .iter()
            .filter(|s| query.status.is_none_or(|st| s.status == st))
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
        Ok(self
            .students
            .iter()
            .find(|s| s.user_id == user_id)
            .map(|s| s.id))
    }

    async fn list_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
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

struct StubAdmissionLookup {
    apps: Vec<AdmissionApplicationRef>,
}

#[async_trait]
impl AdmissionLookupPort for StubAdmissionLookup {
    async fn list_applications(
        &self,
        _query: &AdmissionSearchQuery,
        _page: NormalizedPagination,
    ) -> Result<Page<AdmissionApplicationRef>, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }

    async fn find_by_user_ids(
        &self,
        user_ids: &[Uuid],
    ) -> Result<Vec<AdmissionApplicationRef>, AppError> {
        Ok(self
            .apps
            .iter()
            .filter(|a| user_ids.contains(&a.user_id))
            .cloned()
            .collect())
    }
}

struct TestPorts {
    identity_lookup: Arc<dyn IdentityLookupPort>,
    academic: Arc<dyn AcademicLookupPort>,
    student: Arc<dyn StudentLookupPort>,
    admission: Arc<dyn AdmissionLookupPort>,
}

struct ExportHarness {
    app: Router,
    audit: Arc<RecordingAudit>,
    fund_spp: Uuid,
    acc_cash: Uuid,
}

fn d(year: i16, month: i8, day: i8) -> Result<Date, Box<dyn std::error::Error>> {
    Ok(Date::new(year, month, day)?)
}

fn identity_with(user_id: Uuid, perms: &[&str]) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        username: "bendahara@mts241.sch.id".to_owned(),
        session_id: Uuid::new_v4().to_string(),
        roles: Vec::new(),
        permissions: perms.iter().map(|s| (*s).to_owned()).collect(),
    }
}

fn sample_profile() -> SchoolProfileRef {
    SchoolProfileRef {
        name: DEFAULT_SCHOOL_NAME.to_owned(),
        email: Some("info@mts241.sch.id".to_owned()),
        phone: Some("0262-123456".to_owned()),
        nsm: Some("121232050001".to_owned()),
        npsn: Some("20277777".to_owned()),
        address: Some("Jl. Raya Garut No. 241".to_owned()),
    }
}

fn build_state(
    pool: PgPool,
    tokens: Vec<(String, Identity)>,
    audit: Arc<RecordingAudit>,
    ports: TestPorts,
    bulk_timeout: Duration,
) -> Result<FinanceState, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http, "test-token".to_owned(), Duration::from_secs(2));
    Ok(FinanceState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: bulk_timeout,
        identity: Arc::new(MapIdentity::with_entries(tokens)),
        audit_log: audit,
        storage: Arc::new(StubStorage),
        academic_lookup: ports.academic,
        student_lookup: ports.student,
        identity_lookup: ports.identity_lookup,
        payroll_runs: Arc::new(HttpPayrollRuns::new(client.clone(), "http://127.0.0.1:1")),
        admission_lookup: ports.admission,
        admission_payments: Arc::new(HttpAdmissionPayments::new(client, None)),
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
            .body(Body::from(payload.to_string()))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await?;
    let val = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    Ok((status, val))
}

async fn send_raw(
    app: &Router,
    uri: &str,
    token: Option<&str>,
) -> Result<(StatusCode, HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(Method::GET).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let resp = app.clone().oneshot(builder.body(Body::empty())?).await?;
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await?;
    Ok((status, headers, bytes.to_vec()))
}

async fn lookup_id(pool: &PgPool, table: &'static str, code: &str) -> Result<Uuid, sqlx::Error> {
    let sql = format!("SELECT id FROM {table} WHERE code = $1 AND deleted_at IS NULL");
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(code)
        .fetch_one(pool)
        .await
}

async fn lookup_cat_id(
    pool: &PgPool,
    fund_code: &str,
    cat_code: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT tc.id FROM transaction_categories tc \
         JOIN funds f ON f.id = tc.fund_id \
         WHERE f.code = $1 AND tc.code = $2 AND tc.deleted_at IS NULL",
    )
    .bind(fund_code)
    .bind(cat_code)
    .fetch_one(pool)
    .await
}

struct LineSpec {
    account: Uuid,
    fund: Option<Uuid>,
    category: Option<Uuid>,
}

fn line(account: Uuid, fund: Option<Uuid>, category: Option<Uuid>) -> LineSpec {
    LineSpec {
        account,
        fund,
        category,
    }
}

fn two_line_input(
    entry_date: Date,
    description: &str,
    prefix: DocPrefix,
    source_type: JournalSourceType,
    created_by: Uuid,
    pair: (LineSpec, LineSpec, i64),
) -> PostJournalInput {
    let (dr, cr, amount) = pair;
    PostJournalInput {
        entry_date,
        description: description.to_owned(),
        doc_prefix: Some(prefix),
        entry_number: None,
        source_type,
        source_id: None,
        source_ref: None,
        created_by,
        check_balances: BalanceCheckMode::None,
        lines: vec![
            PostJournalLineInput {
                account_id: dr.account,
                fund_id: dr.fund,
                category_id: dr.category,
                debit: amount,
                credit: 0,
                memo: None,
            },
            PostJournalLineInput {
                account_id: cr.account,
                fund_id: cr.fund,
                category_id: cr.category,
                debit: 0,
                credit: amount,
                memo: None,
            },
        ],
    }
}

async fn seed_opening_and_operating(pool: &PgPool, actor: Uuid) -> TestResult {
    let acc_cash = lookup_id(pool, "accounts", "1101").await?;
    let acc_eq = lookup_id(pool, "accounts", "3101").await?;
    let acc_rev_spp = lookup_id(pool, "accounts", "4101").await?;
    let acc_exp_ops = lookup_id(pool, "accounts", "5106").await?;
    let fund_spp = lookup_id(pool, "funds", "SPP").await?;
    let cat_spp = lookup_cat_id(pool, "SPP", "UANG_SPP").await?;
    let cat_ops = lookup_cat_id(pool, "SPP", "OPERASIONAL_UTILITAS").await?;

    let mut tx = pool.begin().await?;
    let specs = [
        (
            d(2026, 11, 15)?,
            "Saldo awal kas",
            DocPrefix::Ju,
            JournalSourceType::OpeningBalance,
            line(acc_cash, Some(fund_spp), None),
            line(acc_eq, Some(fund_spp), None),
            2_000_000,
        ),
        (
            d(2026, 12, 2)?,
            "SPP Desember",
            DocPrefix::Km,
            JournalSourceType::CashInflow,
            line(acc_cash, Some(fund_spp), Some(cat_spp)),
            line(acc_rev_spp, Some(fund_spp), Some(cat_spp)),
            500_000,
        ),
        (
            d(2026, 12, 4)?,
            "Listrik Desember",
            DocPrefix::Kk,
            JournalSourceType::CashOutflow,
            line(acc_exp_ops, Some(fund_spp), Some(cat_ops)),
            line(acc_cash, Some(fund_spp), Some(cat_ops)),
            150_000,
        ),
    ];
    for (date, desc, pfx, src, dr, cr, amt) in specs {
        post_journal_tx(
            &mut tx,
            two_line_input(date, desc, pfx, src, actor, (dr, cr, amt)),
        )
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

async fn seed_reversed_inflow(pool: &PgPool, actor: Uuid) -> TestResult {
    let acc_cash = lookup_id(pool, "accounts", "1101").await?;
    let acc_rev_spp = lookup_id(pool, "accounts", "4101").await?;
    let fund_spp = lookup_id(pool, "funds", "SPP").await?;
    let cat_spp = lookup_cat_id(pool, "SPP", "UANG_SPP").await?;
    let mut tx = pool.begin().await?;
    let pair = (
        line(acc_cash, Some(fund_spp), Some(cat_spp)),
        line(acc_rev_spp, Some(fund_spp), Some(cat_spp)),
        100_000,
    );
    let orig = post_journal_tx(
        &mut tx,
        two_line_input(
            d(2026, 12, 6)?,
            "Salah input SPP",
            DocPrefix::Km,
            JournalSourceType::CashInflow,
            actor,
            pair,
        ),
    )
    .await?;
    reverse_journal_tx(
        &mut tx,
        ReverseJournalInput {
            journal_entry_id: orig.id,
            reversed_by: actor,
            reversal_date: Some(d(2026, 12, 6)?),
            description: Some("Koreksi salah input".to_owned()),
            check_balances: true,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(())
}

async fn seed_fund_transfer_and_savings(
    app: &Router,
    pool: &PgPool,
    student_user: Uuid,
) -> TestResult {
    let cash_id = lookup_id(pool, "cash_accounts", "KAS_TUNAI").await?;
    let fund_spp = lookup_id(pool, "funds", "SPP").await?;
    let fund_infaq = lookup_id(pool, "funds", "INFAQ").await?;
    let body = json!({
        "transferDate": "2026-12-05",
        "cashAccountId": cash_id,
        "fromFundId": fund_spp,
        "toFundId": fund_infaq,
        "amount": 200_000,
        "description": "Reklasifikasi dana ke Infaq"
    });
    let (st, _) = send_json(
        app,
        Method::POST,
        "/finance-fund-transfers",
        Some("setup"),
        Some(body),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    for (path, date, amount) in [
        ("/finance-savings/deposit", "2026-12-06", 300_000),
        ("/finance-savings/withdraw", "2026-12-07", 120_000),
    ] {
        let payload = json!({
            "userId": student_user,
            "cashAccountId": cash_id,
            "transactionDate": date,
            "amount": amount
        });
        let (st, _) = send_json(app, Method::POST, path, Some("setup"), Some(payload)).await?;
        assert_eq!(st, StatusCode::CREATED);
    }
    Ok(())
}

async fn post_setup_json(
    app: &Router,
    uri: &str,
    expected: StatusCode,
    body: Value,
) -> Result<Value, Box<dyn std::error::Error>> {
    let (st, val) = send_json(app, Method::POST, uri, Some("setup"), Some(body)).await?;
    assert_eq!(st, expected, "uri={uri} body={val}");
    Ok(val)
}

async fn seed_bills_and_waiver(
    app: &Router,
    pool: &PgPool,
    ay_id: Uuid,
    student_user: Uuid,
    applicant_user: Uuid,
) -> TestResult {
    let ft_spp = lookup_id(pool, "fee_types", "SPP_BULANAN").await?;
    let ft_ppdb = lookup_id(pool, "fee_types", "PPDB_GEDUNG").await?;
    let bill = post_setup_json(
        app,
        "/finance-bills",
        StatusCode::CREATED,
        json!({
            "payerKind": "STUDENT", "payerUserId": student_user,
            "feeTypeId": ft_spp, "academicYearId": ay_id,
            "periodYear": 2026, "periodMonth": 12,
            "issueDate": "2026-12-01", "dueDate": "2026-12-10", "amount": 150_000
        }),
    )
    .await?;
    let bill_id = bill["data"]["id"].as_str().ok_or("missing bill id")?;
    let item_id = bill["data"]["items"][0]["id"]
        .as_str()
        .ok_or("missing item id")?;
    let _ = post_setup_json(
        app,
        &format!("/finance-bills/{bill_id}/adjust"),
        StatusCode::OK,
        json!({
            "kind": "WAIVER", "itemId": item_id, "amount": 50_000,
            "reason": "Beasiswa prestasi", "adjustmentDate": "2026-12-02"
        }),
    )
    .await?;
    let _ = post_setup_json(
        app,
        "/finance-bills",
        StatusCode::CREATED,
        json!({
            "payerKind": "APPLICANT", "payerUserId": applicant_user,
            "feeTypeId": ft_ppdb, "academicYearId": ay_id,
            "issueDate": "2026-12-03", "amount": 900_000
        }),
    )
    .await?;
    Ok(())
}

fn default_tokens(actor: Uuid) -> Vec<(String, Identity)> {
    vec![
        (
            "setup".to_owned(),
            identity_with(
                actor,
                &[
                    "finance-fund-transfers.manage",
                    "finance-bills.create",
                    "finance-bills.adjust",
                    "finance-savings.transact",
                    "finance-reports.export",
                ],
            ),
        ),
        (
            "export-only".to_owned(),
            identity_with(actor, &["finance-reports.export"]),
        ),
        (
            "read-only".to_owned(),
            identity_with(actor, &["finance-reports.read"]),
        ),
    ]
}

fn rich_ports(ay_id: Uuid, student_user: Uuid, applicant_user: Uuid) -> TestPorts {
    TestPorts {
        identity_lookup: Arc::new(StubIdentityLookup {
            profile: Ok(Some(sample_profile())),
            delay: Duration::ZERO,
        }),
        academic: Arc::new(StubAcademicLookup {
            active_year: Some(AcademicYearRef {
                id: ay_id,
                name: "2026/2027".to_owned(),
            }),
        }),
        student: Arc::new(StubStudentLookup {
            students: vec![StudentLookupRef {
                id: Uuid::new_v4(),
                user_id: student_user,
                nis: "241001".to_owned(),
                nisn: "0012345678".to_owned(),
                full_name: Some("Ahmad Santri".to_owned()),
                status: StudentStatusFilter::Active,
                grade_id: None,
                grade_name: Some("Kelas 7".to_owned()),
            }],
        }),
        admission: Arc::new(StubAdmissionLookup {
            apps: vec![AdmissionApplicationRef {
                id: Uuid::new_v4(),
                user_id: applicant_user,
                registration_number: "PPDB-001".to_owned(),
                full_name: "Budi Calon".to_owned(),
                status: AdmissionStatusFilter::Verified,
                wave_id: Uuid::new_v4(),
                wave_name: Some("Gelombang 1".to_owned()),
                target_grade_id: None,
            }],
        }),
    }
}

async fn setup_rich_harness(pool: PgPool) -> Result<ExportHarness, Box<dyn std::error::Error>> {
    let actor = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let student_user = Uuid::new_v4();
    let applicant_user = Uuid::new_v4();
    let audit = Arc::new(RecordingAudit::default());
    let state = build_state(
        pool.clone(),
        default_tokens(actor),
        Arc::clone(&audit),
        rich_ports(ay_id, student_user, applicant_user),
        Duration::from_secs(60),
    )?;
    let app = build_router(state);
    seed_opening_and_operating(&pool, actor).await?;
    seed_reversed_inflow(&pool, actor).await?;
    seed_fund_transfer_and_savings(&app, &pool, student_user).await?;
    seed_bills_and_waiver(&app, &pool, ay_id, student_user, applicant_user).await?;
    audit.clear()?;
    Ok(ExportHarness {
        app,
        audit,
        fund_spp: lookup_id(&pool, "funds", "SPP").await?,
        acc_cash: lookup_id(&pool, "accounts", "1101").await?,
    })
}

fn assert_xlsx_headers(
    headers: &HeaderMap,
    expected_filename: &str,
    body_len: usize,
) -> TestResult {
    assert_eq!(
        headers
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some(XLSX_CONTENT_TYPE)
    );
    assert_eq!(
        headers
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        headers
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    assert_eq!(
        headers
            .get(header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok()),
        Some(body_len.to_string().as_str())
    );
    let disp = headers
        .get(header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .ok_or("missing content-disposition")?;
    assert!(
        disp.contains(&format!("attachment; filename=\"{expected_filename}\"")),
        "unexpected disposition: {disp}"
    );
    Ok(())
}

async fn fetch_xlsx_sheet(
    app: &Router,
    uri: &str,
    expected_filename: &str,
    expected_sheet: &str,
    expected_title: &str,
) -> Result<Range<Data>, Box<dyn std::error::Error>> {
    let (status, headers, bytes) = send_raw(app, uri, Some("export-only")).await?;
    assert_eq!(status, StatusCode::OK, "uri={uri}");
    assert_xlsx_headers(&headers, expected_filename, bytes.len())?;
    assert_eq!(bytes.get(0..2), Some(b"PK".as_slice()));

    let mut reader = Xlsx::new(Cursor::new(bytes))?;
    let range = reader.worksheet_range(expected_sheet)?;
    assert_eq!(
        range.get((0, 0)),
        Some(&Data::String(DEFAULT_SCHOOL_NAME.to_owned()))
    );
    let meta = match range.get((1, 0)) {
        Some(Data::String(s)) => s.as_str(),
        _ => "",
    };
    assert!(
        meta.contains("20277777"),
        "missing NPSN in meta row: {meta}"
    );
    assert_eq!(
        range.get((2, 0)),
        Some(&Data::String(expected_title.to_owned()))
    );
    Ok(range)
}

fn find_row_by_label<'a>(
    range: &'a Range<Data>,
    col: usize,
    label: &str,
) -> Result<&'a [Data], Box<dyn std::error::Error>> {
    range
        .rows()
        .find(|row| matches!(row.get(col), Some(Data::String(s)) if s == label))
        .ok_or_else(|| format!("row with col[{col}] == {label:?} not found").into())
}

fn cell_num(row: &[Data], col: usize) -> Result<f64, Box<dyn std::error::Error>> {
    match row.get(col) {
        Some(Data::Float(v)) => Ok(*v),
        Some(Data::Int(v)) => {
            #[expect(clippy::cast_precision_loss, reason = "test helper for exact Rupiah")]
            let f = *v as f64;
            Ok(f)
        }
        other => Err(format!("expected number at col {col}, got {other:?}").into()),
    }
}

fn assert_tri_row(range: &Range<Data>, label: &str, expected: (f64, f64, f64)) -> TestResult {
    let row = find_row_by_label(range, 1, label)?;
    let actual = (cell_num(row, 2)?, cell_num(row, 3)?, cell_num(row, 4)?);
    assert_eq!(actual, expected, "mismatch on row {label:?}");
    Ok(())
}

async fn assert_cashbook_and_fund_exports(h: &ExportHarness) -> TestResult {
    let cb = fetch_xlsx_sheet(
        &h.app,
        "/finance-reports/cashbook/export?format=xlsx&fromDate=2026-12-01&toDate=2026-12-31",
        "buku-kas-umum-2026-12-01-2026-12-31.xlsx",
        "Buku Kas Umum",
        "BUKU KAS UMUM (BKU)",
    )
    .await?;
    assert_eq!(cb.get((5, 0)), Some(&Data::String("Tanggal".to_owned())));
    assert_eq!(
        cell_num(find_row_by_label(&cb, 4, "Saldo Awal Periode")?, 7)?,
        2_000_000.0
    );
    let close = find_row_by_label(&cb, 4, "Saldo Akhir Periode")?;
    assert_eq!(
        (
            cell_num(close, 5)?,
            cell_num(close, 6)?,
            cell_num(close, 7)?
        ),
        (1_100_000.0, 570_000.0, 2_530_000.0)
    );

    let fc_uri = format!(
        "/finance-reports/fund-cashbook/export?format=xlsx&fromDate=2026-12-01&toDate=2026-12-31&fundId={}",
        h.fund_spp
    );
    let fc = fetch_xlsx_sheet(
        &h.app,
        &fc_uri,
        "buku-kas-per-pos-2026-12-01-2026-12-31.xlsx",
        "Buku Kas Per Pos",
        "BUKU KAS POS SPP & OPERASIONAL",
    )
    .await?;
    for (label, expected) in [
        ("Saldo Awal Pos", 2_000_000.0),
        ("Uang SPP", 500_000.0),
        ("Operasional & Utilitas Madrasah", -150_000.0),
        ("Saldo Akhir Pos", 2_150_000.0),
    ] {
        assert_eq!(cell_num(find_row_by_label(&fc, 1, label)?, 5)?, expected);
    }
    Ok(())
}

async fn assert_cash_flow_exports(h: &ExportHarness) -> TestResult {
    let cf = fetch_xlsx_sheet(
        &h.app,
        "/finance-reports/cash-flow/export?format=xlsx&fromDate=2026-12-01&toDate=2026-12-31",
        "laporan-arus-kas-2026-12-01-2026-12-31.xlsx",
        "Laporan Arus Kas",
        "LAPORAN ARUS KAS",
    )
    .await?;
    for (label, expected) in [
        ("Arus Kas Bersih Aktivitas Operasional", 350_000.0),
        ("Arus Kas Bersih Aktivitas Investasi", 0.0),
        ("Arus Kas Bersih Aktivitas Pendanaan", 180_000.0),
        ("Saldo Kas Akhir Periode", 2_530_000.0),
    ] {
        assert_eq!(cell_num(find_row_by_label(&cf, 1, label)?, 2)?, expected);
    }

    let cf_spp = fetch_xlsx_sheet(
        &h.app,
        &format!(
            "/finance-reports/cash-flow/export?format=xlsx&fromDate=2026-12-01&toDate=2026-12-31&fundId={}",
            h.fund_spp
        ),
        "laporan-arus-kas-2026-12-01-2026-12-31.xlsx",
        "Laporan Arus Kas",
        "LAPORAN ARUS KAS",
    )
    .await?;
    assert_eq!(
        cell_num(
            find_row_by_label(&cf_spp, 1, "Total Penyesuaian Kas Periode")?,
            2
        )?,
        -200_000.0
    );
    assert_eq!(
        cell_num(find_row_by_label(&cf_spp, 1, "Saldo Kas Akhir Periode")?, 2)?,
        2_150_000.0
    );
    Ok(())
}

async fn assert_gl_and_tb_exports(h: &ExportHarness) -> TestResult {
    let gl = fetch_xlsx_sheet(
        &h.app,
        &format!(
            "/finance-reports/general-ledger/export?format=xlsx&fromDate=2026-12-01&toDate=2026-12-31&accountId={}",
            h.acc_cash
        ),
        "buku-besar-2026-12-01-2026-12-31.xlsx",
        "Buku Besar",
        "BUKU BESAR (GENERAL LEDGER)",
    )
    .await?;
    assert!(find_row_by_label(&gl, 0, "1101 - Kas Tunai Bendahara (DEBIT)").is_ok());
    assert_eq!(
        cell_num(find_row_by_label(&gl, 3, "Saldo Awal")?, 6)?,
        2_000_000.0
    );
    let gl_close = find_row_by_label(&gl, 3, "Saldo Akhir 1101")?;
    assert_eq!(
        (
            cell_num(gl_close, 4)?,
            cell_num(gl_close, 5)?,
            cell_num(gl_close, 6)?
        ),
        (1_100_000.0, 570_000.0, 2_530_000.0)
    );

    let tb = fetch_xlsx_sheet(
        &h.app,
        "/finance-reports/trial-balance/export?format=xlsx&fromDate=2026-12-01&asOfDate=2026-12-31",
        "neraca-saldo-2026-12-31.xlsx",
        "Neraca Saldo",
        "NERACA SALDO (TRIAL BALANCE)",
    )
    .await?;
    assert_eq!(
        tb.get((3, 0)),
        Some(&Data::String(
            "Periode: 2026-12-01 s.d. 2026-12-31".to_owned()
        ))
    );
    let total = find_row_by_label(&tb, 1, "TOTAL")?;
    assert_eq!(cell_num(total, 2)?, 2_000_000.0);
    assert_eq!(cell_num(total, 3)?, 2_000_000.0);
    assert_eq!(cell_num(total, 4)?, cell_num(total, 5)?);
    assert_eq!(cell_num(total, 6)?, cell_num(total, 7)?);
    assert!(cell_num(total, 6)? > 0.0);
    Ok(())
}

async fn assert_activity_export(h: &ExportHarness) -> TestResult {
    let act = fetch_xlsx_sheet(
        &h.app,
        "/finance-reports/activity/export?format=xlsx&fromDate=2026-12-01&toDate=2026-12-31",
        "laporan-aktivitas-isak35-2026-12-01-2026-12-31.xlsx",
        "Laporan Aktivitas",
        "LAPORAN AKTIVITAS (ISAK 35)",
    )
    .await?;
    assert_tri_row(
        &act,
        "Potongan & Keringanan Biaya Santri (Pengurang)",
        (-50_000.0, 0.0, -50_000.0),
    )?;
    assert_tri_row(&act, "Pendapatan Neto", (600_000.0, 900_000.0, 1_500_000.0))?;
    assert_tri_row(&act, "Total Beban", (150_000.0, 0.0, 150_000.0))?;
    assert_tri_row(
        &act,
        "SURPLUS / (DEFISIT)",
        (450_000.0, 900_000.0, 1_350_000.0),
    )?;
    assert_tri_row(
        &act,
        "Reklasifikasi Antar Pembatasan",
        (-200_000.0, 200_000.0, 0.0),
    )?;
    assert_tri_row(
        &act,
        "Aset Neto Awal Periode",
        (2_000_000.0, 0.0, 2_000_000.0),
    )?;
    assert_tri_row(
        &act,
        "Aset Neto Akhir Periode",
        (2_250_000.0, 1_100_000.0, 3_350_000.0),
    )
}

async fn assert_balance_sheet_export(h: &ExportHarness) -> TestResult {
    let bs = fetch_xlsx_sheet(
        &h.app,
        "/finance-reports/balance-sheet/export?format=xlsx&asOfDate=2026-12-31",
        "neraca-isak35-2026-12-31.xlsx",
        "Laporan Posisi Keuangan",
        "LAPORAN POSISI KEUANGAN / NERACA (ISAK 35)",
    )
    .await?;
    assert_tri_row(&bs, "TOTAL ASET", (2_250_000.0, 1_280_000.0, 3_530_000.0))?;
    assert_tri_row(&bs, "TOTAL LIABILITAS", (0.0, 180_000.0, 180_000.0))?;
    assert_tri_row(
        &bs,
        "TOTAL ASET NETO",
        (2_250_000.0, 1_100_000.0, 3_350_000.0),
    )?;
    assert_tri_row(
        &bs,
        "TOTAL LIABILITAS DAN ASET NETO",
        (2_250_000.0, 1_280_000.0, 3_530_000.0),
    )
}

async fn assert_stage2_exports(h: &ExportHarness) -> TestResult {
    let arr = fetch_xlsx_sheet(
        &h.app,
        "/finance-reports/arrears/export?format=xlsx&asOfDate=2026-12-31",
        "rekap-tunggakan-piutang-2026-12-31.xlsx",
        "Rekap Tunggakan",
        "REKAP PIUTANG & TUNGGAKAN SANTRI / PPDB",
    )
    .await?;
    assert_eq!(
        find_row_by_label(&arr, 3, "Ahmad Santri")?.get(1),
        Some(&Data::String("SANTRI".to_owned()))
    );
    assert_eq!(
        find_row_by_label(&arr, 3, "Budi Calon")?.get(1),
        Some(&Data::String("CALON PPDB".to_owned()))
    );
    let arr_total = find_row_by_label(&arr, 3, "TOTAL")?;
    assert_eq!(cell_num(arr_total, 5)?, 2.0);
    assert_eq!(cell_num(arr_total, 6)?, 900_000.0);
    assert_eq!(cell_num(arr_total, 7)?, 100_000.0);
    assert_eq!(cell_num(arr_total, 8)?, 1_000_000.0);

    let sav = fetch_xlsx_sheet(
        &h.app,
        "/finance-reports/savings-recap/export?format=xlsx&asOfDate=2026-12-31",
        "rekap-tabungan-santri-2026-12-31.xlsx",
        "Rekap Tabungan",
        "REKAP TABUNGAN SANTRI",
    )
    .await?;
    let stu_row = find_row_by_label(&sav, 2, "Ahmad Santri")?;
    assert_eq!(stu_row.get(1), Some(&Data::String("241001".to_owned())));
    assert_eq!(stu_row.get(3), Some(&Data::String("AKTIF".to_owned())));
    let sav_total = find_row_by_label(&sav, 2, "TOTAL LIABILITAS TABUNGAN")?;
    assert_eq!(cell_num(sav_total, 4)?, 300_000.0);
    assert_eq!(cell_num(sav_total, 5)?, 120_000.0);
    assert_eq!(cell_num(sav_total, 6)?, 180_000.0);
    Ok(())
}

async fn assert_unfiltered_variants(h: &ExportHarness) -> TestResult {
    let fc_all = fetch_xlsx_sheet(
        &h.app,
        "/finance-reports/fund-cashbook/export?fromDate=2026-12-01&toDate=2026-12-31",
        "buku-kas-per-pos-2026-12-01-2026-12-31.xlsx",
        "Buku Kas Per Pos",
        "BUKU KAS PER POS / DANA",
    )
    .await?;
    assert_eq!(
        cell_num(find_row_by_label(&fc_all, 1, "Saldo Akhir Pos")?, 5)?,
        2_530_000.0
    );

    let gl_all = fetch_xlsx_sheet(
        &h.app,
        "/finance-reports/general-ledger/export?fromDate=2026-12-01&toDate=2026-12-31",
        "buku-besar-2026-12-01-2026-12-31.xlsx",
        "Buku Besar",
        "BUKU BESAR (GENERAL LEDGER)",
    )
    .await?;
    assert!(find_row_by_label(&gl_all, 0, "1101 - Kas Tunai Bendahara (DEBIT)").is_ok());
    assert!(find_row_by_label(&gl_all, 0, "4101 - Pendapatan SPP (CREDIT)").is_ok());

    let tb_as_of = fetch_xlsx_sheet(
        &h.app,
        "/finance-reports/trial-balance/export?asOfDate=2026-12-31",
        "neraca-saldo-2026-12-31.xlsx",
        "Neraca Saldo",
        "NERACA SALDO (TRIAL BALANCE)",
    )
    .await?;
    assert_eq!(
        tb_as_of.get((3, 0)),
        Some(&Data::String("Per Tanggal: 2026-12-31".to_owned()))
    );
    Ok(())
}

async fn assert_stage2_filter_variants(h: &ExportHarness) -> TestResult {
    let arr_stu = fetch_xlsx_sheet(
        &h.app,
        "/finance-reports/arrears/export?asOfDate=2026-12-31&payerKind=STUDENT&overdueOnly=true",
        "rekap-tunggakan-piutang-2026-12-31.xlsx",
        "Rekap Tunggakan",
        "REKAP PIUTANG & TUNGGAKAN SANTRI / PPDB",
    )
    .await?;
    let stu_total = find_row_by_label(&arr_stu, 3, "TOTAL")?;
    assert_eq!(cell_num(stu_total, 5)?, 1.0);
    assert_eq!(cell_num(stu_total, 7)?, 100_000.0);
    assert_eq!(cell_num(stu_total, 8)?, 100_000.0);

    let sav_inactive = fetch_xlsx_sheet(
        &h.app,
        "/finance-reports/savings-recap/export?asOfDate=2026-12-31&isActive=false",
        "rekap-tabungan-santri-2026-12-31.xlsx",
        "Rekap Tabungan",
        "REKAP TABUNGAN SANTRI",
    )
    .await?;
    let inactive_total = find_row_by_label(&sav_inactive, 2, "TOTAL LIABILITAS TABUNGAN")?;
    assert_eq!(cell_num(inactive_total, 6)?, 0.0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn exports_all_nine_financial_reports_with_headers_and_calamine_totals(
    pool: PgPool,
) -> TestResult {
    let harness = setup_rich_harness(pool).await?;
    assert_cashbook_and_fund_exports(&harness).await?;
    assert_cash_flow_exports(&harness).await?;
    assert_gl_and_tb_exports(&harness).await?;
    assert_activity_export(&harness).await?;
    assert_balance_sheet_export(&harness).await?;
    assert_stage2_exports(&harness).await?;
    assert_unfiltered_variants(&harness).await?;
    assert_stage2_filter_variants(&harness).await?;
    assert_eq!(harness.audit.count()?, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enforces_auth_validation_defaults_and_to_date_fallback(pool: PgPool) -> TestResult {
    let h = setup_rich_harness(pool).await?;

    let (st_unauth, _, _) = send_raw(
        &h.app,
        "/finance-reports/trial-balance/export?format=xlsx",
        None,
    )
    .await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);

    let (st_forbid, _, _) = send_raw(
        &h.app,
        "/finance-reports/trial-balance/export?format=xlsx",
        Some("read-only"),
    )
    .await?;
    assert_eq!(st_forbid, StatusCode::FORBIDDEN);

    for bad_uri in [
        "/finance-reports/unknown-type/export?format=xlsx",
        "/finance-reports/student-bills/export?format=xlsx",
        "/finance-reports/trial-balance/export?format=pdf",
        "/finance-reports/cashbook/export?fromDate=2026-12-31&toDate=2026-12-01",
        "/finance-reports/trial-balance/export?asOfDate=2026-12-31&toDate=2026-12-30",
        "/finance-reports/cashbook/export?cashAccountId=not-a-uuid",
    ] {
        let (st, _, _) = send_raw(&h.app, bad_uri, Some("export-only")).await?;
        assert_eq!(st, StatusCode::BAD_REQUEST, "expected 400 for {bad_uri}");
    }

    let missing_id = Uuid::new_v4();
    for not_found_uri in [
        format!("/finance-reports/cashbook/export?cashAccountId={missing_id}"),
        format!("/finance-reports/fund-cashbook/export?fundId={missing_id}"),
        format!("/finance-reports/general-ledger/export?accountId={missing_id}"),
    ] {
        let (st, _, _) = send_raw(&h.app, &not_found_uri, Some("export-only")).await?;
        assert_eq!(
            st,
            StatusCode::NOT_FOUND,
            "expected 404 for {not_found_uri}"
        );
    }

    for (report_type, prefix, sheet, title) in [
        (
            "balance-sheet",
            "neraca-isak35",
            "Laporan Posisi Keuangan",
            "LAPORAN POSISI KEUANGAN / NERACA (ISAK 35)",
        ),
        (
            "arrears",
            "rekap-tunggakan-piutang",
            "Rekap Tunggakan",
            "REKAP PIUTANG & TUNGGAKAN SANTRI / PPDB",
        ),
        (
            "savings-recap",
            "rekap-tabungan-santri",
            "Rekap Tabungan",
            "REKAP TABUNGAN SANTRI",
        ),
    ] {
        let _ = fetch_xlsx_sheet(
            &h.app,
            &format!("/finance-reports/{report_type}/export?toDate=2026-12-31"),
            &format!("{prefix}-2026-12-31.xlsx"),
            sheet,
            title,
        )
        .await?;
    }
    Ok(())
}

fn empty_ports(identity_lookup: Arc<dyn IdentityLookupPort>) -> TestPorts {
    TestPorts {
        identity_lookup,
        academic: Arc::new(StubAcademicLookup { active_year: None }),
        student: Arc::new(StubStudentLookup {
            students: Vec::new(),
        }),
        admission: Arc::new(StubAdmissionLookup { apps: Vec::new() }),
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn handles_fail_soft_school_profile_and_bulk_router_timeout(pool: PgPool) -> TestResult {
    let actor = Uuid::new_v4();
    let tokens = vec![(
        "export-only".to_owned(),
        identity_with(actor, &["finance-reports.export"]),
    )];
    let state_down = build_state(
        pool.clone(),
        tokens.clone(),
        Arc::new(RecordingAudit::default()),
        empty_ports(Arc::new(StubIdentityLookup {
            profile: Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE")),
            delay: Duration::ZERO,
        })),
        Duration::from_secs(60),
    )?;
    let (st, _, bytes) = send_raw(
        &build_router(state_down),
        "/finance-reports/trial-balance/export?format=xlsx&asOfDate=2026-12-31",
        Some("export-only"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let mut reader = Xlsx::new(Cursor::new(bytes))?;
    let range = reader.worksheet_range("Neraca Saldo")?;
    assert_eq!(
        range.get((0, 0)),
        Some(&Data::String(DEFAULT_SCHOOL_NAME.to_owned()))
    );

    let state_slow = build_state(
        pool,
        tokens,
        Arc::new(RecordingAudit::default()),
        empty_ports(Arc::new(StubIdentityLookup {
            profile: Ok(None),
            delay: Duration::from_millis(150),
        })),
        Duration::from_millis(25),
    )?;
    let (st_timeout, _, _) = send_raw(
        &build_router(state_slow),
        "/finance-reports/trial-balance/export?format=xlsx&asOfDate=2026-12-31",
        Some("export-only"),
    )
    .await?;
    assert_eq!(st_timeout, StatusCode::REQUEST_TIMEOUT);
    Ok(())
}
