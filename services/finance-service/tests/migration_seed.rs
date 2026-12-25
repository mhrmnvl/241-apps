use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use finance_service::app::build_router;
use finance_service::platform::academic_lookup::HttpAcademicLookup;
use finance_service::platform::admission_lookup::HttpAdmissionLookup;
use finance_service::platform::admission_payments::HttpAdmissionPayments;
use finance_service::platform::identity_lookup::HttpIdentityLookup;
use finance_service::platform::payroll_runs::HttpPayrollRuns;
use finance_service::platform::student_lookup::HttpStudentLookup;
use finance_service::state::FinanceState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EXPECTED_TABLES: [&str; 29] = [
    "accounts",
    "budget_lines",
    "budget_plans",
    "cash_accounts",
    "cash_transactions",
    "cash_transfers",
    "cashier_deposit_items",
    "cashier_deposits",
    "document_sequences",
    "fee_package_items",
    "fee_packages",
    "fee_types",
    "finance_proof_files",
    "fiscal_periods",
    "fund_transfers",
    "funds",
    "journal_entries",
    "journal_lines",
    "student_bill_adjustments",
    "student_bill_items",
    "student_bills",
    "student_fee_concessions",
    "student_payment_allocations",
    "student_payments",
    "student_savings_accounts",
    "student_savings_transactions",
    "transaction_categories",
    "transfer_confirmation_items",
    "transfer_confirmations",
];

struct StubIdentity;

#[async_trait]
impl IdentityPort for StubIdentity {
    async fn resolve(&self, _access_token: &str) -> Result<Option<Identity>, AppError> {
        Ok(None)
    }
}

struct StubAudit;

#[async_trait]
impl AuditLogClient for StubAudit {
    async fn create(&self, _entry: AuditLogEntry) -> Result<(), AppError> {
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

fn build_test_state(pool: PgPool) -> Result<FinanceState, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http, "test-token".to_owned(), Duration::from_secs(2));
    let identity_lookup = Arc::new(HttpIdentityLookup::new(
        client.clone(),
        "http://127.0.0.1:1",
    ));
    let student_lookup = Arc::new(HttpStudentLookup::new(
        client.clone(),
        "http://127.0.0.1:1",
        identity_lookup.clone(),
    ));
    Ok(FinanceState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(StubIdentity),
        audit_log: Arc::new(StubAudit),
        storage: Arc::new(StubStorage),
        academic_lookup: Arc::new(HttpAcademicLookup::new(
            client.clone(),
            "http://127.0.0.1:1",
        )),
        student_lookup,
        identity_lookup,
        payroll_runs: Arc::new(HttpPayrollRuns::new(client.clone(), "http://127.0.0.1:1")),
        admission_lookup: Arc::new(HttpAdmissionLookup::new(client.clone(), None)),
        admission_payments: Arc::new(HttpAdmissionPayments::new(client, None)),
    })
}

async fn count_rows(pool: &PgPool, table: &'static str) -> Result<i64, sqlx::Error> {
    let sql = format!("SELECT COUNT(*) FROM {table}");
    sqlx::query_scalar::<_, i64>(sqlx::AssertSqlSafe(sql))
        .fetch_one(pool)
        .await
}

async fn seed_ids(pool: &PgPool) -> Result<(Uuid, Uuid, Uuid), sqlx::Error> {
    let cash_id: Uuid = sqlx::query_scalar("SELECT id FROM cash_accounts WHERE code = 'KAS_TUNAI'")
        .fetch_one(pool)
        .await?;
    let fund_id: Uuid = sqlx::query_scalar("SELECT id FROM funds WHERE code = 'SPP'")
        .fetch_one(pool)
        .await?;
    let cat_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM transaction_categories WHERE fund_id = $1 AND code = 'UANG_SPP'",
    )
    .bind(fund_id)
    .fetch_one(pool)
    .await?;
    Ok((cash_id, fund_id, cat_id))
}

#[sqlx::test(migrations = "./migrations")]
async fn creates_all_29_tables_and_idempotent_reference_seed(pool: PgPool) -> TestResult {
    let existing: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables \
         WHERE table_schema = 'public' AND table_type = 'BASE TABLE' \
         AND table_name <> '_sqlx_migrations' \
         ORDER BY table_name ASC",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(existing, EXPECTED_TABLES);

    assert_eq!(count_rows(&pool, "accounts").await?, 28);
    assert_eq!(count_rows(&pool, "cash_accounts").await?, 1);
    assert_eq!(count_rows(&pool, "funds").await?, 8);
    assert_eq!(count_rows(&pool, "transaction_categories").await?, 32);
    assert_eq!(count_rows(&pool, "fee_types").await?, 12);
    assert_eq!(count_rows(&pool, "fee_packages").await?, 2);
    assert_eq!(count_rows(&pool, "fee_package_items").await?, 9);

    let cash_code: String = sqlx::query_scalar(
        "SELECT code FROM cash_accounts WHERE is_default = true AND type = 'CASH'",
    )
    .fetch_one(&pool)
    .await?;
    assert_eq!(cash_code, "KAS_TUNAI");

    let spp_default: i64 =
        sqlx::query_scalar("SELECT default_amount FROM fee_types WHERE code = 'SPP_BULANAN'")
            .fetch_one(&pool)
            .await?;
    assert_eq!(spp_default, 150_000);

    sqlx::query(
        "INSERT INTO accounts (code, name, type, normal_balance, is_posting, is_system, is_active) \
         VALUES ('1100', 'Kas dan Setara Kas', 'ASSET', 'DEBIT', false, true, true) \
         ON CONFLICT (code) WHERE deleted_at IS NULL DO NOTHING",
    )
    .execute(&pool)
    .await?;
    assert_eq!(count_rows(&pool, "accounts").await?, 28);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enforces_journal_lines_debit_or_credit_check(pool: PgPool) -> TestResult {
    let actor = Uuid::new_v4();
    let entry_id = Uuid::new_v4();
    let account_id: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '1101'")
        .fetch_one(&pool)
        .await?;
    sqlx::query(
        "INSERT INTO journal_entries \
         (id, entry_number, entry_date, description, source_type, created_by_id) \
         VALUES ($1, 'JU-202612-0001', '2026-12-08', 'test', 'MANUAL_ADJUSTMENT', $2)",
    )
    .bind(entry_id)
    .bind(actor)
    .execute(&pool)
    .await?;

    let both_pos = sqlx::query(
        "INSERT INTO journal_lines (journal_entry_id, line_order, account_id, debit, credit) \
         VALUES ($1, 1, $2, 100, 100)",
    )
    .bind(entry_id)
    .bind(account_id)
    .execute(&pool)
    .await;
    assert!(both_pos.is_err());

    let both_zero = sqlx::query(
        "INSERT INTO journal_lines (journal_entry_id, line_order, account_id, debit, credit) \
         VALUES ($1, 1, $2, 0, 0)",
    )
    .bind(entry_id)
    .bind(account_id)
    .execute(&pool)
    .await;
    assert!(both_zero.is_err());

    sqlx::query(
        "INSERT INTO journal_lines (journal_entry_id, line_order, account_id, debit, credit) \
         VALUES ($1, 1, $2, 100, 0)",
    )
    .bind(entry_id)
    .bind(account_id)
    .execute(&pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enforces_concession_discount_and_date_range_checks(pool: PgPool) -> TestResult {
    let actor = Uuid::new_v4();
    let fee_type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM fee_types WHERE code = 'SPP_BULANAN'")
            .fetch_one(&pool)
            .await?;

    for (dtype, val, from, to) in [
        ("PERCENTAGE", 0i64, "2026-07-01", None),
        ("PERCENTAGE", 101, "2026-07-01", None),
        ("FIXED_AMOUNT", 0, "2026-07-01", None),
        ("FIXED_AMOUNT", 10_000, "2026-07-10", Some("2026-07-01")),
    ] {
        let res = sqlx::query(
            "INSERT INTO student_fee_concessions \
             (user_id, fee_type_id, discount_type, discount_value, effective_from, effective_to, reason, approved_by_id) \
             VALUES ($1, $2, $3, $4, $5::date, $6::date, 'invalid', $1)",
        )
        .bind(actor)
        .bind(fee_type_id)
        .bind(dtype)
        .bind(val)
        .bind(from)
        .bind(to)
        .execute(&pool)
        .await;
        assert!(res.is_err());
    }

    sqlx::query(
        "INSERT INTO student_fee_concessions \
         (user_id, fee_type_id, discount_type, discount_value, effective_from, effective_to, reason, approved_by_id) \
         VALUES ($1, $2, 'PERCENTAGE', 50, '2026-07-01', '2027-06-30', 'beasiswa', $1)",
    )
    .bind(actor)
    .bind(fee_type_id)
    .execute(&pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enforces_cashier_deposit_item_source_check_and_active_unique(pool: PgPool) -> TestResult {
    let actor = Uuid::new_v4();
    let (cash_id, fund_id, cat_id) = seed_ids(&pool).await?;
    let entry_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO journal_entries \
         (id, entry_number, entry_date, description, source_type, created_by_id) \
         VALUES ($1, 'JU-202612-0002', '2026-12-08', 'pay', 'BILL_PAYMENT', $2)",
    )
    .bind(entry_id)
    .bind(actor)
    .execute(&pool)
    .await?;
    let payment_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO student_payments \
         (id, receipt_number, payment_date, payer_user_id, cash_account_id, payment_method, total_amount, received_by_id, journal_entry_id) \
         VALUES ($1, 'KWT-202612-0001', '2026-12-08', $2, $3, 'CASH', 150000, $2, $4)",
    )
    .bind(payment_id)
    .bind(actor)
    .bind(cash_id)
    .bind(entry_id)
    .execute(&pool)
    .await?;
    let cash_tx_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO cash_transactions \
         (id, document_number, direction, transaction_date, cash_account_id, fund_id, category_id, amount, description, status, created_by_id) \
         VALUES ($1, 'KM-202612-0001', 'INFLOW', '2026-12-08', $2, $3, $4, 50000, 'inflow', 'APPROVED', $5)",
    )
    .bind(cash_tx_id)
    .bind(cash_id)
    .bind(fund_id)
    .bind(cat_id)
    .bind(actor)
    .execute(&pool)
    .await?;
    let (d1, d2) = (Uuid::new_v4(), Uuid::new_v4());
    for (did, num) in [(d1, "STR-202612-0001"), (d2, "STR-202612-0002")] {
        sqlx::query(
            "INSERT INTO cashier_deposits (id, deposit_number, deposit_date, submitted_by_id, total_amount) \
             VALUES ($1, $2, $3, $4, 150000)",
        )
        .bind(did)
        .bind(num)
        .bind(jiff_sqlx::Date::from(jiff::civil::date(2026, 12, 8)))
        .bind(actor)
        .execute(&pool)
        .await?;
    }
    assert_deposit_item_constraints(&pool, d1, d2, payment_id, cash_tx_id).await?;
    Ok(())
}

async fn assert_deposit_item_constraints(
    pool: &PgPool,
    d1: Uuid,
    d2: Uuid,
    payment_id: Uuid,
    cash_tx_id: Uuid,
) -> TestResult {
    let zero_src = sqlx::query(
        "INSERT INTO cashier_deposit_items (deposit_id, source_type, amount) \
         VALUES ($1, 'BILL_PAYMENT', 150000)",
    )
    .bind(d1)
    .execute(pool)
    .await;
    assert!(zero_src.is_err());

    let two_src = sqlx::query(
        "INSERT INTO cashier_deposit_items (deposit_id, source_type, payment_id, cash_transaction_id, amount) \
         VALUES ($1, 'BILL_PAYMENT', $2, $3, 150000)",
    )
    .bind(d1)
    .bind(payment_id)
    .bind(cash_tx_id)
    .execute(pool)
    .await;
    assert!(two_src.is_err());

    sqlx::query(
        "INSERT INTO cashier_deposit_items (deposit_id, source_type, payment_id, amount, is_active) \
         VALUES ($1, 'BILL_PAYMENT', $2, 150000, true)",
    )
    .bind(d1)
    .bind(payment_id)
    .execute(pool)
    .await?;

    let dup_claim = sqlx::query(
        "INSERT INTO cashier_deposit_items (deposit_id, source_type, payment_id, amount, is_active) \
         VALUES ($1, 'BILL_PAYMENT', $2, 150000, true)",
    )
    .bind(d2)
    .bind(payment_id)
    .execute(pool)
    .await;
    assert!(dup_claim.is_err());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn enforces_partial_unique_indexes_on_journals_budgets_and_monthly_bills(
    pool: PgPool,
) -> TestResult {
    let actor = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let (_, fund_id, cat_id) = seed_ids(&pool).await?;

    sqlx::query(
        "INSERT INTO journal_entries \
         (entry_number, entry_date, description, source_type, source_ref, status, created_by_id) \
         VALUES ('JU-202612-0010', '2026-12-08', 'p1', 'PAYROLL_IMPORT', 'REF-1', 'POSTED', $1)",
    )
    .bind(actor)
    .execute(&pool)
    .await?;
    let dup_ref = sqlx::query(
        "INSERT INTO journal_entries \
         (entry_number, entry_date, description, source_type, source_ref, status, created_by_id) \
         VALUES ('JU-202612-0011', '2026-12-08', 'p2', 'PAYROLL_IMPORT', 'REF-1', 'POSTED', $1)",
    )
    .bind(actor)
    .execute(&pool)
    .await;
    assert!(dup_ref.is_err());

    sqlx::query(
        "INSERT INTO budget_plans (academic_year_id, name, start_date, end_date, version, status) \
         VALUES ($1, 'RAPBM v1', '2026-07-01', '2027-06-30', 1, 'APPROVED')",
    )
    .bind(ay_id)
    .execute(&pool)
    .await?;
    let dup_budget = sqlx::query(
        "INSERT INTO budget_plans (academic_year_id, name, start_date, end_date, version, status) \
         VALUES ($1, 'RAPBM v2', '2026-07-01', '2027-06-30', 2, 'APPROVED')",
    )
    .bind(ay_id)
    .execute(&pool)
    .await;
    assert!(dup_budget.is_err());

    assert_monthly_bill_unique(&pool, actor, ay_id, fund_id, cat_id).await
}

async fn assert_monthly_bill_unique(
    pool: &PgPool,
    actor: Uuid,
    ay_id: Uuid,
    fund_id: Uuid,
    cat_id: Uuid,
) -> TestResult {
    let fee_type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM fee_types WHERE code = 'SPP_BULANAN'")
            .fetch_one(pool)
            .await?;
    let receivable_coa: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '1201'")
        .fetch_one(pool)
        .await?;
    let revenue_coa: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '4101'")
        .fetch_one(pool)
        .await?;
    let bill_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO student_bills \
         (id, bill_number, payer_user_id, payer_kind, payer_name_snapshot, payer_code_snapshot, academic_year_id, issue_date, total_amount, created_by_id) \
         VALUES ($1, 'INV-202612-0001', $2, 'STUDENT', 'Ahmad', '241001', $3, '2026-12-01', 150000, $2)",
    )
    .bind(bill_id)
    .bind(actor)
    .bind(ay_id)
    .execute(pool)
    .await?;
    let insert_item = "INSERT INTO student_bill_items \
         (bill_id, payer_user_id, fee_type_id, fund_id, category_id, receivable_coa_id, revenue_coa_id, description, period_year, period_month, amount, is_voided) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'SPP Des 2026', 2026, 12, 150000, false)";
    sqlx::query(insert_item)
        .bind(bill_id)
        .bind(actor)
        .bind(fee_type_id)
        .bind(fund_id)
        .bind(cat_id)
        .bind(receivable_coa)
        .bind(revenue_coa)
        .execute(pool)
        .await?;
    let dup = sqlx::query(insert_item)
        .bind(bill_id)
        .bind(actor)
        .bind(fee_type_id)
        .bind(fund_id)
        .bind(cat_id)
        .bind(receivable_coa)
        .bind(revenue_coa)
        .execute(pool)
        .await;
    assert!(dup.is_err());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn health_router_returns_ok_with_request_id(pool: PgPool) -> TestResult {
    let state = build_test_state(pool)?;
    let router = build_router(state);
    let req = Request::builder().uri("/health").body(Body::empty())?;
    let resp = router.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.headers().contains_key("x-request-id"));
    Ok(())
}
