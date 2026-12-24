use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use finance_service::app::build_router;
use finance_service::modules::accounts::{
    allocate_cash_posting_coa_tx, find_account_by_code_tx, find_account_by_id_tx,
};
use finance_service::modules::cash_accounts::{
    find_cash_account_by_id_tx, list_active_bank_accounts,
};
use finance_service::modules::funds::{
    find_category_by_id_tx, find_fund_by_code_tx, find_fund_by_id_tx, find_funds_by_ids_tx,
    list_active_categories_by_fund_ids_tx,
};
use finance_service::modules::ledger::{
    BalanceCheckMode, PostJournalInput, PostJournalLineInput, post_journal_tx,
};
use finance_service::platform::academic_lookup::HttpAcademicLookup;
use finance_service::platform::admission_lookup::HttpAdmissionLookup;
use finance_service::platform::admission_payments::HttpAdmissionPayments;
use finance_service::platform::identity_lookup::HttpIdentityLookup;
use finance_service::platform::payroll_runs::HttpPayrollRuns;
use finance_service::platform::student_lookup::HttpStudentLookup;
use finance_service::shared::enums::{CashAccountType, DocPrefix, JournalSourceType};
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

fn identity_with_perms(user_id: Uuid, perms: &[&str]) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        username: "bendahara@mts241.sch.id".to_owned(),
        session_id: Uuid::new_v4().to_string(),
        roles: Vec::new(),
        permissions: perms.iter().map(|s| (*s).to_owned()).collect(),
    }
}

fn build_state(
    pool: PgPool,
    identity: Arc<dyn IdentityPort>,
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
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        identity,
        audit_log: Arc::new(RecordingAudit::default()),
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
    if bytes.is_empty() {
        return Ok((status, Value::Null));
    }
    Ok((status, serde_json::from_slice(&bytes)?))
}

fn master_data_identity(user_id: Uuid) -> Arc<dyn IdentityPort> {
    Arc::new(MapIdentity::with_entries(vec![
        (
            "acc-read".to_owned(),
            identity_with_perms(user_id, &["finance-accounts.read"]),
        ),
        (
            "acc-manage".to_owned(),
            identity_with_perms(
                user_id,
                &["finance-accounts.read", "finance-accounts.manage"],
            ),
        ),
        (
            "fund-read".to_owned(),
            identity_with_perms(user_id, &["finance-funds.read"]),
        ),
        (
            "fund-manage".to_owned(),
            identity_with_perms(user_id, &["finance-funds.read", "finance-funds.manage"]),
        ),
        (
            "all".to_owned(),
            identity_with_perms(
                user_id,
                &[
                    "finance-accounts.read",
                    "finance-accounts.manage",
                    "finance-funds.read",
                    "finance-funds.manage",
                ],
            ),
        ),
        ("none".to_owned(), identity_with_perms(user_id, &[])),
    ]))
}

#[sqlx::test(migrations = "./migrations")]
async fn accounts_system_immutability_crud_hierarchy_and_usage_guards(pool: PgPool) -> TestResult {
    let user_id = Uuid::new_v4();
    let state = build_state(pool.clone(), master_data_identity(user_id))?;
    let router = build_router(state);

    let (st, list_body) = send_json(
        router.clone(),
        Method::GET,
        "/finance-accounts",
        Some("acc-read"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let accounts = list_body["data"].as_array().ok_or("data not array")?;
    assert_eq!(accounts.len(), 28);
    assert_eq!(accounts[0]["code"], "1100");

    let (st_filter, filtered) = send_json(
        router.clone(),
        Method::GET,
        "/finance-accounts?type=ASSET&isPosting=true&search=1101",
        Some("acc-read"),
        None,
    )
    .await?;
    assert_eq!(st_filter, StatusCode::OK);
    let filtered_arr = filtered["data"].as_array().ok_or("filtered not array")?;
    assert_eq!(filtered_arr.len(), 1);
    let coa_1101_id = filtered_arr[0]["id"].as_str().ok_or("missing 1101 id")?;

    let (st_sys_code, sys_code_body) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-accounts/{coa_1101_id}"),
        Some("acc-manage"),
        Some(json!({ "code": "1199" })),
    )
    .await?;
    assert_eq!(st_sys_code, StatusCode::CONFLICT);
    assert_eq!(sys_code_body["code"], "SYSTEM_ACCOUNT_IMMUTABLE");

    let (st_sys_parent, sys_parent_body) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-accounts/{coa_1101_id}"),
        Some("acc-manage"),
        Some(json!({ "parentId": null })),
    )
    .await?;
    assert_eq!(st_sys_parent, StatusCode::CONFLICT);
    assert_eq!(sys_parent_body["code"], "SYSTEM_ACCOUNT_IMMUTABLE");

    let (st_sys_status, sys_status_body) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-accounts/{coa_1101_id}/status"),
        Some("acc-manage"),
        Some(json!({ "isActive": false })),
    )
    .await?;
    assert_eq!(st_sys_status, StatusCode::CONFLICT);
    assert_eq!(sys_status_body["code"], "SYSTEM_ACCOUNT_IMMUTABLE");

    let (st_sys_del, sys_del_body) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-accounts/{coa_1101_id}"),
        Some("acc-manage"),
        None,
    )
    .await?;
    assert_eq!(st_sys_del, StatusCode::CONFLICT);
    assert_eq!(sys_del_body["code"], "SYSTEM_ACCOUNT_NOT_DELETABLE");

    let (st_sys_name, sys_name_body) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-accounts/{coa_1101_id}"),
        Some("acc-manage"),
        Some(json!({ "name": "Kas Tunai Bendahara Utama" })),
    )
    .await?;
    assert_eq!(st_sys_name, StatusCode::OK);
    assert_eq!(sys_name_body["data"]["name"], "Kas Tunai Bendahara Utama");

    let (st_hdr, hdr_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "5200",
            "name": "Beban Tambahan",
            "type": "EXPENSE",
            "isPosting": false
        })),
    )
    .await?;
    assert_eq!(st_hdr, StatusCode::CREATED);
    assert_eq!(hdr_body["data"]["normalBalance"], "DEBIT");
    let hdr_id = hdr_body["data"]["id"].as_str().ok_or("missing hdr id")?;

    let (st_bad_type, _) = send_json(
        router.clone(),
        Method::POST,
        "/finance-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "4201",
            "name": "Salah Induk",
            "type": "REVENUE",
            "parentId": hdr_id
        })),
    )
    .await?;
    assert_eq!(st_bad_type, StatusCode::BAD_REQUEST);

    let (st_child, child_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "5201",
            "name": "Beban Ekstrakurikuler",
            "type": "EXPENSE",
            "parentId": hdr_id
        })),
    )
    .await?;
    assert_eq!(st_child, StatusCode::CREATED);
    let child_id = child_body["data"]["id"]
        .as_str()
        .ok_or("missing child id")?;

    let (st_dup, _) = send_json(
        router.clone(),
        Method::POST,
        "/finance-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "5201",
            "name": "Duplikat",
            "type": "EXPENSE"
        })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);

    let (st_hdr_del_blocked, _) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-accounts/{hdr_id}"),
        Some("acc-manage"),
        None,
    )
    .await?;
    assert_eq!(st_hdr_del_blocked, StatusCode::CONFLICT);

    let (st_hdr_to_posting, _) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-accounts/{hdr_id}"),
        Some("acc-manage"),
        Some(json!({ "isPosting": true })),
    )
    .await?;
    assert_eq!(st_hdr_to_posting, StatusCode::CONFLICT);

    let (st_hdr_sub, hdr_sub_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "5210",
            "name": "Sub Header Beban",
            "type": "EXPENSE",
            "parentId": hdr_id,
            "isPosting": false
        })),
    )
    .await?;
    assert_eq!(st_hdr_sub, StatusCode::CREATED);
    let hdr_sub_id = hdr_sub_body["data"]["id"]
        .as_str()
        .ok_or("missing sub header id")?;

    let (st_cycle, _) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-accounts/{hdr_id}"),
        Some("acc-manage"),
        Some(json!({ "parentId": hdr_sub_id })),
    )
    .await?;
    assert_eq!(st_cycle, StatusCode::BAD_REQUEST);

    let spp_id: Uuid = sqlx::query_scalar("SELECT id FROM funds WHERE code = 'SPP'")
        .fetch_one(&pool)
        .await?;
    let (st_cat, _) = send_json(
        router.clone(),
        Method::POST,
        &format!("/finance-funds/{spp_id}/categories"),
        Some("fund-manage"),
        Some(json!({
            "code": "BEBAN_EKSTRA_TEST",
            "name": "Beban Ekstra Test",
            "direction": "OUTFLOW",
            "coaAccountId": child_id
        })),
    )
    .await?;
    assert_eq!(st_cat, StatusCode::CREATED);

    let (st_del_ref, _) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-accounts/{child_id}"),
        Some("acc-manage"),
        None,
    )
    .await?;
    assert_eq!(st_del_ref, StatusCode::CONFLICT);

    let (st_del_sub, _) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-accounts/{hdr_sub_id}"),
        Some("acc-manage"),
        None,
    )
    .await?;
    assert_eq!(st_del_sub, StatusCode::NO_CONTENT);

    let (st_unused, unused_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "5299",
            "name": "Beban Sementara",
            "type": "EXPENSE"
        })),
    )
    .await?;
    assert_eq!(st_unused, StatusCode::CREATED);
    let unused_id = unused_body["data"]["id"]
        .as_str()
        .ok_or("missing unused id")?;

    let (st_del_ok, _) = send_json(
        router,
        Method::DELETE,
        &format!("/finance-accounts/{unused_id}"),
        Some("acc-manage"),
        None,
    )
    .await?;
    assert_eq!(st_del_ok, StatusCode::NO_CONTENT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cash_accounts_auto_allocation_concurrency_default_and_balances(
    pool: PgPool,
) -> TestResult {
    let user_id = Uuid::new_v4();
    let state = build_state(pool.clone(), master_data_identity(user_id))?;
    let router = build_router(state);

    let (st_first, first_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-cash-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "BANK_BSI",
            "name": "Bank BSI Operasional",
            "type": "BANK",
            "bankName": "BSI",
            "accountNumber": "7001234567",
            "accountHolder": "MTs Persis 241"
        })),
    )
    .await?;
    assert_eq!(st_first, StatusCode::CREATED);
    let first_coa_id: Uuid = first_body["data"]["coaAccountId"]
        .as_str()
        .ok_or("missing coaAccountId")?
        .parse()?;
    let first_coa_code: String = sqlx::query_scalar("SELECT code FROM accounts WHERE id = $1")
        .bind(first_coa_id)
        .fetch_one(&pool)
        .await?;
    assert_eq!(first_coa_code, "1102");

    let req_a = send_json(
        router.clone(),
        Method::POST,
        "/finance-cash-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "BANK_BRI",
            "name": "Bank BRI Sekolah",
            "type": "BANK"
        })),
    );
    let req_b = send_json(
        router.clone(),
        Method::POST,
        "/finance-cash-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "BANK_BJB",
            "name": "Bank BJB BOS",
            "type": "BANK"
        })),
    );
    let (res_a, res_b) = tokio::join!(req_a, req_b);
    let (st_a, body_a) = res_a?;
    let (st_b, body_b) = res_b?;
    assert_eq!(st_a, StatusCode::CREATED);
    assert_eq!(st_b, StatusCode::CREATED);

    let coa_a: Uuid = body_a["data"]["coaAccountId"]
        .as_str()
        .ok_or("missing coa a")?
        .parse()?;
    let coa_b: Uuid = body_b["data"]["coaAccountId"]
        .as_str()
        .ok_or("missing coa b")?
        .parse()?;
    let mut codes: Vec<String> =
        sqlx::query_scalar("SELECT code FROM accounts WHERE id = ANY($1) ORDER BY code ASC")
            .bind(vec![coa_a, coa_b])
            .fetch_all(&pool)
            .await?;
    codes.sort();
    assert_eq!(codes, vec!["1103".to_owned(), "1104".to_owned()]);

    let (st_def, def_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-cash-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "KAS_KECIL",
            "name": "Kas Kecil",
            "type": "CASH",
            "isDefault": true
        })),
    )
    .await?;
    assert_eq!(st_def, StatusCode::CREATED);
    assert_eq!(def_body["data"]["isDefault"], true);

    let default_codes: Vec<String> = sqlx::query_scalar(
        "SELECT code FROM cash_accounts WHERE is_default = true AND deleted_at IS NULL",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(default_codes, vec!["KAS_KECIL".to_owned()]);

    let coa_1101_id: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '1101'")
        .fetch_one(&pool)
        .await?;
    let coa_4101_id: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '4101'")
        .fetch_one(&pool)
        .await?;
    let spp_id: Uuid = sqlx::query_scalar("SELECT id FROM funds WHERE code = 'SPP'")
        .fetch_one(&pool)
        .await?;
    let mut tx = pool.begin().await?;
    post_journal_tx(
        &mut tx,
        PostJournalInput {
            entry_date: jiff::civil::date(2026, 7, 15),
            description: "Setoran awal kas".to_owned(),
            source_type: JournalSourceType::CashInflow,
            source_id: None,
            source_ref: None,
            created_by: user_id,
            entry_number: None,
            doc_prefix: Some(DocPrefix::Km),
            check_balances: BalanceCheckMode::None,
            lines: vec![
                PostJournalLineInput {
                    account_id: coa_1101_id,
                    fund_id: Some(spp_id),
                    category_id: None,
                    debit: 750_000,
                    credit: 0,
                    memo: None,
                },
                PostJournalLineInput {
                    account_id: coa_4101_id,
                    fund_id: Some(spp_id),
                    category_id: None,
                    debit: 0,
                    credit: 750_000,
                    memo: None,
                },
            ],
        },
    )
    .await?;
    tx.commit().await?;

    let (st_list, list_body) = send_json(
        router.clone(),
        Method::GET,
        "/finance-cash-accounts",
        Some("acc-read"),
        None,
    )
    .await?;
    assert_eq!(st_list, StatusCode::OK);
    let items = list_body["data"].as_array().ok_or("list not array")?;
    let cash_on_hand = items
        .iter()
        .find(|row| row["code"] == "KAS_TUNAI")
        .ok_or("KAS_TUNAI missing")?;
    assert_eq!(cash_on_hand["balance"], 750_000);
    assert_eq!(cash_on_hand["isDefault"], false);

    let (st_bound, _) = send_json(
        router,
        Method::POST,
        "/finance-cash-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "KAS_DUP_COA",
            "name": "Duplikat COA",
            "type": "CASH",
            "coaAccountId": coa_1101_id
        })),
    )
    .await?;
    assert_eq!(st_bound, StatusCode::CONFLICT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn funds_system_guards_categories_coa_alignment_and_live_balances(
    pool: PgPool,
) -> TestResult {
    let user_id = Uuid::new_v4();
    let state = build_state(pool.clone(), master_data_identity(user_id))?;
    let router = build_router(state);

    let savings_id: Uuid = sqlx::query_scalar("SELECT id FROM funds WHERE code = 'TABUNGAN'")
        .fetch_one(&pool)
        .await?;

    let (st_sys_edit, sys_edit_body) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-funds/{savings_id}"),
        Some("fund-manage"),
        Some(json!({ "restriction": "UNRESTRICTED" })),
    )
    .await?;
    assert_eq!(st_sys_edit, StatusCode::CONFLICT);
    assert_eq!(sys_edit_body["code"], "SYSTEM_FUND_IMMUTABLE");

    let (st_sys_status, sys_status_body) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-funds/{savings_id}/status"),
        Some("fund-manage"),
        Some(json!({ "isActive": false })),
    )
    .await?;
    assert_eq!(st_sys_status, StatusCode::CONFLICT);
    assert_eq!(sys_status_body["code"], "SYSTEM_FUND_IMMUTABLE");

    let (st_sys_del, sys_del_body) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-funds/{savings_id}"),
        Some("fund-manage"),
        None,
    )
    .await?;
    assert_eq!(st_sys_del, StatusCode::CONFLICT);
    assert_eq!(sys_del_body["code"], "SYSTEM_FUND_NOT_DELETABLE");

    let (st_sys_name, sys_name_body) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-funds/{savings_id}"),
        Some("fund-manage"),
        Some(json!({ "name": "Tabungan Santri Aktif" })),
    )
    .await?;
    assert_eq!(st_sys_name, StatusCode::OK);
    assert_eq!(sys_name_body["data"]["name"], "Tabungan Santri Aktif");

    let (st_bad_savings, _) = send_json(
        router.clone(),
        Method::POST,
        "/finance-funds",
        Some("fund-manage"),
        Some(json!({
            "code": "TAB_CUSTOM",
            "name": "Tabungan Tambahan",
            "restriction": "RESTRICTED",
            "kind": "SAVINGS"
        })),
    )
    .await?;
    assert_eq!(st_bad_savings, StatusCode::BAD_REQUEST);

    let (st_create_fund, created_fund) = send_json(
        router.clone(),
        Method::POST,
        "/finance-funds",
        Some("fund-manage"),
        Some(json!({
            "code": "EKSTRA",
            "name": "Dana Ekstrakurikuler",
            "restriction": "UNRESTRICTED",
            "sortOrder": 9
        })),
    )
    .await?;
    assert_eq!(st_create_fund, StatusCode::CREATED);
    assert_eq!(created_fund["data"]["cashBalance"], 0);
    let extra_fund_id = created_fund["data"]["id"]
        .as_str()
        .ok_or("missing fund id")?;

    let rev_coa: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '4109'")
        .fetch_one(&pool)
        .await?;
    let exp_coa: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '5109'")
        .fetch_one(&pool)
        .await?;

    let (st_mismatch_in, mismatch_in_body) = send_json(
        router.clone(),
        Method::POST,
        &format!("/finance-funds/{extra_fund_id}/categories"),
        Some("fund-manage"),
        Some(json!({
            "code": "SALAH_IN",
            "name": "Salah Masuk",
            "direction": "INFLOW",
            "coaAccountId": exp_coa
        })),
    )
    .await?;
    assert_eq!(st_mismatch_in, StatusCode::BAD_REQUEST);
    assert_eq!(mismatch_in_body["code"], "CATEGORY_COA_MISMATCH");

    let (st_mismatch_out, mismatch_out_body) = send_json(
        router.clone(),
        Method::POST,
        &format!("/finance-funds/{extra_fund_id}/categories"),
        Some("fund-manage"),
        Some(json!({
            "code": "SALAH_OUT",
            "name": "Salah Keluar",
            "direction": "OUTFLOW",
            "coaAccountId": rev_coa
        })),
    )
    .await?;
    assert_eq!(st_mismatch_out, StatusCode::BAD_REQUEST);
    assert_eq!(mismatch_out_body["code"], "CATEGORY_COA_MISMATCH");

    let (st_ok_cat, ok_cat_body) = send_json(
        router.clone(),
        Method::POST,
        &format!("/finance-funds/{extra_fund_id}/categories"),
        Some("fund-manage"),
        Some(json!({
            "code": "IURAN_EKSTRA",
            "name": "Iuran Ekstra",
            "direction": "INFLOW",
            "scope": "INTERNAL",
            "coaAccountId": rev_coa
        })),
    )
    .await?;
    assert_eq!(st_ok_cat, StatusCode::CREATED);
    let cat_id = ok_cat_body["data"]["id"].as_str().ok_or("missing cat id")?;

    let (st_upd_mismatch, upd_mismatch_body) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-funds/{extra_fund_id}/categories/{cat_id}"),
        Some("fund-manage"),
        Some(json!({ "direction": "OUTFLOW" })),
    )
    .await?;
    assert_eq!(st_upd_mismatch, StatusCode::BAD_REQUEST);
    assert_eq!(upd_mismatch_body["code"], "CATEGORY_COA_MISMATCH");

    let (st_del_used_fund, _) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-funds/{extra_fund_id}"),
        Some("fund-manage"),
        None,
    )
    .await?;
    assert_eq!(st_del_used_fund, StatusCode::CONFLICT);

    let (st_list_cats, list_cats_body) = send_json(
        router.clone(),
        Method::GET,
        &format!("/finance-funds/{extra_fund_id}/categories?direction=INFLOW&scope=INTERNAL"),
        Some("fund-read"),
        None,
    )
    .await?;
    assert_eq!(st_list_cats, StatusCode::OK);
    assert_eq!(list_cats_body["data"].as_array().map(Vec::len), Some(1));

    let every_fund = "/finance-funds/categories";
    let (status, _) = send_json(router.clone(), Method::GET, every_fund, None, None).await?;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let reader = Some("fund-read");
    let (status, body) = send_json(router.clone(), Method::GET, every_fund, reader, None).await?;
    assert_eq!(status, StatusCode::OK);
    let rows = body["data"].as_array().ok_or("no categories")?;
    assert!(rows.iter().any(|row| row["id"] == cat_id));
    assert!(rows.iter().any(|row| row["fundId"] != json!(extra_fund_id)));

    let coa_1101_id: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '1101'")
        .fetch_one(&pool)
        .await?;
    let spp_id: Uuid = sqlx::query_scalar("SELECT id FROM funds WHERE code = 'SPP'")
        .fetch_one(&pool)
        .await?;
    let mut tx = pool.begin().await?;
    post_journal_tx(
        &mut tx,
        PostJournalInput {
            entry_date: jiff::civil::date(2026, 7, 16),
            description: "Penerimaan SPP".to_owned(),
            source_type: JournalSourceType::CashInflow,
            source_id: None,
            source_ref: None,
            created_by: user_id,
            entry_number: None,
            doc_prefix: Some(DocPrefix::Km),
            check_balances: BalanceCheckMode::None,
            lines: vec![
                PostJournalLineInput {
                    account_id: coa_1101_id,
                    fund_id: Some(spp_id),
                    category_id: None,
                    debit: 500_000,
                    credit: 0,
                    memo: None,
                },
                PostJournalLineInput {
                    account_id: rev_coa,
                    fund_id: Some(spp_id),
                    category_id: None,
                    debit: 0,
                    credit: 500_000,
                    memo: None,
                },
            ],
        },
    )
    .await?;
    tx.commit().await?;

    let (st_funds, funds_body) = send_json(
        router,
        Method::GET,
        "/finance-funds",
        Some("fund-read"),
        None,
    )
    .await?;
    assert_eq!(st_funds, StatusCode::OK);
    let funds = funds_body["data"].as_array().ok_or("funds not array")?;
    let spp = funds
        .iter()
        .find(|row| row["code"] == "SPP")
        .ok_or("SPP missing")?;
    assert_eq!(spp["cashBalance"], 500_000);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn master_data_http_enforces_permissions(pool: PgPool) -> TestResult {
    let user_id = Uuid::new_v4();
    let state = build_state(pool.clone(), master_data_identity(user_id))?;
    let router = build_router(state);
    let spp_id: Uuid = sqlx::query_scalar("SELECT id FROM funds WHERE code = 'SPP'")
        .fetch_one(&pool)
        .await?;

    let (st_unauth, _) =
        send_json(router.clone(), Method::GET, "/finance-accounts", None, None).await?;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);

    for (method, path, token, body) in [
        (
            Method::GET,
            "/finance-accounts".to_owned(),
            "fund-read",
            None,
        ),
        (
            Method::POST,
            "/finance-accounts".to_owned(),
            "acc-read",
            Some(json!({ "code": "5999", "name": "Test", "type": "EXPENSE" })),
        ),
        (
            Method::GET,
            "/finance-cash-accounts".to_owned(),
            "fund-read",
            None,
        ),
        (
            Method::POST,
            "/finance-cash-accounts".to_owned(),
            "acc-read",
            Some(json!({ "code": "BANK_X", "name": "Bank X", "type": "BANK" })),
        ),
        (Method::GET, "/finance-funds".to_owned(), "acc-read", None),
        (
            Method::POST,
            "/finance-funds".to_owned(),
            "fund-read",
            Some(json!({ "code": "F_X", "name": "Dana X", "restriction": "UNRESTRICTED" })),
        ),
        (
            Method::GET,
            format!("/finance-funds/{spp_id}/categories"),
            "acc-read",
            None,
        ),
        (
            Method::POST,
            format!("/finance-funds/{spp_id}/categories"),
            "fund-read",
            Some(json!({
                "code": "C_X",
                "name": "Cat X",
                "direction": "INFLOW",
                "coaAccountId": Uuid::new_v4()
            })),
        ),
    ] {
        let (st, _) = send_json(router.clone(), method, &path, Some(token), body).await?;
        assert_eq!(st, StatusCode::FORBIDDEN, "expected 403 for {path}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cross_module_ports_expose_required_tx_and_bank_helpers(pool: PgPool) -> TestResult {
    let mut tx = pool.begin().await?;
    let acc_1101 = find_account_by_code_tx(&mut *tx, "1101")
        .await?
        .ok_or("1101 not found")?;
    let acc_by_id = find_account_by_id_tx(&mut *tx, acc_1101.id)
        .await?
        .ok_or("1101 by id not found")?;
    assert_eq!(acc_by_id.code, "1101");

    let allocated = allocate_cash_posting_coa_tx(&mut tx, "Bank Uji").await?;
    assert_eq!(allocated.code, "1102");

    let cash_id: Uuid = sqlx::query_scalar("SELECT id FROM cash_accounts WHERE code = 'KAS_TUNAI'")
        .fetch_one(&mut *tx)
        .await?;
    let cash_row = find_cash_account_by_id_tx(&mut *tx, cash_id)
        .await?
        .ok_or("KAS_TUNAI not found")?;
    assert_eq!(cash_row.account_type, CashAccountType::Cash);

    sqlx::query(
        "INSERT INTO cash_accounts (id, code, name, type, bank_name, account_number, account_holder, coa_account_id, is_default, is_active) \
         VALUES ($1, 'BANK_TEST', 'Bank Test', 'BANK', 'BSI', '12345', 'MTs 241', $2, false, true)",
    )
    .bind(Uuid::new_v4())
    .bind(allocated.id)
    .execute(&mut *tx)
    .await?;

    let banks = list_active_bank_accounts(&mut *tx).await?;
    assert_eq!(banks.len(), 1);
    assert_eq!(banks[0].code, "BANK_TEST");

    let spp = find_fund_by_code_tx(&mut *tx, "SPP")
        .await?
        .ok_or("SPP missing")?;
    let savings = find_fund_by_code_tx(&mut *tx, "TABUNGAN")
        .await?
        .ok_or("TABUNGAN missing")?;
    let spp_by_id = find_fund_by_id_tx(&mut *tx, spp.id)
        .await?
        .ok_or("SPP by id missing")?;
    assert_eq!(spp_by_id.code, "SPP");

    let found_funds = find_funds_by_ids_tx(&mut *tx, &[spp.id, savings.id]).await?;
    assert_eq!(found_funds.len(), 2);

    let cats = list_active_categories_by_fund_ids_tx(&mut *tx, &[spp.id]).await?;
    let first_cat_row = cats.first().ok_or("no active categories for SPP")?;
    let first_cat = find_category_by_id_tx(&mut *tx, first_cat_row.id)
        .await?
        .ok_or("first category missing")?;
    assert_eq!(first_cat.fund_id, spp.id);

    tx.rollback().await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn master_data_edge_cases_cover_updates_status_and_validation(pool: PgPool) -> TestResult {
    let user_id = Uuid::new_v4();
    let state = build_state(pool.clone(), master_data_identity(user_id))?;
    let router = build_router(state);

    let (st_coa, coa_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "1150",
            "name": "Kas Khusus",
            "type": "ASSET",
            "restriction": "RESTRICTED"
        })),
    )
    .await?;
    assert_eq!(st_coa, StatusCode::CREATED);
    let coa_1150_id = coa_body["data"]["id"].as_str().ok_or("missing 1150 id")?;

    let (st_clear_res, clear_res_body) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-accounts/{coa_1150_id}"),
        Some("acc-manage"),
        Some(json!({ "restriction": null })),
    )
    .await?;
    assert_eq!(st_clear_res, StatusCode::OK);
    assert!(clear_res_body["data"]["restriction"].is_null());

    let (st_self_parent, _) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-accounts/{coa_1150_id}"),
        Some("acc-manage"),
        Some(json!({ "parentId": coa_1150_id })),
    )
    .await?;
    assert_eq!(st_self_parent, StatusCode::BAD_REQUEST);

    let (st_bind_ok, bind_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-cash-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "BANK_KHUSUS",
            "name": "Bank Khusus",
            "type": "BANK",
            "bankName": "Mandiri",
            "coaAccountId": coa_1150_id
        })),
    )
    .await?;
    assert_eq!(st_bind_ok, StatusCode::CREATED);
    let bank_id = bind_body["data"]["id"].as_str().ok_or("missing bank id")?;

    let (st_del_bound_coa, _) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-accounts/{coa_1150_id}"),
        Some("acc-manage"),
        None,
    )
    .await?;
    assert_eq!(st_del_bound_coa, StatusCode::CONFLICT);

    let (st_upd_bank, upd_bank_body) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-cash-accounts/{bank_id}"),
        Some("acc-manage"),
        Some(json!({ "bankName": null, "isDefault": true })),
    )
    .await?;
    assert_eq!(st_upd_bank, StatusCode::OK);
    assert!(upd_bank_body["data"]["bankName"].is_null());
    assert_eq!(upd_bank_body["data"]["isDefault"], true);

    let (st_bank_status, bank_status_body) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-cash-accounts/{bank_id}/status"),
        Some("acc-manage"),
        Some(json!({ "isActive": false })),
    )
    .await?;
    assert_eq!(st_bank_status, StatusCode::OK);
    assert_eq!(bank_status_body["data"]["isActive"], false);

    let coa_4101_id: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '4101'")
        .fetch_one(&pool)
        .await?;
    let (st_bad_cash_coa, _) = send_json(
        router.clone(),
        Method::POST,
        "/finance-cash-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "BAD_COA_CASH",
            "name": "Salah COA",
            "type": "BANK",
            "coaAccountId": coa_4101_id
        })),
    )
    .await?;
    assert_eq!(st_bad_cash_coa, StatusCode::BAD_REQUEST);

    let (st_f1, f1_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-funds",
        Some("fund-manage"),
        Some(json!({
            "code": "TEMP_FUND",
            "name": "Dana Sementara",
            "restriction": "UNRESTRICTED",
            "description": "Sementara"
        })),
    )
    .await?;
    assert_eq!(st_f1, StatusCode::CREATED);
    let f1_id = f1_body["data"]["id"].as_str().ok_or("missing f1 id")?;

    let (st_f1_upd, f1_upd_body) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-funds/{f1_id}"),
        Some("fund-manage"),
        Some(json!({ "restriction": "RESTRICTED", "description": null })),
    )
    .await?;
    assert_eq!(st_f1_upd, StatusCode::OK);
    assert_eq!(f1_upd_body["data"]["restriction"], "RESTRICTED");
    assert!(f1_upd_body["data"]["description"].is_null());

    let (st_f1_del, _) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-funds/{f1_id}"),
        Some("fund-manage"),
        None,
    )
    .await?;
    assert_eq!(st_f1_del, StatusCode::NO_CONTENT);

    let (st_rev, rev_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "4299",
            "name": "Pendapatan Uji",
            "type": "REVENUE"
        })),
    )
    .await?;
    assert_eq!(st_rev, StatusCode::CREATED);
    let rev_id = rev_body["data"]["id"].as_str().ok_or("missing rev id")?;
    let spp_id: Uuid = sqlx::query_scalar("SELECT id FROM funds WHERE code = 'SPP'")
        .fetch_one(&pool)
        .await?;

    let (st_cat, cat_body) = send_json(
        router.clone(),
        Method::POST,
        &format!("/finance-funds/{spp_id}/categories"),
        Some("fund-manage"),
        Some(json!({
            "code": "CAT_ACTIVATE_TEST",
            "name": "Uji Aktivasi",
            "direction": "INFLOW",
            "coaAccountId": rev_id
        })),
    )
    .await?;
    assert_eq!(st_cat, StatusCode::CREATED);
    let cat_id = cat_body["data"]["id"].as_str().ok_or("missing cat id")?;

    let (st_cat_off, _) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-funds/{spp_id}/categories/{cat_id}/status"),
        Some("fund-manage"),
        Some(json!({ "isActive": false })),
    )
    .await?;
    assert_eq!(st_cat_off, StatusCode::OK);

    let (st_rev_off, _) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-accounts/{rev_id}/status"),
        Some("acc-manage"),
        Some(json!({ "isActive": false })),
    )
    .await?;
    assert_eq!(st_rev_off, StatusCode::OK);

    let (st_cat_on_blocked, _) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-funds/{spp_id}/categories/{cat_id}/status"),
        Some("fund-manage"),
        Some(json!({ "isActive": true })),
    )
    .await?;
    assert_eq!(st_cat_on_blocked, StatusCode::BAD_REQUEST);

    let (st_missing_fund_cats, _) = send_json(
        router,
        Method::GET,
        &format!("/finance-funds/{}/categories", Uuid::new_v4()),
        Some("fund-read"),
        None,
    )
    .await?;
    assert_eq!(st_missing_fund_cats, StatusCode::NOT_FOUND);
    Ok(())
}

#[test]
fn query_params_use_camel_case_and_type_rename_in_openapi() {
    use finance_service::modules::accounts::dto::ListAccountsQuery;
    use finance_service::modules::cash_accounts::dto::ListCashAccountsQuery;
    use utoipa::IntoParams;
    use utoipa::openapi::path::ParameterIn;

    let acc_params: Vec<String> = ListAccountsQuery::into_params(|| Some(ParameterIn::Query))
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert!(acc_params.contains(&"type".to_owned()));
    assert!(acc_params.contains(&"isPosting".to_owned()));
    assert!(acc_params.contains(&"isActive".to_owned()));
    assert!(acc_params.contains(&"search".to_owned()));

    let cash_params: Vec<String> = ListCashAccountsQuery::into_params(|| Some(ParameterIn::Query))
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert!(cash_params.contains(&"type".to_owned()));
    assert!(cash_params.contains(&"isActive".to_owned()));
}

#[sqlx::test(migrations = "./migrations")]
async fn journal_lines_block_fund_restriction_and_account_type_posting_delete(
    pool: PgPool,
) -> TestResult {
    let user_id = Uuid::new_v4();
    let state = build_state(pool.clone(), master_data_identity(user_id))?;
    let router = build_router(state);

    let (st_acc, acc_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "4288",
            "name": "Pendapatan Jurnal Uji",
            "type": "REVENUE"
        })),
    )
    .await?;
    assert_eq!(st_acc, StatusCode::CREATED);
    let acc_id: Uuid = acc_body["data"]["id"]
        .as_str()
        .ok_or("missing acc id")?
        .parse()?;

    let (st_fund, fund_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-funds",
        Some("fund-manage"),
        Some(json!({
            "code": "JURNAL_FUND",
            "name": "Dana Uji Jurnal",
            "restriction": "UNRESTRICTED"
        })),
    )
    .await?;
    assert_eq!(st_fund, StatusCode::CREATED);
    let fund_id: Uuid = fund_body["data"]["id"]
        .as_str()
        .ok_or("missing fund id")?
        .parse()?;

    let coa_1101_id: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '1101'")
        .fetch_one(&pool)
        .await?;
    let mut tx = pool.begin().await?;
    post_journal_tx(
        &mut tx,
        PostJournalInput {
            entry_date: jiff::civil::date(2026, 8, 10),
            description: "Jurnal uji proteksi referensi".to_owned(),
            source_type: JournalSourceType::CashInflow,
            source_id: None,
            source_ref: None,
            created_by: user_id,
            entry_number: None,
            doc_prefix: Some(DocPrefix::Km),
            check_balances: BalanceCheckMode::None,
            lines: vec![
                PostJournalLineInput {
                    account_id: coa_1101_id,
                    fund_id: Some(fund_id),
                    category_id: None,
                    debit: 100_000,
                    credit: 0,
                    memo: None,
                },
                PostJournalLineInput {
                    account_id: acc_id,
                    fund_id: Some(fund_id),
                    category_id: None,
                    debit: 0,
                    credit: 100_000,
                    memo: None,
                },
            ],
        },
    )
    .await?;
    tx.commit().await?;

    let (st_fund_res, _) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-funds/{fund_id}"),
        Some("fund-manage"),
        Some(json!({ "restriction": "RESTRICTED" })),
    )
    .await?;
    assert_eq!(st_fund_res, StatusCode::CONFLICT);

    let (st_acc_type, _) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-accounts/{acc_id}"),
        Some("acc-manage"),
        Some(json!({ "type": "EXPENSE" })),
    )
    .await?;
    assert_eq!(st_acc_type, StatusCode::CONFLICT);

    let (st_acc_hdr, _) = send_json(
        router.clone(),
        Method::PATCH,
        &format!("/finance-accounts/{acc_id}"),
        Some("acc-manage"),
        Some(json!({ "isPosting": false })),
    )
    .await?;
    assert_eq!(st_acc_hdr, StatusCode::CONFLICT);

    let (st_acc_del, _) = send_json(
        router,
        Method::DELETE,
        &format!("/finance-accounts/{acc_id}"),
        Some("acc-manage"),
        None,
    )
    .await?;
    assert_eq!(st_acc_del, StatusCode::CONFLICT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn metadata_patch_omitting_flags_does_not_clobber_default_or_status(
    pool: PgPool,
) -> TestResult {
    let user_id = Uuid::new_v4();
    let state = build_state(pool.clone(), master_data_identity(user_id))?;
    let router = build_router(state);

    let cash_id: Uuid = sqlx::query_scalar("SELECT id FROM cash_accounts WHERE code = 'KAS_TUNAI'")
        .fetch_one(&pool)
        .await?;
    let (st_b, b_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-cash-accounts",
        Some("acc-manage"),
        Some(json!({
            "code": "BANK_ALT",
            "name": "Bank Alternatif",
            "type": "BANK"
        })),
    )
    .await?;
    assert_eq!(st_b, StatusCode::CREATED);
    let bank_id = b_body["data"]["id"].as_str().ok_or("missing bank id")?;

    let cash_uri = format!("/finance-cash-accounts/{cash_id}");
    let bank_uri = format!("/finance-cash-accounts/{bank_id}");
    let patch_cash_meta = send_json(
        router.clone(),
        Method::PATCH,
        &cash_uri,
        Some("acc-manage"),
        Some(json!({ "name": "Kas Tunai Bendahara Renamed" })),
    );
    let promote_bank = send_json(
        router.clone(),
        Method::PATCH,
        &bank_uri,
        Some("acc-manage"),
        Some(json!({ "isDefault": true })),
    );
    let (res_cash, res_bank) = tokio::join!(patch_cash_meta, promote_bank);
    assert_eq!(res_cash?.0, StatusCode::OK);
    assert_eq!(res_bank?.0, StatusCode::OK);

    let default_codes: Vec<String> = sqlx::query_scalar(
        "SELECT code FROM cash_accounts WHERE is_default = true AND deleted_at IS NULL",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(default_codes, vec!["BANK_ALT".to_owned()]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn fee_types_and_budget_references_block_account_and_fund_soft_delete(
    pool: PgPool,
) -> TestResult {
    let user_id = Uuid::new_v4();
    let identity = Arc::new(MapIdentity::with_entries(vec![(
        "full".to_owned(),
        identity_with_perms(
            user_id,
            &[
                "finance-accounts.read",
                "finance-accounts.manage",
                "finance-funds.read",
                "finance-funds.manage",
                "finance-fee-configs.manage",
            ],
        ),
    )]));
    let state = build_state(pool.clone(), identity)?;
    let router = build_router(state);

    let (st_recv, recv_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-accounts",
        Some("full"),
        Some(json!({
            "code": "1250",
            "name": "Piutang Kegiatan Uji",
            "type": "ASSET"
        })),
    )
    .await?;
    assert_eq!(st_recv, StatusCode::CREATED);
    let recv_coa_id: Uuid = recv_body["data"]["id"].as_str().ok_or("recv id")?.parse()?;

    let (st_rev, rev_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-accounts",
        Some("full"),
        Some(json!({
            "code": "4250",
            "name": "Pendapatan Kegiatan Uji",
            "type": "REVENUE"
        })),
    )
    .await?;
    assert_eq!(st_rev, StatusCode::CREATED);
    let rev_coa_id: Uuid = rev_body["data"]["id"].as_str().ok_or("rev id")?.parse()?;

    let (st_fund, fund_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-funds",
        Some("full"),
        Some(json!({
            "code": "FEE_GUARD_FUND",
            "name": "Dana Uji FeeType",
            "restriction": "RESTRICTED"
        })),
    )
    .await?;
    assert_eq!(st_fund, StatusCode::CREATED);
    let fund_id: Uuid = fund_body["data"]["id"].as_str().ok_or("fund id")?.parse()?;

    let seeded_rev_coa: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '4109'")
        .fetch_one(&pool)
        .await?;
    let (st_cat, cat_body) = send_json(
        router.clone(),
        Method::POST,
        &format!("/finance-funds/{fund_id}/categories"),
        Some("full"),
        Some(json!({
            "code": "CAT_FEE_GUARD",
            "name": "Kategori Uji FeeType",
            "direction": "INFLOW",
            "coaAccountId": seeded_rev_coa
        })),
    )
    .await?;
    assert_eq!(st_cat, StatusCode::CREATED);
    let cat_id: Uuid = cat_body["data"]["id"].as_str().ok_or("cat id")?.parse()?;

    let (st_ft, ft_body) = send_json(
        router.clone(),
        Method::POST,
        "/finance-fee-configs/types",
        Some("full"),
        Some(json!({
            "code": "FT_GUARD_TEST",
            "name": "Biaya Uji Guard",
            "fundId": fund_id,
            "categoryId": cat_id,
            "receivableCoaId": recv_coa_id,
            "revenueCoaId": rev_coa_id,
            "billingCycle": "ONE_TIME",
            "defaultAmount": 50_000
        })),
    )
    .await?;
    assert_eq!(st_ft, StatusCode::CREATED, "create fee type: {ft_body}");
    let fee_type_id: Uuid = ft_body["data"]["id"]
        .as_str()
        .ok_or("fee type id")?
        .parse()?;

    let (st_del_recv, _) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-accounts/{recv_coa_id}"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(st_del_recv, StatusCode::CONFLICT);

    let (st_del_rev, _) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-accounts/{rev_coa_id}"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(st_del_rev, StatusCode::CONFLICT);

    sqlx::query("UPDATE transaction_categories SET deleted_at = NOW() WHERE id = $1")
        .bind(cat_id)
        .execute(&pool)
        .await?;

    let (st_del_fund, _) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-funds/{fund_id}"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(st_del_fund, StatusCode::CONFLICT);

    sqlx::query("UPDATE fee_types SET deleted_at = NOW() WHERE id = $1")
        .bind(fee_type_id)
        .execute(&pool)
        .await?;

    let (st_del_recv_ok, _) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-accounts/{recv_coa_id}"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(st_del_recv_ok, StatusCode::NO_CONTENT);

    let (st_del_rev_ok, _) = send_json(
        router.clone(),
        Method::DELETE,
        &format!("/finance-accounts/{rev_coa_id}"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(st_del_rev_ok, StatusCode::NO_CONTENT);

    let (st_del_fund_ok, _) = send_json(
        router,
        Method::DELETE,
        &format!("/finance-funds/{fund_id}"),
        Some("full"),
        None,
    )
    .await?;
    assert_eq!(st_del_fund_ok, StatusCode::NO_CONTENT);
    Ok(())
}
