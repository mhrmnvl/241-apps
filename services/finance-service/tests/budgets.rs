use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use calamine::{Data, Reader, Xlsx};
use finance_service::app::build_router;
use finance_service::modules::budgets::domain::{
    BudgetLineDraftInput, BudgetLineRecord, BudgetPlanRecord, CashRealizationAggregateRow,
    assert_approvable_budget_plan, assert_budget_draft_status, assert_budget_line_inputs,
    assert_revisable_budget_plan, assert_valid_date_range, build_budget_realization_report,
    normalize_plan_name, summarize_active_budget_outflows, validate_resolved_budget_lines,
};
use finance_service::modules::budgets::{
    ActiveBudgetSummary, BudgetCheckResult, check_outflow_tx, get_active_budget_summary,
};
use finance_service::modules::funds::{CategoryRow, FundRow};
use finance_service::modules::ledger::{
    BalanceCheckMode, PostJournalInput, PostJournalLineInput, ReverseJournalInput,
    acquire_advisory_locks_tx, post_journal_tx, reverse_journal_tx,
};
use finance_service::platform::academic_lookup::{
    AcademicLookupPort, AcademicYearRef, ClassroomListQuery, ClassroomRef, GradeRef, SemesterRef,
};
use finance_service::platform::admission_lookup::HttpAdmissionLookup;
use finance_service::platform::admission_payments::HttpAdmissionPayments;
use finance_service::platform::identity_lookup::{
    IdentityLookupPort, PersonProfileRef, SchoolProfileRef,
};
use finance_service::platform::payroll_runs::HttpPayrollRuns;
use finance_service::platform::student_lookup::HttpStudentLookup;
use finance_service::shared::enums::{
    BudgetPlanStatus, CategoryDirection, CategoryScope, DocPrefix, FundKind, FundRestriction,
    JournalSourceType,
};
use finance_service::shared::excel::XLSX_CONTENT_TYPE;
use finance_service::shared::lock_keys::budget_check_lock_key;
use finance_service::state::FinanceState;
use jiff::Timestamp;
use jiff::civil::Date;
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

struct StubStorage;

#[async_trait]
impl ObjectStoragePort for StubStorage {
    async fn put(&self, _key: &str, _bytes: Vec<u8>, _content_type: &str) -> Result<(), AppError> {
        Ok(())
    }

    async fn get(&self, _key: &str) -> Result<StoredObject, AppError> {
        Err(AppError::not_found_text("missing"))
    }

    async fn delete(&self, _key: &str) -> Result<(), AppError> {
        Ok(())
    }
}

struct StubAcademicLookup {
    years: Result<Vec<AcademicYearRef>, AppError>,
}

#[async_trait]
impl AcademicLookupPort for StubAcademicLookup {
    async fn active_academic_year(&self) -> Result<Option<AcademicYearRef>, AppError> {
        Ok(self.years.as_ref().ok().and_then(|v| v.first().cloned()))
    }

    async fn list_academic_years(&self) -> Result<Vec<AcademicYearRef>, AppError> {
        self.years.clone()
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

struct StubIdentityLookup {
    profile: Result<Option<SchoolProfileRef>, AppError>,
}

#[async_trait]
impl IdentityLookupPort for StubIdentityLookup {
    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError> {
        self.profile.clone()
    }

    async fn resolve_profiles(
        &self,
        _user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, PersonProfileRef>, AppError> {
        Ok(HashMap::new())
    }
}

fn d(year: i16, month: i8, day: i8) -> Result<Date, Box<dyn std::error::Error>> {
    Ok(Date::new(year, month, day)?)
}

fn identity_with_perms(user_id: Uuid, perms: &[&str]) -> Identity {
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
        name: "MTs Persis 241 Al-Ikhlash".to_owned(),
        email: Some("info@mts241.sch.id".to_owned()),
        phone: Some("0262-123456".to_owned()),
        nsm: Some("121232050001".to_owned()),
        npsn: Some("20277777".to_owned()),
        address: Some("Jl. Raya Garut No. 241".to_owned()),
    }
}

fn build_state(
    pool: PgPool,
    identity: Arc<dyn IdentityPort>,
    audit: Arc<RecordingAudit>,
    academic_lookup: Arc<dyn AcademicLookupPort>,
    identity_lookup: Arc<dyn IdentityLookupPort>,
) -> Result<FinanceState, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http, "test-token".to_owned(), Duration::from_secs(2));
    let student_lookup = Arc::new(HttpStudentLookup::new(
        client.clone(),
        "http://127.0.0.1:1",
        Arc::clone(&identity_lookup),
    ));
    Ok(FinanceState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        identity,
        audit_log: audit,
        storage: Arc::new(StubStorage),
        academic_lookup,
        student_lookup,
        identity_lookup,
        payroll_runs: Arc::new(HttpPayrollRuns::new(client.clone(), "http://127.0.0.1:1")),
        admission_lookup: Arc::new(HttpAdmissionLookup::new(client.clone(), None)),
        admission_payments: Arc::new(HttpAdmissionPayments::new(client, None)),
    })
}

async fn send_json(
    router: axum::Router,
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
    let resp = router.oneshot(req).await?;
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
    router: axum::Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
) -> Result<(StatusCode, axum::http::HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let req = builder.body(Body::empty())?;
    let resp = router.oneshot(req).await?;
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await?;
    Ok((status, headers, bytes.to_vec()))
}

async fn lookup_fund_id(pool: &PgPool, code: &str) -> Result<Uuid, Box<dyn std::error::Error>> {
    let id: Uuid =
        sqlx::query_scalar("SELECT id FROM funds WHERE code = $1 AND deleted_at IS NULL")
            .bind(code)
            .fetch_one(pool)
            .await?;
    Ok(id)
}

async fn lookup_account_id(pool: &PgPool, code: &str) -> Result<Uuid, Box<dyn std::error::Error>> {
    let id: Uuid =
        sqlx::query_scalar("SELECT id FROM accounts WHERE code = $1 AND deleted_at IS NULL")
            .bind(code)
            .fetch_one(pool)
            .await?;
    Ok(id)
}

async fn lookup_category_id(
    pool: &PgPool,
    fund_code: &str,
    cat_code: &str,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let id: Uuid = sqlx::query_scalar(
        "SELECT tc.id FROM transaction_categories tc \
         JOIN funds f ON f.id = tc.fund_id \
         WHERE f.code = $1 AND tc.code = $2 AND tc.deleted_at IS NULL",
    )
    .bind(fund_code)
    .bind(cat_code)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

fn sample_fund(id: Uuid, code: &str, kind: FundKind, is_active: bool) -> FundRow {
    let now = Timestamp::now();
    FundRow {
        id,
        code: code.to_owned(),
        name: format!("Dana {code}"),
        restriction: FundRestriction::Unrestricted,
        kind,
        description: None,
        is_system: kind == FundKind::Savings,
        is_active,
        sort_order: 1,
        created_at: now,
        updated_at: now,
    }
}

fn sample_cat(
    id: Uuid,
    fund_id: Uuid,
    code: &str,
    direction: CategoryDirection,
    is_active: bool,
) -> CategoryRow {
    let now = Timestamp::now();
    CategoryRow {
        id,
        fund_id,
        code: code.to_owned(),
        name: format!("Kategori {code}"),
        direction,
        scope: CategoryScope::General,
        coa_account_id: Uuid::new_v4(),
        is_active,
        created_at: now,
        updated_at: now,
    }
}

fn assert_err_code<T>(
    res: Result<T, AppError>,
    expected_status: StatusCode,
    expected_code: Option<&str>,
) {
    let err = res.err();
    assert!(err.is_some());
    if let Some(app_err) = err {
        assert_eq!(app_err.status_code(), expected_status);
        let actual_code = match &app_err {
            AppError::BadRequest(refusal) | AppError::Conflict(refusal) => {
                Some(refusal.code.as_str())
            }
            _ => None,
        };
        assert_eq!(actual_code, expected_code);
    }
}

#[test]
fn domain_validates_plan_name_and_date_range() -> TestResult {
    let start = d(2026, 7, 1)?;
    let end = d(2027, 6, 30)?;
    assert_err_code(
        normalize_plan_name("   "),
        StatusCode::BAD_REQUEST,
        Some("INVALID_BUDGET_CONFIGURATION"),
    );
    assert_err_code(
        normalize_plan_name(&"a".repeat(151)),
        StatusCode::BAD_REQUEST,
        Some("INVALID_BUDGET_CONFIGURATION"),
    );
    assert_eq!(normalize_plan_name("  RAPBM 2026  ")?, "RAPBM 2026");
    assert!(assert_valid_date_range(start, end).is_ok());
    assert_err_code(
        assert_valid_date_range(start, start),
        StatusCode::BAD_REQUEST,
        Some("INVALID_BUDGET_CONFIGURATION"),
    );
    assert_err_code(
        assert_valid_date_range(end, start),
        StatusCode::BAD_REQUEST,
        Some("INVALID_BUDGET_CONFIGURATION"),
    );
    Ok(())
}

#[test]
fn domain_validates_empty_zero_and_duplicate_line_inputs() {
    assert_err_code(
        assert_budget_line_inputs(&[]),
        StatusCode::BAD_REQUEST,
        Some("BUDGET_PLAN_EMPTY"),
    );
    let (f_spp, c_spp_out) = (Uuid::new_v4(), Uuid::new_v4());
    let zero_line = BudgetLineDraftInput {
        fund_id: f_spp,
        category_id: c_spp_out,
        planned_amount: 0,
        note: None,
    };
    assert_err_code(
        assert_budget_line_inputs(&[zero_line]),
        StatusCode::BAD_REQUEST,
        Some("INVALID_BUDGET_CONFIGURATION"),
    );
    let dup = BudgetLineDraftInput {
        fund_id: f_spp,
        category_id: c_spp_out,
        planned_amount: 100_000,
        note: None,
    };
    assert_err_code(
        assert_budget_line_inputs(&[dup.clone(), dup]),
        StatusCode::BAD_REQUEST,
        Some("INVALID_BUDGET_CONFIGURATION"),
    );
}

#[test]
fn domain_rejects_savings_and_inactive_fund_or_category() {
    let (f_spp, f_sav, f_off) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (c_out, c_sav, c_off) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let funds: HashMap<_, _> = [
        sample_fund(f_spp, "SPP", FundKind::Operational, true),
        sample_fund(f_sav, "TABUNGAN", FundKind::Savings, true),
        sample_fund(f_off, "OLD", FundKind::Operational, false),
    ]
    .into_iter()
    .map(|f| (f.id, f))
    .collect();
    let cats: HashMap<_, _> = [
        sample_cat(c_out, f_spp, "ATK", CategoryDirection::Outflow, true),
        sample_cat(c_sav, f_sav, "SETOR", CategoryDirection::Inflow, true),
        sample_cat(c_off, f_spp, "OLD_CAT", CategoryDirection::Outflow, false),
    ]
    .into_iter()
    .map(|c| (c.id, c))
    .collect();
    for (fid, cid, st, code) in [
        (
            f_sav,
            c_sav,
            StatusCode::CONFLICT,
            Some("SAVINGS_TRANSFER_FORBIDDEN"),
        ),
        (
            f_off,
            c_out,
            StatusCode::BAD_REQUEST,
            Some("INVALID_BUDGET_CONFIGURATION"),
        ),
        (
            f_spp,
            c_off,
            StatusCode::BAD_REQUEST,
            Some("INVALID_BUDGET_CONFIGURATION"),
        ),
    ] {
        let input = [BudgetLineDraftInput {
            fund_id: fid,
            category_id: cid,
            planned_amount: 100_000,
            note: None,
        }];
        let res = validate_resolved_budget_lines(&input, &funds, &cats);
        assert_err_code(res, st, code);
    }
}

#[test]
fn domain_enforces_draft_approve_and_approved_revise_transitions() -> TestResult {
    assert_err_code(
        assert_budget_draft_status(BudgetPlanStatus::Approved),
        StatusCode::CONFLICT,
        Some("BUDGET_PLAN_NOT_DRAFT"),
    );
    let empty_draft = sample_empty_draft(d(2026, 7, 1)?, d(2027, 6, 30)?);
    assert_err_code(
        assert_approvable_budget_plan(&empty_draft),
        StatusCode::BAD_REQUEST,
        Some("BUDGET_PLAN_EMPTY"),
    );
    assert_err_code(
        assert_revisable_budget_plan(&empty_draft),
        StatusCode::CONFLICT,
        None,
    );
    Ok(())
}

fn sample_empty_draft(start_date: Date, end_date: Date) -> BudgetPlanRecord {
    BudgetPlanRecord {
        id: Uuid::new_v4(),
        academic_year_id: Uuid::new_v4(),
        name: "RAPBM 2026".to_owned(),
        start_date,
        end_date,
        version: 1,
        status: BudgetPlanStatus::Draft,
        approved_by: None,
        approved_at: None,
        created_by: Some(Uuid::new_v4()),
        created_at: Timestamp::now(),
        updated_at: Timestamp::now(),
        lines: Vec::new(),
    }
}

fn make_budget_line(
    plan_id: Uuid,
    fund: (Uuid, &str),
    cat: (Uuid, &str, CategoryDirection),
    planned_amount: i64,
) -> BudgetLineRecord {
    let now = Timestamp::now();
    BudgetLineRecord {
        id: Uuid::new_v4(),
        budget_plan_id: plan_id,
        fund_id: fund.0,
        category_id: cat.0,
        planned_amount,
        note: None,
        created_at: now,
        updated_at: now,
        fund_code: fund.1.to_owned(),
        fund_name: fund.1.to_owned(),
        fund_kind: FundKind::Operational,
        fund_restriction: FundRestriction::Unrestricted,
        category_code: cat.1.to_owned(),
        category_name: cat.1.to_owned(),
        category_direction: cat.2,
    }
}

fn make_agg_row(
    fund: (Uuid, &str),
    cat: (Uuid, &str, CategoryDirection),
    inflow_realized: i64,
    outflow_realized: i64,
) -> CashRealizationAggregateRow {
    CashRealizationAggregateRow {
        fund_id: fund.0,
        fund_code: fund.1.to_owned(),
        fund_name: fund.1.to_owned(),
        fund_kind: FundKind::Operational,
        fund_restriction: FundRestriction::Unrestricted,
        category_id: cat.0,
        category_code: cat.1.to_owned(),
        category_name: cat.1.to_owned(),
        category_direction: cat.2,
        inflow_realized,
        outflow_realized,
    }
}

fn sample_realization_fixture()
-> Result<(BudgetPlanRecord, Vec<CashRealizationAggregateRow>), Box<dyn std::error::Error>> {
    let now = Timestamp::now();
    let plan_id = Uuid::new_v4();
    let ppdb = (Uuid::new_v4(), "PPDB");
    let spp = (Uuid::new_v4(), "SPP");
    let c_in = (Uuid::new_v4(), "PPDB_IN", CategoryDirection::Inflow);
    let c_out = (Uuid::new_v4(), "ATK", CategoryDirection::Outflow);
    let c_unb = (Uuid::new_v4(), "LAINNYA", CategoryDirection::Inflow);
    let mut plan = sample_empty_draft(d(2026, 7, 1)?, d(2027, 6, 30)?);
    plan.id = plan_id;
    plan.status = BudgetPlanStatus::Approved;
    plan.approved_by = Some(Uuid::new_v4());
    plan.approved_at = Some(now);
    plan.lines = vec![
        make_budget_line(plan_id, ppdb, c_in, 1_500_000),
        make_budget_line(plan_id, spp, c_out, 300_000),
    ];
    let aggs = vec![
        make_agg_row(ppdb, c_in, 500_000, 0),
        make_agg_row(spp, c_out, 0, 450_000),
        make_agg_row(spp, c_unb, 50_000, 0),
    ];
    Ok((plan, aggs))
}

#[test]
fn domain_computes_realization_over_budget_and_summary() -> TestResult {
    let (plan, aggregates) = sample_realization_fixture()?;
    let plan_id = plan.id;
    let report = build_budget_realization_report(plan.clone(), &aggregates);
    assert_eq!(report.lines[0].absorption_percent, Some(33.33));
    assert!(!report.lines[0].is_over_budget);
    assert_eq!(report.lines[1].remaining_amount, -150_000);
    assert_eq!(report.lines[1].absorption_percent, Some(150.0));
    assert!(report.lines[1].is_over_budget);
    assert_eq!(report.unbudgeted_lines.len(), 1);
    assert_eq!(report.totals.planned_inflow, 1_500_000);
    assert_eq!(report.totals.total_inflow_realized, 550_000);
    assert_eq!(report.totals.inflow_realization_percent, Some(33.33));
    assert_eq!(report.totals.outflow_absorption_percent, Some(150.0));
    assert_eq!(report.totals.over_budget_categories_count, 1);

    let summary = summarize_active_budget_outflows(plan, &aggregates);
    assert_eq!(
        summary,
        ActiveBudgetSummary {
            active_budget_plan_id: Some(plan_id),
            active_budget_absorption_percent: Some(150.0),
            over_budget_categories_count: 1,
        }
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn budget_lifecycle_versioning_permissions_and_audit_logs(pool: PgPool) -> TestResult {
    let ay_id = Uuid::new_v4();
    let actor_id = Uuid::new_v4();
    let identity = Arc::new(MapIdentity::with_entries(vec![
        (
            "full".to_owned(),
            identity_with_perms(
                actor_id,
                &[
                    "finance-budgets.read",
                    "finance-budgets.manage",
                    "finance-budgets.approve",
                ],
            ),
        ),
        (
            "read-only".to_owned(),
            identity_with_perms(actor_id, &["finance-budgets.read"]),
        ),
    ]));
    let audit = Arc::new(RecordingAudit::default());
    let academic = Arc::new(StubAcademicLookup {
        years: Ok(vec![AcademicYearRef {
            id: ay_id,
            name: "2026/2027".to_owned(),
        }]),
    });
    let id_lookup = Arc::new(StubIdentityLookup {
        profile: Ok(Some(sample_profile())),
    });
    let state = build_state(pool.clone(), identity, audit.clone(), academic, id_lookup)?;
    let router = build_router(state);

    let fund_ppdb = lookup_fund_id(&pool, "PPDB").await?;
    let cat_ppdb_in = lookup_category_id(&pool, "PPDB", "PENDAFTARAN_PPDB").await?;
    let fund_spp = lookup_fund_id(&pool, "SPP").await?;
    let cat_spp_out = lookup_category_id(&pool, "SPP", "OPERASIONAL_UTILITAS").await?;

    let (status, _) = send_json(
        router.clone(),
        Method::POST,
        "/finance-budgets",
        Some("read-only"),
        Some(json!({
            "academicYearId": ay_id,
            "name": "RAPBM 2026/2027",
            "startDate": "2026-07-01",
            "endDate": "2027-06-30",
            "lines": [{ "fundId": fund_ppdb, "categoryId": cat_ppdb_in, "plannedAmount": 1_500_000 }]
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-budgets",
        Some("full"),
        Some(json!({
            "academicYearId": Uuid::new_v4(),
            "name": "RAPBM Unknown AY",
            "startDate": "2026-07-01",
            "endDate": "2027-06-30",
            "lines": [{ "fundId": fund_ppdb, "categoryId": cat_ppdb_in, "plannedAmount": 1_500_000 }]
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");

    let (status, created) = send_json(
        router.clone(),
        Method::POST,
        "/finance-budgets",
        Some("full"),
        Some(json!({
            "academicYearId": ay_id,
            "name": "RAPBM 2026/2027",
            "startDate": "2026-07-01",
            "endDate": "2027-06-30",
            "lines": [
                { "fundId": fund_ppdb, "categoryId": cat_ppdb_in, "plannedAmount": 1_500_000, "note": "Target PPDB" },
                { "fundId": fund_spp, "categoryId": cat_spp_out, "plannedAmount": 300_000, "note": "Pagu ATK" }
            ]
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let v1_id = created["data"]["id"].as_str().ok_or("missing v1 id")?;
    assert_eq!(created["data"]["version"], 1);
    assert_eq!(created["data"]["status"], "DRAFT");
    assert_eq!(created["data"]["startDate"], "2026-07-01");
    assert_eq!(created["data"]["endDate"], "2027-06-30");
    assert_eq!(created["data"]["totalPlannedInflow"], 1_500_000);
    assert_eq!(created["data"]["totalPlannedOutflow"], 300_000);

    let (status, updated) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-budgets/{v1_id}"),
        Some("full"),
        Some(json!({
            "name": "RAPBM 2026/2027 Revisi Awal",
            "lines": [
                { "fundId": fund_ppdb, "categoryId": cat_ppdb_in, "plannedAmount": 2_000_000 },
                { "fundId": fund_spp, "categoryId": cat_spp_out, "plannedAmount": 400_000 }
            ]
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["data"]["name"], "RAPBM 2026/2027 Revisi Awal");
    assert_eq!(updated["data"]["totalPlannedInflow"], 2_000_000);
    assert_eq!(updated["data"]["totalPlannedOutflow"], 400_000);

    let (status, approved) = send_json(
        router.clone(),
        Method::POST,
        &format!("/finance-budgets/{v1_id}/approve"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK, "{approved}");
    assert_eq!(approved["data"]["status"], "APPROVED");
    assert_eq!(approved["data"]["approvedBy"], actor_id.to_string());

    let (status, err) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-budgets/{v1_id}"),
        Some("full"),
        Some(json!({ "name": "Nope" })),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(err["code"], "BUDGET_PLAN_NOT_DRAFT");

    let (status, revised) = send_json(
        router.clone(),
        Method::POST,
        &format!("/finance-budgets/{v1_id}/revise"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED, "{revised}");
    let v2_id = revised["data"]["id"].as_str().ok_or("missing v2 id")?;
    assert_eq!(revised["data"]["version"], 2);
    assert_eq!(revised["data"]["status"], "DRAFT");
    assert_eq!(revised["data"]["lines"].as_array().map(Vec::len), Some(2));

    let (status, _) = send_json(
        router.clone(),
        Method::POST,
        &format!("/finance-budgets/{v2_id}/revise"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);

    let (status, approved_v2) = send_json(
        router.clone(),
        Method::POST,
        &format!("/finance-budgets/{v2_id}/approve"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK, "{approved_v2}");
    assert_eq!(approved_v2["data"]["status"], "APPROVED");

    let (status, fetched_v1) = send_json(
        router.clone(),
        Method::GET,
        &format!("/finance-budgets/{v1_id}"),
        Some("read-only"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched_v1["data"]["status"], "SUPERSEDED");

    let (status, list) = send_json(
        router.clone(),
        Method::GET,
        &format!("/finance-budgets?academicYearId={ay_id}&status=APPROVED"),
        Some("read-only"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let items = list["data"].as_array().ok_or("expected array")?;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["id"], v2_id);

    let actions: Vec<String> = audit
        .snapshot()?
        .into_iter()
        .map(|entry| entry.action)
        .collect();
    assert_eq!(
        actions,
        vec![
            "finance-budgets.manage",
            "finance-budgets.manage",
            "finance-budgets.approve",
            "finance-budgets.manage",
            "finance-budgets.approve",
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_approve_leaves_exactly_one_approved_plan_per_academic_year(
    pool: PgPool,
) -> TestResult {
    let ay_id = Uuid::new_v4();
    let actor_id = Uuid::new_v4();
    let identity = Arc::new(MapIdentity::with_entries(vec![(
        "full".to_owned(),
        identity_with_perms(
            actor_id,
            &[
                "finance-budgets.read",
                "finance-budgets.manage",
                "finance-budgets.approve",
            ],
        ),
    )]));
    let audit = Arc::new(RecordingAudit::default());
    let academic = Arc::new(StubAcademicLookup {
        years: Ok(vec![AcademicYearRef {
            id: ay_id,
            name: "2026/2027".to_owned(),
        }]),
    });
    let id_lookup = Arc::new(StubIdentityLookup { profile: Ok(None) });
    let state = build_state(pool.clone(), identity, audit, academic, id_lookup)?;
    let router = build_router(state);

    let fund_spp = lookup_fund_id(&pool, "SPP").await?;
    let cat_spp_out = lookup_category_id(&pool, "SPP", "OPERASIONAL_UTILITAS").await?;

    let payload = json!({
        "academicYearId": ay_id,
        "name": "RAPBM Race",
        "startDate": "2026-07-01",
        "endDate": "2027-06-30",
        "lines": [{ "fundId": fund_spp, "categoryId": cat_spp_out, "plannedAmount": 500_000 }]
    });

    let (s1, p1) = send_json(
        router.clone(),
        Method::POST,
        "/finance-budgets",
        Some("full"),
        Some(payload.clone()),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    let (s2, p2) = send_json(
        router.clone(),
        Method::POST,
        "/finance-budgets",
        Some("full"),
        Some(payload),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);

    let id1 = p1["data"]["id"].as_str().ok_or("id1")?.to_owned();
    let id2 = p2["data"]["id"].as_str().ok_or("id2")?.to_owned();

    let url1 = format!("/finance-budgets/{id1}/approve");
    let url2 = format!("/finance-budgets/{id2}/approve");
    let (r1, r2) = tokio::join!(
        send_json(router.clone(), Method::POST, &url1, Some("full"), None),
        send_json(router.clone(), Method::POST, &url2, Some("full"), None),
    );
    assert_eq!(r1?.0, StatusCode::OK);
    assert_eq!(r2?.0, StatusCode::OK);

    let approved_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM budget_plans WHERE academic_year_id = $1 AND status = 'APPROVED'",
    )
    .bind(ay_id)
    .fetch_one(&pool)
    .await?;
    let superseded_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM budget_plans WHERE academic_year_id = $1 AND status = 'SUPERSEDED'",
    )
    .bind(ay_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(approved_count, 1);
    assert_eq!(superseded_count, 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn realization_nets_reversals_checks_outflow_with_lock_and_exports_xlsx(
    pool: PgPool,
) -> TestResult {
    let ay_id = Uuid::new_v4();
    let actor_id = Uuid::new_v4();
    let identity = Arc::new(MapIdentity::with_entries(vec![
        (
            "full".to_owned(),
            identity_with_perms(
                actor_id,
                &[
                    "finance-budgets.read",
                    "finance-budgets.manage",
                    "finance-budgets.approve",
                    "finance-reports.export",
                ],
            ),
        ),
        (
            "read-only".to_owned(),
            identity_with_perms(actor_id, &["finance-budgets.read"]),
        ),
        (
            "export-only".to_owned(),
            identity_with_perms(actor_id, &["finance-reports.export"]),
        ),
    ]));
    let audit = Arc::new(RecordingAudit::default());
    let academic = Arc::new(StubAcademicLookup {
        years: Ok(vec![AcademicYearRef {
            id: ay_id,
            name: "2026/2027".to_owned(),
        }]),
    });
    let id_lookup = Arc::new(StubIdentityLookup {
        profile: Ok(Some(sample_profile())),
    });
    let state = build_state(pool.clone(), identity, audit, academic, id_lookup)?;
    let router = build_router(state);

    let acc_cash = lookup_account_id(&pool, "1101").await?;
    let acc_rev_ppdb = lookup_account_id(&pool, "4102").await?;
    let acc_rev_spp = lookup_account_id(&pool, "4101").await?;
    let acc_exp_ops = lookup_account_id(&pool, "5106").await?;
    let acc_equity = lookup_account_id(&pool, "3101").await?;

    let fund_ppdb = lookup_fund_id(&pool, "PPDB").await?;
    let cat_ppdb_in = lookup_category_id(&pool, "PPDB", "PENDAFTARAN_PPDB").await?;
    let fund_spp = lookup_fund_id(&pool, "SPP").await?;
    let cat_spp_in = lookup_category_id(&pool, "SPP", "UANG_SPP").await?;
    let cat_spp_out = lookup_category_id(&pool, "SPP", "OPERASIONAL_UTILITAS").await?;
    let cat_spp_unb_out = lookup_category_id(&pool, "SPP", "TRANSPORT_PERJALANAN").await?;

    let (st, created) = send_json(
        router.clone(),
        Method::POST,
        "/finance-budgets",
        Some("full"),
        Some(json!({
            "academicYearId": ay_id,
            "name": "RAPBM 2026/2027",
            "startDate": "2026-07-01",
            "endDate": "2027-06-30",
            "lines": [
                { "fundId": fund_ppdb, "categoryId": cat_ppdb_in, "plannedAmount": 1_000_000 },
                { "fundId": fund_spp, "categoryId": cat_spp_out, "plannedAmount": 200_000 }
            ]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "{created}");
    let plan_id = Uuid::parse_str(created["data"]["id"].as_str().ok_or("plan id")?)?;
    let (st, _) = send_json(
        router.clone(),
        Method::POST,
        &format!("/finance-budgets/{plan_id}/approve"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    {
        let mut tx = pool.begin().await?;
        post_journal_tx(
            &mut tx,
            PostJournalInput {
                entry_date: d(2026, 7, 1)?,
                description: "Saldo awal SPP".to_owned(),
                doc_prefix: Some(DocPrefix::Ju),
                entry_number: None,
                source_type: JournalSourceType::OpeningBalance,
                source_id: None,
                source_ref: None,
                created_by: actor_id,
                check_balances: BalanceCheckMode::None,
                lines: vec![
                    PostJournalLineInput {
                        account_id: acc_cash,
                        fund_id: Some(fund_spp),
                        category_id: None,
                        debit: 2_000_000,
                        credit: 0,
                        memo: None,
                    },
                    PostJournalLineInput {
                        account_id: acc_equity,
                        fund_id: Some(fund_spp),
                        category_id: None,
                        debit: 0,
                        credit: 2_000_000,
                        memo: None,
                    },
                ],
            },
        )
        .await?;

        post_journal_tx(
            &mut tx,
            PostJournalInput {
                entry_date: d(2026, 8, 10)?,
                description: "Pendaftaran PPDB".to_owned(),
                doc_prefix: Some(DocPrefix::Km),
                entry_number: None,
                source_type: JournalSourceType::AdmissionImport,
                source_id: None,
                source_ref: None,
                created_by: actor_id,
                check_balances: BalanceCheckMode::None,
                lines: vec![
                    PostJournalLineInput {
                        account_id: acc_cash,
                        fund_id: Some(fund_ppdb),
                        category_id: None,
                        debit: 500_000,
                        credit: 0,
                        memo: None,
                    },
                    PostJournalLineInput {
                        account_id: acc_rev_ppdb,
                        fund_id: Some(fund_ppdb),
                        category_id: Some(cat_ppdb_in),
                        debit: 0,
                        credit: 500_000,
                        memo: None,
                    },
                ],
            },
        )
        .await?;

        let outflow_kept = post_journal_tx(
            &mut tx,
            PostJournalInput {
                entry_date: d(2026, 8, 12)?,
                description: "Beli ATK".to_owned(),
                doc_prefix: Some(DocPrefix::Kk),
                entry_number: None,
                source_type: JournalSourceType::CashOutflow,
                source_id: None,
                source_ref: None,
                created_by: actor_id,
                check_balances: BalanceCheckMode::Auto,
                lines: vec![
                    PostJournalLineInput {
                        account_id: acc_exp_ops,
                        fund_id: Some(fund_spp),
                        category_id: Some(cat_spp_out),
                        debit: 150_000,
                        credit: 0,
                        memo: None,
                    },
                    PostJournalLineInput {
                        account_id: acc_cash,
                        fund_id: Some(fund_spp),
                        category_id: None,
                        debit: 0,
                        credit: 150_000,
                        memo: None,
                    },
                ],
            },
        )
        .await?;
        assert_ne!(outflow_kept.id, Uuid::nil());

        let outflow_to_reverse = post_journal_tx(
            &mut tx,
            PostJournalInput {
                entry_date: d(2026, 8, 14)?,
                description: "Beli ATK salah".to_owned(),
                doc_prefix: Some(DocPrefix::Kk),
                entry_number: None,
                source_type: JournalSourceType::CashOutflow,
                source_id: None,
                source_ref: None,
                created_by: actor_id,
                check_balances: BalanceCheckMode::Auto,
                lines: vec![
                    PostJournalLineInput {
                        account_id: acc_exp_ops,
                        fund_id: Some(fund_spp),
                        category_id: Some(cat_spp_out),
                        debit: 120_000,
                        credit: 0,
                        memo: None,
                    },
                    PostJournalLineInput {
                        account_id: acc_cash,
                        fund_id: Some(fund_spp),
                        category_id: None,
                        debit: 0,
                        credit: 120_000,
                        memo: None,
                    },
                ],
            },
        )
        .await?;

        reverse_journal_tx(
            &mut tx,
            ReverseJournalInput {
                journal_entry_id: outflow_to_reverse.id,
                reversed_by: actor_id,
                reversal_date: Some(d(2026, 8, 15)?),
                description: Some("Batal salah nominal".to_owned()),
                check_balances: false,
            },
        )
        .await?;

        post_journal_tx(
            &mut tx,
            PostJournalInput {
                entry_date: d(2026, 8, 20)?,
                description: "Transport unbudgeted".to_owned(),
                doc_prefix: Some(DocPrefix::Kk),
                entry_number: None,
                source_type: JournalSourceType::CashOutflow,
                source_id: None,
                source_ref: None,
                created_by: actor_id,
                check_balances: BalanceCheckMode::Auto,
                lines: vec![
                    PostJournalLineInput {
                        account_id: acc_exp_ops,
                        fund_id: Some(fund_spp),
                        category_id: Some(cat_spp_unb_out),
                        debit: 50_000,
                        credit: 0,
                        memo: None,
                    },
                    PostJournalLineInput {
                        account_id: acc_cash,
                        fund_id: Some(fund_spp),
                        category_id: None,
                        debit: 0,
                        credit: 50_000,
                        memo: None,
                    },
                ],
            },
        )
        .await?;

        post_journal_tx(
            &mut tx,
            PostJournalInput {
                entry_date: d(2026, 6, 15)?,
                description: "Di luar periode".to_owned(),
                doc_prefix: Some(DocPrefix::Km),
                entry_number: None,
                source_type: JournalSourceType::CashInflow,
                source_id: None,
                source_ref: None,
                created_by: actor_id,
                check_balances: BalanceCheckMode::None,
                lines: vec![
                    PostJournalLineInput {
                        account_id: acc_cash,
                        fund_id: Some(fund_spp),
                        category_id: None,
                        debit: 999_000,
                        credit: 0,
                        memo: None,
                    },
                    PostJournalLineInput {
                        account_id: acc_rev_spp,
                        fund_id: Some(fund_spp),
                        category_id: Some(cat_spp_in),
                        debit: 0,
                        credit: 999_000,
                        memo: None,
                    },
                ],
            },
        )
        .await?;
        tx.commit().await?;
    }

    let (st, real) = send_json(
        router.clone(),
        Method::GET,
        &format!("/finance-budgets/{plan_id}/realization"),
        Some("read-only"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "{real}");
    assert_eq!(real["data"]["totals"]["plannedInflow"], 1_000_000);
    assert_eq!(real["data"]["totals"]["realizedInflow"], 500_000);
    assert_eq!(real["data"]["totals"]["plannedOutflow"], 200_000);
    assert_eq!(real["data"]["totals"]["realizedOutflow"], 150_000);
    assert_eq!(real["data"]["totals"]["unbudgetedOutflow"], 50_000);
    assert_eq!(real["data"]["totals"]["totalOutflowRealized"], 200_000);
    assert_eq!(real["data"]["totals"]["outflowAbsorptionPercent"], 75.0);
    assert_eq!(real["data"]["totals"]["overBudgetCategoriesCount"], 0);

    {
        let mut tx = pool.begin().await?;
        let over: BudgetCheckResult =
            check_outflow_tx(&mut tx, d(2026, 9, 1)?, fund_spp, cat_spp_out, 80_000).await?;
        assert!(over.has_active_budget);
        assert_eq!(over.budget_plan_id, Some(plan_id));
        assert!(over.budget_line_id.is_some());
        assert_eq!(over.planned_amount, Some(200_000));
        assert_eq!(over.realized_before, 150_000);
        assert_eq!(over.projected_amount, 230_000);
        assert_eq!(over.overage, 30_000);
        assert!(over.exceeded);

        let unbudgeted =
            check_outflow_tx(&mut tx, d(2026, 9, 1)?, fund_spp, cat_spp_unb_out, 900_000).await?;
        assert!(unbudgeted.has_active_budget);
        assert_eq!(unbudgeted.budget_plan_id, Some(plan_id));
        assert_eq!(unbudgeted.budget_line_id, None);
        assert!(!unbudgeted.exceeded);

        let outside =
            check_outflow_tx(&mut tx, d(2025, 1, 1)?, fund_spp, cat_spp_out, 900_000).await?;
        assert!(!outside.has_active_budget);
        assert_eq!(outside.budget_plan_id, None);
        assert!(!outside.exceeded);
        tx.rollback().await?;
    }

    {
        let mut lock_tx = pool.begin().await?;
        let key = budget_check_lock_key(plan_id, fund_spp, cat_spp_out);
        acquire_advisory_locks_tx(&mut lock_tx, &[key]).await?;

        let pool_clone = pool.clone();
        let lock_check_date = d(2026, 9, 2)?;
        let waiter = tokio::spawn(async move {
            let mut tx2 = pool_clone.begin().await?;
            let res =
                check_outflow_tx(&mut tx2, lock_check_date, fund_spp, cat_spp_out, 10_000).await?;
            tx2.commit().await?;
            Ok::<BudgetCheckResult, Box<dyn std::error::Error + Send + Sync>>(res)
        });

        tokio::time::sleep(Duration::from_millis(80)).await;
        assert!(!waiter.is_finished());
        lock_tx.commit().await?;
        let res = waiter
            .await?
            .map_err(|err| format!("waiter failed: {err}"))?;
        assert!(!res.exceeded);
    }

    let summary = get_active_budget_summary(&pool, d(2026, 9, 1)?).await?;
    assert_eq!(
        summary,
        ActiveBudgetSummary {
            active_budget_plan_id: Some(plan_id),
            active_budget_absorption_percent: Some(75.0),
            over_budget_categories_count: 0,
        }
    );
    let no_summary = get_active_budget_summary(&pool, d(2025, 1, 1)?).await?;
    assert_eq!(
        no_summary,
        ActiveBudgetSummary {
            active_budget_plan_id: None,
            active_budget_absorption_percent: None,
            over_budget_categories_count: 0,
        }
    );

    let (st_read_only, _, _) = send_raw(
        router.clone(),
        Method::GET,
        &format!("/finance-budgets/{plan_id}/realization/export"),
        Some("read-only"),
    )
    .await?;
    assert_eq!(st_read_only, StatusCode::FORBIDDEN);

    let (st_export_only, _, _) = send_raw(
        router.clone(),
        Method::GET,
        &format!("/finance-budgets/{plan_id}/realization/export"),
        Some("export-only"),
    )
    .await?;
    assert_eq!(st_export_only, StatusCode::FORBIDDEN);

    let (st_ok, headers, xlsx_bytes) = send_raw(
        router.clone(),
        Method::GET,
        &format!("/finance-budgets/{plan_id}/realization/export"),
        Some("full"),
    )
    .await?;
    assert_eq!(st_ok, StatusCode::OK);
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
    let disp = headers
        .get(header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .ok_or("missing content-disposition")?;
    assert!(
        disp.contains("attachment; filename=\"realisasi-rapbm-v1-2026-07-01-2027-06-30.xlsx\"")
    );

    let mut reader = Xlsx::new(Cursor::new(xlsx_bytes))?;
    let range = reader.worksheet_range("Realisasi RAPBM")?;
    assert_eq!(
        range.get((0, 0)),
        Some(&Data::String("MTs Persis 241 Al-Ikhlash".to_owned()))
    );
    assert_eq!(
        range.get((2, 0)),
        Some(&Data::String(
            "LAPORAN REALISASI ANGGARAN (RAPBM)".to_owned()
        ))
    );

    let mut found_inflow_total = false;
    let mut found_outflow_total = false;
    let mut found_unbudgeted = false;
    let mut found_surplus = false;
    for row in range.rows() {
        if let Some(Data::String(label)) = row.first() {
            if label == "Total Penerimaan RAPBM" {
                assert_eq!(row.get(4), Some(&Data::Float(1_000_000.0)));
                assert_eq!(row.get(5), Some(&Data::Float(500_000.0)));
                assert_eq!(row.get(6), Some(&Data::Float(500_000.0)));
                found_inflow_total = true;
            } else if label == "Total Pengeluaran RAPBM" {
                assert_eq!(row.get(4), Some(&Data::Float(200_000.0)));
                assert_eq!(row.get(5), Some(&Data::Float(150_000.0)));
                assert_eq!(row.get(6), Some(&Data::Float(50_000.0)));
                found_outflow_total = true;
            } else if label == "REALISASI DI LUAR PAGU (UNBUDGETED)" {
                found_unbudgeted = true;
            } else if label == "SURPLUS / (DEFISIT) BERSIH" {
                assert_eq!(row.get(4), Some(&Data::Float(800_000.0)));
                assert_eq!(row.get(5), Some(&Data::Float(300_000.0)));
                assert_eq!(row.get(6), Some(&Data::Float(500_000.0)));
                found_surplus = true;
            }
        }
    }
    assert!(found_inflow_total);
    assert!(found_outflow_total);
    assert!(found_unbudgeted);
    assert!(found_surplus);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn http_validation_fail_closed_academic_and_fail_soft_export_profile(
    pool: PgPool,
) -> TestResult {
    let ay_id = Uuid::new_v4();
    let actor_id = Uuid::new_v4();
    let identity = Arc::new(MapIdentity::with_entries(vec![(
        "full".to_owned(),
        identity_with_perms(
            actor_id,
            &[
                "finance-budgets.read",
                "finance-budgets.manage",
                "finance-budgets.approve",
                "finance-reports.export",
            ],
        ),
    )]));
    let audit = Arc::new(RecordingAudit::default());
    let failing_academic = Arc::new(StubAcademicLookup {
        years: Err(AppError::service_unavailable_text("academic down")),
    });
    let failing_id_lookup = Arc::new(StubIdentityLookup {
        profile: Err(AppError::service_unavailable_text("identity down")),
    });
    let fund_spp = lookup_fund_id(&pool, "SPP").await?;
    let cat_spp_out = lookup_category_id(&pool, "SPP", "OPERASIONAL_UTILITAS").await?;
    let fund_tab = lookup_fund_id(&pool, "TABUNGAN").await?;

    let state_down = build_state(
        pool.clone(),
        identity.clone(),
        audit.clone(),
        failing_academic,
        failing_id_lookup.clone(),
    )?;
    let router_down = build_router(state_down);
    let (st, _) = send_json(
        router_down,
        Method::POST,
        "/finance-budgets",
        Some("full"),
        Some(json!({
            "academicYearId": ay_id,
            "name": "RAPBM",
            "startDate": "2026-07-01",
            "endDate": "2027-06-30",
            "lines": [{ "fundId": fund_spp, "categoryId": cat_spp_out, "plannedAmount": 100_000 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);

    let ok_academic = Arc::new(StubAcademicLookup {
        years: Ok(vec![AcademicYearRef {
            id: ay_id,
            name: "2026/2027".to_owned(),
        }]),
    });
    let state = build_state(
        pool.clone(),
        identity,
        audit,
        ok_academic,
        failing_id_lookup,
    )?;
    let router = build_router(state);

    let (st, err) = send_json(
        router.clone(),
        Method::POST,
        "/finance-budgets",
        Some("full"),
        Some(json!({
            "academicYearId": ay_id,
            "name": "RAPBM Empty",
            "startDate": "2026-07-01",
            "endDate": "2027-06-30",
            "lines": []
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(err["code"], "BUDGET_PLAN_EMPTY");

    let (st, err) = send_json(
        router.clone(),
        Method::POST,
        "/finance-budgets",
        Some("full"),
        Some(json!({
            "academicYearId": ay_id,
            "name": "RAPBM Savings",
            "startDate": "2026-07-01",
            "endDate": "2027-06-30",
            "lines": [{ "fundId": fund_tab, "categoryId": cat_spp_out, "plannedAmount": 100_000 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(err["code"], "SAVINGS_TRANSFER_FORBIDDEN");

    let (st, created) = send_json(
        router.clone(),
        Method::POST,
        "/finance-budgets",
        Some("full"),
        Some(json!({
            "academicYearId": ay_id,
            "name": "RAPBM Fail-Soft Export",
            "startDate": "2026-07-01",
            "endDate": "2027-06-30",
            "lines": [{ "fundId": fund_spp, "categoryId": cat_spp_out, "plannedAmount": 100_000 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let plan_id = created["data"]["id"].as_str().ok_or("plan id")?;

    let (st_exp, _, bytes) = send_raw(
        router.clone(),
        Method::GET,
        &format!("/finance-budgets/{plan_id}/realization/export"),
        Some("full"),
    )
    .await?;
    assert_eq!(st_exp, StatusCode::OK);
    let mut reader = Xlsx::new(Cursor::new(bytes))?;
    let range = reader.worksheet_range("Realisasi RAPBM")?;
    assert_eq!(
        range.get((0, 0)),
        Some(&Data::String("MTs Persis 241 Al-Ikhlash".to_owned()))
    );

    let approve_url = format!("/finance-budgets/{plan_id}/approve");
    let (r1, r2) = tokio::join!(
        send_json(
            router.clone(),
            Method::POST,
            &approve_url,
            Some("full"),
            None,
        ),
        send_json(
            router.clone(),
            Method::POST,
            &approve_url,
            Some("full"),
            None,
        ),
    );
    let mut statuses = [r1?.0, r2?.0];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CONFLICT]);

    let (st_unauth, _) =
        send_json(router.clone(), Method::GET, "/finance-budgets", None, None).await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);

    let missing_id = Uuid::new_v4();
    for (method, path) in [
        (Method::GET, format!("/finance-budgets/{missing_id}")),
        (
            Method::POST,
            format!("/finance-budgets/{missing_id}/approve"),
        ),
        (
            Method::POST,
            format!("/finance-budgets/{missing_id}/revise"),
        ),
        (
            Method::GET,
            format!("/finance-budgets/{missing_id}/realization"),
        ),
    ] {
        let (st, _) = send_json(router.clone(), method, &path, Some("full"), None).await?;
        assert_eq!(st, StatusCode::NOT_FOUND, "expected 404 for {path}");
    }
    let (st_patch_404, _) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-budgets/{missing_id}"),
        Some("full"),
        Some(json!({ "name": "Missing" })),
    )
    .await?;
    assert_eq!(st_patch_404, StatusCode::NOT_FOUND);
    let (st_exp_404, _, _) = send_raw(
        router.clone(),
        Method::GET,
        &format!("/finance-budgets/{missing_id}/realization/export"),
        Some("full"),
    )
    .await?;
    assert_eq!(st_exp_404, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payroll_import_and_overlapping_academic_years_tie_breaker(pool: PgPool) -> TestResult {
    let ay1 = Uuid::new_v4();
    let ay2 = Uuid::new_v4();
    let actor_id = Uuid::new_v4();
    let identity = Arc::new(MapIdentity::with_entries(vec![(
        "full".to_owned(),
        identity_with_perms(
            actor_id,
            &[
                "finance-budgets.read",
                "finance-budgets.manage",
                "finance-budgets.approve",
            ],
        ),
    )]));
    let audit = Arc::new(RecordingAudit::default());
    let academic = Arc::new(StubAcademicLookup {
        years: Ok(vec![
            AcademicYearRef {
                id: ay1,
                name: "2026/2027".to_owned(),
            },
            AcademicYearRef {
                id: ay2,
                name: "2026/2027-B".to_owned(),
            },
        ]),
    });
    let id_lookup = Arc::new(StubIdentityLookup { profile: Ok(None) });
    let state = build_state(pool.clone(), identity, audit, academic, id_lookup)?;
    let router = build_router(state);

    let acc_cash = lookup_account_id(&pool, "1101").await?;
    let acc_equity = lookup_account_id(&pool, "3101").await?;
    let acc_exp_payroll = lookup_account_id(&pool, "5101").await?;
    let acc_rev_other = lookup_account_id(&pool, "4109").await?;
    let fund_spp = lookup_fund_id(&pool, "SPP").await?;
    let cat_payroll_out = lookup_category_id(&pool, "SPP", "GAJI_HONOR_PEGAWAI").await?;
    let cat_other_in = lookup_category_id(&pool, "SPP", "PEMASUKAN_LAINNYA").await?;

    let (s1, p1) = send_json(
        router.clone(),
        Method::POST,
        "/finance-budgets",
        Some("full"),
        Some(json!({
            "academicYearId": ay1,
            "name": "RAPBM Older Start",
            "startDate": "2026-07-01",
            "endDate": "2027-06-30",
            "lines": [
                { "fundId": fund_spp, "categoryId": cat_payroll_out, "plannedAmount": 500_000 },
                { "fundId": fund_spp, "categoryId": cat_other_in, "plannedAmount": 100_000 }
            ]
        })),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    let p1_id = Uuid::parse_str(p1["data"]["id"].as_str().ok_or("p1 id")?)?;

    let (s2, p2) = send_json(
        router.clone(),
        Method::POST,
        "/finance-budgets",
        Some("full"),
        Some(json!({
            "academicYearId": ay2,
            "name": "RAPBM Newer Start",
            "startDate": "2026-08-01",
            "endDate": "2027-06-30",
            "lines": [
                { "fundId": fund_spp, "categoryId": cat_payroll_out, "plannedAmount": 250_000 }
            ]
        })),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);
    let p2_id = Uuid::parse_str(p2["data"]["id"].as_str().ok_or("p2 id")?)?;

    assert_eq!(
        send_json(
            router.clone(),
            Method::POST,
            &format!("/finance-budgets/{p1_id}/approve"),
            Some("full"),
            None,
        )
        .await?
        .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            router.clone(),
            Method::POST,
            &format!("/finance-budgets/{p2_id}/approve"),
            Some("full"),
            None,
        )
        .await?
        .0,
        StatusCode::OK
    );

    {
        let mut tx = pool.begin().await?;
        post_journal_tx(
            &mut tx,
            PostJournalInput {
                entry_date: d(2026, 7, 1)?,
                description: "Saldo awal".to_owned(),
                doc_prefix: Some(DocPrefix::Ju),
                entry_number: None,
                source_type: JournalSourceType::OpeningBalance,
                source_id: None,
                source_ref: None,
                created_by: actor_id,
                check_balances: BalanceCheckMode::None,
                lines: vec![
                    PostJournalLineInput {
                        account_id: acc_cash,
                        fund_id: Some(fund_spp),
                        category_id: None,
                        debit: 2_000_000,
                        credit: 0,
                        memo: None,
                    },
                    PostJournalLineInput {
                        account_id: acc_equity,
                        fund_id: Some(fund_spp),
                        category_id: None,
                        debit: 0,
                        credit: 2_000_000,
                        memo: None,
                    },
                ],
            },
        )
        .await?;

        post_journal_tx(
            &mut tx,
            PostJournalInput {
                entry_date: d(2026, 8, 5)?,
                description: "Gaji Agustus".to_owned(),
                doc_prefix: Some(DocPrefix::Kk),
                entry_number: None,
                source_type: JournalSourceType::PayrollImport,
                source_id: None,
                source_ref: Some("PAYROLL_RUN:1".to_owned()),
                created_by: actor_id,
                check_balances: BalanceCheckMode::Auto,
                lines: vec![
                    PostJournalLineInput {
                        account_id: acc_exp_payroll,
                        fund_id: Some(fund_spp),
                        category_id: Some(cat_payroll_out),
                        debit: 300_000,
                        credit: 0,
                        memo: None,
                    },
                    PostJournalLineInput {
                        account_id: acc_cash,
                        fund_id: Some(fund_spp),
                        category_id: None,
                        debit: 0,
                        credit: 300_000,
                        memo: None,
                    },
                ],
            },
        )
        .await?;

        post_journal_tx(
            &mut tx,
            PostJournalInput {
                entry_date: d(2026, 8, 6)?,
                description: "Recovery payroll ke pendapatan".to_owned(),
                doc_prefix: Some(DocPrefix::Km),
                entry_number: None,
                source_type: JournalSourceType::PayrollImport,
                source_id: None,
                source_ref: Some("PAYROLL_RUN:2".to_owned()),
                created_by: actor_id,
                check_balances: BalanceCheckMode::None,
                lines: vec![
                    PostJournalLineInput {
                        account_id: acc_cash,
                        fund_id: Some(fund_spp),
                        category_id: None,
                        debit: 40_000,
                        credit: 0,
                        memo: None,
                    },
                    PostJournalLineInput {
                        account_id: acc_rev_other,
                        fund_id: Some(fund_spp),
                        category_id: Some(cat_other_in),
                        debit: 0,
                        credit: 40_000,
                        memo: None,
                    },
                ],
            },
        )
        .await?;

        post_journal_tx(
            &mut tx,
            PostJournalInput {
                entry_date: d(2026, 8, 7)?,
                description: "Manual adjustment excluded".to_owned(),
                doc_prefix: Some(DocPrefix::Ju),
                entry_number: None,
                source_type: JournalSourceType::ManualAdjustment,
                source_id: None,
                source_ref: None,
                created_by: actor_id,
                check_balances: BalanceCheckMode::Auto,
                lines: vec![
                    PostJournalLineInput {
                        account_id: acc_exp_payroll,
                        fund_id: Some(fund_spp),
                        category_id: Some(cat_payroll_out),
                        debit: 99_000,
                        credit: 0,
                        memo: None,
                    },
                    PostJournalLineInput {
                        account_id: acc_cash,
                        fund_id: Some(fund_spp),
                        category_id: None,
                        debit: 0,
                        credit: 99_000,
                        memo: None,
                    },
                ],
            },
        )
        .await?;
        tx.commit().await?;
    }

    let (st, real1) = send_json(
        router.clone(),
        Method::GET,
        &format!("/finance-budgets/{p1_id}/realization"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "{real1}");
    assert_eq!(real1["data"]["totals"]["realizedInflow"], 40_000);
    assert_eq!(real1["data"]["totals"]["realizedOutflow"], 300_000);

    let mut tx = pool.begin().await?;
    let chk = check_outflow_tx(&mut tx, d(2026, 9, 1)?, fund_spp, cat_payroll_out, 10_000).await?;
    assert_eq!(chk.budget_plan_id, Some(p2_id));
    assert_eq!(chk.planned_amount, Some(250_000));
    assert_eq!(chk.realized_before, 300_000);
    assert_eq!(chk.projected_amount, 310_000);
    assert_eq!(chk.overage, 60_000);
    assert!(chk.exceeded);
    tx.rollback().await?;
    Ok(())
}
