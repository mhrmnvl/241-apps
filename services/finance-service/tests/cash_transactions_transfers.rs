use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use finance_service::app::{MAX_UPLOAD_BODY_BYTES, build_router};
use finance_service::modules::accounts::AccountRow;
use finance_service::modules::budgets::BudgetCheckResult;
use finance_service::modules::cash_accounts::CashAccountRow;
use finance_service::modules::cash_transactions::domain::{
    ActiveDepositRef, CashTxJournalInput, CashTxRefsInput, assert_approvable_status,
    assert_editable_status, assert_not_in_locked_deposit, assert_over_budget_confirmed,
    assert_proof_attachable_status, assert_rejectable_status, assert_submittable_status,
    assert_voidable_status, build_cash_tx_journal_lines, over_budget_audit_fields,
    validate_cash_tx_refs,
};
use finance_service::modules::funds::{CategoryRow, FundRow};
use finance_service::modules::ledger::read_balances_snapshot;
use finance_service::modules::transfers::domain::{
    FundTransferJournalInput, assert_operational_funds_for_transfer,
    assert_posted_transfer_voidable, build_cash_transfer_journal_lines,
    build_fund_transfer_journal_lines, validate_transfer_basics,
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
    AccountType, CashAccountType, CashTransactionStatus, CashierDepositStatus, CategoryDirection,
    CategoryScope, FundKind, FundRestriction, NormalBalance, TransferStatus,
};
use finance_service::shared::proof_upload::MAX_PROOF_BYTES;
use finance_service::state::FinanceState;
use jiff::Timestamp;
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
type TestHarness = (FinanceState, Arc<RecordingAudit>, Arc<MemoryStorage>);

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
    on_put_void_tx: Mutex<Option<(PgPool, Uuid)>>,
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

    fn arm_void_on_next_put(
        &self,
        pool: PgPool,
        tx_id: Uuid,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut guard = self
            .on_put_void_tx
            .lock()
            .map_err(|_| "hook mutex poisoned")?;
        *guard = Some((pool, tx_id));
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
                .on_put_void_tx
                .lock()
                .map_err(|_| AppError::internal("hook mutex poisoned"))?;
            guard.take()
        };
        if let Some((pool, tx_id)) = maybe_hook {
            sqlx::query(
                "UPDATE cash_transactions SET status = 'VOIDED', void_reason = 'race' WHERE id = $1",
            )
            .bind(tx_id)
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

struct StubAcademicLookup {
    years: Vec<AcademicYearRef>,
}

#[async_trait]
impl AcademicLookupPort for StubAcademicLookup {
    async fn active_academic_year(&self) -> Result<Option<AcademicYearRef>, AppError> {
        Ok(self.years.first().cloned())
    }

    async fn list_academic_years(&self) -> Result<Vec<AcademicYearRef>, AppError> {
        Ok(self.years.clone())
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

struct StubIdentityLookup;

#[async_trait]
impl IdentityLookupPort for StubIdentityLookup {
    async fn get_school_profile(&self) -> Result<SchoolProfileRef, AppError> {
        Err(AppError::not_found("SCHOOL_UNIT_NOT_SET_UP"))
    }

    async fn resolve_profiles(
        &self,
        _user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, PersonProfileRef>, AppError> {
        Ok(HashMap::new())
    }
}

fn identity_with(user_id: Uuid, permissions: &[&str]) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        username: "bendahara@mts241.sch.id".to_owned(),
        session_id: Uuid::new_v4().to_string(),
        roles: Vec::new(),
        permissions: permissions.iter().map(|s| (*s).to_owned()).collect(),
    }
}

fn build_state(
    pool: PgPool,
    tokens: Vec<(String, Identity)>,
    years: Vec<AcademicYearRef>,
) -> Result<TestHarness, Box<dyn std::error::Error>> {
    let audit = Arc::new(RecordingAudit::default());
    let storage = Arc::new(MemoryStorage::default());
    let http = reqwest::Client::builder().build()?;
    let client = ServiceClient::new(http, "test-token".to_owned(), Duration::from_secs(2));
    let state = FinanceState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(MapIdentity::with_entries(tokens)),
        audit_log: Arc::clone(&audit) as Arc<dyn AuditLogClient>,
        storage: Arc::clone(&storage) as Arc<dyn ObjectStoragePort>,
        academic_lookup: Arc::new(StubAcademicLookup { years }),
        student_lookup: Arc::new(HttpStudentLookup::new(
            client.clone(),
            "http://127.0.0.1:1",
            Arc::new(StubIdentityLookup),
        )),
        identity_lookup: Arc::new(StubIdentityLookup),
        payroll_runs: Arc::new(HttpPayrollRuns::new(client.clone(), "http://127.0.0.1:1")),
        admission_lookup: Arc::new(HttpAdmissionLookup::new(client.clone(), None)),
        admission_payments: Arc::new(HttpAdmissionPayments::new(client, None)),
    };
    Ok((state, audit, storage))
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
    let req = if let Some(json_body) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&json_body)?))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 16 * 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes)?;
    Ok((status, parsed))
}

fn build_multipart_body(
    boundary: &str,
    filename: &str,
    content_type: &str,
    bytes: &[u8],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() + 256);
    out.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    out.extend_from_slice(
        format!(
            "Content-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {content_type}\r\n\r\n"
        )
        .as_bytes(),
    );
    out.extend_from_slice(bytes);
    out.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    out
}

async fn send_proof_upload(
    app: &axum::Router,
    uri: &str,
    token: &str,
    filename: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "----FinanceProofBoundary777";
    let payload = build_multipart_body(boundary, filename, content_type, bytes);
    let req = Request::builder()
        .method(Method::PUT)
        .uri(uri)
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(payload))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let raw = to_bytes(resp.into_body(), 16 * 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&raw)?;
    Ok((status, parsed))
}

struct SeedFixture {
    cash_on_hand: Uuid,
    spp_fund: Uuid,
    exam_fund: Uuid,
    ppdb_fund: Uuid,
    savings_fund: Uuid,
    spp_inflow_cat: Uuid,
    spp_outflow_cat: Uuid,
    ppdb_inflow_cat: Uuid,
    savings_inflow_cat: Uuid,
}

async fn query_fund_id(pool: &PgPool, code: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM funds WHERE code = $1")
        .bind(code)
        .fetch_one(pool)
        .await
}

async fn query_first_category(
    pool: &PgPool,
    fund_id: Uuid,
    direction: &str,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM transaction_categories WHERE fund_id = $1 AND direction = $2 ORDER BY code ASC LIMIT 1",
    )
    .bind(fund_id)
    .bind(direction)
    .fetch_one(pool)
    .await
}

async fn load_seed_fixture(pool: &PgPool) -> Result<SeedFixture, Box<dyn std::error::Error>> {
    let cash_on_hand: Uuid =
        sqlx::query_scalar("SELECT id FROM cash_accounts WHERE code = 'KAS_TUNAI'")
            .fetch_one(pool)
            .await?;
    let spp_fund = query_fund_id(pool, "SPP").await?;
    let exam_fund = query_fund_id(pool, "UJIAN").await?;
    let ppdb_fund = query_fund_id(pool, "PPDB").await?;
    let savings_fund = query_fund_id(pool, "TABUNGAN").await?;
    let spp_inflow_cat = query_first_category(pool, spp_fund, "INFLOW").await?;
    let spp_outflow_cat = query_first_category(pool, spp_fund, "OUTFLOW").await?;
    let ppdb_inflow_cat = query_first_category(pool, ppdb_fund, "INFLOW").await?;
    let coa_4109: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '4109'")
        .fetch_one(pool)
        .await?;
    let savings_inflow_cat = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO transaction_categories (id, fund_id, code, name, direction, scope, coa_account_id, is_active) \
         VALUES ($1, $2, 'TEST_TABUNGAN_IN', 'Test Tabungan Inflow', 'INFLOW', 'GENERAL', $3, true)",
    )
    .bind(savings_inflow_cat)
    .bind(savings_fund)
    .bind(coa_4109)
    .execute(pool)
    .await?;
    Ok(SeedFixture {
        cash_on_hand,
        spp_fund,
        exam_fund,
        ppdb_fund,
        savings_fund,
        spp_inflow_cat,
        spp_outflow_cat,
        ppdb_inflow_cat,
        savings_inflow_cat,
    })
}

fn sample_cash_account(active: bool) -> CashAccountRow {
    CashAccountRow {
        id: Uuid::new_v4(),
        code: "KAS_TUNAI".to_owned(),
        name: "Kas Tunai".to_owned(),
        account_type: CashAccountType::Cash,
        bank_name: None,
        account_number: None,
        account_holder: None,
        coa_account_id: Uuid::new_v4(),
        is_default: true,
        is_active: active,
        created_at: Timestamp::now(),
        updated_at: Timestamp::now(),
    }
}

fn sample_fund(kind: FundKind, restriction: FundRestriction, active: bool) -> FundRow {
    FundRow {
        id: Uuid::new_v4(),
        code: "SPP".to_owned(),
        name: "SPP".to_owned(),
        restriction,
        kind,
        description: None,
        is_system: kind == FundKind::Savings,
        is_active: active,
        sort_order: 1,
        created_at: Timestamp::now(),
        updated_at: Timestamp::now(),
    }
}

fn sample_category(fund_id: Uuid, direction: CategoryDirection, active: bool) -> CategoryRow {
    CategoryRow {
        id: Uuid::new_v4(),
        fund_id,
        code: "ATK".to_owned(),
        name: "ATK".to_owned(),
        direction,
        scope: CategoryScope::General,
        coa_account_id: Uuid::new_v4(),
        is_active: active,
        created_at: Timestamp::now(),
        updated_at: Timestamp::now(),
    }
}

fn sample_equity(code: &str, restriction: FundRestriction) -> AccountRow {
    AccountRow {
        id: Uuid::new_v4(),
        code: code.to_owned(),
        name: "Aset Neto".to_owned(),
        account_type: AccountType::NetAsset,
        normal_balance: NormalBalance::Credit,
        restriction: Some(restriction),
        parent_id: None,
        is_posting: true,
        is_system: true,
        is_active: true,
        created_at: Timestamp::now(),
        updated_at: Timestamp::now(),
    }
}

#[test]
fn domain_cash_tx_refs_and_journal_lines() -> TestResult {
    let cash = sample_cash_account(true);
    let spp = sample_fund(FundKind::Operational, FundRestriction::Unrestricted, true);
    let savings = sample_fund(FundKind::Savings, FundRestriction::Restricted, true);
    let cat_in = sample_category(spp.id, CategoryDirection::Inflow, true);
    let cat_sav = sample_category(savings.id, CategoryDirection::Inflow, true);

    let savings_err = validate_cash_tx_refs(CashTxRefsInput {
        direction: CategoryDirection::Inflow,
        amount: 50_000,
        description: "Setor",
        counterparty: None,
        cash_account: Some(cash.clone()),
        fund: Some(savings),
        category: Some(cat_sav),
    });
    assert!(matches!(
        savings_err,
        Err(AppError::Conflict(ref refusal)) if refusal.code == "SAVINGS_TRANSFER_FORBIDDEN"
    ));

    let valid = validate_cash_tx_refs(CashTxRefsInput {
        direction: CategoryDirection::Inflow,
        amount: 75_000,
        description: "  Donasi  ",
        counterparty: Some("  Wali Santri  "),
        cash_account: Some(cash.clone()),
        fund: Some(spp.clone()),
        category: Some(cat_in.clone()),
    })?;
    assert_eq!(valid.description, "Donasi");
    assert_eq!(valid.counterparty.as_deref(), Some("Wali Santri"));

    let lines = build_cash_tx_journal_lines(CashTxJournalInput {
        direction: CategoryDirection::Inflow,
        cash_coa_account_id: cash.coa_account_id,
        category_coa_account_id: cat_in.coa_account_id,
        fund_id: spp.id,
        category_id: cat_in.id,
        amount: 75_000,
        description: "Donasi".to_owned(),
        counterparty: Some("Wali Santri".to_owned()),
    });
    assert_eq!(lines[0].debit, 75_000);
    assert_eq!(lines[0].category_id, None);
    assert_eq!(lines[1].credit, 75_000);
    assert_eq!(lines[1].category_id, Some(cat_in.id));
    Ok(())
}

#[test]
fn domain_cash_tx_workflow_status_guards() {
    assert!(assert_editable_status(CashTransactionStatus::Draft).is_ok());
    assert!(assert_editable_status(CashTransactionStatus::Rejected).is_ok());
    assert!(assert_editable_status(CashTransactionStatus::Approved).is_err());
    assert!(
        assert_submittable_status(CategoryDirection::Outflow, CashTransactionStatus::Draft).is_ok()
    );
    assert!(
        assert_submittable_status(CategoryDirection::Inflow, CashTransactionStatus::Draft).is_err()
    );
    assert!(
        assert_approvable_status(
            CategoryDirection::Outflow,
            CashTransactionStatus::PendingApproval
        )
        .is_ok()
    );
    assert!(assert_rejectable_status(CashTransactionStatus::PendingApproval).is_ok());
    assert!(assert_voidable_status(CashTransactionStatus::Approved, Some(Uuid::new_v4())).is_ok());
    assert!(assert_voidable_status(CashTransactionStatus::Approved, None).is_err());
    assert!(assert_proof_attachable_status(CashTransactionStatus::Voided).is_err());
}

#[test]
fn domain_cash_tx_deposit_and_budget_guards() -> TestResult {
    let locked = ActiveDepositRef {
        deposit_number: "STR-202612-0001".to_owned(),
        status: CashierDepositStatus::Submitted,
    };
    assert!(assert_not_in_locked_deposit(Some(&locked)).is_err());
    let draft = ActiveDepositRef {
        deposit_number: "STR-202612-0001".to_owned(),
        status: CashierDepositStatus::Draft,
    };
    assert!(assert_not_in_locked_deposit(Some(&draft)).is_ok());

    let exceeded_check = BudgetCheckResult {
        has_active_budget: true,
        budget_plan_id: Some(Uuid::new_v4()),
        budget_line_id: Some(Uuid::new_v4()),
        planned_amount: Some(100_000),
        realized_before: 80_000,
        projected_amount: 130_000,
        overage: 30_000,
        exceeded: true,
    };
    let budget_err = assert_over_budget_confirmed(&exceeded_check, false);
    assert!(matches!(
        budget_err,
        Err(AppError::Conflict(ref refusal)) if refusal.code == "OVER_BUDGET_CONFIRMATION_REQUIRED"
    ));
    assert!(assert_over_budget_confirmed(&exceeded_check, true).is_ok());
    let meta = over_budget_audit_fields(Some(&exceeded_check))
        .ok_or("expected over-budget audit fields")?;
    assert_eq!(meta.get("overageAmount"), Some(&json!(30_000)));
    Ok(())
}

#[test]
fn domain_transfer_validation_and_lines() -> TestResult {
    let same_id = Uuid::new_v4();
    assert!(validate_transfer_basics(same_id, same_id, "same", 10_000, "desc").is_err());
    assert_eq!(
        validate_transfer_basics(Uuid::new_v4(), Uuid::new_v4(), "same", 10_000, "  ok  ")?,
        "ok"
    );

    let spp = sample_fund(FundKind::Operational, FundRestriction::Unrestricted, true);
    let savings = sample_fund(FundKind::Savings, FundRestriction::Restricted, true);
    let sav_err = assert_operational_funds_for_transfer(Some(savings), Some(spp.clone()));
    assert!(matches!(
        sav_err,
        Err(AppError::Conflict(ref refusal)) if refusal.code == "SAVINGS_TRANSFER_FORBIDDEN"
    ));

    let cash_lines =
        build_cash_transfer_journal_lines(Uuid::new_v4(), Uuid::new_v4(), spp.id, 50_000, "setor");
    assert_eq!(cash_lines.len(), 2);
    assert_eq!(cash_lines[0].debit, 50_000);
    assert_eq!(cash_lines[1].credit, 50_000);
    assert!(assert_posted_transfer_voidable(TransferStatus::Posted, Some(Uuid::new_v4())).is_ok());
    assert!(assert_posted_transfer_voidable(TransferStatus::Voided, Some(Uuid::new_v4())).is_err());
    Ok(())
}

#[test]
fn domain_fund_transfer_equity_reclassification() -> TestResult {
    let cash_coa = Uuid::new_v4();
    let spp = sample_fund(FundKind::Operational, FundRestriction::Unrestricted, true);
    let exam = sample_fund(FundKind::Operational, FundRestriction::Restricted, true);
    let ppdb = sample_fund(FundKind::Operational, FundRestriction::Restricted, true);
    let u3101 = sample_equity("3101", FundRestriction::Unrestricted);
    let r3201 = sample_equity("3201", FundRestriction::Restricted);

    let same_rest = build_fund_transfer_journal_lines(&FundTransferJournalInput {
        cash_coa_id: cash_coa,
        from_fund: &ppdb,
        to_fund: &exam,
        amount: 200_000,
        description: "same".to_owned(),
        unrestricted_account: None,
        restricted_account: None,
    })?;
    assert_eq!(same_rest.len(), 2);

    let cross = build_fund_transfer_journal_lines(&FundTransferJournalInput {
        cash_coa_id: cash_coa,
        from_fund: &spp,
        to_fund: &exam,
        amount: 200_000,
        description: "subsidi".to_owned(),
        unrestricted_account: Some(&u3101),
        restricted_account: Some(&r3201),
    })?;
    assert_eq!(cross.len(), 4);
    assert_eq!(cross[2].account_id, u3101.id);
    assert_eq!(cross[2].fund_id, Some(spp.id));
    assert_eq!(cross[2].debit, 200_000);
    assert_eq!(cross[3].account_id, r3201.id);
    assert_eq!(cross[3].fund_id, Some(exam.id));
    assert_eq!(cross[3].credit, 200_000);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cash_tx_inflow_outflow_permissions_and_savings_guard(pool: PgPool) -> TestResult {
    let ids = load_seed_fixture(&pool).await?;
    let actor = Uuid::new_v4();
    let (state, audit, _) = build_state(
        pool.clone(),
        vec![
            (
                "create-only".to_owned(),
                identity_with(actor, &["finance-transactions.create"]),
            ),
            (
                "submitter".to_owned(),
                identity_with(
                    actor,
                    &["finance-transactions.create", "finance-transactions.submit"],
                ),
            ),
            (
                "approver".to_owned(),
                identity_with(
                    actor,
                    &[
                        "finance-transactions.create",
                        "finance-transactions.approve",
                        "finance-transactions.read",
                    ],
                ),
            ),
        ],
        Vec::new(),
    )?;
    let app = build_router(state);

    let (unauth, _) = send_json(&app, Method::GET, "/finance-transactions", None, None).await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let (status, inflow) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("create-only"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_inflow_cat,
            "amount": 500_000,
            "description": "Penerimaan infaq harian",
            "counterparty": "Donatur A"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(inflow["data"]["status"], "APPROVED");
    assert_eq!(inflow["data"]["documentNumber"], "KM-202612-0001");
    assert_eq!(inflow["data"]["transactionDate"], "2026-12-04");
    assert_eq!(inflow["data"]["amount"], 500_000);
    assert!(inflow["data"]["journalEntryId"].is_string());

    let (sav_status, sav_body) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("create-only"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.savings_fund,
            "categoryId": ids.savings_inflow_cat,
            "amount": 50_000,
            "description": "Invalid savings inflow"
        })),
    )
    .await?;
    assert_eq!(sav_status, StatusCode::CONFLICT);
    assert_eq!(sav_body["code"], "SAVINGS_TRANSFER_FORBIDDEN");

    let (draft_status, draft) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("create-only"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_outflow_cat,
            "amount": 100_000,
            "description": "Pembelian ATK"
        })),
    )
    .await?;
    assert_eq!(draft_status, StatusCode::CREATED);
    assert_eq!(draft["data"]["status"], "DRAFT");
    assert_eq!(draft["data"]["documentNumber"], "KK-202612-0001");
    assert!(draft["data"]["journalEntryId"].is_null());

    let (forbid_submit, _) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("create-only"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_outflow_cat,
            "amount": 50_000,
            "description": "Needs submit perm",
            "submitImmediately": true
        })),
    )
    .await?;
    assert_eq!(forbid_submit, StatusCode::FORBIDDEN);

    let (pending_status, pending) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("submitter"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_outflow_cat,
            "amount": 50_000,
            "description": "Submitted outflow",
            "submitImmediately": true
        })),
    )
    .await?;
    assert_eq!(pending_status, StatusCode::CREATED);
    assert_eq!(pending["data"]["status"], "PENDING_APPROVAL");
    assert!(pending["data"]["submittedAt"].is_string());

    let (forbid_approve, _) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("submitter"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_outflow_cat,
            "amount": 50_000,
            "description": "Needs approve perm",
            "approveImmediately": true
        })),
    )
    .await?;
    assert_eq!(forbid_approve, StatusCode::FORBIDDEN);

    let (approved_status, approved) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("approver"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_outflow_cat,
            "amount": 120_000,
            "description": "Direct approved outflow",
            "submitImmediately": true,
            "approveImmediately": true
        })),
    )
    .await?;
    assert_eq!(approved_status, StatusCode::CREATED);
    assert_eq!(approved["data"]["status"], "APPROVED");
    assert!(approved["data"]["journalEntryId"].is_string());

    let entries = audit.snapshot()?;
    let actions: Vec<&str> = entries.iter().map(|e| e.action.as_str()).collect();
    assert!(actions.contains(&"finance-transactions.create"));
    assert!(actions.contains(&"finance-transactions.approve"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cash_tx_rapbm_over_budget_confirmation_and_audit(pool: PgPool) -> TestResult {
    let ids = load_seed_fixture(&pool).await?;
    let actor = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let (state, audit, _) = build_state(
        pool.clone(),
        vec![(
            "full".to_owned(),
            identity_with(
                actor,
                &[
                    "finance-budgets.manage",
                    "finance-budgets.approve",
                    "finance-transactions.create",
                    "finance-transactions.submit",
                    "finance-transactions.approve",
                ],
            ),
        )],
        vec![AcademicYearRef {
            id: ay_id,
            name: "2026/2027".to_owned(),
        }],
    )?;
    let app = build_router(state);

    let (in_st, _) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-08-01",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_inflow_cat,
            "amount": 1_000_000,
            "description": "Saldo awal operasional"
        })),
    )
    .await?;
    assert_eq!(in_st, StatusCode::CREATED);

    let (bp_st, bp) = send_json(
        &app,
        Method::POST,
        "/finance-budgets",
        Some("full"),
        Some(json!({
            "academicYearId": ay_id,
            "name": "RAPBM 2026/2027",
            "startDate": "2026-07-01",
            "endDate": "2027-06-30",
            "lines": [{
                "fundId": ids.spp_fund,
                "categoryId": ids.spp_outflow_cat,
                "plannedAmount": 100_000
            }]
        })),
    )
    .await?;
    assert_eq!(bp_st, StatusCode::CREATED);
    let bp_id = bp["data"]["id"].as_str().ok_or("missing budget plan id")?;

    let (ap_st, _) = send_json(
        &app,
        Method::POST,
        &format!("/finance-budgets/{bp_id}/approve"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(ap_st, StatusCode::OK);

    let (blocked_st, blocked) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-08-10",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_outflow_cat,
            "amount": 150_000,
            "description": "Melebihi pagu",
            "approveImmediately": true
        })),
    )
    .await?;
    assert_eq!(blocked_st, StatusCode::CONFLICT);
    assert_eq!(blocked["code"], "OVER_BUDGET_CONFIRMATION_REQUIRED");

    let (ok_st, ok_body) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-08-10",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_outflow_cat,
            "amount": 150_000,
            "description": "Melebihi pagu dengan konfirmasi",
            "approveImmediately": true,
            "confirmOverBudget": true
        })),
    )
    .await?;
    assert_eq!(ok_st, StatusCode::CREATED);
    assert_eq!(ok_body["data"]["budgetWarningConfirmed"], true);

    let (pend_st, pend) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-08-11",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_outflow_cat,
            "amount": 25_000,
            "description": "Outflow pending over budget",
            "submitImmediately": true
        })),
    )
    .await?;
    assert_eq!(pend_st, StatusCode::CREATED);
    let pend_id = pend["data"]["id"].as_str().ok_or("missing pending tx id")?;

    let (def_block, def_err) = send_json(
        &app,
        Method::POST,
        &format!("/finance-transactions/{pend_id}/approve"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(def_block, StatusCode::CONFLICT);
    assert_eq!(def_err["code"], "OVER_BUDGET_CONFIRMATION_REQUIRED");

    let (def_ok, def_body) = send_json(
        &app,
        Method::POST,
        &format!("/finance-transactions/{pend_id}/approve"),
        Some("full"),
        Some(json!({ "confirmOverBudget": true })),
    )
    .await?;
    assert_eq!(def_ok, StatusCode::OK);
    assert_eq!(def_body["data"]["status"], "APPROVED");
    assert_eq!(def_body["data"]["budgetWarningConfirmed"], true);

    let entries = audit.snapshot()?;
    let approve_audits: Vec<&AuditLogEntry> = entries
        .iter()
        .filter(|e| e.action == "finance-transactions.approve")
        .collect();
    assert_eq!(approve_audits.len(), 2);
    let first_meta = approve_audits[0]
        .metadata
        .as_ref()
        .ok_or("missing metadata")?;
    assert_eq!(first_meta["plannedAmount"], 100_000);
    assert_eq!(first_meta["realizedBefore"], 0);
    assert_eq!(first_meta["projectedAmount"], 150_000);
    assert_eq!(first_meta["overageAmount"], 50_000);
    let second_meta = approve_audits[1]
        .metadata
        .as_ref()
        .ok_or("missing metadata")?;
    assert_eq!(second_meta["realizedBefore"], 150_000);
    assert_eq!(second_meta["projectedAmount"], 175_000);
    assert_eq!(second_meta["overageAmount"], 75_000);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cash_tx_workflow_list_void_and_deposit_lock_guard(pool: PgPool) -> TestResult {
    let ids = load_seed_fixture(&pool).await?;
    let actor = Uuid::new_v4();
    let (state, _, _) = build_state(
        pool.clone(),
        vec![(
            "full".to_owned(),
            identity_with(
                actor,
                &[
                    "finance-transactions.read",
                    "finance-transactions.create",
                    "finance-transactions.submit",
                    "finance-transactions.approve",
                    "finance-transactions.void",
                ],
            ),
        )],
        Vec::new(),
    )?;
    let app = build_router(state);

    let (in_st, inflow) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_inflow_cat,
            "amount": 400_000,
            "description": "Inflow deposit test"
        })),
    )
    .await?;
    assert_eq!(in_st, StatusCode::CREATED);
    let inflow_id = Uuid::parse_str(inflow["data"]["id"].as_str().ok_or("missing id")?)?;

    let (d_st, draft) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-12-05",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_outflow_cat,
            "amount": 100_000,
            "description": "Draft outflow",
            "counterparty": "Toko Lama"
        })),
    )
    .await?;
    assert_eq!(d_st, StatusCode::CREATED);
    let tx_id = draft["data"]["id"].as_str().ok_or("missing tx id")?;

    let (upd_st, upd) = send_json(
        &app,
        Method::PATCH,
        &format!("/finance-transactions/{tx_id}"),
        Some("full"),
        Some(json!({
            "amount": 125_000,
            "description": "Draft revisi",
            "counterparty": null
        })),
    )
    .await?;
    assert_eq!(upd_st, StatusCode::OK);
    assert_eq!(upd["data"]["amount"], 125_000);
    assert!(upd["data"]["counterparty"].is_null());

    let (sub_st, sub) = send_json(
        &app,
        Method::POST,
        &format!("/finance-transactions/{tx_id}/submit"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(sub_st, StatusCode::OK);
    assert_eq!(sub["data"]["status"], "PENDING_APPROVAL");

    let (edit_pending_st, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/finance-transactions/{tx_id}"),
        Some("full"),
        Some(json!({ "description": "Cannot edit pending" })),
    )
    .await?;
    assert_eq!(edit_pending_st, StatusCode::CONFLICT);

    let (rej_st, rej) = send_json(
        &app,
        Method::POST,
        &format!("/finance-transactions/{tx_id}/reject"),
        Some("full"),
        Some(json!({ "rejectionReason": "Nota kurang jelas" })),
    )
    .await?;
    assert_eq!(rej_st, StatusCode::OK);
    assert_eq!(rej["data"]["status"], "REJECTED");
    assert_eq!(rej["data"]["rejectionReason"], "Nota kurang jelas");

    let (rev_st, rev) = send_json(
        &app,
        Method::PATCH,
        &format!("/finance-transactions/{tx_id}"),
        Some("full"),
        Some(json!({ "description": "Draft diperbaiki" })),
    )
    .await?;
    assert_eq!(rev_st, StatusCode::OK);
    assert_eq!(rev["data"]["status"], "DRAFT");
    assert!(rev["data"]["rejectionReason"].is_null());

    let (sub2_st, _) = send_json(
        &app,
        Method::POST,
        &format!("/finance-transactions/{tx_id}/submit"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(sub2_st, StatusCode::OK);

    let (app_st, approved) = send_json(
        &app,
        Method::POST,
        &format!("/finance-transactions/{tx_id}/approve"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(app_st, StatusCode::OK);
    assert_eq!(approved["data"]["status"], "APPROVED");
    let orig_journal_id = Uuid::parse_str(
        approved["data"]["journalEntryId"]
            .as_str()
            .ok_or("missing journalEntryId")?,
    )?;

    let (list_st, list_body) = send_json(
        &app,
        Method::GET,
        "/finance-transactions?direction=OUTFLOW&status=APPROVED&search=diperbaiki&sortBy=amount&sortOrder=asc&page=1&limit=10",
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(list_st, StatusCode::OK);
    assert_eq!(list_body["meta"]["total"], 1);
    assert!(list_body["meta"].get("totalPages").is_none());

    let (get_st, get_body) = send_json(
        &app,
        Method::GET,
        &format!("/finance-transactions/{tx_id}"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(get_st, StatusCode::OK);
    assert_eq!(get_body["data"]["id"], tx_id);

    let (void_st, voided) = send_json(
        &app,
        Method::POST,
        &format!("/finance-transactions/{tx_id}/void"),
        Some("full"),
        Some(json!({ "voidReason": "Batal belanja" })),
    )
    .await?;
    assert_eq!(void_st, StatusCode::OK);
    assert_eq!(voided["data"]["status"], "VOIDED");
    assert_eq!(voided["data"]["voidReason"], "Batal belanja");

    let (double_void, _) = send_json(
        &app,
        Method::POST,
        &format!("/finance-transactions/{tx_id}/void"),
        Some("full"),
        Some(json!({ "voidReason": "Double void" })),
    )
    .await?;
    assert_eq!(double_void, StatusCode::CONFLICT);

    let j_status: String = sqlx::query_scalar("SELECT status FROM journal_entries WHERE id = $1")
        .bind(orig_journal_id)
        .fetch_one(&pool)
        .await?;
    assert_eq!(j_status, "REVERSED");

    let deposit_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO cashier_deposits (id, deposit_number, deposit_date, submitted_by, total_amount, status) \
         VALUES ($1, 'STR-202612-0001', '2026-12-04', $2, 400000, 'SUBMITTED')",
    )
    .bind(deposit_id)
    .bind(actor)
    .execute(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO cashier_deposit_items (id, deposit_id, source_type, cash_transaction_id, amount, is_active) \
         VALUES ($1, $2, 'CASH_INFLOW', $3, 400000, true)",
    )
    .bind(Uuid::new_v4())
    .bind(deposit_id)
    .bind(inflow_id)
    .execute(&pool)
    .await?;

    let (locked_sub, _) = send_json(
        &app,
        Method::POST,
        &format!("/finance-transactions/{inflow_id}/void"),
        Some("full"),
        Some(json!({ "voidReason": "Try void submitted" })),
    )
    .await?;
    assert_eq!(locked_sub, StatusCode::CONFLICT);

    sqlx::query("UPDATE cashier_deposits SET status = 'RECEIVED' WHERE id = $1")
        .bind(deposit_id)
        .execute(&pool)
        .await?;
    let (locked_rec, _) = send_json(
        &app,
        Method::POST,
        &format!("/finance-transactions/{inflow_id}/void"),
        Some("full"),
        Some(json!({ "voidReason": "Try void received" })),
    )
    .await?;
    assert_eq!(locked_rec, StatusCode::CONFLICT);

    sqlx::query("UPDATE cashier_deposits SET status = 'DRAFT' WHERE id = $1")
        .bind(deposit_id)
        .execute(&pool)
        .await?;
    let (draft_dep_ok, _) = send_json(
        &app,
        Method::POST,
        &format!("/finance-transactions/{inflow_id}/void"),
        Some("full"),
        Some(json!({ "voidReason": "Allowed while deposit is DRAFT" })),
    )
    .await?;
    assert_eq!(draft_dep_ok, StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cash_tx_proof_upload_validation_orphan_cleanup_refcount_and_download(
    pool: PgPool,
) -> TestResult {
    let ids = load_seed_fixture(&pool).await?;
    let actor = Uuid::new_v4();
    let (state, _, storage) = build_state(
        pool.clone(),
        vec![(
            "full".to_owned(),
            identity_with(
                actor,
                &[
                    "finance-transactions.read",
                    "finance-transactions.create",
                    "finance-transactions.void",
                ],
            ),
        )],
        Vec::new(),
    )?;
    let app = build_router(state);

    let (st1, tx1) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_inflow_cat,
            "amount": 100_000,
            "description": "Proof test 1"
        })),
    )
    .await?;
    assert_eq!(st1, StatusCode::CREATED);
    let tx1_id = tx1["data"]["id"].as_str().ok_or("missing tx1 id")?;

    let (no_proof_dl, _) = send_json(
        &app,
        Method::GET,
        &format!("/finance-transactions/{tx1_id}/proof"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(no_proof_dl, StatusCode::NOT_FOUND);

    let (bad_st, bad_body) = send_proof_upload(
        &app,
        &format!("/finance-transactions/{tx1_id}/proof"),
        "full",
        "bad.html",
        "text/html",
        b"<html>not allowed</html>",
    )
    .await?;
    assert_eq!(bad_st, StatusCode::BAD_REQUEST);
    assert_eq!(bad_body["code"], "INVALID_FILE_TYPE");

    let mut huge_pdf = b"%PDF-1.7\n".to_vec();
    huge_pdf.resize(MAX_PROOF_BYTES + 1, b'0');
    let (big_st, big_body) = send_proof_upload(
        &app,
        &format!("/finance-transactions/{tx1_id}/proof"),
        "full",
        "huge.pdf",
        "application/pdf",
        &huge_pdf,
    )
    .await?;
    assert_eq!(big_st, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(big_body["statusCode"], 413);

    let mut over_layer_limit = b"%PDF-1.7\n".to_vec();
    over_layer_limit.resize(MAX_UPLOAD_BODY_BYTES + 1024, b'0');
    let boundary = "----OverSixMiB";
    let over_req = Request::builder()
        .method(Method::PUT)
        .uri(format!("/finance-transactions/{tx1_id}/proof"))
        .header(header::AUTHORIZATION, "Bearer full")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(build_multipart_body(
            boundary,
            "over6m.pdf",
            "application/pdf",
            &over_layer_limit,
        )))?;
    let over_resp = app.clone().oneshot(over_req).await?;
    assert_eq!(over_resp.status(), StatusCode::PAYLOAD_TOO_LARGE);

    let mut large_valid_jpg = vec![0xFF, 0xD8, 0xFF, 0xE0];
    large_valid_jpg.resize(2 * 1024 * 1024, 0xAB);
    let (up1_st, up1) = send_proof_upload(
        &app,
        &format!("/finance-transactions/{tx1_id}/proof"),
        "full",
        "../kwitansi 1.jpg",
        "image/jpeg",
        &large_valid_jpg,
    )
    .await?;
    assert_eq!(up1_st, StatusCode::OK);
    let proof1_id = Uuid::parse_str(
        up1["data"]["proofFile"]["id"]
            .as_str()
            .ok_or("missing proof1 id")?,
    )?;
    let proof1_key = up1["data"]["proofFile"]["storageKey"]
        .as_str()
        .ok_or("missing storageKey")?
        .to_owned();
    assert_eq!(up1["data"]["proofFile"]["mimeType"], "image/jpeg");
    assert_eq!(up1["data"]["proofFile"]["originalName"], "kwitansi 1.jpg");

    let dl_req = Request::builder()
        .method(Method::GET)
        .uri(format!("/finance-transactions/{tx1_id}/proof"))
        .header(header::AUTHORIZATION, "Bearer full")
        .body(Body::empty())?;
    let dl_resp = app.clone().oneshot(dl_req).await?;
    assert_eq!(dl_resp.status(), StatusCode::OK);
    assert_eq!(
        dl_resp
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("image/jpeg")
    );
    assert_eq!(
        dl_resp
            .headers()
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        dl_resp
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    let disp = dl_resp
        .headers()
        .get(header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .ok_or("missing content-disposition")?;
    assert!(disp.starts_with("attachment; filename=\""));
    let dl_bytes = to_bytes(dl_resp.into_body(), 16 * 1024 * 1024).await?;
    assert_eq!(dl_bytes.as_ref(), large_valid_jpg.as_slice());

    let png_bytes = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    let (up2_st, up2) = send_proof_upload(
        &app,
        &format!("/finance-transactions/{tx1_id}/proof"),
        "full",
        "bukti2.png",
        "image/png",
        &png_bytes,
    )
    .await?;
    assert_eq!(up2_st, StatusCode::OK);
    let proof2_id = Uuid::parse_str(
        up2["data"]["proofFile"]["id"]
            .as_str()
            .ok_or("missing proof2 id")?,
    )?;
    let proof2_key = up2["data"]["proofFile"]["storageKey"]
        .as_str()
        .ok_or("missing proof2 key")?
        .to_owned();
    assert!(storage.deleted()?.contains(&proof1_key));
    let old_exists: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM finance_proof_files WHERE id = $1")
            .bind(proof1_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(old_exists, 0);

    sqlx::query(
        "INSERT INTO transfer_confirmations \
         (id, confirmation_number, payer_user_id, target_cash_account_id, transfer_date, amount, proof_file_id, status) \
         VALUES ($1, 'TRF-202612-0001', $2, $3, '2026-12-04', 100000, $4, 'PENDING')",
    )
    .bind(Uuid::new_v4())
    .bind(actor)
    .bind(ids.cash_on_hand)
    .bind(proof2_id)
    .execute(&pool)
    .await?;

    let pdf_bytes = b"%PDF-1.7\nshared-replace".to_vec();
    let (up3_st, _) = send_proof_upload(
        &app,
        &format!("/finance-transactions/{tx1_id}/proof"),
        "full",
        "bukti3.pdf",
        "application/pdf",
        &pdf_bytes,
    )
    .await?;
    assert_eq!(up3_st, StatusCode::OK);
    assert!(!storage.deleted()?.contains(&proof2_key));
    let shared_exists: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM finance_proof_files WHERE id = $1")
            .bind(proof2_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(shared_exists, 1);

    let tx1_uuid = Uuid::parse_str(tx1_id)?;
    let keys_before_race = storage.keys()?.len();
    storage.arm_void_on_next_put(pool.clone(), tx1_uuid)?;
    let (race_st, _) = send_proof_upload(
        &app,
        &format!("/finance-transactions/{tx1_id}/proof"),
        "full",
        "orphan.pdf",
        "application/pdf",
        b"%PDF-1.7\norphan",
    )
    .await?;
    assert_eq!(race_st, StatusCode::CONFLICT);
    assert_eq!(storage.keys()?.len(), keys_before_race);

    let (voided_st, _) = send_proof_upload(
        &app,
        &format!("/finance-transactions/{tx1_id}/proof"),
        "full",
        "after-void.pdf",
        "application/pdf",
        b"%PDF-1.7\nafter",
    )
    .await?;
    assert_eq!(voided_st, StatusCode::CONFLICT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cash_and_fund_transfers_balance_checks_reclassification_and_void(
    pool: PgPool,
) -> TestResult {
    let ids = load_seed_fixture(&pool).await?;
    let actor = Uuid::new_v4();
    let (state, audit, _) = build_state(
        pool.clone(),
        vec![(
            "full".to_owned(),
            identity_with(
                actor,
                &[
                    "finance-accounts.manage",
                    "finance-transactions.read",
                    "finance-transactions.create",
                    "finance-transactions.approve",
                    "finance-transactions.void",
                    "finance-fund-transfers.read",
                    "finance-fund-transfers.manage",
                ],
            ),
        )],
        Vec::new(),
    )?;
    let app = build_router(state);

    let (bank_st, bank) = send_json(
        &app,
        Method::POST,
        "/finance-cash-accounts",
        Some("full"),
        Some(json!({
            "code": "BANK_BSI",
            "name": "Bank BSI",
            "type": "BANK"
        })),
    )
    .await?;
    assert_eq!(bank_st, StatusCode::CREATED);
    let bank_id = Uuid::parse_str(bank["data"]["id"].as_str().ok_or("missing bank id")?)?;

    let (in1_st, _) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_inflow_cat,
            "amount": 500_000,
            "description": "Modal SPP"
        })),
    )
    .await?;
    assert_eq!(in1_st, StatusCode::CREATED);

    let (in2_st, _) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.ppdb_fund,
            "categoryId": ids.ppdb_inflow_cat,
            "amount": 300_000,
            "description": "Modal PPDB"
        })),
    )
    .await?;
    assert_eq!(in2_st, StatusCode::CREATED);

    let (same_cash_st, _) = send_json(
        &app,
        Method::POST,
        "/finance-cash-transfers",
        Some("full"),
        Some(json!({
            "transferDate": "2026-12-04",
            "fromCashAccountId": ids.cash_on_hand,
            "toCashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "amount": 50_000,
            "description": "Same cash account"
        })),
    )
    .await?;
    assert_eq!(same_cash_st, StatusCode::BAD_REQUEST);

    let (ct_short_fund, ct_short_body) = send_json(
        &app,
        Method::POST,
        "/finance-cash-transfers",
        Some("full"),
        Some(json!({
            "transferDate": "2026-12-04",
            "fromCashAccountId": ids.cash_on_hand,
            "toCashAccountId": bank_id,
            "fundId": ids.exam_fund,
            "amount": 100_000,
            "description": "Ujian has 0 balance"
        })),
    )
    .await?;
    assert_eq!(ct_short_fund, StatusCode::CONFLICT);
    assert_eq!(ct_short_body["code"], "FUND_BALANCE_INSUFFICIENT");

    let (ct_st, ct) = send_json(
        &app,
        Method::POST,
        "/finance-cash-transfers",
        Some("full"),
        Some(json!({
            "transferDate": "2026-12-04",
            "fromCashAccountId": ids.cash_on_hand,
            "toCashAccountId": bank_id,
            "fundId": ids.spp_fund,
            "amount": 200_000,
            "description": "Setor SPP ke Bank BSI"
        })),
    )
    .await?;
    assert_eq!(ct_st, StatusCode::CREATED);
    assert_eq!(ct["data"]["documentNumber"], "KT-202612-0001");
    assert_eq!(ct["data"]["status"], "POSTED");
    let ct_id = ct["data"]["id"].as_str().ok_or("missing ct id")?;

    let (ct_list_st, ct_list) = send_json(
        &app,
        Method::GET,
        &format!("/finance-cash-transfers?cashAccountId={bank_id}"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(ct_list_st, StatusCode::OK);
    assert_eq!(ct_list["meta"]["total"], 1);
    assert!(ct_list["meta"].get("totalPages").is_none());

    let (ct_void_st, ct_void) = send_json(
        &app,
        Method::POST,
        &format!("/finance-cash-transfers/{ct_id}/void"),
        Some("full"),
        Some(json!({ "voidReason": "Batal setor" })),
    )
    .await?;
    assert_eq!(ct_void_st, StatusCode::OK);
    assert_eq!(ct_void["data"]["status"], "VOIDED");

    let (ct_double_void, _) = send_json(
        &app,
        Method::POST,
        &format!("/finance-cash-transfers/{ct_id}/void"),
        Some("full"),
        Some(json!({ "voidReason": "Double void" })),
    )
    .await?;
    assert_eq!(ct_double_void, StatusCode::CONFLICT);

    let (ft_sav_st, ft_sav) = send_json(
        &app,
        Method::POST,
        "/finance-fund-transfers",
        Some("full"),
        Some(json!({
            "transferDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fromFundId": ids.spp_fund,
            "toFundId": ids.savings_fund,
            "amount": 50_000,
            "description": "Forbid savings"
        })),
    )
    .await?;
    assert_eq!(ft_sav_st, StatusCode::CONFLICT);
    assert_eq!(ft_sav["code"], "SAVINGS_TRANSFER_FORBIDDEN");

    let (ft_cross_st, ft_cross) = send_json(
        &app,
        Method::POST,
        "/finance-fund-transfers",
        Some("full"),
        Some(json!({
            "transferDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fromFundId": ids.spp_fund,
            "toFundId": ids.exam_fund,
            "amount": 150_000,
            "description": "Subsidi ujian dari SPP"
        })),
    )
    .await?;
    assert_eq!(ft_cross_st, StatusCode::CREATED);
    assert_eq!(ft_cross["data"]["documentNumber"], "KT-202612-0002");
    let ft_cross_id = ft_cross["data"]["id"].as_str().ok_or("missing ft id")?;
    let ft_journal_id = Uuid::parse_str(
        ft_cross["data"]["journalEntryId"]
            .as_str()
            .ok_or("missing journalEntryId")?,
    )?;

    let equity_lines: Vec<(String, Option<Uuid>, i64, i64)> = sqlx::query_as(
        "SELECT a.code, jl.fund_id, jl.debit, jl.credit \
         FROM journal_lines jl \
         JOIN accounts a ON a.id = jl.account_id \
         WHERE jl.journal_entry_id = $1 AND a.code IN ('3101', '3201') \
         ORDER BY jl.line_order ASC",
    )
    .bind(ft_journal_id)
    .fetch_all(&pool)
    .await?;
    assert_eq!(
        equity_lines,
        vec![
            ("3101".to_owned(), Some(ids.spp_fund), 150_000, 0),
            ("3201".to_owned(), Some(ids.exam_fund), 0, 150_000),
        ]
    );

    let (ft_same_st, ft_same) = send_json(
        &app,
        Method::POST,
        "/finance-fund-transfers",
        Some("full"),
        Some(json!({
            "transferDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fromFundId": ids.ppdb_fund,
            "toFundId": ids.exam_fund,
            "amount": 100_000,
            "description": "Same restriction transfer"
        })),
    )
    .await?;
    assert_eq!(ft_same_st, StatusCode::CREATED);
    let ft_same_j = Uuid::parse_str(
        ft_same["data"]["journalEntryId"]
            .as_str()
            .ok_or("missing journalEntryId")?,
    )?;
    let same_line_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM journal_lines WHERE journal_entry_id = $1")
            .bind(ft_same_j)
            .fetch_one(&pool)
            .await?;
    assert_eq!(same_line_count, 2);

    let (ft_rev_st, ft_rev) = send_json(
        &app,
        Method::POST,
        "/finance-fund-transfers",
        Some("full"),
        Some(json!({
            "transferDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fromFundId": ids.exam_fund,
            "toFundId": ids.spp_fund,
            "amount": 50_000,
            "description": "Pengembalian sisa ujian ke SPP"
        })),
    )
    .await?;
    assert_eq!(ft_rev_st, StatusCode::CREATED);
    let ft_rev_j = Uuid::parse_str(
        ft_rev["data"]["journalEntryId"]
            .as_str()
            .ok_or("missing journalEntryId")?,
    )?;
    let rev_equity: Vec<(String, Option<Uuid>, i64, i64)> = sqlx::query_as(
        "SELECT a.code, jl.fund_id, jl.debit, jl.credit \
         FROM journal_lines jl \
         JOIN accounts a ON a.id = jl.account_id \
         WHERE jl.journal_entry_id = $1 AND a.code IN ('3101', '3201') \
         ORDER BY jl.line_order ASC",
    )
    .bind(ft_rev_j)
    .fetch_all(&pool)
    .await?;
    assert_eq!(
        rev_equity,
        vec![
            ("3201".to_owned(), Some(ids.exam_fund), 50_000, 0),
            ("3101".to_owned(), Some(ids.spp_fund), 0, 50_000),
        ]
    );

    let (ft_list_st, ft_list) = send_json(
        &app,
        Method::GET,
        &format!("/finance-fund-transfers?fundId={}", ids.exam_fund),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(ft_list_st, StatusCode::OK);
    assert_eq!(ft_list["meta"]["total"], 3);

    let (ft_void_st, ft_void) = send_json(
        &app,
        Method::POST,
        &format!("/finance-fund-transfers/{ft_cross_id}/void"),
        Some("full"),
        Some(json!({ "voidReason": "Koreksi subsidi" })),
    )
    .await?;
    assert_eq!(ft_void_st, StatusCode::OK);
    assert_eq!(ft_void["data"]["status"], "VOIDED");

    let snap = read_balances_snapshot(
        &pool,
        &[ids.cash_on_hand, bank_id],
        &[ids.spp_fund, ids.ppdb_fund, ids.exam_fund],
    )
    .await?;
    assert_eq!(
        snap.cash_account_balances.get(&ids.cash_on_hand),
        Some(&800_000)
    );
    assert_eq!(snap.cash_account_balances.get(&bank_id), Some(&0));
    assert_eq!(snap.fund_cash_balances.get(&ids.spp_fund), Some(&550_000));
    assert_eq!(snap.fund_cash_balances.get(&ids.ppdb_fund), Some(&200_000));
    assert_eq!(snap.fund_cash_balances.get(&ids.exam_fund), Some(&50_000));

    let entries = audit.snapshot()?;
    let actions: Vec<&str> = entries.iter().map(|e| e.action.as_str()).collect();
    assert!(actions.contains(&"finance-cash-transfers.create"));
    assert!(actions.contains(&"finance-transactions.void"));
    assert!(actions.contains(&"finance-fund-transfers.manage"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn permission_matrix_closed_period_and_void_balance_guard(pool: PgPool) -> TestResult {
    let ids = load_seed_fixture(&pool).await?;
    let actor = Uuid::new_v4();
    let (state, _, _) = build_state(
        pool.clone(),
        vec![
            ("none".to_owned(), identity_with(actor, &[])),
            (
                "full".to_owned(),
                identity_with(
                    actor,
                    &[
                        "finance-periods.close",
                        "finance-transactions.read",
                        "finance-transactions.create",
                        "finance-transactions.approve",
                        "finance-transactions.void",
                        "finance-fund-transfers.read",
                        "finance-fund-transfers.manage",
                    ],
                ),
            ),
        ],
        Vec::new(),
    )?;
    let app = build_router(state);

    let dummy = Uuid::new_v4();
    for (method, path) in [
        (Method::GET, "/finance-transactions".to_owned()),
        (Method::GET, format!("/finance-transactions/{dummy}")),
        (Method::GET, format!("/finance-transactions/{dummy}/proof")),
        (
            Method::POST,
            format!("/finance-transactions/{dummy}/submit"),
        ),
        (
            Method::POST,
            format!("/finance-transactions/{dummy}/approve"),
        ),
        (Method::GET, "/finance-cash-transfers".to_owned()),
        (Method::GET, "/finance-fund-transfers".to_owned()),
    ] {
        let (st, _) = send_json(&app, method, &path, Some("none"), None).await?;
        assert_eq!(st, StatusCode::FORBIDDEN);
    }

    let (bad_range, _) = send_json(
        &app,
        Method::GET,
        "/finance-transactions?fromDate=2026-12-10&toDate=2026-12-01",
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(bad_range, StatusCode::BAD_REQUEST);

    let (in_st, inflow) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-11-05",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_inflow_cat,
            "amount": 100_000,
            "description": "Inflow before spend"
        })),
    )
    .await?;
    assert_eq!(in_st, StatusCode::CREATED);
    let inflow_id = inflow["data"]["id"].as_str().ok_or("missing inflow id")?;

    let (out_st, _) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-11-06",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_outflow_cat,
            "amount": 80_000,
            "description": "Spend cash",
            "approveImmediately": true
        })),
    )
    .await?;
    assert_eq!(out_st, StatusCode::CREATED);

    let (void_short_st, void_short_body) = send_json(
        &app,
        Method::POST,
        &format!("/finance-transactions/{inflow_id}/void"),
        Some("full"),
        Some(json!({ "voidReason": "Cannot drive cash negative" })),
    )
    .await?;
    assert_eq!(void_short_st, StatusCode::CONFLICT);
    assert_eq!(void_short_body["code"], "CASH_ACCOUNT_BALANCE_INSUFFICIENT");

    let (close_st, _) = send_json(
        &app,
        Method::POST,
        "/finance-periods/2026/11/close",
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(close_st, StatusCode::OK);

    let (closed_draft_st, closed_body) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-11-20",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_outflow_cat,
            "amount": 10_000,
            "description": "Closed period draft"
        })),
    )
    .await?;
    assert_eq!(closed_draft_st, StatusCode::CONFLICT);
    assert_eq!(closed_body["code"], "PERIOD_CLOSED");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_outflows_serialize_on_same_cash_account_and_fund(pool: PgPool) -> TestResult {
    let ids = load_seed_fixture(&pool).await?;
    let actor = Uuid::new_v4();
    let (state, _, _) = build_state(
        pool.clone(),
        vec![(
            "full".to_owned(),
            identity_with(
                actor,
                &[
                    "finance-transactions.create",
                    "finance-transactions.approve",
                ],
            ),
        )],
        Vec::new(),
    )?;
    let app = build_router(state);

    let (in_st, _) = send_json(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("full"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_inflow_cat,
            "amount": 100_000,
            "description": "Seed balance for race"
        })),
    )
    .await?;
    assert_eq!(in_st, StatusCode::CREATED);

    let payload = |label: &str| {
        json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": ids.cash_on_hand,
            "fundId": ids.spp_fund,
            "categoryId": ids.spp_outflow_cat,
            "amount": 80_000,
            "description": label,
            "approveImmediately": true
        })
    };

    let (r1, r2) = tokio::join!(
        send_json(
            &app,
            Method::POST,
            "/finance-transactions",
            Some("full"),
            Some(payload("Race outflow A")),
        ),
        send_json(
            &app,
            Method::POST,
            "/finance-transactions",
            Some("full"),
            Some(payload("Race outflow B")),
        ),
    );
    let (s1, b1) = r1?;
    let (s2, b2) = r2?;
    let statuses = [s1, s2];
    assert_eq!(
        statuses
            .iter()
            .filter(|&&s| s == StatusCode::CREATED)
            .count(),
        1
    );
    assert_eq!(
        statuses
            .iter()
            .filter(|&&s| s == StatusCode::CONFLICT)
            .count(),
        1
    );
    let conflict_body = if s1 == StatusCode::CONFLICT { b1 } else { b2 };
    assert_eq!(conflict_body["code"], "CASH_ACCOUNT_BALANCE_INSUFFICIENT");

    let snap = read_balances_snapshot(&pool, &[ids.cash_on_hand], &[ids.spp_fund]).await?;
    assert_eq!(
        snap.cash_account_balances.get(&ids.cash_on_hand),
        Some(&20_000)
    );
    assert_eq!(snap.fund_cash_balances.get(&ids.spp_fund), Some(&20_000));
    Ok(())
}
