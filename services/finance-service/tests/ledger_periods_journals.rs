use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use chrono::NaiveDate;
use chrono_tz::Asia::Jakarta;
use finance_service::app::build_router;
use finance_service::modules::ledger::{
    BalanceCheckMode, PostJournalInput, PostJournalLineInput, ReverseJournalInput,
    next_document_number_tx, post_journal_tx, read_balances_snapshot, reverse_journal_tx,
};
use finance_service::platform::academic_lookup::HttpAcademicLookup;
use finance_service::platform::admission_lookup::HttpAdmissionLookup;
use finance_service::platform::admission_payments::HttpAdmissionPayments;
use finance_service::platform::identity_lookup::HttpIdentityLookup;
use finance_service::platform::payroll_runs::HttpPayrollRuns;
use finance_service::platform::student_lookup::HttpStudentLookup;
use finance_service::shared::enums::{DocPrefix, JournalSourceType, JournalStatus};
use finance_service::state::FinanceState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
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
        Err(AppError::not_found("missing"))
    }

    async fn delete(&self, _key: &str) -> Result<(), AppError> {
        Ok(())
    }
}

fn identity_with_perms(user_id: Uuid, perms: &[&str]) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        identifier: "bendahara@mts241.sch.id".to_owned(),
        session_id: Uuid::new_v4().to_string(),
        roles: Vec::new(),
        permissions: perms.iter().map(|s| (*s).to_owned()).collect(),
    }
}

fn build_state(
    pool: PgPool,
    identity: Arc<dyn IdentityPort>,
    audit: Arc<RecordingAudit>,
) -> Result<FinanceState, Box<dyn std::error::Error>> {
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
        tz: Jakarta,
        bulk_request_timeout: Duration::from_secs(60),
        identity,
        audit_log: audit,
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
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes)?;
    Ok((status, parsed))
}

struct SeedFixture {
    kas_id: Uuid,
    coa_1101: Uuid,
    coa_3101: Uuid,
    coa_3201: Uuid,
    coa_4101: Uuid,
    coa_5101: Uuid,
    fund_spp: Uuid,
    fund_bos: Uuid,
    fund_tabungan: Uuid,
    cat_spp_in: Uuid,
    cat_bos_out: Uuid,
}

async fn load_seed(pool: &PgPool) -> Result<SeedFixture, sqlx::Error> {
    let kas_id: Uuid = sqlx::query_scalar("SELECT id FROM cash_accounts WHERE code = 'KAS_TUNAI'")
        .fetch_one(pool)
        .await?;
    let coa_1101 = account_id(pool, "1101").await?;
    let coa_3101 = account_id(pool, "3101").await?;
    let coa_3201 = account_id(pool, "3201").await?;
    let coa_4101 = account_id(pool, "4101").await?;
    let coa_5101 = account_id(pool, "5101").await?;
    let fund_spp = fund_id(pool, "SPP").await?;
    let fund_bos = fund_id(pool, "BOS").await?;
    let fund_tabungan = fund_id(pool, "TABUNGAN").await?;
    let cat_spp_in: Uuid = sqlx::query_scalar(
        "SELECT id FROM transaction_categories WHERE fund_id = $1 AND code = 'UANG_SPP'",
    )
    .bind(fund_spp)
    .fetch_one(pool)
    .await?;
    let cat_bos_out: Uuid = sqlx::query_scalar(
        "SELECT id FROM transaction_categories WHERE fund_id = $1 AND direction = 'OUTFLOW' LIMIT 1",
    )
    .bind(fund_bos)
    .fetch_one(pool)
    .await?;
    Ok(SeedFixture {
        kas_id,
        coa_1101,
        coa_3101,
        coa_3201,
        coa_4101,
        coa_5101,
        fund_spp,
        fund_bos,
        fund_tabungan,
        cat_spp_in,
        cat_bos_out,
    })
}

async fn account_id(pool: &PgPool, code: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM accounts WHERE code = $1")
        .bind(code)
        .fetch_one(pool)
        .await
}

async fn fund_id(pool: &PgPool, code: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM funds WHERE code = $1")
        .bind(code)
        .fetch_one(pool)
        .await
}

fn d(y: i32, m: u32, day: u32) -> Result<NaiveDate, Box<dyn std::error::Error>> {
    NaiveDate::from_ymd_opt(y, m, day).ok_or_else(|| "invalid date".into())
}

fn cash_inflow_input(
    date: NaiveDate,
    cash_coa: Uuid,
    rev_coa: Uuid,
    fund: Uuid,
    amount: i64,
    actor: Uuid,
) -> PostJournalInput {
    PostJournalInput {
        entry_date: date,
        description: "Setoran awal kas".to_owned(),
        source_type: JournalSourceType::ManualAdjustment,
        source_id: None,
        source_ref: None,
        created_by: actor,
        entry_number: None,
        doc_prefix: Some(DocPrefix::Ju),
        lines: vec![
            PostJournalLineInput {
                account_id: cash_coa,
                fund_id: Some(fund),
                category_id: None,
                debit: amount,
                credit: 0,
                memo: None,
            },
            PostJournalLineInput {
                account_id: rev_coa,
                fund_id: Some(fund),
                category_id: None,
                debit: 0,
                credit: amount,
                memo: None,
            },
        ],
        check_balances: BalanceCheckMode::None,
    }
}

fn cash_outflow_input(
    date: NaiveDate,
    cash_coa: Uuid,
    exp_coa: Uuid,
    fund: Uuid,
    amount: i64,
    actor: Uuid,
) -> PostJournalInput {
    PostJournalInput {
        entry_date: date,
        description: "Pengeluaran kas".to_owned(),
        source_type: JournalSourceType::CashOutflow,
        source_id: None,
        source_ref: None,
        created_by: actor,
        entry_number: None,
        doc_prefix: Some(DocPrefix::Kk),
        lines: vec![
            PostJournalLineInput {
                account_id: exp_coa,
                fund_id: Some(fund),
                category_id: None,
                debit: amount,
                credit: 0,
                memo: None,
            },
            PostJournalLineInput {
                account_id: cash_coa,
                fund_id: Some(fund),
                category_id: None,
                debit: 0,
                credit: amount,
                memo: None,
            },
        ],
        check_balances: BalanceCheckMode::Auto,
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn document_sequences_is_atomic_under_concurrent_join(pool: PgPool) -> TestResult {
    let date = d(2026, 12, 8)?;
    let run_one = || async {
        let mut tx = pool.begin().await?;
        let num = next_document_number_tx(&mut tx, DocPrefix::Ju, date).await?;
        tx.commit().await?;
        Ok::<String, AppError>(num)
    };
    let (r1, r2, r3, r4, r5, r6) = tokio::join!(
        run_one(),
        run_one(),
        run_one(),
        run_one(),
        run_one(),
        run_one()
    );
    let mut nums = vec![r1?, r2?, r3?, r4?, r5?, r6?];
    nums.sort();
    assert_eq!(
        nums,
        vec![
            "JU-202612-0001",
            "JU-202612-0002",
            "JU-202612-0003",
            "JU-202612-0004",
            "JU-202612-0005",
            "JU-202612-0006",
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_cash_outflow_race_allows_one_and_blocks_second(pool: PgPool) -> TestResult {
    let s = load_seed(&pool).await?;
    let actor = Uuid::new_v4();
    let date = d(2026, 12, 10)?;

    let mut tx = pool.begin().await?;
    post_journal_tx(
        &mut tx,
        cash_inflow_input(date, s.coa_1101, s.coa_4101, s.fund_spp, 500_000, actor),
    )
    .await?;
    tx.commit().await?;

    let attempt = || async {
        let mut t = pool.begin().await?;
        let posted = post_journal_tx(
            &mut t,
            cash_outflow_input(date, s.coa_1101, s.coa_5101, s.fund_spp, 400_000, actor),
        )
        .await?;
        t.commit().await?;
        Ok::<_, AppError>(posted)
    };
    let (a, b) = tokio::join!(attempt(), attempt());
    let (ok_count, err) = match (a, b) {
        (Ok(_), Err(e)) | (Err(e), Ok(_)) => (1, e),
        (Ok(_), Ok(_)) => return Err("both concurrent outflows succeeded".into()),
        (Err(e1), Err(e2)) => return Err(format!("both failed: {e1} / {e2}").into()),
    };
    assert_eq!(ok_count, 1);
    assert_eq!(err.status_code(), StatusCode::CONFLICT);
    assert!(matches!(
        err,
        AppError::Conflict {
            code: Some(ref code),
            ..
        } if code == "INSUFFICIENT_BALANCE"
    ));

    let snap = read_balances_snapshot(&pool, &[s.kas_id], &[s.fund_spp]).await?;
    assert_eq!(snap.cash_account_balances.get(&s.kas_id), Some(&100_000));
    assert_eq!(snap.fund_cash_balances.get(&s.fund_spp), Some(&100_000));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn independent_fund_balance_check_rejects_fund_overdraw(pool: PgPool) -> TestResult {
    let s = load_seed(&pool).await?;
    let actor = Uuid::new_v4();
    let date = d(2026, 12, 10)?;

    let mut tx = pool.begin().await?;
    post_journal_tx(
        &mut tx,
        cash_inflow_input(date, s.coa_1101, s.coa_4101, s.fund_spp, 500_000, actor),
    )
    .await?;
    post_journal_tx(
        &mut tx,
        cash_inflow_input(date, s.coa_1101, s.coa_4101, s.fund_bos, 100_000, actor),
    )
    .await?;
    tx.commit().await?;

    let mut tx2 = pool.begin().await?;
    let err = post_journal_tx(
        &mut tx2,
        cash_outflow_input(date, s.coa_1101, s.coa_5101, s.fund_bos, 200_000, actor),
    )
    .await
    .err()
    .ok_or("expected insufficient fund balance error")?;
    assert_eq!(err.status_code(), StatusCode::CONFLICT);
    assert!(matches!(
        err,
        AppError::Conflict {
            code: Some(ref code),
            ..
        } if code == "INSUFFICIENT_BALANCE"
    ));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn source_ref_blocks_duplicate_posted_and_allows_repost_after_reversal(
    pool: PgPool,
) -> TestResult {
    let s = load_seed(&pool).await?;
    let actor = Uuid::new_v4();
    let date = d(2026, 12, 5)?;

    let make_input = || {
        let mut inp = cash_inflow_input(date, s.coa_1101, s.coa_4101, s.fund_spp, 250_000, actor);
        inp.source_type = JournalSourceType::PayrollImport;
        inp.source_ref = Some("PAYROLL_RUN:run-1".to_owned());
        inp
    };

    let mut tx1 = pool.begin().await?;
    let first = post_journal_tx(&mut tx1, make_input()).await?;
    tx1.commit().await?;

    let mut tx2 = pool.begin().await?;
    let dup = post_journal_tx(&mut tx2, make_input())
        .await
        .err()
        .ok_or("expected duplicate source_ref error")?;
    assert!(matches!(
        dup,
        AppError::Conflict {
            code: Some(ref code),
            ..
        } if code == "DUPLICATE_SOURCE_REF"
    ));
    tx2.rollback().await?;

    let mut tx3 = pool.begin().await?;
    let rev = reverse_journal_tx(
        &mut tx3,
        ReverseJournalInput {
            journal_entry_id: first.id,
            reversed_by: actor,
            reversal_date: None,
            description: Some("Batal impor".to_owned()),
            check_balances: true,
        },
    )
    .await?;
    assert_eq!(rev.reverses_entry_id, Some(first.id));
    assert_eq!(rev.entry_date, date);
    tx3.commit().await?;

    let mut tx4 = pool.begin().await?;
    let reposted = post_journal_tx(&mut tx4, make_input()).await?;
    assert_eq!(reposted.status, JournalStatus::Posted);
    tx4.commit().await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn fiscal_period_close_blocks_pending_approval_and_closed_period_blocks_posting(
    pool: PgPool,
) -> TestResult {
    let s = load_seed(&pool).await?;
    let actor = Uuid::new_v4();
    let audit = Arc::new(RecordingAudit::default());
    let id_port = Arc::new(MapIdentity::with_entries(vec![(
        "tok-all".to_owned(),
        identity_with_perms(
            actor,
            &[
                "finance-periods.read",
                "finance-periods.close",
                "finance-periods.reopen",
            ],
        ),
    )]));
    let state = build_state(pool.clone(), id_port, audit.clone())?;

    sqlx::query(
        "INSERT INTO cash_transactions \
         (document_number, direction, transaction_date, cash_account_id, fund_id, category_id, amount, description, status, created_by) \
         VALUES ('KK-202611-0001', 'OUTFLOW', '2026-11-15', $1, $2, $3, 50000, 'Pending', 'PENDING_APPROVAL', $4)",
    )
    .bind(s.kas_id)
    .bind(s.fund_bos)
    .bind(s.cat_bos_out)
    .bind(actor)
    .execute(&pool)
    .await?;

    let (st, body) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-periods/2026/11/close",
        Some("tok-all"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(body["code"], "PENDING_APPROVAL_EXISTS");

    let (st, _) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-periods/2026/12/close",
        Some("tok-all"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let (st, dup_close) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-periods/2026/12/close",
        Some("tok-all"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(dup_close["code"], "PERIOD_CLOSED");

    let mut tx = pool.begin().await?;
    let err = post_journal_tx(
        &mut tx,
        cash_inflow_input(
            d(2026, 12, 12)?,
            s.coa_1101,
            s.coa_4101,
            s.fund_spp,
            100_000,
            actor,
        ),
    )
    .await
    .err()
    .ok_or("expected PERIOD_CLOSED")?;
    assert!(matches!(
        err,
        AppError::Conflict {
            code: Some(ref code),
            ..
        } if code == "PERIOD_CLOSED"
    ));
    tx.rollback().await?;

    let (st, _) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-periods/2026/12/reopen",
        Some("tok-all"),
        Some(json!({ "reopenReason": "Koreksi audit" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let logs = audit.snapshot()?;
    assert!(logs.iter().any(|e| e.action == "finance-periods.reopen"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn reversal_checks_both_original_and_reversal_periods(pool: PgPool) -> TestResult {
    let s = load_seed(&pool).await?;
    let actor = Uuid::new_v4();
    let audit = Arc::new(RecordingAudit::default());
    let id_port = Arc::new(MapIdentity::with_entries(vec![(
        "tok".to_owned(),
        identity_with_perms(actor, &["finance-periods.close", "finance-periods.reopen"]),
    )]));
    let state = build_state(pool.clone(), id_port, audit)?;

    let mut tx = pool.begin().await?;
    let entry = post_journal_tx(
        &mut tx,
        cash_inflow_input(
            d(2026, 10, 15)?,
            s.coa_1101,
            s.coa_4101,
            s.fund_spp,
            200_000,
            actor,
        ),
    )
    .await?;
    tx.commit().await?;

    let (st, _) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-periods/2026/11/close",
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let mut tx_rev1 = pool.begin().await?;
    let err_rev_closed = reverse_journal_tx(
        &mut tx_rev1,
        ReverseJournalInput {
            journal_entry_id: entry.id,
            reversed_by: actor,
            reversal_date: Some(d(2026, 11, 2)?),
            description: Some("Rev".to_owned()),
            check_balances: true,
        },
    )
    .await
    .err()
    .ok_or("expected PERIOD_CLOSED on reversal period")?;
    assert!(matches!(
        err_rev_closed,
        AppError::Conflict {
            code: Some(ref code),
            ..
        } if code == "PERIOD_CLOSED"
    ));
    tx_rev1.rollback().await?;

    let (st, _) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-periods/2026/11/reopen",
        Some("tok"),
        Some(json!({ "reopenReason": "Buka Nov" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = send_json(
        build_router(state),
        Method::POST,
        "/finance-periods/2026/10/close",
        Some("tok"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let mut tx_rev2 = pool.begin().await?;
    let err_orig_closed = reverse_journal_tx(
        &mut tx_rev2,
        ReverseJournalInput {
            journal_entry_id: entry.id,
            reversed_by: actor,
            reversal_date: Some(d(2026, 11, 2)?),
            description: Some("Rev".to_owned()),
            check_balances: true,
        },
    )
    .await
    .err()
    .ok_or("expected PERIOD_CLOSED on original period")?;
    assert!(matches!(
        err_orig_closed,
        AppError::Conflict {
            code: Some(ref code),
            ..
        } if code == "PERIOD_CLOSED"
    ));
    tx_rev2.rollback().await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn journals_pagination_uses_id_asc_tie_breaker_and_omits_total_pages(
    pool: PgPool,
) -> TestResult {
    let s = load_seed(&pool).await?;
    let actor = Uuid::new_v4();
    let audit = Arc::new(RecordingAudit::default());
    let id_port = Arc::new(MapIdentity::with_entries(vec![(
        "tok-read".to_owned(),
        identity_with_perms(actor, &["finance-journals.read"]),
    )]));
    let state = build_state(pool.clone(), id_port, audit)?;

    let mut ids = [
        Uuid::parse_str("00000000-0000-0000-0000-000000000003")?,
        Uuid::parse_str("00000000-0000-0000-0000-000000000001")?,
        Uuid::parse_str("00000000-0000-0000-0000-000000000002")?,
    ];
    for (idx, id) in ids.iter().enumerate() {
        let num = format!("JU-202612-000{}", idx + 1);
        sqlx::query(
            "INSERT INTO journal_entries \
             (id, entry_number, entry_date, description, source_type, created_by) \
             VALUES ($1, $2, '2026-12-08', 'Tie test', 'MANUAL_ADJUSTMENT', $3)",
        )
        .bind(id)
        .bind(&num)
        .bind(actor)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO journal_lines (journal_entry_id, line_order, account_id, fund_id, debit, credit) \
             VALUES ($1, 1, $2, $3, 10000, 0), ($1, 2, $4, $3, 0, 10000)",
        )
        .bind(id)
        .bind(s.coa_1101)
        .bind(s.fund_spp)
        .bind(s.coa_4101)
        .execute(&pool)
        .await?;
    }
    ids.sort();

    let (st, p1) = send_json(
        build_router(state.clone()),
        Method::GET,
        "/finance-journals?page=1&limit=2&sortBy=entryDate&sortOrder=desc",
        Some("tok-read"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(p1["meta"]["total"], 3);
    assert_eq!(p1["meta"]["page"], 1);
    assert_eq!(p1["meta"]["limit"], 2);
    assert!(p1["meta"].get("totalPages").is_none());
    assert_eq!(p1["data"][0]["id"], ids[0].to_string());
    assert_eq!(p1["data"][1]["id"], ids[1].to_string());

    let (st, p2) = send_json(
        build_router(state),
        Method::GET,
        "/finance-journals?page=2&limit=2&sortBy=entryDate&sortOrder=desc",
        Some("tok-read"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(p2["data"][0]["id"], ids[2].to_string());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn http_permissions_and_journal_workflows_emit_audits(pool: PgPool) -> TestResult {
    let s = load_seed(&pool).await?;
    let actor = Uuid::new_v4();
    let audit = Arc::new(RecordingAudit::default());
    let id_port = Arc::new(MapIdentity::with_entries(vec![
        ("tok-none".to_owned(), identity_with_perms(actor, &[])),
        (
            "tok-all".to_owned(),
            identity_with_perms(
                actor,
                &[
                    "finance-periods.read",
                    "finance-journals.read",
                    "finance-journals.manage",
                ],
            ),
        ),
    ]));
    let state = build_state(pool.clone(), id_port, audit.clone())?;

    let (st, _) = send_json(
        build_router(state.clone()),
        Method::GET,
        "/finance-periods",
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    let some_id = Uuid::new_v4();
    for (method, path, body) in [
        (Method::GET, "/finance-periods".to_owned(), None),
        (
            Method::POST,
            "/finance-periods/2026/12/close".to_owned(),
            None,
        ),
        (
            Method::POST,
            "/finance-periods/2026/12/reopen".to_owned(),
            Some(json!({ "reopenReason": "x" })),
        ),
        (Method::GET, "/finance-journals".to_owned(), None),
        (Method::GET, format!("/finance-journals/{some_id}"), None),
        (
            Method::POST,
            "/finance-journals".to_owned(),
            Some(json!({ "entryDate": "2026-12-01", "description": "x", "lines": [] })),
        ),
        (
            Method::POST,
            "/finance-journals/opening-balance".to_owned(),
            Some(json!({ "entryDate": "2026-12-01", "description": "x", "lines": [] })),
        ),
        (
            Method::POST,
            format!("/finance-journals/{some_id}/reverse"),
            Some(json!({ "reason": "x" })),
        ),
    ] {
        let (code, _) = send_json(
            build_router(state.clone()),
            method,
            &path,
            Some("tok-none"),
            body,
        )
        .await?;
        assert_eq!(code, StatusCode::FORBIDDEN);
    }

    assert_opening_balance_rejections(&state, &s).await?;
    assert_opening_balance_post_http(&state, &s).await?;
    let manual_id = assert_manual_post_and_filters_http(&state, &s).await?;
    assert_reverse_subledger_and_audits(&state, &s, &audit, actor, &manual_id).await
}

async fn assert_opening_balance_rejections(state: &FinanceState, s: &SeedFixture) -> TestResult {
    let (st, direct_eq) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-journals/opening-balance",
        Some("tok-all"),
        Some(json!({
            "entryDate": "2026-12-01",
            "description": "Direct 3101",
            "lines": [{ "accountId": s.coa_3101, "debit": 100_000 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(direct_eq["statusCode"], 400);

    let (st, sav_err) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-journals/opening-balance",
        Some("tok-all"),
        Some(json!({
            "entryDate": "2026-12-01",
            "description": "Saldo tabungan",
            "lines": [{ "accountId": s.coa_1101, "fundId": s.fund_tabungan, "debit": 100_000 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(sav_err["code"], "SAVINGS_OPENING_USE_SUBLEDGER");
    Ok(())
}

async fn assert_opening_balance_post_http(state: &FinanceState, s: &SeedFixture) -> TestResult {
    let (st, ob) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-journals/opening-balance",
        Some("tok-all"),
        Some(json!({
            "entryDate": "2026-12-01",
            "description": "Saldo awal kas",
            "lines": [
                { "accountId": s.coa_1101, "fundId": s.fund_spp, "debit": 500_000 },
                { "accountId": s.coa_1101, "fundId": s.fund_bos, "debit": 300_000 }
            ]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let lines = ob["data"]["lines"].as_array().ok_or("missing lines")?;
    assert_eq!(lines.len(), 4);
    assert!(
        lines
            .iter()
            .any(|l| l["accountId"] == s.coa_3101.to_string() && l["credit"] == 500_000)
    );
    assert!(
        lines
            .iter()
            .any(|l| l["accountId"] == s.coa_3201.to_string() && l["credit"] == 300_000)
    );
    Ok(())
}

async fn assert_manual_post_and_filters_http(
    state: &FinanceState,
    s: &SeedFixture,
) -> Result<String, Box<dyn std::error::Error>> {
    let (st, manual) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-journals",
        Some("tok-all"),
        Some(json!({
            "entryDate": "2026-12-04",
            "description": "Koreksi penerimaan unik",
            "lines": [
                { "accountId": s.coa_1101, "fundId": s.fund_spp, "debit": 100_000 },
                { "accountId": s.coa_4101, "fundId": s.fund_spp, "categoryId": s.cat_spp_in, "credit": 100_000 }
            ]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let manual_id = manual["data"]["id"]
        .as_str()
        .ok_or("missing manual id")?
        .to_owned();

    let uri = format!(
        "/finance-journals?search=unik&sourceType=MANUAL_ADJUSTMENT&fundId={}&accountId={}",
        s.fund_spp, s.coa_4101
    );
    let (st, filtered) = send_json(
        build_router(state.clone()),
        Method::GET,
        &uri,
        Some("tok-all"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(filtered["meta"]["total"], 1);

    let (st, periods) = send_json(
        build_router(state.clone()),
        Method::GET,
        "/finance-periods?year=2026",
        Some("tok-all"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(periods["data"][0]["year"], 2026);
    assert_eq!(periods["data"][0]["month"], 12);
    Ok(manual_id)
}

async fn assert_reverse_subledger_and_audits(
    state: &FinanceState,
    s: &SeedFixture,
    audit: &RecordingAudit,
    actor: Uuid,
    manual_id: &str,
) -> TestResult {
    let (st, fetched) = send_json(
        build_router(state.clone()),
        Method::GET,
        &format!("/finance-journals/{manual_id}"),
        Some("tok-all"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(fetched["data"]["id"], manual_id);

    let (st, rev) = send_json(
        build_router(state.clone()),
        Method::POST,
        &format!("/finance-journals/{manual_id}/reverse"),
        Some("tok-all"),
        Some(json!({ "reason": "Salah nominal" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(rev["data"]["reversesEntryId"], manual_id);

    let mut tx = state.pool.begin().await?;
    let sub_entry = post_journal_tx(
        &mut tx,
        cash_outflow_input(
            d(2026, 12, 6)?,
            s.coa_1101,
            s.coa_5101,
            s.fund_spp,
            50_000,
            actor,
        ),
    )
    .await?;
    tx.commit().await?;

    let (st, _) = send_json(
        build_router(state.clone()),
        Method::POST,
        &format!("/finance-journals/{}/reverse", sub_entry.id),
        Some("tok-all"),
        Some(json!({ "reason": "Coba balik langsung" })),
    )
    .await?;
    assert_eq!(st, StatusCode::CONFLICT);

    let actions: Vec<String> = audit.snapshot()?.into_iter().map(|e| e.action).collect();
    assert!(actions.contains(&"finance-journals.post-opening-balance".to_owned()));
    assert!(actions.contains(&"finance-journals.post-manual".to_owned()));
    assert!(actions.contains(&"finance-journals.reverse".to_owned()));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn out_of_range_accounting_dates_return_bad_request(pool: PgPool) -> TestResult {
    let s = load_seed(&pool).await?;
    let actor = Uuid::new_v4();
    let audit = Arc::new(RecordingAudit::default());
    let id_port = Arc::new(MapIdentity::with_entries(vec![(
        "tok".to_owned(),
        identity_with_perms(actor, &["finance-journals.manage"]),
    )]));
    let state = build_state(pool.clone(), id_port, audit)?;

    for bad_date in ["1999-12-31", "2101-01-01"] {
        let (st, body) = send_json(
            build_router(state.clone()),
            Method::POST,
            "/finance-journals",
            Some("tok"),
            Some(json!({
                "entryDate": bad_date,
                "description": "Tanggal di luar rentang",
                "lines": [
                    { "accountId": s.coa_1101, "fundId": s.fund_spp, "debit": 10_000 },
                    { "accountId": s.coa_4101, "fundId": s.fund_spp, "credit": 10_000 }
                ]
            })),
        )
        .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["statusCode"], 400);
    }

    let mut tx = pool.begin().await?;
    let entry = post_journal_tx(
        &mut tx,
        cash_inflow_input(
            d(2026, 12, 10)?,
            s.coa_1101,
            s.coa_4101,
            s.fund_spp,
            50_000,
            actor,
        ),
    )
    .await?;
    tx.commit().await?;

    let mut tx2 = pool.begin().await?;
    let err = reverse_journal_tx(
        &mut tx2,
        ReverseJournalInput {
            journal_entry_id: entry.id,
            reversed_by: actor,
            reversal_date: Some(d(2101, 1, 1)?),
            description: Some("Rev bad date".to_owned()),
            check_balances: true,
        },
    )
    .await
    .err()
    .ok_or("expected 400 on out-of-range reversal date")?;
    assert_eq!(err.status_code(), StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn reversal_guards_reject_insufficient_balance_already_reversed_and_reversal_entry(
    pool: PgPool,
) -> TestResult {
    let s = load_seed(&pool).await?;
    let actor = Uuid::new_v4();
    let date = d(2026, 12, 10)?;

    let mut tx = pool.begin().await?;
    let inflow = post_journal_tx(
        &mut tx,
        cash_inflow_input(date, s.coa_1101, s.coa_4101, s.fund_spp, 500_000, actor),
    )
    .await?;
    let outflow = post_journal_tx(
        &mut tx,
        cash_outflow_input(date, s.coa_1101, s.coa_5101, s.fund_spp, 300_000, actor),
    )
    .await?;
    tx.commit().await?;

    let mut tx_insuff = pool.begin().await?;
    let err_insuff = reverse_journal_tx(
        &mut tx_insuff,
        ReverseJournalInput {
            journal_entry_id: inflow.id,
            reversed_by: actor,
            reversal_date: None,
            description: Some("Batal masuk".to_owned()),
            check_balances: true,
        },
    )
    .await
    .err()
    .ok_or("expected INSUFFICIENT_BALANCE on inflow reversal")?;
    assert!(matches!(
        err_insuff,
        AppError::Conflict {
            code: Some(ref code),
            ..
        } if code == "INSUFFICIENT_BALANCE"
    ));
    tx_insuff.rollback().await?;

    assert_double_and_meta_reversal_blocked(&pool, outflow.id, actor).await
}

async fn assert_double_and_meta_reversal_blocked(
    pool: &PgPool,
    target_id: Uuid,
    actor: Uuid,
) -> TestResult {
    let mut tx1 = pool.begin().await?;
    let rev = reverse_journal_tx(
        &mut tx1,
        ReverseJournalInput {
            journal_entry_id: target_id,
            reversed_by: actor,
            reversal_date: None,
            description: Some("Batal keluar".to_owned()),
            check_balances: true,
        },
    )
    .await?;
    tx1.commit().await?;

    for bad_id in [target_id, rev.id] {
        let mut tx = pool.begin().await?;
        let err = reverse_journal_tx(
            &mut tx,
            ReverseJournalInput {
                journal_entry_id: bad_id,
                reversed_by: actor,
                reversal_date: None,
                description: Some("Batal ulang".to_owned()),
                check_balances: true,
            },
        )
        .await
        .err()
        .ok_or("expected 409 conflict")?;
        assert_eq!(err.status_code(), StatusCode::CONFLICT);
        tx.rollback().await?;
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_double_reversal_race_allows_exactly_one(pool: PgPool) -> TestResult {
    let s = load_seed(&pool).await?;
    let actor = Uuid::new_v4();
    let date = d(2026, 12, 10)?;

    let mut tx = pool.begin().await?;
    let entry = post_journal_tx(
        &mut tx,
        cash_inflow_input(date, s.coa_1101, s.coa_4101, s.fund_spp, 200_000, actor),
    )
    .await?;
    tx.commit().await?;

    let attempt = || async {
        let mut t = pool.begin().await?;
        let rev = reverse_journal_tx(
            &mut t,
            ReverseJournalInput {
                journal_entry_id: entry.id,
                reversed_by: actor,
                reversal_date: None,
                description: Some("Race reversal".to_owned()),
                check_balances: true,
            },
        )
        .await?;
        t.commit().await?;
        Ok::<_, AppError>(rev)
    };
    let (a, b) = tokio::join!(attempt(), attempt());
    let err = match (a, b) {
        (Ok(_), Err(e)) | (Err(e), Ok(_)) => e,
        (Ok(_), Ok(_)) => return Err("both concurrent reversals succeeded".into()),
        (Err(e1), Err(e2)) => return Err(format!("both failed: {e1} / {e2}").into()),
    };
    assert_eq!(err.status_code(), StatusCode::CONFLICT);

    let snap = read_balances_snapshot(&pool, &[s.kas_id], &[s.fund_spp]).await?;
    assert_eq!(snap.cash_account_balances.get(&s.kas_id), Some(&0));
    assert_eq!(snap.fund_cash_balances.get(&s.fund_spp), Some(&0));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn post_manual_rejects_inactive_fund_inactive_category_and_fund_mismatch(
    pool: PgPool,
) -> TestResult {
    let s = load_seed(&pool).await?;
    let actor = Uuid::new_v4();
    let audit = Arc::new(RecordingAudit::default());
    let id_port = Arc::new(MapIdentity::with_entries(vec![(
        "tok".to_owned(),
        identity_with_perms(actor, &["finance-journals.manage"]),
    )]));
    let state = build_state(pool.clone(), id_port, audit)?;

    let (st_mismatch, _) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-journals",
        Some("tok"),
        Some(json!({
            "entryDate": "2026-12-04",
            "description": "Kategori beda dana",
            "lines": [
                { "accountId": s.coa_1101, "fundId": s.fund_spp, "debit": 10_000 },
                { "accountId": s.coa_4101, "fundId": s.fund_spp, "categoryId": s.cat_bos_out, "credit": 10_000 }
            ]
        })),
    )
    .await?;
    assert_eq!(st_mismatch, StatusCode::BAD_REQUEST);

    sqlx::query("UPDATE transaction_categories SET is_active = false WHERE id = $1")
        .bind(s.cat_bos_out)
        .execute(&pool)
        .await?;
    let (st_inactive_cat, _) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-journals",
        Some("tok"),
        Some(json!({
            "entryDate": "2026-12-04",
            "description": "Kategori nonaktif",
            "lines": [
                { "accountId": s.coa_1101, "fundId": s.fund_bos, "debit": 10_000 },
                { "accountId": s.coa_4101, "fundId": s.fund_bos, "categoryId": s.cat_bos_out, "credit": 10_000 }
            ]
        })),
    )
    .await?;
    assert_eq!(st_inactive_cat, StatusCode::BAD_REQUEST);

    sqlx::query("UPDATE funds SET is_active = false WHERE id = $1")
        .bind(s.fund_bos)
        .execute(&pool)
        .await?;
    let (st_inactive_fund, _) = send_json(
        build_router(state),
        Method::POST,
        "/finance-journals",
        Some("tok"),
        Some(json!({
            "entryDate": "2026-12-04",
            "description": "Dana nonaktif",
            "lines": [
                { "accountId": s.coa_1101, "fundId": s.fund_bos, "debit": 10_000 },
                { "accountId": s.coa_4101, "fundId": s.fund_bos, "credit": 10_000 }
            ]
        })),
    )
    .await?;
    assert_eq!(st_inactive_fund, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn reopen_fiscal_period_returns_404_when_missing_and_409_when_already_open(
    pool: PgPool,
) -> TestResult {
    let actor = Uuid::new_v4();
    let audit = Arc::new(RecordingAudit::default());
    let id_port = Arc::new(MapIdentity::with_entries(vec![(
        "tok".to_owned(),
        identity_with_perms(actor, &["finance-periods.reopen"]),
    )]));
    let state = build_state(pool.clone(), id_port, audit)?;

    let (st_missing, _) = send_json(
        build_router(state.clone()),
        Method::POST,
        "/finance-periods/2026/8/reopen",
        Some("tok"),
        Some(json!({ "reopenReason": "Tidak ada" })),
    )
    .await?;
    assert_eq!(st_missing, StatusCode::NOT_FOUND);

    sqlx::query("INSERT INTO fiscal_periods (year, month, status) VALUES (2026, 9, 'OPEN')")
        .execute(&pool)
        .await?;

    let (st_open, _) = send_json(
        build_router(state),
        Method::POST,
        "/finance-periods/2026/9/reopen",
        Some("tok"),
        Some(json!({ "reopenReason": "Sudah terbuka" })),
    )
    .await?;
    assert_eq!(st_open, StatusCode::CONFLICT);
    Ok(())
}
