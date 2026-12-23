use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use finance_service::app::build_router;
use finance_service::modules::bills::{
    BillItemPaidUpdate, BillItemRow, BillPaidUpdate, BillRow, PayerReceivablesSummary,
    ReceivablesSummary, apply_paid_amounts_tx, compute_bill_item_remaining, compute_bill_status,
    get_payer_receivables_summary, get_receivables_summary, list_bills_for_payer,
    lock_bills_for_update_tx,
};
use finance_service::modules::fee_configs::{
    ConcessionRow, domain::assert_valid_concession_rule, domain::compute_concession_amount,
    find_fee_type_by_id, find_package_by_id, list_active_concessions,
};
use finance_service::platform::academic_lookup::{
    AcademicLookupPort, AcademicYearRef, ClassroomListQuery, ClassroomRef, GradeRef, SemesterRef,
};
use finance_service::platform::admission_lookup::{
    AdmissionApplicationRef, AdmissionLookupPort, AdmissionSearchQuery, AdmissionStatusFilter,
    HttpAdmissionLookup,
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
use finance_service::shared::enums::{BillStatus, DiscountType};
use finance_service::state::FinanceState;
use jiff::Timestamp;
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
        Err(AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, _key: &str) -> Result<(), AppError> {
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

struct StubIdentityLookup;

#[async_trait]
impl IdentityLookupPort for StubIdentityLookup {
    async fn get_school_profile(&self) -> Result<Option<SchoolProfileRef>, AppError> {
        Ok(None)
    }

    async fn resolve_profiles(
        &self,
        _user_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, PersonProfileRef>, AppError> {
        Ok(HashMap::new())
    }
}

#[derive(Default)]
struct FakeStudentLookup {
    students: Vec<StudentLookupRef>,
    enrollments: Vec<StudentEnrollmentRef>,
}

#[async_trait]
impl StudentLookupPort for FakeStudentLookup {
    async fn search_students(
        &self,
        query: &StudentSearchQuery,
    ) -> Result<Vec<StudentLookupRef>, AppError> {
        Ok(self
            .students
            .iter()
            .filter(|s| query.status.is_none_or(|st| s.status == st))
            .filter(|s| query.grade_id.is_none_or(|g| s.grade_id == Some(g)))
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
        query: &EnrollmentSearchQuery,
    ) -> Result<Vec<StudentEnrollmentRef>, AppError> {
        Ok(self
            .enrollments
            .iter()
            .filter(|e| query.classroom_id.is_none_or(|c| e.classroom_id == c))
            .filter(|e| query.semester_id.is_none_or(|s| e.semester_id == s))
            .cloned()
            .collect())
    }
}

#[derive(Default)]
struct FakeAdmissionLookup {
    applications: Vec<AdmissionApplicationRef>,
}

#[async_trait]
impl AdmissionLookupPort for FakeAdmissionLookup {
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
            .applications
            .iter()
            .filter(|a| user_ids.contains(&a.user_id))
            .cloned()
            .collect())
    }
}

fn identity_with_perms(user_id: Uuid, perms: &[&str]) -> Identity {
    Identity {
        user_id: user_id.to_string(),
        username: "bendahara@mts241.sch.id".to_owned(),
        session_id: Uuid::new_v4().to_string(),
        roles: Vec::new(),
        permissions: perms.iter().map(|p| (*p).to_owned()).collect(),
    }
}

fn build_test_state(
    pool: PgPool,
    student_lookup: Arc<dyn StudentLookupPort>,
    admission_lookup: Arc<dyn AdmissionLookupPort>,
    actor_id: Uuid,
) -> Result<(FinanceState, Arc<RecordingAudit>), Box<dyn std::error::Error>> {
    let audit = Arc::new(RecordingAudit::default());
    let http = ServiceClient::build_http_client()?;
    let service_client = ServiceClient::new(http, "test-token".to_owned(), Duration::from_secs(2));
    let all_perms = [
        "finance-fee-configs.read",
        "finance-fee-configs.manage",
        "finance-bills.read",
        "finance-bills.create",
        "finance-bills.adjust",
        "finance-bills.void",
        "finance-periods.close",
    ];
    let identity = Arc::new(MapIdentity::with_entries(vec![
        (
            "full-token".to_owned(),
            identity_with_perms(actor_id, &all_perms),
        ),
        (
            "read-only".to_owned(),
            identity_with_perms(
                actor_id,
                &["finance-fee-configs.read", "finance-bills.read"],
            ),
        ),
        ("no-perms".to_owned(), identity_with_perms(actor_id, &[])),
    ]));
    let state = FinanceState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        identity,
        audit_log: audit.clone(),
        storage: Arc::new(StubStorage),
        academic_lookup: Arc::new(StubAcademicLookup),
        student_lookup,
        identity_lookup: Arc::new(StubIdentityLookup),
        payroll_runs: Arc::new(HttpPayrollRuns::new(
            service_client.clone(),
            "http://127.0.0.1:1",
        )),
        admission_lookup,
        admission_payments: Arc::new(HttpAdmissionPayments::new(service_client, None)),
    };
    Ok((state, audit))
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
    let json_val: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, json_val))
}

fn d(y: i16, m: i8, day: i8) -> Result<Date, Box<dyn std::error::Error>> {
    Ok(Date::new(y, m, day)?)
}

#[test]
fn domain_concession_half_up_rupiah_rounding() {
    assert_eq!(
        compute_concession_amount(150_001, DiscountType::Percentage, 50),
        75_001
    );
    assert_eq!(
        compute_concession_amount(150_001, DiscountType::Percentage, 49),
        73_500
    );
    assert_eq!(
        compute_concession_amount(150_000, DiscountType::Percentage, 100),
        150_000
    );
    assert_eq!(
        compute_concession_amount(150_000, DiscountType::FixedAmount, 200_000),
        150_000
    );
    assert_eq!(
        compute_concession_amount(150_000, DiscountType::FixedAmount, 45_000),
        45_000
    );
}

#[test]
fn domain_concession_rule_validation() -> TestResult {
    assert!(
        assert_valid_concession_rule(DiscountType::Percentage, 1, d(2026, 7, 1)?, None).is_ok()
    );
    assert!(
        assert_valid_concession_rule(
            DiscountType::Percentage,
            100,
            d(2026, 7, 1)?,
            Some(d(2026, 7, 1)?)
        )
        .is_ok()
    );
    let start = d(2026, 7, 1)?;
    let before = d(2026, 6, 30)?;
    for (dtype, val, to, code) in [
        (DiscountType::Percentage, 0, None, "FIELD_OUT_OF_RANGE"),
        (DiscountType::Percentage, 101, None, "FIELD_OUT_OF_RANGE"),
        (DiscountType::FixedAmount, 0, None, "FIELD_NOT_POSITIVE"),
        (
            DiscountType::FixedAmount,
            10_000,
            Some(before),
            "END_DATE_BEFORE_START",
        ),
    ] {
        let err = assert_valid_concession_rule(dtype, val, start, to);
        assert!(matches!(
            err,
            Err(AppError::BadRequest(ref refusal)) if refusal.code == code
        ));
    }
    Ok(())
}

#[test]
fn domain_bill_status_precedence_and_item_remaining() {
    assert_eq!(
        compute_bill_status(BillStatus::Voided, 100_000, 0, 0, 0),
        BillStatus::Voided
    );
    assert_eq!(
        compute_bill_status(BillStatus::Open, 100_000, 20_000, 30_000, 50_000),
        BillStatus::WrittenOff
    );
    assert_eq!(
        compute_bill_status(BillStatus::Open, 100_000, 50_000, 0, 50_000),
        BillStatus::Paid
    );
    assert_eq!(
        compute_bill_status(BillStatus::Open, 100_000, 100_000, 0, 0),
        BillStatus::Waived
    );
    assert_eq!(
        compute_bill_status(BillStatus::Open, 100_000, 20_000, 0, 10_000),
        BillStatus::Partial
    );
    assert_eq!(
        compute_bill_status(BillStatus::Open, 100_000, 20_000, 0, 0),
        BillStatus::Open
    );

    let now = Timestamp::now();
    let item = BillItemRow {
        id: Uuid::new_v4(),
        bill_id: Uuid::new_v4(),
        payer_user_id: Uuid::new_v4(),
        fee_type_id: Uuid::new_v4(),
        fund_id: Uuid::new_v4(),
        category_id: Uuid::new_v4(),
        receivable_coa_id: Uuid::new_v4(),
        revenue_coa_id: Uuid::new_v4(),
        description: "SPP".to_owned(),
        period_year: Some(2026),
        period_month: Some(12),
        amount: 150_000,
        waived_amount: 50_000,
        written_off_amount: 10_000,
        paid_amount: 40_000,
        is_voided: false,
        created_at: now,
        updated_at: now,
    };
    assert_eq!(compute_bill_item_remaining(&item), 50_000);
    let mut voided = item;
    voided.is_voided = true;
    assert_eq!(compute_bill_item_remaining(&voided), 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn fee_configs_crud_concessions_and_audit(pool: PgPool) -> TestResult {
    let actor_id = Uuid::new_v4();
    let student_user_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let students = Arc::new(FakeStudentLookup {
        students: vec![StudentLookupRef {
            id: student_id,
            user_id: student_user_id,
            nis: "241001".to_owned(),
            nisn: "0012345678".to_owned(),
            status: StudentStatusFilter::Active,
            grade_id: None,
            grade_name: None,
            full_name: Some("Ahmad Santri".to_owned()),
        }],
        enrollments: Vec::new(),
    });
    let (state, audit) = build_test_state(
        pool.clone(),
        students,
        Arc::new(FakeAdmissionLookup::default()),
        actor_id,
    )?;
    let app = build_router(state);

    let (unauth_status, _) =
        send_json(&app, Method::GET, "/finance-fee-configs/types", None, None).await?;
    assert_eq!(unauth_status, StatusCode::UNAUTHORIZED);

    let (forbid_status, _) = send_json(
        &app,
        Method::POST,
        "/finance-fee-configs/types",
        Some("read-only"),
        Some(json!({
            "code": "NO_PERM",
            "name": "No Permission",
            "fundId": Uuid::new_v4(),
            "categoryId": Uuid::new_v4(),
            "receivableCoaId": Uuid::new_v4(),
            "revenueCoaId": Uuid::new_v4(),
            "billingCycle": "MONTHLY",
            "defaultAmount": 10_000
        })),
    )
    .await?;
    assert_eq!(forbid_status, StatusCode::FORBIDDEN);

    let (status, types_resp) = send_json(
        &app,
        Method::GET,
        "/finance-fee-configs/types?billingCycle=MONTHLY",
        Some("full-token"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let types_arr = types_resp["data"].as_array().ok_or("expected data array")?;
    assert!(types_arr.iter().any(|t| t["code"] == "SPP_BULANAN"));
    let spp_type_id: Uuid = types_arr
        .iter()
        .find(|t| t["code"] == "SPP_BULANAN")
        .and_then(|t| t["id"].as_str())
        .ok_or("missing SPP_BULANAN")?
        .parse()?;

    let spp_fund_id: Uuid = sqlx::query_scalar("SELECT id FROM funds WHERE code = 'SPP'")
        .fetch_one(&pool)
        .await?;
    let savings_fund_id: Uuid = sqlx::query_scalar("SELECT id FROM funds WHERE code = 'TABUNGAN'")
        .fetch_one(&pool)
        .await?;
    let spp_cat_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM transaction_categories WHERE fund_id = $1 AND direction = 'INFLOW' LIMIT 1",
    )
    .bind(spp_fund_id)
    .fetch_one(&pool)
    .await?;
    let rec_coa_id: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '1201'")
        .fetch_one(&pool)
        .await?;
    let rev_coa_id: Uuid = sqlx::query_scalar("SELECT id FROM accounts WHERE code = '4101'")
        .fetch_one(&pool)
        .await?;

    let (bad_savings, bad_savings_body) = send_json(
        &app,
        Method::POST,
        "/finance-fee-configs/types",
        Some("full-token"),
        Some(json!({
            "code": "BAD_SAVINGS_FEE",
            "name": "Bad Savings Fee",
            "fundId": savings_fund_id,
            "categoryId": spp_cat_id,
            "receivableCoaId": rec_coa_id,
            "revenueCoaId": rev_coa_id,
            "billingCycle": "MONTHLY",
            "defaultAmount": 50000
        })),
    )
    .await?;
    assert_eq!(bad_savings, StatusCode::BAD_REQUEST);
    assert_eq!(bad_savings_body["code"], "FEE_TYPE_USES_SAVINGS_FUND");

    let (created_status, created_type) = send_json(
        &app,
        Method::POST,
        "/finance-fee-configs/types",
        Some("full-token"),
        Some(json!({
            "code": "SPP_MAHAD",
            "name": "SPP Ma'had Bulanan",
            "fundId": spp_fund_id,
            "categoryId": spp_cat_id,
            "receivableCoaId": rec_coa_id,
            "revenueCoaId": rev_coa_id,
            "billingCycle": "MONTHLY",
            "defaultAmount": 250_000
        })),
    )
    .await?;
    assert_eq!(created_status, StatusCode::CREATED);
    let custom_type_id: Uuid = created_type["data"]["id"]
        .as_str()
        .ok_or("missing fee type id")?
        .parse()?;
    assert_eq!(created_type["data"]["defaultAmount"], 250_000);

    let (upd_type_status, upd_type) = send_json(
        &app,
        Method::PATCH,
        &format!("/finance-fee-configs/types/{custom_type_id}"),
        Some("full-token"),
        Some(json!({ "name": "SPP Ma'had Baru", "defaultAmount": 275_000 })),
    )
    .await?;
    assert_eq!(upd_type_status, StatusCode::OK);
    assert_eq!(upd_type["data"]["name"], "SPP Ma'had Baru");
    assert_eq!(upd_type["data"]["defaultAmount"], 275_000);

    let loaded_ft = find_fee_type_by_id(&pool, custom_type_id)
        .await?
        .ok_or("expected fee type")?;
    assert_eq!(loaded_ft.default_amount, 275_000);

    let (pkg_status, pkg_body) = send_json(
        &app,
        Method::POST,
        "/finance-fee-configs/packages",
        Some("full-token"),
        Some(json!({
            "code": "PAKET_UJI",
            "name": "Paket Uji",
            "description": "Deskripsi awal",
            "maxInstallmentSemesters": 2,
            "items": [
                { "feeTypeId": spp_type_id, "amount": 150_000, "sortOrder": 1 },
                { "feeTypeId": custom_type_id, "amount": 275_000, "sortOrder": 2 }
            ]
        })),
    )
    .await?;
    assert_eq!(pkg_status, StatusCode::CREATED);
    let pkg_id: Uuid = pkg_body["data"]["id"]
        .as_str()
        .ok_or("missing package id")?
        .parse()?;
    assert_eq!(pkg_body["data"]["items"].as_array().map(Vec::len), Some(2));

    let (pkg_upd_status, pkg_upd) = send_json(
        &app,
        Method::PATCH,
        &format!("/finance-fee-configs/packages/{pkg_id}"),
        Some("full-token"),
        Some(json!({
            "description": null,
            "items": [
                { "feeTypeId": custom_type_id, "amount": 300_000, "sortOrder": 0 }
            ]
        })),
    )
    .await?;
    assert_eq!(pkg_upd_status, StatusCode::OK);
    assert!(pkg_upd["data"]["description"].is_null());
    assert_eq!(pkg_upd["data"]["items"].as_array().map(Vec::len), Some(1));

    let loaded_pkg = find_package_by_id(&pool, pkg_id)
        .await?
        .ok_or("expected package")?;
    assert_eq!(loaded_pkg.items.len(), 1);
    assert_eq!(loaded_pkg.items[0].amount, 300_000);

    let (bad_conc_status, bad_conc) = send_json(
        &app,
        Method::POST,
        "/finance-fee-configs/concessions",
        Some("full-token"),
        Some(json!({
            "userId": student_user_id,
            "feeTypeId": spp_type_id,
            "discountType": "PERCENTAGE",
            "discountValue": 101,
            "effectiveFrom": "2026-07-01",
            "reason": "Tidak valid"
        })),
    )
    .await?;
    assert_eq!(bad_conc_status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_conc["code"], "FIELD_OUT_OF_RANGE");

    let (conc_status, conc_body) = send_json(
        &app,
        Method::POST,
        "/finance-fee-configs/concessions",
        Some("full-token"),
        Some(json!({
            "userId": student_user_id,
            "feeTypeId": spp_type_id,
            "discountType": "PERCENTAGE",
            "discountValue": 50,
            "effectiveFrom": "2026-07-01",
            "effectiveTo": "2027-06-30",
            "reason": "Anak Guru"
        })),
    )
    .await?;
    assert_eq!(conc_status, StatusCode::CREATED);
    let conc_id: Uuid = conc_body["data"]["id"]
        .as_str()
        .ok_or("missing concession id")?
        .parse()?;
    assert_eq!(conc_body["data"]["effectiveFrom"], "2026-07-01");
    assert_eq!(conc_body["data"]["effectiveTo"], "2027-06-30");
    assert_eq!(conc_body["data"]["discountValue"], 50);

    let (conc_upd_status, conc_upd) = send_json(
        &app,
        Method::PATCH,
        &format!("/finance-fee-configs/concessions/{conc_id}"),
        Some("full-token"),
        Some(json!({
            "discountValue": 25,
            "effectiveTo": null,
            "reason": "Penyesuaian"
        })),
    )
    .await?;
    assert_eq!(conc_upd_status, StatusCode::OK);
    assert_eq!(conc_upd["data"]["discountValue"], 25);
    assert!(conc_upd["data"]["effectiveTo"].is_null());

    let active_concs: Vec<ConcessionRow> =
        list_active_concessions(&pool, Some(student_user_id), Some(spp_type_id)).await?;
    assert_eq!(active_concs.len(), 1);
    assert_eq!(active_concs[0].discount_value, 25);

    let audits = audit.snapshot()?;
    let actions: Vec<&str> = audits.iter().map(|a| a.action.as_str()).collect();
    assert!(actions.contains(&"finance-fee-configs.create-concession"));
    assert!(actions.contains(&"finance-fee-configs.update-concession"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bill_issuance_concessions_opening_balance_and_optional_admission(
    pool: PgPool,
) -> TestResult {
    let actor_id = Uuid::new_v4();
    let approver_older = Uuid::new_v4();
    let approver_newer = Uuid::new_v4();
    let student_user_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let full_waive_user_id = Uuid::new_v4();
    let full_waive_student_id = Uuid::new_v4();
    let applicant_user_id = Uuid::new_v4();
    let application_id = Uuid::new_v4();
    let academic_year_id = Uuid::new_v4();

    let students = Arc::new(FakeStudentLookup {
        students: vec![
            StudentLookupRef {
                id: student_id,
                user_id: student_user_id,
                nis: "241010".to_owned(),
                nisn: "0099990001".to_owned(),
                status: StudentStatusFilter::Active,
                grade_id: None,
                grade_name: None,
                full_name: Some("Budi Santri".to_owned()),
            },
            StudentLookupRef {
                id: full_waive_student_id,
                user_id: full_waive_user_id,
                nis: "241011".to_owned(),
                nisn: "0099990002".to_owned(),
                status: StudentStatusFilter::Active,
                grade_id: None,
                grade_name: None,
                full_name: Some("Yatim Beasiswa".to_owned()),
            },
        ],
        enrollments: Vec::new(),
    });
    let admissions = Arc::new(FakeAdmissionLookup {
        applications: vec![AdmissionApplicationRef {
            id: application_id,
            user_id: applicant_user_id,
            registration_number: "PPDB-2026-001".to_owned(),
            full_name: "Calon Santri Baru".to_owned(),
            status: AdmissionStatusFilter::Accepted,
            wave_id: Uuid::new_v4(),
            wave_name: Some("Gelombang 1".to_owned()),
            target_grade_id: None,
        }],
    });
    let (state, audit) = build_test_state(pool.clone(), students.clone(), admissions, actor_id)?;
    let app = build_router(state);

    let spp_type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM fee_types WHERE code = 'SPP_BULANAN'")
            .fetch_one(&pool)
            .await?;
    let ppdb_pkg_id: Uuid =
        sqlx::query_scalar("SELECT id FROM fee_packages WHERE code = 'PAKET_PPDB_DAFTAR_ULANG'")
            .fetch_one(&pool)
            .await?;

    sqlx::query(
        "INSERT INTO student_fee_concessions \
            (id, user_id, fee_type_id, discount_type, discount_value, effective_from, reason, is_active, approved_by, created_at) \
         VALUES \
            ($1, $2, $3, 'PERCENTAGE', 20, '2026-01-01', 'Potongan lama', true, $4, NOW() - INTERVAL '1 hour'), \
            ($5, $2, $3, 'PERCENTAGE', 50, '2026-01-01', 'Potongan terbaru', true, $6, NOW())",
    )
    .bind(Uuid::new_v4())
    .bind(student_user_id)
    .bind(spp_type_id)
    .bind(approver_older)
    .bind(Uuid::new_v4())
    .bind(approver_newer)
    .execute(&pool)
    .await?;

    let (issue_status, issued) = send_json(
        &app,
        Method::POST,
        "/finance-bills",
        Some("full-token"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": student_user_id,
            "feeTypeId": spp_type_id,
            "academicYearId": academic_year_id,
            "periodYear": 2026,
            "periodMonth": 8,
            "issueDate": "2026-08-01",
            "dueDate": "2026-08-10",
            "amount": 150_001
        })),
    )
    .await?;
    assert_eq!(issue_status, StatusCode::CREATED);
    assert_eq!(issued["data"]["totalAmount"], 150_001);
    assert_eq!(issued["data"]["waivedAmount"], 75_001);
    assert_eq!(issued["data"]["remainingAmount"], 75_000);
    assert_eq!(issued["data"]["status"], "OPEN");
    assert_eq!(issued["data"]["items"][0]["amount"], 150_001);
    assert_eq!(issued["data"]["items"][0]["waivedAmount"], 75_001);
    assert_eq!(issued["data"]["adjustments"][0]["kind"], "WAIVER");
    assert_eq!(issued["data"]["adjustments"][0]["amount"], 75_001);
    assert_eq!(
        issued["data"]["adjustments"][0]["approvedBy"],
        approver_newer.to_string()
    );

    let waiver_je_id: Uuid = issued["data"]["adjustments"][0]["journalEntryId"]
        .as_str()
        .ok_or("missing waiver journalEntryId")?
        .parse()?;
    let waiver_debit_code: String = sqlx::query_scalar(
        "SELECT a.code FROM journal_lines jl JOIN accounts a ON a.id = jl.account_id \
         WHERE jl.journal_entry_id = $1 AND jl.debit > 0",
    )
    .bind(waiver_je_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(waiver_debit_code, "4901");

    sqlx::query(
        "INSERT INTO student_fee_concessions \
            (id, user_id, fee_type_id, discount_type, discount_value, effective_from, reason, is_active, approved_by) \
         VALUES ($1, $2, $3, 'PERCENTAGE', 100, '2026-01-01', 'Beasiswa penuh', true, $4)",
    )
    .bind(Uuid::new_v4())
    .bind(full_waive_user_id)
    .bind(spp_type_id)
    .bind(actor_id)
    .execute(&pool)
    .await?;

    let (waived_status, waived_bill) = send_json(
        &app,
        Method::POST,
        "/finance-bills",
        Some("full-token"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": full_waive_user_id,
            "feeTypeId": spp_type_id,
            "academicYearId": academic_year_id,
            "periodYear": 2026,
            "periodMonth": 8,
            "issueDate": "2026-08-01"
        })),
    )
    .await?;
    assert_eq!(waived_status, StatusCode::CREATED);
    assert_eq!(waived_bill["data"]["status"], "WAIVED");
    assert_eq!(waived_bill["data"]["remainingAmount"], 0);

    let (ob_status, ob_bill) = send_json(
        &app,
        Method::POST,
        "/finance-bills",
        Some("full-token"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": student_user_id,
            "feeTypeId": spp_type_id,
            "academicYearId": academic_year_id,
            "issueDate": "2026-07-01",
            "isOpeningBalance": true,
            "amount": 300_000
        })),
    )
    .await?;
    assert_eq!(ob_status, StatusCode::CREATED);
    assert_eq!(ob_bill["data"]["waivedAmount"], 0);
    assert_eq!(
        ob_bill["data"]["adjustments"].as_array().map(Vec::len),
        Some(0)
    );
    let ob_je_id: Uuid = ob_bill["data"]["issueJournalEntryId"]
        .as_str()
        .ok_or("missing opening balance journalEntryId")?
        .parse()?;
    let (ob_source_type, ob_credit_code): (String, String) = sqlx::query_as(
        "SELECT je.source_type, a.code \
         FROM journal_entries je \
         JOIN journal_lines jl ON jl.journal_entry_id = je.id AND jl.credit > 0 \
         JOIN accounts a ON a.id = jl.account_id \
         WHERE je.id = $1",
    )
    .bind(ob_je_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(ob_source_type, "OPENING_BALANCE");
    assert_eq!(ob_credit_code, "3101");

    let restricted_ft_id: Uuid =
        sqlx::query_scalar("SELECT id FROM fee_types WHERE code = 'PPDB_GEDUNG'")
            .fetch_one(&pool)
            .await?;
    let (ob_r_status, ob_r_bill) = send_json(
        &app,
        Method::POST,
        "/finance-bills",
        Some("full-token"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": student_user_id,
            "feeTypeId": restricted_ft_id,
            "academicYearId": academic_year_id,
            "issueDate": "2026-07-02",
            "isOpeningBalance": true,
            "amount": 250_000
        })),
    )
    .await?;
    assert_eq!(ob_r_status, StatusCode::CREATED);
    let ob_r_je_id: Uuid = ob_r_bill["data"]["issueJournalEntryId"]
        .as_str()
        .ok_or("missing restricted opening balance journalEntryId")?
        .parse()?;
    let ob_r_credit_code: String = sqlx::query_scalar(
        "SELECT a.code FROM journal_lines jl JOIN accounts a ON a.id = jl.account_id \
         WHERE jl.journal_entry_id = $1 AND jl.credit > 0",
    )
    .bind(ob_r_je_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(ob_r_credit_code, "3201");

    let (app_status, app_bill) = send_json(
        &app,
        Method::POST,
        "/finance-bills",
        Some("full-token"),
        Some(json!({
            "payerKind": "APPLICANT",
            "payerUserId": applicant_user_id,
            "feePackageId": ppdb_pkg_id,
            "academicYearId": academic_year_id,
            "issueDate": "2026-07-05"
        })),
    )
    .await?;
    assert_eq!(app_status, StatusCode::CREATED);
    assert_eq!(app_bill["data"]["payerKind"], "APPLICANT");
    assert_eq!(app_bill["data"]["payerCodeSnapshot"], "PPDB-2026-001");
    assert_eq!(
        app_bill["data"]["admissionApplicationId"],
        application_id.to_string()
    );
    assert_eq!(app_bill["data"]["items"].as_array().map(Vec::len), Some(3));

    let http = ServiceClient::build_http_client()?;
    let service_client = ServiceClient::new(http, "test-token".to_owned(), Duration::from_secs(2));
    let none_admission = Arc::new(HttpAdmissionLookup::new(service_client, None));
    let (no_adm_state, _) = build_test_state(pool.clone(), students, none_admission, actor_id)?;
    let no_adm_app = build_router(no_adm_state);

    let (adm_503_status, _) = send_json(
        &no_adm_app,
        Method::POST,
        "/finance-bills",
        Some("full-token"),
        Some(json!({
            "payerKind": "APPLICANT",
            "payerUserId": applicant_user_id,
            "feeTypeId": spp_type_id,
            "academicYearId": academic_year_id,
            "issueDate": "2026-07-06"
        })),
    )
    .await?;
    assert_eq!(adm_503_status, StatusCode::SERVICE_UNAVAILABLE);

    let (stu_ok_status, _) = send_json(
        &no_adm_app,
        Method::POST,
        "/finance-bills",
        Some("full-token"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": student_user_id,
            "feeTypeId": spp_type_id,
            "academicYearId": academic_year_id,
            "periodYear": 2026,
            "periodMonth": 9,
            "issueDate": "2026-09-01"
        })),
    )
    .await?;
    assert_eq!(stu_ok_status, StatusCode::CREATED);

    let audits = audit.snapshot()?;
    assert!(audits.iter().any(|a| a.action == "finance-bills.create"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bulk_spp_idempotency_concurrency_and_abort_on_closed_period(pool: PgPool) -> TestResult {
    let actor_id = Uuid::new_v4();
    let academic_year_id = Uuid::new_v4();
    let semester_id = Uuid::new_v4();
    let classroom_id = Uuid::new_v4();
    let s1_id = Uuid::new_v4();
    let s1_user = Uuid::new_v4();
    let s2_id = Uuid::new_v4();
    let s2_user = Uuid::new_v4();

    let students = Arc::new(FakeStudentLookup {
        students: vec![
            StudentLookupRef {
                id: s1_id,
                user_id: s1_user,
                nis: "241101".to_owned(),
                nisn: "0011111101".to_owned(),
                status: StudentStatusFilter::Active,
                grade_id: None,
                grade_name: None,
                full_name: Some("Santri Satu".to_owned()),
            },
            StudentLookupRef {
                id: s2_id,
                user_id: s2_user,
                nis: "241102".to_owned(),
                nisn: "0011111102".to_owned(),
                status: StudentStatusFilter::Active,
                grade_id: None,
                grade_name: None,
                full_name: Some("Santri Dua".to_owned()),
            },
        ],
        enrollments: vec![
            StudentEnrollmentRef {
                id: Uuid::new_v4(),
                student_id: s1_id,
                classroom_id,
                semester_id,
                status: Some("ACTIVE".to_owned()),
                student_user_id: Some(s1_user),
                student_nis: Some("241101".to_owned()),
                student_nisn: Some("0011111101".to_owned()),
                student_name: Some("Santri Satu".to_owned()),
            },
            StudentEnrollmentRef {
                id: Uuid::new_v4(),
                student_id: s2_id,
                classroom_id,
                semester_id,
                status: Some("ACTIVE".to_owned()),
                student_user_id: Some(s2_user),
                student_nis: Some("241102".to_owned()),
                student_nisn: Some("0011111102".to_owned()),
                student_name: Some("Santri Dua".to_owned()),
            },
        ],
    });
    let (state, audit) = build_test_state(
        pool.clone(),
        students,
        Arc::new(FakeAdmissionLookup::default()),
        actor_id,
    )?;
    let app = build_router(state);

    let spp_type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM fee_types WHERE code = 'SPP_BULANAN'")
            .fetch_one(&pool)
            .await?;
    let onetime_type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM fee_types WHERE code = 'PPDB_GEDUNG'")
            .fetch_one(&pool)
            .await?;

    let (non_monthly_status, non_monthly_body) = send_json(
        &app,
        Method::POST,
        "/finance-bills/bulk-spp",
        Some("full-token"),
        Some(json!({
            "feeTypeId": onetime_type_id,
            "academicYearId": academic_year_id,
            "periodYear": 2026,
            "periodMonth": 10
        })),
    )
    .await?;
    assert_eq!(non_monthly_status, StatusCode::BAD_REQUEST);
    assert_eq!(non_monthly_body["code"], "BULK_SPP_NEEDS_MONTHLY_FEE");

    let payload = json!({
        "feeTypeId": spp_type_id,
        "academicYearId": academic_year_id,
        "semesterId": semester_id,
        "classroomId": classroom_id,
        "periodYear": 2026,
        "periodMonth": 10,
        "issueDate": "2026-10-01",
        "dueDate": "2026-10-10"
    });

    let (r1, r2) = tokio::join!(
        send_json(
            &app,
            Method::POST,
            "/finance-bills/bulk-spp",
            Some("full-token"),
            Some(payload.clone()),
        ),
        send_json(
            &app,
            Method::POST,
            "/finance-bills/bulk-spp",
            Some("full-token"),
            Some(payload.clone()),
        )
    );
    let (st1, b1) = r1?;
    let (st2, b2) = r2?;
    assert_eq!(st1, StatusCode::CREATED);
    assert_eq!(st2, StatusCode::CREATED);
    let total_created = b1["data"]["createdCount"].as_i64().unwrap_or(0)
        + b2["data"]["createdCount"].as_i64().unwrap_or(0);
    let total_skipped = b1["data"]["skippedCount"].as_i64().unwrap_or(0)
        + b2["data"]["skippedCount"].as_i64().unwrap_or(0);
    assert_eq!(total_created, 2);
    assert_eq!(total_skipped, 2);

    let db_items_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM student_bill_items \
         WHERE fee_type_id = $1 AND period_year = 2026 AND period_month = 10 AND is_voided = false",
    )
    .bind(spp_type_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(db_items_count, 2);

    let (rerun_status, rerun_body) = send_json(
        &app,
        Method::POST,
        "/finance-bills/bulk-spp",
        Some("full-token"),
        Some(payload),
    )
    .await?;
    assert_eq!(rerun_status, StatusCode::CREATED);
    assert_eq!(rerun_body["data"]["createdCount"], 0);
    assert_eq!(rerun_body["data"]["skippedCount"], 2);

    sqlx::query(
        "INSERT INTO fiscal_periods (year, month, status) VALUES (2026, 11, 'CLOSED') \
         ON CONFLICT (year, month) DO UPDATE SET status = 'CLOSED'",
    )
    .execute(&pool)
    .await?;
    let (closed_status, closed_body) = send_json(
        &app,
        Method::POST,
        "/finance-bills/bulk-spp",
        Some("full-token"),
        Some(json!({
            "feeTypeId": spp_type_id,
            "academicYearId": academic_year_id,
            "periodYear": 2026,
            "periodMonth": 11,
            "issueDate": "2026-11-01",
            "userIds": [s1_user]
        })),
    )
    .await?;
    assert_eq!(closed_status, StatusCode::CONFLICT);
    assert_eq!(closed_body["code"], "PERIOD_CLOSED");

    let audits = audit.snapshot()?;
    assert!(audits.iter().any(|a| a.action == "finance-bills.bulk-spp"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bill_adjust_void_list_and_cross_module_ports(pool: PgPool) -> TestResult {
    let actor_id = Uuid::new_v4();
    let academic_year_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let student_user_id = Uuid::new_v4();

    let students = Arc::new(FakeStudentLookup {
        students: vec![StudentLookupRef {
            id: student_id,
            user_id: student_user_id,
            nis: "241201".to_owned(),
            nisn: "0022222201".to_owned(),
            status: StudentStatusFilter::Active,
            grade_id: None,
            grade_name: None,
            full_name: Some("Candra Santri".to_owned()),
        }],
        enrollments: Vec::new(),
    });
    let (state, audit) = build_test_state(
        pool.clone(),
        students,
        Arc::new(FakeAdmissionLookup::default()),
        actor_id,
    )?;
    let app = build_router(state);

    let spp_type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM fee_types WHERE code = 'SPP_BULANAN'")
            .fetch_one(&pool)
            .await?;

    let (st_create, b_create) = send_json(
        &app,
        Method::POST,
        "/finance-bills",
        Some("full-token"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": student_user_id,
            "feeTypeId": spp_type_id,
            "academicYearId": academic_year_id,
            "periodYear": 2026,
            "periodMonth": 12,
            "issueDate": "2026-12-01",
            "dueDate": "2026-12-05",
            "amount": 150_000
        })),
    )
    .await?;
    assert_eq!(st_create, StatusCode::CREATED);
    let bill_id: Uuid = b_create["data"]["id"]
        .as_str()
        .ok_or("missing bill id")?
        .parse()?;
    let item_id: Uuid = b_create["data"]["items"][0]["id"]
        .as_str()
        .ok_or("missing item id")?
        .parse()?;

    let (st_waive, b_waive) = send_json(
        &app,
        Method::POST,
        &format!("/finance-bills/{bill_id}/adjust"),
        Some("full-token"),
        Some(json!({
            "kind": "WAIVER",
            "itemId": item_id,
            "amount": 50_000,
            "reason": "Keringanan sebagian",
            "adjustmentDate": "2026-12-02"
        })),
    )
    .await?;
    assert_eq!(st_waive, StatusCode::OK);
    assert_eq!(b_waive["data"]["waivedAmount"], 50_000);
    assert_eq!(b_waive["data"]["remainingAmount"], 100_000);
    assert_eq!(b_waive["data"]["status"], "OPEN");

    let (st_over, _) = send_json(
        &app,
        Method::POST,
        &format!("/finance-bills/{bill_id}/adjust"),
        Some("full-token"),
        Some(json!({
            "kind": "WRITEOFF",
            "itemId": item_id,
            "amount": 100_001,
            "reason": "Melebihi sisa"
        })),
    )
    .await?;
    assert_eq!(st_over, StatusCode::CONFLICT);

    let (st_wo, b_wo) = send_json(
        &app,
        Method::POST,
        &format!("/finance-bills/{bill_id}/adjust"),
        Some("full-token"),
        Some(json!({
            "kind": "WRITEOFF",
            "itemId": item_id,
            "amount": 100_000,
            "reason": "Hapus piutang macet",
            "adjustmentDate": "2026-12-03"
        })),
    )
    .await?;
    assert_eq!(st_wo, StatusCode::OK);
    assert_eq!(b_wo["data"]["writtenOffAmount"], 100_000);
    assert_eq!(b_wo["data"]["remainingAmount"], 0);
    assert_eq!(b_wo["data"]["status"], "WRITTEN_OFF");

    let wo_je_id: Uuid = b_wo["data"]["adjustments"][1]["journalEntryId"]
        .as_str()
        .ok_or("missing writeoff journal id")?
        .parse()?;
    let wo_debit_code: String = sqlx::query_scalar(
        "SELECT a.code FROM journal_lines jl JOIN accounts a ON a.id = jl.account_id \
         WHERE jl.journal_entry_id = $1 AND jl.debit > 0",
    )
    .bind(wo_je_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(wo_debit_code, "5107");

    let (st_void, b_void) = send_json(
        &app,
        Method::POST,
        &format!("/finance-bills/{bill_id}/void"),
        Some("full-token"),
        Some(json!({ "voidReason": "Salah penerbitan" })),
    )
    .await?;
    assert_eq!(st_void, StatusCode::OK);
    assert_eq!(b_void["data"]["status"], "VOIDED");
    assert_eq!(b_void["data"]["items"][0]["isVoided"], true);

    let reversed_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM journal_entries WHERE source_id = $1 AND status = 'REVERSED'",
    )
    .bind(bill_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(reversed_count, 3);

    let (st_void_again, b_void_again) = send_json(
        &app,
        Method::POST,
        &format!("/finance-bills/{bill_id}/void"),
        Some("full-token"),
        Some(json!({ "voidReason": "Ulang" })),
    )
    .await?;
    assert_eq!(st_void_again, StatusCode::CONFLICT);
    assert_eq!(b_void_again["code"], "BILL_ALREADY_VOIDED");

    let (st_reissue, b_reissue) = send_json(
        &app,
        Method::POST,
        "/finance-bills",
        Some("full-token"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": student_user_id,
            "feeTypeId": spp_type_id,
            "academicYearId": academic_year_id,
            "periodYear": 2026,
            "periodMonth": 12,
            "issueDate": "2026-12-01",
            "dueDate": "2026-12-05",
            "amount": 150_000
        })),
    )
    .await?;
    assert_eq!(st_reissue, StatusCode::CREATED);
    let bill2_id: Uuid = b_reissue["data"]["id"]
        .as_str()
        .ok_or("missing bill2 id")?
        .parse()?;
    let item2_id: Uuid = b_reissue["data"]["items"][0]["id"]
        .as_str()
        .ok_or("missing item2 id")?
        .parse()?;

    let summary_before: ReceivablesSummary =
        get_receivables_summary(&pool, d(2026, 12, 10)?).await?;
    assert_eq!(summary_before.total_receivables, 150_000);
    assert_eq!(summary_before.overdue_receivables, 150_000);

    let mut tx = pool.begin().await?;
    let locked: Vec<BillRow> = lock_bills_for_update_tx(&mut tx, &[bill2_id]).await?;
    assert_eq!(locked.len(), 1);
    let updated_paid = apply_paid_amounts_tx(
        &mut tx,
        &[BillPaidUpdate {
            bill_id: bill2_id,
            new_paid_amount: 50_000,
            new_status: BillStatus::Partial,
            items: vec![BillItemPaidUpdate {
                bill_item_id: item2_id,
                new_paid_amount: 50_000,
            }],
        }],
    )
    .await?;
    tx.commit().await?;
    assert_eq!(updated_paid[0].paid_amount, 50_000);
    assert_eq!(updated_paid[0].status, BillStatus::Partial);

    let (st_void_paid, b_void_paid) = send_json(
        &app,
        Method::POST,
        &format!("/finance-bills/{bill2_id}/void"),
        Some("full-token"),
        Some(json!({ "voidReason": "Tidak boleh batal" })),
    )
    .await?;
    assert_eq!(st_void_paid, StatusCode::CONFLICT);
    assert_eq!(b_void_paid["code"], "BILL_HAS_PAYMENTS");

    let (st_list, b_list) = send_json(
        &app,
        Method::GET,
        &format!("/finance-bills?payerUserId={student_user_id}&status=PARTIAL&page=1&limit=10"),
        Some("full-token"),
        None,
    )
    .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(b_list["meta"]["total"], 1);
    assert_eq!(b_list["meta"]["page"], 1);
    assert_eq!(b_list["meta"]["limit"], 10);
    assert!(b_list["meta"].get("totalPages").is_none());

    let (st_get, b_get) = send_json(
        &app,
        Method::GET,
        &format!("/finance-bills/{bill2_id}"),
        Some("full-token"),
        None,
    )
    .await?;
    assert_eq!(st_get, StatusCode::OK);
    assert_eq!(b_get["data"]["id"], bill2_id.to_string());

    let payer_bills =
        list_bills_for_payer(&pool, student_user_id, Some(academic_year_id), None).await?;
    assert_eq!(payer_bills.len(), 2);

    let audits = audit.snapshot()?;
    let actions: Vec<&str> = audits.iter().map(|a| a.action.as_str()).collect();
    assert!(actions.contains(&"finance-bills.adjust"));
    assert!(actions.contains(&"finance-bills.void"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn fee_configs_list_filters_and_concurrent_patch_serialization(pool: PgPool) -> TestResult {
    let actor_id = Uuid::new_v4();
    let student_user_id = Uuid::new_v4();
    let other_user_id = Uuid::new_v4();
    let students = Arc::new(FakeStudentLookup {
        students: vec![
            StudentLookupRef {
                id: Uuid::new_v4(),
                user_id: student_user_id,
                nis: "241301".to_owned(),
                nisn: "0033333301".to_owned(),
                status: StudentStatusFilter::Active,
                grade_id: None,
                grade_name: None,
                full_name: Some("Dina Santri".to_owned()),
            },
            StudentLookupRef {
                id: Uuid::new_v4(),
                user_id: other_user_id,
                nis: "241302".to_owned(),
                nisn: "0033333302".to_owned(),
                status: StudentStatusFilter::Active,
                grade_id: None,
                grade_name: None,
                full_name: Some("Eko Santri".to_owned()),
            },
        ],
        enrollments: Vec::new(),
    });
    let (state, _) = build_test_state(
        pool.clone(),
        students,
        Arc::new(FakeAdmissionLookup::default()),
        actor_id,
    )?;
    let app = build_router(state);

    let (pkg_st, pkg_list) = send_json(
        &app,
        Method::GET,
        "/finance-fee-configs/packages?isActive=true&search=DAFTAR_ULANG",
        Some("full-token"),
        None,
    )
    .await?;
    assert_eq!(pkg_st, StatusCode::OK);
    let pkgs = pkg_list["data"]
        .as_array()
        .ok_or("expected packages array")?;
    assert_eq!(pkgs.len(), 1);
    assert_eq!(pkgs[0]["code"], "PAKET_PPDB_DAFTAR_ULANG");

    let spp_type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM fee_types WHERE code = 'SPP_BULANAN'")
            .fetch_one(&pool)
            .await?;

    let (c1_st, c1_body) = send_json(
        &app,
        Method::POST,
        "/finance-fee-configs/concessions",
        Some("full-token"),
        Some(json!({
            "userId": student_user_id,
            "feeTypeId": spp_type_id,
            "discountType": "FIXED_AMOUNT",
            "discountValue": 50_000,
            "effectiveFrom": "2026-07-01",
            "reason": "Potongan aktif",
            "isActive": true
        })),
    )
    .await?;
    assert_eq!(c1_st, StatusCode::CREATED);
    let conc_id: Uuid = c1_body["data"]["id"]
        .as_str()
        .ok_or("missing concession id")?
        .parse()?;

    let (c2_st, _) = send_json(
        &app,
        Method::POST,
        "/finance-fee-configs/concessions",
        Some("full-token"),
        Some(json!({
            "userId": other_user_id,
            "feeTypeId": spp_type_id,
            "discountType": "PERCENTAGE",
            "discountValue": 20,
            "effectiveFrom": "2026-07-01",
            "reason": "Potongan nonaktif",
            "isActive": false
        })),
    )
    .await?;
    assert_eq!(c2_st, StatusCode::CREATED);

    let (list_st, list_body) = send_json(
        &app,
        Method::GET,
        &format!(
            "/finance-fee-configs/concessions?userId={student_user_id}&feeTypeId={spp_type_id}&isActive=true"
        ),
        Some("full-token"),
        None,
    )
    .await?;
    assert_eq!(list_st, StatusCode::OK);
    let concs = list_body["data"]
        .as_array()
        .ok_or("expected concessions array")?;
    assert_eq!(concs.len(), 1);
    assert_eq!(concs[0]["id"], conc_id.to_string());

    let conc_path = format!("/finance-fee-configs/concessions/{conc_id}");
    let (r_a, r_b) = tokio::join!(
        send_json(
            &app,
            Method::PATCH,
            &conc_path,
            Some("full-token"),
            Some(json!({ "discountType": "PERCENTAGE", "discountValue": 50 })),
        ),
        send_json(
            &app,
            Method::PATCH,
            &conc_path,
            Some("full-token"),
            Some(json!({ "discountValue": 80_000 })),
        )
    );
    let (st_a, body_a) = r_a?;
    let (st_b, body_b) = r_b?;
    assert_eq!(st_a, StatusCode::OK);
    assert!(
        st_b == StatusCode::OK
            || (st_b == StatusCode::BAD_REQUEST && body_b["code"] == "FIELD_OUT_OF_RANGE"),
        "unexpected concurrent PATCH result: st_a={st_a} body_a={body_a} st_b={st_b} body_b={body_b}"
    );
    let (final_type, final_val): (String, i64) = sqlx::query_as(
        "SELECT discount_type, discount_value FROM student_fee_concessions WHERE id = $1",
    )
    .bind(conc_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(final_type, "PERCENTAGE");
    assert!((1..=100).contains(&final_val));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bills_filters_sort_overdue_payer_summary_and_bulk_explicit_concession(
    pool: PgPool,
) -> TestResult {
    let actor_id = Uuid::new_v4();
    let academic_year_id = Uuid::new_v4();
    let student_a_user = Uuid::new_v4();
    let student_b_user = Uuid::new_v4();
    let students = Arc::new(FakeStudentLookup {
        students: vec![
            StudentLookupRef {
                id: Uuid::new_v4(),
                user_id: student_a_user,
                nis: "241401".to_owned(),
                nisn: "0044444401".to_owned(),
                status: StudentStatusFilter::Active,
                grade_id: None,
                grade_name: None,
                full_name: Some("Farhan Santri".to_owned()),
            },
            StudentLookupRef {
                id: Uuid::new_v4(),
                user_id: student_b_user,
                nis: "241402".to_owned(),
                nisn: "0044444402".to_owned(),
                status: StudentStatusFilter::Active,
                grade_id: None,
                grade_name: None,
                full_name: Some("Gita Santri".to_owned()),
            },
        ],
        enrollments: Vec::new(),
    });
    let (state, _) = build_test_state(
        pool.clone(),
        students,
        Arc::new(FakeAdmissionLookup::default()),
        actor_id,
    )?;
    let app = build_router(state);

    let spp_type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM fee_types WHERE code = 'SPP_BULANAN'")
            .fetch_one(&pool)
            .await?;

    let (st_overdue, _) = send_json(
        &app,
        Method::POST,
        "/finance-bills",
        Some("full-token"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": student_a_user,
            "feeTypeId": spp_type_id,
            "academicYearId": academic_year_id,
            "periodYear": 2020,
            "periodMonth": 1,
            "issueDate": "2020-01-01",
            "dueDate": "2020-01-10",
            "amount": 120_000,
            "note": "Tagihan Khusus Alpha"
        })),
    )
    .await?;
    assert_eq!(st_overdue, StatusCode::CREATED);

    let (st_running, _) = send_json(
        &app,
        Method::POST,
        "/finance-bills",
        Some("full-token"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": student_a_user,
            "feeTypeId": spp_type_id,
            "academicYearId": academic_year_id,
            "periodYear": 2099,
            "periodMonth": 12,
            "issueDate": "2099-12-01",
            "dueDate": "2099-12-31",
            "amount": 250_000,
            "note": "Tagihan Beta"
        })),
    )
    .await?;
    assert_eq!(st_running, StatusCode::CREATED);

    let (st_search, b_search) = send_json(
        &app,
        Method::GET,
        "/finance-bills?search=Alpha",
        Some("full-token"),
        None,
    )
    .await?;
    assert_eq!(st_search, StatusCode::OK);
    assert_eq!(b_search["meta"]["total"], 1);
    assert_eq!(b_search["data"][0]["totalAmount"], 120_000);

    let (st_od_list, b_od_list) = send_json(
        &app,
        Method::GET,
        &format!("/finance-bills?payerUserId={student_a_user}&overdueOnly=true"),
        Some("full-token"),
        None,
    )
    .await?;
    assert_eq!(st_od_list, StatusCode::OK);
    assert_eq!(b_od_list["meta"]["total"], 1);
    assert_eq!(b_od_list["data"][0]["dueDate"], "2020-01-10");

    let (st_asc, b_asc) = send_json(
        &app,
        Method::GET,
        &format!("/finance-bills?payerUserId={student_a_user}&sortBy=totalAmount&sortOrder=asc"),
        Some("full-token"),
        None,
    )
    .await?;
    assert_eq!(st_asc, StatusCode::OK);
    assert_eq!(b_asc["data"][0]["totalAmount"], 120_000);
    assert_eq!(b_asc["data"][1]["totalAmount"], 250_000);

    let (st_desc, b_desc) = send_json(
        &app,
        Method::GET,
        &format!("/finance-bills?payerUserId={student_a_user}&sortBy=totalAmount&sortOrder=desc"),
        Some("full-token"),
        None,
    )
    .await?;
    assert_eq!(st_desc, StatusCode::OK);
    assert_eq!(b_desc["data"][0]["totalAmount"], 250_000);
    assert_eq!(b_desc["data"][1]["totalAmount"], 120_000);

    let payer_summary: PayerReceivablesSummary =
        get_payer_receivables_summary(&pool, student_a_user, d(2026, 12, 10)?).await?;
    assert_eq!(payer_summary.overdue_amount, 120_000);
    assert_eq!(payer_summary.running_installment_remaining, 250_000);
    assert_eq!(payer_summary.total_remaining, 370_000);
    assert_eq!(payer_summary.unpaid_bill_count, 2);

    let (conc_st, _) = send_json(
        &app,
        Method::POST,
        "/finance-fee-configs/concessions",
        Some("full-token"),
        Some(json!({
            "userId": student_b_user,
            "feeTypeId": spp_type_id,
            "discountType": "PERCENTAGE",
            "discountValue": 50,
            "effectiveFrom": "2026-01-01",
            "reason": "Potongan SPP 50%"
        })),
    )
    .await?;
    assert_eq!(conc_st, StatusCode::CREATED);

    let (bulk_st, bulk_body) = send_json(
        &app,
        Method::POST,
        "/finance-bills/bulk-spp",
        Some("full-token"),
        Some(json!({
            "feeTypeId": spp_type_id,
            "academicYearId": academic_year_id,
            "periodYear": 2026,
            "periodMonth": 9,
            "issueDate": "2026-09-01",
            "userIds": [student_b_user]
        })),
    )
    .await?;
    assert_eq!(bulk_st, StatusCode::CREATED);
    assert_eq!(bulk_body["data"]["createdCount"], 1);
    assert_eq!(bulk_body["data"]["skippedCount"], 0);
    assert_eq!(bulk_body["data"]["bills"][0]["totalAmount"], 150_000);
    assert_eq!(bulk_body["data"]["bills"][0]["waivedAmount"], 75_000);
    assert_eq!(bulk_body["data"]["bills"][0]["remainingAmount"], 75_000);
    assert_eq!(
        bulk_body["data"]["bills"][0]["adjustments"][0]["kind"],
        "WAIVER"
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn bills_permission_enforcement_returns_403(pool: PgPool) -> TestResult {
    let actor_id = Uuid::new_v4();
    let (state, _) = build_test_state(
        pool,
        Arc::new(FakeStudentLookup::default()),
        Arc::new(FakeAdmissionLookup::default()),
        actor_id,
    )?;
    let app = build_router(state);
    let dummy_id = Uuid::new_v4();

    let (st_list, _) =
        send_json(&app, Method::GET, "/finance-bills", Some("no-perms"), None).await?;
    assert_eq!(st_list, StatusCode::FORBIDDEN);

    let (st_issue, _) = send_json(
        &app,
        Method::POST,
        "/finance-bills",
        Some("read-only"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": dummy_id,
            "feeTypeId": dummy_id,
            "academicYearId": dummy_id,
            "issueDate": "2026-12-01"
        })),
    )
    .await?;
    assert_eq!(st_issue, StatusCode::FORBIDDEN);

    let (st_bulk, _) = send_json(
        &app,
        Method::POST,
        "/finance-bills/bulk-spp",
        Some("read-only"),
        Some(json!({
            "feeTypeId": dummy_id,
            "academicYearId": dummy_id,
            "periodYear": 2026,
            "periodMonth": 12
        })),
    )
    .await?;
    assert_eq!(st_bulk, StatusCode::FORBIDDEN);

    let (st_adjust, _) = send_json(
        &app,
        Method::POST,
        &format!("/finance-bills/{dummy_id}/adjust"),
        Some("read-only"),
        Some(json!({
            "kind": "WAIVER",
            "itemId": dummy_id,
            "amount": 10_000,
            "reason": "Tidak berhak"
        })),
    )
    .await?;
    assert_eq!(st_adjust, StatusCode::FORBIDDEN);

    let (st_void, _) = send_json(
        &app,
        Method::POST,
        &format!("/finance-bills/{dummy_id}/void"),
        Some("read-only"),
        Some(json!({ "voidReason": "Tidak berhak" })),
    )
    .await?;
    assert_eq!(st_void, StatusCode::FORBIDDEN);
    Ok(())
}
