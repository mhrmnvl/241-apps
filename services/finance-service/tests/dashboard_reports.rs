use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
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
use finance_service::shared::date::today_jakarta;
use finance_service::shared::enums::{DocPrefix, JournalSourceType};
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

struct NoopAudit;

#[async_trait]
impl AuditLogClient for NoopAudit {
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

struct StubAcademicLookup {
    fail: bool,
    active_year: Option<AcademicYearRef>,
    semesters: Vec<SemesterRef>,
    classrooms: Vec<ClassroomRef>,
}

#[async_trait]
impl AcademicLookupPort for StubAcademicLookup {
    async fn active_academic_year(&self) -> Result<Option<AcademicYearRef>, AppError> {
        if self.fail {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self.active_year.clone())
    }

    async fn list_academic_years(&self) -> Result<Vec<AcademicYearRef>, AppError> {
        if self.fail {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self.active_year.clone().into_iter().collect())
    }

    async fn list_semesters(&self) -> Result<Vec<SemesterRef>, AppError> {
        if self.fail {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self.semesters.clone())
    }

    async fn list_grades(&self) -> Result<Vec<GradeRef>, AppError> {
        if self.fail {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(Vec::new())
    }

    async fn list_classrooms(
        &self,
        query: &ClassroomListQuery,
    ) -> Result<Vec<ClassroomRef>, AppError> {
        if self.fail {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self
            .classrooms
            .iter()
            .filter(|c| {
                query
                    .academic_year_id
                    .is_none_or(|ay| c.academic_year_id == ay)
            })
            .cloned()
            .collect())
    }
}

struct StubStudentLookup {
    fail: bool,
    students: Vec<StudentLookupRef>,
    enrollments: Vec<StudentEnrollmentRef>,
}

#[async_trait]
impl StudentLookupPort for StubStudentLookup {
    async fn search_students(
        &self,
        query: &StudentSearchQuery,
    ) -> Result<Vec<StudentLookupRef>, AppError> {
        if self.fail {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        let needle = query.search.as_deref().map(str::to_ascii_lowercase);
        Ok(self
            .students
            .iter()
            .filter(|s| query.status.is_none_or(|st| s.status == st))
            .filter(|s| {
                needle.as_ref().is_none_or(|n| {
                    s.nis.to_ascii_lowercase().contains(n)
                        || s.full_name
                            .as_deref()
                            .unwrap_or_default()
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
        if self.fail {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self
            .students
            .iter()
            .find(|s| s.user_id == user_id)
            .map(|s| s.id))
    }

    async fn list_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        if self.fail {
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
        query: &EnrollmentSearchQuery,
    ) -> Result<Vec<StudentEnrollmentRef>, AppError> {
        if self.fail {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self
            .enrollments
            .iter()
            .filter(|e| query.semester_id.is_none_or(|sid| e.semester_id == sid))
            .cloned()
            .collect())
    }
}

struct StubAdmissionLookup {
    fail: bool,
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
        if self.fail {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self
            .apps
            .iter()
            .filter(|a| user_ids.contains(&a.user_id))
            .cloned()
            .collect())
    }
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

fn build_state(
    pool: PgPool,
    tokens: Vec<(String, Identity)>,
    academic: Arc<dyn AcademicLookupPort>,
    student: Arc<dyn StudentLookupPort>,
    admission: Arc<dyn AdmissionLookupPort>,
) -> Result<FinanceState, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http, "test-token".to_owned(), Duration::from_secs(2));
    Ok(FinanceState {
        pool,
        tz: jakarta_tz(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(MapIdentity::with_entries(tokens)),
        audit_log: Arc::new(NoopAudit),
        storage: Arc::new(StubStorage),
        academic_lookup: academic,
        student_lookup: student,
        identity_lookup: Arc::new(StubIdentityLookup),
        payroll_runs: Arc::new(HttpPayrollRuns::new(client.clone(), "http://127.0.0.1:1")),
        admission_lookup: admission,
        admission_payments: Arc::new(HttpAdmissionPayments::new(client, None)),
    })
}

async fn send_req(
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
    let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&bytes).into_owned()))
    };
    Ok((status, parsed))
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

fn d(y: i16, m: i8, day: i8) -> Date {
    Date::new(y, m, day).unwrap_or(Date::MIN)
}

#[sqlx::test(migrations = "./migrations")]
async fn enforces_auth_and_permissions_across_dashboard_and_all_11_reports(
    pool: PgPool,
) -> TestResult {
    let actor = Uuid::new_v4();
    let some_user = Uuid::new_v4();
    let state = build_state(
        pool,
        vec![
            (
                "dash".to_owned(),
                identity_with(actor, &["finance-dashboards.read"]),
            ),
            (
                "rep".to_owned(),
                identity_with(actor, &["finance-reports.read"]),
            ),
            (
                "other".to_owned(),
                identity_with(actor, &["finance-accounts.read"]),
            ),
        ],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: None,
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(StubStudentLookup {
            fail: false,
            students: Vec::new(),
            enrollments: Vec::new(),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: Vec::new(),
        }),
    )?;
    let app = build_router(state);

    let (status, _) = send_req(&app, Method::GET, "/finance-dashboard", None, None).await?;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _) = send_req(&app, Method::GET, "/finance-dashboard", Some("rep"), None).await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    let (status, _) = send_req(&app, Method::GET, "/finance-dashboard", Some("dash"), None).await?;
    assert_eq!(status, StatusCode::OK);

    let report_uris = [
        "/finance-reports/cashbook".to_owned(),
        "/finance-reports/fund-cashbook".to_owned(),
        "/finance-reports/general-ledger".to_owned(),
        "/finance-reports/trial-balance".to_owned(),
        "/finance-reports/activity".to_owned(),
        "/finance-reports/balance-sheet".to_owned(),
        "/finance-reports/cash-flow".to_owned(),
        "/finance-reports/arrears".to_owned(),
        format!("/finance-reports/student-bills/{some_user}"),
        "/finance-reports/savings-recap".to_owned(),
        format!("/finance-reports/savings-card/{some_user}"),
    ];
    for uri in &report_uris {
        let (st_unauth, _) = send_req(&app, Method::GET, uri, None, None).await?;
        assert_eq!(st_unauth, StatusCode::UNAUTHORIZED, "uri={uri}");
        let (st_forbid, _) = send_req(&app, Method::GET, uri, Some("dash"), None).await?;
        assert_eq!(st_forbid, StatusCode::FORBIDDEN, "uri={uri}");
        let (st_other, _) = send_req(&app, Method::GET, uri, Some("other"), None).await?;
        assert_eq!(st_other, StatusCode::FORBIDDEN, "uri={uri}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn dashboard_aggregates_balances_receipts_receivables_budget_series_and_fail_soft(
    pool: PgPool,
) -> TestResult {
    let actor = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let cls_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let student_user = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let alumni_user = Uuid::new_v4();
    let alumni_id = Uuid::new_v4();
    let applicant_user = Uuid::new_v4();
    let applicant_app_id = Uuid::new_v4();

    let all_perms = &[
        "finance-dashboards.read",
        "finance-journals.manage",
        "finance-transactions.create",
        "finance-transactions.submit",
        "finance-transactions.approve",
        "finance-transactions.void",
        "finance-bills.create",
        "finance-payments.create",
        "finance-savings.transact",
        "finance-budgets.manage",
        "finance-budgets.approve",
    ];
    let academic = Arc::new(StubAcademicLookup {
        fail: false,
        active_year: Some(AcademicYearRef {
            id: ay_id,
            name: "2026/2027".to_owned(),
        }),
        semesters: vec![SemesterRef {
            id: sem_id,
            academic_year_id: ay_id,
            academic_year_name: Some("2026/2027".to_owned()),
            type_id: None,
            type_name: Some("Ganjil".to_owned()),
            is_active: true,
            start_date: Some("2026-07-01".to_owned()),
            end_date: Some("2026-12-31".to_owned()),
            sequence: 1,
        }],
        classrooms: vec![ClassroomRef {
            id: cls_id,
            code: "7A".to_owned(),
            name: Some("VII-A".to_owned()),
            grade_id,
            academic_year_id: ay_id,
            capacity: 30,
            grade_level: Some(7),
            grade_name: Some("Kelas VII".to_owned()),
        }],
    });
    let students = Arc::new(StubStudentLookup {
        fail: false,
        students: vec![
            StudentLookupRef {
                id: student_id,
                user_id: student_user,
                nis: "241001".to_owned(),
                nisn: "001".to_owned(),
                status: StudentStatusFilter::Active,
                grade_id: Some(grade_id),
                grade_name: Some("Kelas VII".to_owned()),
                full_name: Some("Ahmad".to_owned()),
            },
            StudentLookupRef {
                id: alumni_id,
                user_id: alumni_user,
                nis: "240001".to_owned(),
                nisn: "002".to_owned(),
                status: StudentStatusFilter::Graduated,
                grade_id: None,
                grade_name: Some("Kelas IX".to_owned()),
                full_name: Some("Alumni 2025".to_owned()),
            },
        ],
        enrollments: vec![StudentEnrollmentRef {
            id: Uuid::new_v4(),
            student_id,
            classroom_id: cls_id,
            semester_id: sem_id,
            status: Some("ACTIVE".to_owned()),
            student_user_id: Some(student_user),
            student_nis: Some("241001".to_owned()),
            student_nisn: Some("001".to_owned()),
            student_name: Some("Ahmad".to_owned()),
        }],
    });
    let admissions = Arc::new(StubAdmissionLookup {
        fail: false,
        apps: vec![AdmissionApplicationRef {
            id: applicant_app_id,
            user_id: applicant_user,
            registration_number: "PPDB-2026-0001".to_owned(),
            full_name: "Calon Santri".to_owned(),
            status: AdmissionStatusFilter::Accepted,
            wave_id: Uuid::new_v4(),
            wave_name: Some("Gelombang 1".to_owned()),
            target_grade_id: None,
        }],
    });

    let state = build_state(
        pool.clone(),
        vec![("admin".to_owned(), identity_with(actor, all_perms))],
        academic,
        students,
        admissions,
    )?;
    let app = build_router(state);

    let cash_id = lookup_id(&pool, "cash_accounts", "KAS_TUNAI").await?;
    let coa_1101 = lookup_id(&pool, "accounts", "1101").await?;
    let coa_4102 = lookup_id(&pool, "accounts", "4102").await?;
    let fund_spp = lookup_id(&pool, "funds", "SPP").await?;
    let fund_ppdb = lookup_id(&pool, "funds", "PPDB").await?;
    let fund_infaq = lookup_id(&pool, "funds", "INFAQ").await?;
    let cat_spp_in = lookup_cat_id(&pool, "SPP", "UANG_SPP").await?;
    let cat_spp_out = lookup_cat_id(&pool, "SPP", "OPERASIONAL_UTILITAS").await?;
    let cat_ppdb_in = lookup_cat_id(&pool, "PPDB", "PENDAFTARAN_PPDB").await?;
    let cat_infaq_in = lookup_cat_id(&pool, "INFAQ", "PENERIMAAN_INFAQ").await?;
    let ft_spp = lookup_id(&pool, "fee_types", "SPP_BULANAN").await?;
    let ft_ppdb = lookup_id(&pool, "fee_types", "PPDB_GEDUNG").await?;

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-journals/opening-balance",
        Some("admin"),
        Some(json!({
            "entryDate": "2026-12-01",
            "description": "Saldo awal kas",
            "lines": [
                { "accountId": coa_1101, "fundId": fund_spp, "debit": 1_000_000, "credit": 0 }
            ]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("admin"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-07",
            "cashAccountId": cash_id,
            "fundId": fund_spp,
            "categoryId": cat_spp_in,
            "amount": 50_000,
            "description": "SPP tunai"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, void_tx_resp) = send_req(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("admin"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-07",
            "cashAccountId": cash_id,
            "fundId": fund_infaq,
            "categoryId": cat_infaq_in,
            "amount": 75_000,
            "description": "Infaq valid"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let _ = void_tx_resp;

    let (st, to_void) = send_req(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("admin"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-07",
            "cashAccountId": cash_id,
            "fundId": fund_infaq,
            "categoryId": cat_infaq_in,
            "amount": 999_000,
            "description": "Salah input"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let void_id = to_void["data"]["id"].as_str().ok_or("missing id")?;
    let (st, _) = send_req(
        &app,
        Method::POST,
        &format!("/finance-transactions/{void_id}/void"),
        Some("admin"),
        Some(json!({ "voidReason": "Batal" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("admin"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-12-07",
            "cashAccountId": cash_id,
            "fundId": fund_spp,
            "categoryId": cat_spp_out,
            "amount": 100_000,
            "description": "Menunggu persetujuan",
            "submitImmediately": true
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let mut tx = pool.begin().await?;
    let adm_post = post_journal_tx(
        &mut tx,
        PostJournalInput {
            entry_date: d(2026, 12, 7),
            entry_number: None,
            doc_prefix: Some(DocPrefix::Km),
            description: "Import PPDB".to_owned(),
            source_type: JournalSourceType::AdmissionImport,
            source_id: None,
            source_ref: Some("ADMISSION_PAYMENT:test-1".to_owned()),
            created_by: actor,
            check_balances: BalanceCheckMode::None,
            lines: vec![
                PostJournalLineInput {
                    account_id: coa_1101,
                    fund_id: Some(fund_ppdb),
                    category_id: Some(cat_ppdb_in),
                    debit: 200_000,
                    credit: 0,
                    memo: None,
                },
                PostJournalLineInput {
                    account_id: coa_4102,
                    fund_id: Some(fund_ppdb),
                    category_id: Some(cat_ppdb_in),
                    debit: 0,
                    credit: 200_000,
                    memo: None,
                },
            ],
        },
    )
    .await?;
    let _ = adm_post;
    let adm_rev_orig = post_journal_tx(
        &mut tx,
        PostJournalInput {
            entry_date: d(2026, 12, 7),
            entry_number: None,
            doc_prefix: Some(DocPrefix::Km),
            description: "Import PPDB batal".to_owned(),
            source_type: JournalSourceType::AdmissionImport,
            source_id: None,
            source_ref: Some("ADMISSION_PAYMENT:test-2".to_owned()),
            created_by: actor,
            check_balances: BalanceCheckMode::None,
            lines: vec![
                PostJournalLineInput {
                    account_id: coa_1101,
                    fund_id: Some(fund_ppdb),
                    category_id: Some(cat_ppdb_in),
                    debit: 50_000,
                    credit: 0,
                    memo: None,
                },
                PostJournalLineInput {
                    account_id: coa_4102,
                    fund_id: Some(fund_ppdb),
                    category_id: Some(cat_ppdb_in),
                    debit: 0,
                    credit: 50_000,
                    memo: None,
                },
            ],
        },
    )
    .await?;
    reverse_journal_tx(
        &mut tx,
        ReverseJournalInput {
            journal_entry_id: adm_rev_orig.id,
            reversal_date: Some(d(2026, 12, 7)),
            description: Some("Reversal PPDB".to_owned()),
            reversed_by: actor,
            check_balances: true,
        },
    )
    .await?;
    tx.commit().await?;

    let (st, stu_bill) = send_req(
        &app,
        Method::POST,
        "/finance-bills",
        Some("admin"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": student_user,
            "feeTypeId": ft_spp,
            "academicYearId": ay_id,
            "periodYear": 2026,
            "periodMonth": 12,
            "issueDate": "2026-12-01",
            "dueDate": "2026-12-05",
            "amount": 300_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let stu_bill_id = stu_bill["data"]["id"].as_str().ok_or("missing bill id")?;
    let stu_item_id = stu_bill["data"]["items"][0]["id"]
        .as_str()
        .ok_or("missing item id")?;

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-payments",
        Some("admin"),
        Some(json!({
            "paymentDate": "2026-12-07",
            "payerUserId": student_user,
            "cashAccountId": cash_id,
            "paymentMethod": "CASH",
            "allocations": [{ "billId": stu_bill_id, "billItemId": stu_item_id, "amount": 150_000 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, app_bill) = send_req(
        &app,
        Method::POST,
        "/finance-bills",
        Some("admin"),
        Some(json!({
            "payerKind": "APPLICANT",
            "payerUserId": applicant_user,
            "feeTypeId": ft_ppdb,
            "academicYearId": ay_id,
            "issueDate": "2026-12-01",
            "amount": 900_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let app_bill_id = app_bill["data"]["id"]
        .as_str()
        .ok_or("missing app bill id")?;
    let app_item_id = app_bill["data"]["items"][0]["id"]
        .as_str()
        .ok_or("missing item id")?;
    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-payments",
        Some("admin"),
        Some(json!({
            "paymentDate": "2026-12-07",
            "payerUserId": applicant_user,
            "cashAccountId": cash_id,
            "paymentMethod": "CASH",
            "allocations": [{ "billId": app_bill_id, "billItemId": app_item_id, "amount": 700_000 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-bills",
        Some("admin"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": alumni_user,
            "feeTypeId": ft_spp,
            "academicYearId": ay_id,
            "periodYear": 2026,
            "periodMonth": 12,
            "issueDate": "2026-12-01",
            "dueDate": "2026-12-05",
            "amount": 400_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-savings/deposit",
        Some("admin"),
        Some(json!({
            "userId": student_user,
            "cashAccountId": cash_id,
            "transactionDate": "2026-12-07",
            "amount": 125_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-savings/deposit",
        Some("admin"),
        Some(json!({
            "userId": student_user,
            "cashAccountId": cash_id,
            "transactionDate": "2026-12-07",
            "amount": 100_000,
            "isOpeningBalance": true
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, dash) = send_req(
        &app,
        Method::GET,
        "/finance-dashboard?year=2026&date=2026-12-07",
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "dash={dash}");
    let data = &dash["data"];
    assert_eq!(data["totalCashBalance"], data["totalFundCashBalance"]);
    assert_eq!(data["totalCashBalance"], json!(2_400_000));
    assert_eq!(data["pendingApprovalCount"], json!(1));
    assert_eq!(data["totalReceivables"], json!(750_000));
    assert_eq!(data["activeStudentReceivables"], json!(350_000));
    assert_eq!(data["alumniReceivables"], json!(400_000));
    assert_eq!(data["alumniReceivableCount"], json!(1));
    assert_eq!(data["resolvedAcademicYearId"], json!(ay_id));
    assert_eq!(data["totalSavingsLiability"], json!(225_000));

    assert_eq!(data["dailyReceipts"]["date"], json!("2026-12-07"));
    assert_eq!(data["dailyReceipts"]["spp"], json!(200_000));
    assert_eq!(data["dailyReceipts"]["ppdb"], json!(900_000));
    assert_eq!(data["dailyReceipts"]["savings"], json!(125_000));
    assert_eq!(data["dailyReceipts"]["other"], json!(75_000));
    assert_eq!(data["dailyReceipts"]["total"], json!(1_300_000));

    let series = data["monthlySeries"].as_array().ok_or("series not array")?;
    assert_eq!(series.len(), 12);
    let dec = series
        .iter()
        .find(|p| p["month"] == "2026-12")
        .ok_or("missing 2026-12")?;
    assert_eq!(dec["inflow"], json!(1_175_000));
    assert_eq!(dec["outflow"], json!(0));
    assert_eq!(dec["net"], json!(1_175_000));

    let recaps = data["activityRecapsByClass"]
        .as_array()
        .ok_or("recaps not array")?;
    assert_eq!(recaps.len(), 3);
    assert_eq!(recaps[0]["classLabel"], json!("VII-A"));
    assert_eq!(recaps[0]["progressPercent"], json!(50.0));
    assert_eq!(recaps[1]["payerGroup"], json!("APPLICANT"));
    assert_eq!(recaps[1]["progressPercent"], json!(77.78));
    assert_eq!(recaps[2]["payerGroup"], json!("ALUMNI"));
    assert_eq!(recaps[2]["progressPercent"], json!(0.0));

    let (st_all, dash_all) = send_req(
        &app,
        Method::GET,
        "/finance-dashboard?months=6&academicYearId=all",
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_all, StatusCode::OK);
    assert_eq!(dash_all["data"]["resolvedAcademicYearId"], Value::Null);
    assert_eq!(
        dash_all["data"]["monthlySeries"].as_array().map(Vec::len),
        Some(6)
    );

    let (st_bad, _) = send_req(
        &app,
        Method::GET,
        "/finance-dashboard?academicYearId=invalid",
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_bad, StatusCode::BAD_REQUEST);

    let fail_state = build_state(
        pool,
        vec![("admin".to_owned(), identity_with(actor, all_perms))],
        Arc::new(StubAcademicLookup {
            fail: true,
            active_year: None,
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(StubStudentLookup {
            fail: true,
            students: Vec::new(),
            enrollments: Vec::new(),
        }),
        Arc::new(StubAdmissionLookup {
            fail: true,
            apps: Vec::new(),
        }),
    )?;
    let fail_app = build_router(fail_state);
    let (st_fs, fs_dash) = send_req(
        &fail_app,
        Method::GET,
        "/finance-dashboard?year=2026&date=2026-12-07",
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st_fs, StatusCode::OK);
    assert_eq!(fs_dash["data"]["totalCashBalance"], json!(2_400_000));
    assert_eq!(fs_dash["data"]["alumniReceivables"], json!(0));
    assert_eq!(fs_dash["data"]["activeStudentReceivables"], json!(750_000));
    assert_eq!(fs_dash["data"]["resolvedAcademicYearId"], Value::Null);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cashbook_fund_cashbook_gl_and_trial_balance_handle_reversals_accurately(
    pool: PgPool,
) -> TestResult {
    let actor = Uuid::new_v4();
    let perms = &[
        "finance-reports.read",
        "finance-journals.manage",
        "finance-transactions.create",
        "finance-transactions.approve",
        "finance-transactions.void",
    ];
    let state = build_state(
        pool.clone(),
        vec![("rep".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: None,
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(StubStudentLookup {
            fail: false,
            students: Vec::new(),
            enrollments: Vec::new(),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: Vec::new(),
        }),
    )?;
    let app = build_router(state);

    let cash_id = lookup_id(&pool, "cash_accounts", "KAS_TUNAI").await?;
    let coa_1101 = lookup_id(&pool, "accounts", "1101").await?;
    let coa_1209 = lookup_id(&pool, "accounts", "1209").await?;
    let fund_spp = lookup_id(&pool, "funds", "SPP").await?;
    let cat_spp_in = lookup_cat_id(&pool, "SPP", "UANG_SPP").await?;
    let cat_spp_out = lookup_cat_id(&pool, "SPP", "OPERASIONAL_UTILITAS").await?;

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-journals/opening-balance",
        Some("rep"),
        Some(json!({
            "entryDate": "2026-11-20",
            "description": "Saldo awal Nov",
            "lines": [
                { "accountId": coa_1101, "fundId": fund_spp, "debit": 1_000_000, "credit": 0 }
            ]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("rep"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-03",
            "cashAccountId": cash_id,
            "fundId": fund_spp,
            "categoryId": cat_spp_in,
            "amount": 500_000,
            "description": "SPP Desember"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, void_tx) = send_req(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("rep"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": cash_id,
            "fundId": fund_spp,
            "categoryId": cat_spp_in,
            "amount": 300_000,
            "description": "SPP duplikat"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let void_tx_id = void_tx["data"]["id"].as_str().ok_or("missing tx id")?;
    let (st, _) = send_req(
        &app,
        Method::POST,
        &format!("/finance-transactions/{void_tx_id}/void"),
        Some("rep"),
        Some(json!({ "voidReason": "Duplikat", "reversalDate": "2026-12-05" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("rep"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-12-08",
            "cashAccountId": cash_id,
            "fundId": fund_spp,
            "categoryId": cat_spp_out,
            "amount": 200_000,
            "description": "ATK",
            "approveImmediately": true
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, cb) = send_req(
        &app,
        Method::GET,
        &format!(
            "/finance-reports/cashbook?fromDate=2026-12-01&toDate=2026-12-31&cashAccountId={cash_id}"
        ),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "cb={cb}");
    assert_eq!(cb["data"]["openingBalance"], json!(1_000_000));
    assert_eq!(cb["data"]["totalDebit"], json!(800_000));
    assert_eq!(cb["data"]["totalCredit"], json!(500_000));
    assert_eq!(cb["data"]["endingBalance"], json!(1_300_000));
    let entries = cb["data"]["entries"].as_array().ok_or("entries array")?;
    assert_eq!(entries.len(), 4);
    assert_eq!(entries[3]["runningBalance"], json!(1_300_000));

    let (st, fcb) = send_req(
        &app,
        Method::GET,
        &format!(
            "/finance-reports/fund-cashbook?fromDate=2026-12-01&toDate=2026-12-31&fundId={fund_spp}"
        ),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "fcb={fcb}");
    assert_eq!(fcb["data"]["fund"]["code"], json!("SPP"));
    assert_eq!(fcb["data"]["openingBalance"], json!(1_000_000));
    assert_eq!(fcb["data"]["endingBalance"], json!(1_300_000));
    let breakdown = fcb["data"]["categoryBreakdown"]
        .as_array()
        .ok_or("breakdown array")?;
    assert_eq!(breakdown.len(), 2);
    assert_eq!(breakdown[0]["categoryCode"], json!("UANG_SPP"));
    assert_eq!(breakdown[0]["net"], json!(500_000));
    assert_eq!(breakdown[1]["categoryCode"], json!("OPERASIONAL_UTILITAS"));
    assert_eq!(breakdown[1]["net"], json!(-200_000));

    let (st, gl) = send_req(
        &app,
        Method::GET,
        &format!("/finance-reports/general-ledger?fromDate=2026-12-01&toDate=2026-12-31&accountId={coa_1209}"),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let gl_accounts = gl["data"]["accounts"].as_array().ok_or("accounts array")?;
    assert_eq!(gl_accounts.len(), 1);
    assert_eq!(gl_accounts[0]["accountCode"], json!("1209"));
    assert_eq!(gl_accounts[0]["endingBalance"], json!(0));
    assert_eq!(gl_accounts[0]["entries"].as_array().map(Vec::len), Some(0));

    let (st, tb) = send_req(
        &app,
        Method::GET,
        "/finance-reports/trial-balance?fromDate=2026-12-01&asOfDate=2026-12-31",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "tb={tb}");
    assert_eq!(tb["data"]["isBalanced"], json!(true));
    assert_eq!(tb["data"]["totalOpeningDebit"], json!(1_000_000));
    assert_eq!(tb["data"]["totalOpeningCredit"], json!(1_000_000));
    assert_eq!(tb["data"]["totalDebit"], tb["data"]["totalCredit"]);
    assert_eq!(tb["data"]["totalDebit"], json!(1_500_000));

    let (st_conflict, _) = send_req(
        &app,
        Method::GET,
        "/finance-reports/trial-balance?asOfDate=2026-12-31&toDate=2026-12-15",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st_conflict, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn isak35_activity_balance_sheet_and_cash_flow_reconcile_across_restrictions_and_reversals(
    pool: PgPool,
) -> TestResult {
    let actor = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let student_user = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let perms = &[
        "finance-reports.read",
        "finance-journals.manage",
        "finance-transactions.create",
        "finance-transactions.approve",
        "finance-transactions.void",
        "finance-fund-transfers.manage",
        "finance-bills.create",
        "finance-bills.adjust",
        "finance-payments.create",
        "finance-savings.transact",
    ];
    let state = build_state(
        pool.clone(),
        vec![("rep".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: Some(AcademicYearRef {
                id: ay_id,
                name: "2026/2027".to_owned(),
            }),
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(StubStudentLookup {
            fail: false,
            students: vec![StudentLookupRef {
                id: student_id,
                user_id: student_user,
                nis: "241010".to_owned(),
                nisn: "010".to_owned(),
                status: StudentStatusFilter::Active,
                grade_id: None,
                grade_name: Some("Kelas VII".to_owned()),
                full_name: Some("Budi".to_owned()),
            }],
            enrollments: Vec::new(),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: Vec::new(),
        }),
    )?;
    let app = build_router(state);

    let cash_id = lookup_id(&pool, "cash_accounts", "KAS_TUNAI").await?;
    let coa_1101 = lookup_id(&pool, "accounts", "1101").await?;
    let fund_spp = lookup_id(&pool, "funds", "SPP").await?;
    let fund_infaq = lookup_id(&pool, "funds", "INFAQ").await?;
    let cat_infaq_in = lookup_cat_id(&pool, "INFAQ", "PENERIMAAN_INFAQ").await?;
    let cat_spp_in = lookup_cat_id(&pool, "SPP", "UANG_SPP").await?;
    let cat_spp_out = lookup_cat_id(&pool, "SPP", "OPERASIONAL_UTILITAS").await?;
    let ft_spp = lookup_id(&pool, "fee_types", "SPP_BULANAN").await?;

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-journals/opening-balance",
        Some("rep"),
        Some(json!({
            "entryDate": "2026-11-15",
            "description": "Saldo awal Nov",
            "lines": [
                { "accountId": coa_1101, "fundId": fund_spp, "debit": 1_000_000, "credit": 0 },
                { "accountId": coa_1101, "fundId": fund_infaq, "debit": 500_000, "credit": 0 }
            ]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, bill_resp) = send_req(
        &app,
        Method::POST,
        "/finance-bills",
        Some("rep"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": student_user,
            "feeTypeId": ft_spp,
            "academicYearId": ay_id,
            "periodYear": 2026,
            "periodMonth": 12,
            "issueDate": "2026-12-01",
            "amount": 600_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let bill_id = bill_resp["data"]["id"].as_str().ok_or("bill id")?;
    let item_id = bill_resp["data"]["items"][0]["id"]
        .as_str()
        .ok_or("item id")?;

    let (st, _) = send_req(
        &app,
        Method::POST,
        &format!("/finance-bills/{bill_id}/adjust"),
        Some("rep"),
        Some(json!({
            "kind": "WAIVER",
            "itemId": item_id,
            "amount": 100_000,
            "reason": "Beasiswa",
            "adjustmentDate": "2026-12-02"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-payments",
        Some("rep"),
        Some(json!({
            "paymentDate": "2026-12-03",
            "payerUserId": student_user,
            "cashAccountId": cash_id,
            "paymentMethod": "CASH",
            "allocations": [{ "billId": bill_id, "billItemId": item_id, "amount": 500_000 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("rep"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": cash_id,
            "fundId": fund_infaq,
            "categoryId": cat_infaq_in,
            "amount": 300_000,
            "description": "Infaq terikat"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, void_inflow) = send_req(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("rep"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-12-04",
            "cashAccountId": cash_id,
            "fundId": fund_spp,
            "categoryId": cat_spp_in,
            "amount": 400_000,
            "description": "Salah catat"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let void_id = void_inflow["data"]["id"].as_str().ok_or("void id")?;
    let (st, _) = send_req(
        &app,
        Method::POST,
        &format!("/finance-transactions/{void_id}/void"),
        Some("rep"),
        Some(json!({ "voidReason": "Koreksi", "reversalDate": "2026-12-04" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("rep"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": "2026-12-05",
            "cashAccountId": cash_id,
            "fundId": fund_spp,
            "categoryId": cat_spp_out,
            "amount": 200_000,
            "description": "Beban operasional",
            "approveImmediately": true
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-fund-transfers",
        Some("rep"),
        Some(json!({
            "transferDate": "2026-12-06",
            "cashAccountId": cash_id,
            "fromFundId": fund_spp,
            "toFundId": fund_infaq,
            "amount": 250_000,
            "description": "Reklasifikasi dana"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-savings/deposit",
        Some("rep"),
        Some(json!({
            "userId": student_user,
            "cashAccountId": cash_id,
            "transactionDate": "2026-12-07",
            "amount": 120_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-savings/withdraw",
        Some("rep"),
        Some(json!({
            "userId": student_user,
            "cashAccountId": cash_id,
            "transactionDate": "2026-12-08",
            "amount": 20_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, act) = send_req(
        &app,
        Method::GET,
        "/finance-reports/activity?fromDate=2026-12-01&toDate=2026-12-31",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "act={act}");
    let ad = &act["data"];
    assert_eq!(
        ad["beginningNetAssets"],
        json!({ "unrestricted": 1_000_000, "restricted": 500_000, "total": 1_500_000 })
    );
    assert_eq!(
        ad["totalRevenue"],
        json!({ "unrestricted": 600_000, "restricted": 300_000, "total": 900_000 })
    );
    assert_eq!(
        ad["totalContraRevenue"],
        json!({ "unrestricted": 100_000, "restricted": 0, "total": 100_000 })
    );
    assert_eq!(
        ad["netRevenue"],
        json!({ "unrestricted": 500_000, "restricted": 300_000, "total": 800_000 })
    );
    assert_eq!(
        ad["totalExpense"],
        json!({ "unrestricted": 200_000, "restricted": 0, "total": 200_000 })
    );
    assert_eq!(
        ad["surplusDeficit"],
        json!({ "unrestricted": 300_000, "restricted": 300_000, "total": 600_000 })
    );
    assert_eq!(
        ad["netAssetReclassification"],
        json!({ "unrestricted": -250_000, "restricted": 250_000, "total": 0 })
    );
    assert_eq!(
        ad["endingNetAssets"],
        json!({ "unrestricted": 1_050_000, "restricted": 1_050_000, "total": 2_100_000 })
    );

    let (st, bs) = send_req(
        &app,
        Method::GET,
        "/finance-reports/balance-sheet?asOfDate=2026-12-31",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "bs={bs}");
    let bsd = &bs["data"];
    assert_eq!(bsd["isBalanced"], json!(true));
    assert_eq!(
        bsd["accumulatedSurplus"],
        json!({ "unrestricted": 300_000, "restricted": 300_000, "total": 600_000 })
    );
    assert_eq!(bsd["totals"]["netAssets"], ad["endingNetAssets"]);
    assert_eq!(
        bsd["totals"]["liabilities"],
        json!({ "unrestricted": 0, "restricted": 100_000, "total": 100_000 })
    );
    assert_eq!(
        bsd["totals"]["assets"],
        json!({ "unrestricted": 1_050_000, "restricted": 1_150_000, "total": 2_200_000 })
    );

    let (st, cf) = send_req(
        &app,
        Method::GET,
        "/finance-reports/cash-flow?fromDate=2026-12-01&toDate=2026-12-31",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "cf={cf}");
    let cfd = &cf["data"];
    assert_eq!(cfd["openingCash"], json!(1_500_000));
    assert_eq!(cfd["investingItems"], json!([]));
    assert_eq!(cfd["netInvesting"], json!(0));
    assert_eq!(cfd["netOperating"], json!(600_000));
    assert_eq!(cfd["netFinancing"], json!(100_000));
    assert_eq!(cfd["netAdjustments"], json!(0));
    assert_eq!(cfd["netCashChange"], json!(700_000));
    assert_eq!(cfd["endingCash"], json!(2_200_000));
    assert_eq!(cfd["isReconciled"], json!(true));

    let (st, cf_infaq) = send_req(
        &app,
        Method::GET,
        &format!(
            "/finance-reports/cash-flow?fromDate=2026-12-01&toDate=2026-12-31&fundId={fund_infaq}"
        ),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(cf_infaq["data"]["netAdjustments"], json!(250_000));
    assert_eq!(cf_infaq["data"]["endingCash"], json!(1_050_000));
    assert_eq!(cf_infaq["data"]["isReconciled"], json!(true));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn arrears_student_bills_savings_recap_and_savings_card_reports_work_end_to_end(
    pool: PgPool,
) -> TestResult {
    let actor = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let student_user = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let student_no_sav_user = Uuid::new_v4();
    let student_no_sav_id = Uuid::new_v4();
    let alumni_user = Uuid::new_v4();
    let alumni_id = Uuid::new_v4();
    let applicant_user = Uuid::new_v4();
    let applicant_app_id = Uuid::new_v4();
    let perms = &[
        "finance-reports.read",
        "finance-bills.create",
        "finance-bills.void",
        "finance-payments.create",
        "finance-payments.void",
        "finance-savings.transact",
        "finance-savings.void",
    ];
    let state = build_state(
        pool.clone(),
        vec![("rep".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: Some(AcademicYearRef {
                id: ay_id,
                name: "2026/2027".to_owned(),
            }),
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(StubStudentLookup {
            fail: false,
            students: vec![
                StudentLookupRef {
                    id: student_id,
                    user_id: student_user,
                    nis: "241001".to_owned(),
                    nisn: "001".to_owned(),
                    status: StudentStatusFilter::Active,
                    grade_id: None,
                    grade_name: Some("Kelas 7A".to_owned()),
                    full_name: Some("Santri Pertama".to_owned()),
                },
                StudentLookupRef {
                    id: student_no_sav_id,
                    user_id: student_no_sav_user,
                    nis: "241002".to_owned(),
                    nisn: "002".to_owned(),
                    status: StudentStatusFilter::Active,
                    grade_id: None,
                    grade_name: Some("Kelas 7B".to_owned()),
                    full_name: Some("Santri Tanpa Tabungan".to_owned()),
                },
                StudentLookupRef {
                    id: alumni_id,
                    user_id: alumni_user,
                    nis: "240009".to_owned(),
                    nisn: "009".to_owned(),
                    status: StudentStatusFilter::Graduated,
                    grade_id: None,
                    grade_name: Some("Kelas 9A".to_owned()),
                    full_name: Some("Alumni Tunggakan".to_owned()),
                },
            ],
            enrollments: Vec::new(),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: vec![AdmissionApplicationRef {
                id: applicant_app_id,
                user_id: applicant_user,
                registration_number: "PPDB-2026-0042".to_owned(),
                full_name: "Calon Santri PPDB".to_owned(),
                status: AdmissionStatusFilter::Accepted,
                wave_id: Uuid::new_v4(),
                wave_name: Some("Gelombang 1".to_owned()),
                target_grade_id: None,
            }],
        }),
    )?;
    let app = build_router(state);

    let cash_id = lookup_id(&pool, "cash_accounts", "KAS_TUNAI").await?;
    let ft_spp = lookup_id(&pool, "fee_types", "SPP_BULANAN").await?;
    let ft_ppdb = lookup_id(&pool, "fee_types", "PPDB_GEDUNG").await?;

    let (st, b_overdue) = send_req(
        &app,
        Method::POST,
        "/finance-bills",
        Some("rep"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": student_user,
            "feeTypeId": ft_spp,
            "academicYearId": ay_id,
            "periodYear": 2026,
            "periodMonth": 11,
            "issueDate": "2026-11-01",
            "dueDate": "2026-12-05",
            "amount": 150_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let b_overdue_id = b_overdue["data"]["id"].as_str().ok_or("b_overdue id")?;
    let item_overdue = b_overdue["data"]["items"][0]["id"]
        .as_str()
        .ok_or("item id")?;

    let (st, p1) = send_req(
        &app,
        Method::POST,
        "/finance-payments",
        Some("rep"),
        Some(json!({
            "paymentDate": "2026-12-06",
            "payerUserId": student_user,
            "cashAccountId": cash_id,
            "paymentMethod": "CASH",
            "allocations": [{ "billId": b_overdue_id, "billItemId": item_overdue, "amount": 50_000 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let _ = p1;

    let (st, p2) = send_req(
        &app,
        Method::POST,
        "/finance-payments",
        Some("rep"),
        Some(json!({
            "paymentDate": "2026-12-07",
            "payerUserId": student_user,
            "cashAccountId": cash_id,
            "paymentMethod": "CASH",
            "allocations": [{ "billId": b_overdue_id, "billItemId": item_overdue, "amount": 25_000 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let p2_id = p2["data"]["id"].as_str().ok_or("p2 id")?;
    let (st, _) = send_req(
        &app,
        Method::POST,
        &format!("/finance-payments/{p2_id}/void"),
        Some("rep"),
        Some(json!({ "voidReason": "Salah nominal" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let (st, b_void) = send_req(
        &app,
        Method::POST,
        "/finance-bills",
        Some("rep"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": student_user,
            "feeTypeId": ft_spp,
            "academicYearId": ay_id,
            "periodYear": 2026,
            "periodMonth": 12,
            "issueDate": "2026-12-01",
            "dueDate": "2026-12-20",
            "amount": 200_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let b_void_id = b_void["data"]["id"].as_str().ok_or("b_void id")?;
    let (st, _) = send_req(
        &app,
        Method::POST,
        &format!("/finance-bills/{b_void_id}/void"),
        Some("rep"),
        Some(json!({ "voidReason": "Batal tagih" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-bills",
        Some("rep"),
        Some(json!({
            "payerKind": "APPLICANT",
            "payerUserId": applicant_user,
            "feeTypeId": ft_ppdb,
            "academicYearId": ay_id,
            "issueDate": "2026-12-01",
            "amount": 900_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-bills",
        Some("rep"),
        Some(json!({
            "payerKind": "STUDENT",
            "payerUserId": alumni_user,
            "feeTypeId": ft_spp,
            "academicYearId": ay_id,
            "periodYear": 2026,
            "periodMonth": 11,
            "issueDate": "2026-11-01",
            "dueDate": "2026-12-01",
            "amount": 300_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, arr) = send_req(
        &app,
        Method::GET,
        "/finance-reports/arrears?asOfDate=2026-12-10",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "arr={arr}");
    assert_eq!(arr["data"]["totals"]["payerCount"], json!(3));
    assert_eq!(arr["data"]["totals"]["overdueAmount"], json!(400_000));
    assert_eq!(
        arr["data"]["totals"]["runningInstallmentRemaining"],
        json!(900_000)
    );
    assert_eq!(arr["data"]["totals"]["totalRemaining"], json!(1_300_000));

    let (st, arr_grad) = send_req(
        &app,
        Method::GET,
        "/finance-reports/arrears?asOfDate=2026-12-10&studentStatus=GRADUATED",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(arr_grad["data"]["totals"]["payerCount"], json!(1));
    assert_eq!(
        arr_grad["data"]["items"][0]["payerName"],
        json!("Alumni Tunggakan")
    );

    let (st, sb) = send_req(
        &app,
        Method::GET,
        &format!("/finance-reports/student-bills/{student_user}?asOfDate=2026-12-10"),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "sb={sb}");
    assert_eq!(sb["data"]["payerInfo"]["name"], json!("Santri Pertama"));
    assert_eq!(sb["data"]["summary"]["totalBilled"], json!(150_000));
    assert_eq!(sb["data"]["summary"]["totalPaid"], json!(50_000));
    assert_eq!(sb["data"]["summary"]["overdueAmount"], json!(100_000));
    assert_eq!(sb["data"]["summary"]["billCount"], json!(1));
    assert_eq!(sb["data"]["bills"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        sb["data"]["paymentsSummary"]["totalPostedAmount"],
        json!(50_000)
    );
    assert_eq!(sb["data"]["paymentsSummary"]["postedCount"], json!(1));
    assert_eq!(sb["data"]["paymentsSummary"]["voidedCount"], json!(1));

    let (st_404, _) = send_req(
        &app,
        Method::GET,
        &format!("/finance-reports/student-bills/{}", Uuid::new_v4()),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-savings/deposit",
        Some("rep"),
        Some(json!({
            "userId": student_user,
            "cashAccountId": cash_id,
            "transactionDate": "2026-12-02",
            "amount": 100_000,
            "isOpeningBalance": true
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let (st, dep_void) = send_req(
        &app,
        Method::POST,
        "/finance-savings/deposit",
        Some("rep"),
        Some(json!({
            "userId": student_user,
            "cashAccountId": cash_id,
            "transactionDate": "2026-12-03",
            "amount": 150_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let dep_void_id = dep_void["data"]["id"].as_str().ok_or("dep id")?;
    let (st, _) = send_req(
        &app,
        Method::POST,
        &format!("/finance-savings/transactions/{dep_void_id}/void"),
        Some("rep"),
        Some(json!({ "voidReason": "Batal setor" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-savings/withdraw",
        Some("rep"),
        Some(json!({
            "userId": student_user,
            "cashAccountId": cash_id,
            "transactionDate": "2026-12-08",
            "amount": 40_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, sr_early) = send_req(
        &app,
        Method::GET,
        "/finance-reports/savings-recap?asOfDate=2026-12-05",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        sr_early["data"]["totals"]["totalSavingsLiability"],
        json!(100_000)
    );

    let (st, sr) = send_req(
        &app,
        Method::GET,
        "/finance-reports/savings-recap?asOfDate=2026-12-10",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "sr={sr}");
    assert_eq!(sr["data"]["totals"]["accountCount"], json!(1));
    assert_eq!(sr["data"]["totals"]["totalDeposits"], json!(100_000));
    assert_eq!(sr["data"]["totals"]["totalWithdrawals"], json!(40_000));
    assert_eq!(sr["data"]["totals"]["totalSavingsLiability"], json!(60_000));

    let (st, sc) = send_req(
        &app,
        Method::GET,
        &format!("/finance-reports/savings-card/{student_user}?asOfDate=2026-12-10"),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "sc={sc}");
    assert_eq!(sc["data"]["studentName"], json!("Santri Pertama"));
    assert_eq!(sc["data"]["totalDeposits"], json!(100_000));
    assert_eq!(sc["data"]["totalWithdrawals"], json!(40_000));
    assert_eq!(sc["data"]["currentBalance"], json!(60_000));
    assert_eq!(sc["data"]["transactions"].as_array().map(Vec::len), Some(3));

    let (st, sc_empty) = send_req(
        &app,
        Method::GET,
        &format!("/finance-reports/savings-card/{student_no_sav_user}"),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(sc_empty["data"]["accountId"], Value::Null);
    assert_eq!(sc_empty["data"]["currentBalance"], json!(0));
    assert_eq!(
        sc_empty["data"]["transactions"].as_array().map(Vec::len),
        Some(0)
    );

    let (st_sc_404, _) = send_req(
        &app,
        Method::GET,
        &format!("/finance-reports/savings-card/{}", Uuid::new_v4()),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st_sc_404, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn dashboard_budget_absorption_and_payroll_recovery_routing(pool: PgPool) -> TestResult {
    let actor = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let today = today_jakarta(&jakarta_tz());
    let year = today.year();
    let start_date = format!("{year:04}-01-01");
    let end_date = format!("{year:04}-12-31");
    let tx_date_str = today.to_string();
    let target_month = format!("{year:04}-{:02}", today.month());

    let perms = &[
        "finance-dashboards.read",
        "finance-journals.manage",
        "finance-transactions.create",
        "finance-transactions.approve",
        "finance-budgets.manage",
        "finance-budgets.approve",
    ];
    let state = build_state(
        pool.clone(),
        vec![("admin".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: Some(AcademicYearRef {
                id: ay_id,
                name: format!("{year}/{}", year + 1),
            }),
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(StubStudentLookup {
            fail: false,
            students: Vec::new(),
            enrollments: Vec::new(),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: Vec::new(),
        }),
    )?;
    let app = build_router(state);

    let cash_id = lookup_id(&pool, "cash_accounts", "KAS_TUNAI").await?;
    let coa_1101 = lookup_id(&pool, "accounts", "1101").await?;
    let coa_4109 = lookup_id(&pool, "accounts", "4109").await?;
    let coa_5101 = lookup_id(&pool, "accounts", "5101").await?;
    let fund_spp = lookup_id(&pool, "funds", "SPP").await?;
    let cat_spp_out = lookup_cat_id(&pool, "SPP", "OPERASIONAL_UTILITAS").await?;
    let cat_salary = lookup_cat_id(&pool, "SPP", "GAJI_HONOR_PEGAWAI").await?;
    let cat_other_in = lookup_cat_id(&pool, "SPP", "PEMASUKAN_LAINNYA").await?;

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-journals/opening-balance",
        Some("admin"),
        Some(json!({
            "entryDate": start_date,
            "description": "Saldo awal",
            "lines": [{ "accountId": coa_1101, "fundId": fund_spp, "debit": 2_000_000, "credit": 0 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, plan) = send_req(
        &app,
        Method::POST,
        "/finance-budgets",
        Some("admin"),
        Some(json!({
            "academicYearId": ay_id,
            "name": "RAPBM Aktif",
            "startDate": start_date,
            "endDate": end_date,
            "lines": [
                { "fundId": fund_spp, "categoryId": cat_spp_out, "plannedAmount": 100_000 },
                { "fundId": fund_spp, "categoryId": cat_salary, "plannedAmount": 200_000 }
            ]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let plan_id = plan["data"]["id"].as_str().ok_or("plan id")?;
    let (st, _) = send_req(
        &app,
        Method::POST,
        &format!("/finance-budgets/{plan_id}/approve"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("admin"),
        Some(json!({
            "direction": "OUTFLOW",
            "transactionDate": tx_date_str,
            "cashAccountId": cash_id,
            "fundId": fund_spp,
            "categoryId": cat_spp_out,
            "amount": 150_000,
            "description": "Melebihi pagu",
            "approveImmediately": true,
            "confirmOverBudget": true
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let mut tx = pool.begin().await?;
    let _ = post_journal_tx(
        &mut tx,
        PostJournalInput {
            entry_date: today,
            entry_number: None,
            doc_prefix: Some(DocPrefix::Kk),
            description: "Gaji pegawai".to_owned(),
            source_type: JournalSourceType::PayrollImport,
            source_id: None,
            source_ref: Some("PAYROLL_RUN:run-out".to_owned()),
            created_by: actor,
            check_balances: BalanceCheckMode::Auto,
            lines: vec![
                PostJournalLineInput {
                    account_id: coa_5101,
                    fund_id: Some(fund_spp),
                    category_id: Some(cat_salary),
                    debit: 150_000,
                    credit: 0,
                    memo: None,
                },
                PostJournalLineInput {
                    account_id: coa_1101,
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
    let _ = post_journal_tx(
        &mut tx,
        PostJournalInput {
            entry_date: today,
            entry_number: None,
            doc_prefix: Some(DocPrefix::Km),
            description: "Pengembalian kelebihan gaji".to_owned(),
            source_type: JournalSourceType::PayrollImport,
            source_id: None,
            source_ref: Some("PAYROLL_RUN:run-in".to_owned()),
            created_by: actor,
            check_balances: BalanceCheckMode::None,
            lines: vec![
                PostJournalLineInput {
                    account_id: coa_1101,
                    fund_id: Some(fund_spp),
                    category_id: None,
                    debit: 25_000,
                    credit: 0,
                    memo: None,
                },
                PostJournalLineInput {
                    account_id: coa_4109,
                    fund_id: Some(fund_spp),
                    category_id: Some(cat_other_in),
                    debit: 0,
                    credit: 25_000,
                    memo: None,
                },
            ],
        },
    )
    .await?;
    tx.commit().await?;

    let (st, dash) = send_req(
        &app,
        Method::GET,
        &format!("/finance-dashboard?year={year}"),
        Some("admin"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "dash={dash}");
    assert_eq!(dash["data"]["activeBudgetAbsorptionPercent"], json!(100.0));
    assert_eq!(dash["data"]["overBudgetCategoriesCount"], json!(1));
    let series = dash["data"]["monthlySeries"]
        .as_array()
        .ok_or("series array")?;
    let point = series
        .iter()
        .find(|p| p["month"] == target_month)
        .ok_or("missing current month")?;
    assert_eq!(point["inflow"], json!(25_000));
    assert_eq!(point["outflow"], json!(300_000));
    assert_eq!(point["net"], json!(-275_000));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn cross_month_reversals_voided_reclassification_and_stage2_filters_fail_soft(
    pool: PgPool,
) -> TestResult {
    let actor = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let applicant_user = Uuid::new_v4();
    let student_user = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let perms = &[
        "finance-reports.read",
        "finance-journals.manage",
        "finance-transactions.create",
        "finance-transactions.void",
        "finance-fund-transfers.manage",
        "finance-bills.create",
        "finance-savings.transact",
    ];
    let state = build_state(
        pool.clone(),
        vec![("rep".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: Some(AcademicYearRef {
                id: ay_id,
                name: "2026/2027".to_owned(),
            }),
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(StubStudentLookup {
            fail: false,
            students: vec![StudentLookupRef {
                id: student_id,
                user_id: student_user,
                nis: "241077".to_owned(),
                nisn: "077".to_owned(),
                status: StudentStatusFilter::Active,
                grade_id: None,
                grade_name: Some("Kelas 8A".to_owned()),
                full_name: Some("Zaki".to_owned()),
            }],
            enrollments: Vec::new(),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: vec![AdmissionApplicationRef {
                id: Uuid::new_v4(),
                user_id: applicant_user,
                registration_number: "PPDB-2026-0077".to_owned(),
                full_name: "Calon FailSoft".to_owned(),
                status: AdmissionStatusFilter::Accepted,
                wave_id: Uuid::new_v4(),
                wave_name: Some("Gelombang 2".to_owned()),
                target_grade_id: None,
            }],
        }),
    )?;
    let app = build_router(state);

    let cash_id = lookup_id(&pool, "cash_accounts", "KAS_TUNAI").await?;
    let coa_1101 = lookup_id(&pool, "accounts", "1101").await?;
    let fund_spp = lookup_id(&pool, "funds", "SPP").await?;
    let fund_infaq = lookup_id(&pool, "funds", "INFAQ").await?;
    let cat_spp_in = lookup_cat_id(&pool, "SPP", "UANG_SPP").await?;
    let ft_ppdb = lookup_id(&pool, "fee_types", "PPDB_GEDUNG").await?;

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-journals/opening-balance",
        Some("rep"),
        Some(json!({
            "entryDate": "2026-11-01",
            "description": "Saldo awal",
            "lines": [{ "accountId": coa_1101, "fundId": fund_spp, "debit": 500_000, "credit": 0 }]
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, nov_in) = send_req(
        &app,
        Method::POST,
        "/finance-transactions",
        Some("rep"),
        Some(json!({
            "direction": "INFLOW",
            "transactionDate": "2026-11-20",
            "cashAccountId": cash_id,
            "fundId": fund_spp,
            "categoryId": cat_spp_in,
            "amount": 200_000,
            "description": "Inflow Nov batal Des"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let nov_id = nov_in["data"]["id"].as_str().ok_or("nov id")?;
    let (st, _) = send_req(
        &app,
        Method::POST,
        &format!("/finance-transactions/{nov_id}/void"),
        Some("rep"),
        Some(json!({ "voidReason": "Batal bulan depan", "reversalDate": "2026-12-05" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let (st, ft_resp) = send_req(
        &app,
        Method::POST,
        "/finance-fund-transfers",
        Some("rep"),
        Some(json!({
            "transferDate": "2026-12-10",
            "cashAccountId": cash_id,
            "fromFundId": fund_spp,
            "toFundId": fund_infaq,
            "amount": 100_000,
            "description": "Reklasifikasi batal"
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let ft_id = ft_resp["data"]["id"].as_str().ok_or("ft id")?;
    let (st, _) = send_req(
        &app,
        Method::POST,
        &format!("/finance-fund-transfers/{ft_id}/void"),
        Some("rep"),
        Some(json!({ "voidReason": "Salah pos", "reversalDate": "2026-12-11" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);

    let (st, nov_cb) = send_req(
        &app,
        Method::GET,
        "/finance-reports/cashbook?fromDate=2026-11-01&toDate=2026-11-30",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(nov_cb["data"]["endingBalance"], json!(700_000));

    let (st, dec_cb) = send_req(
        &app,
        Method::GET,
        "/finance-reports/cashbook?fromDate=2026-12-01&toDate=2026-12-31",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(dec_cb["data"]["openingBalance"], json!(700_000));
    assert_eq!(dec_cb["data"]["endingBalance"], json!(500_000));

    let (st, dec_act) = send_req(
        &app,
        Method::GET,
        "/finance-reports/activity?fromDate=2026-12-01&toDate=2026-12-31",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        dec_act["data"]["netAssetReclassification"],
        json!({ "unrestricted": 0, "restricted": 0, "total": 0 })
    );
    let (st, dec_bs) = send_req(
        &app,
        Method::GET,
        "/finance-reports/balance-sheet?asOfDate=2026-12-31",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(dec_bs["data"]["isBalanced"], json!(true));

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-bills",
        Some("rep"),
        Some(json!({
            "payerKind": "APPLICANT",
            "payerUserId": applicant_user,
            "feeTypeId": ft_ppdb,
            "academicYearId": ay_id,
            "issueDate": "2026-12-01",
            "amount": 450_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, _) = send_req(
        &app,
        Method::POST,
        "/finance-savings/deposit",
        Some("rep"),
        Some(json!({
            "userId": student_user,
            "cashAccountId": cash_id,
            "transactionDate": "2026-12-12",
            "amount": 80_000
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);

    let (st, sr_match) = send_req(
        &app,
        Method::GET,
        "/finance-reports/savings-recap?asOfDate=2026-12-31&search=Zaki&isActive=true",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(sr_match["data"]["totals"]["accountCount"], json!(1));
    let (st, sr_miss) = send_req(
        &app,
        Method::GET,
        "/finance-reports/savings-recap?asOfDate=2026-12-31&search=TidakAda",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(sr_miss["data"]["totals"]["accountCount"], json!(0));

    let (st_sc_bad, _) = send_req(
        &app,
        Method::GET,
        &format!(
            "/finance-reports/savings-card/{student_user}?fromDate=2026-12-20&toDate=2026-12-01"
        ),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st_sc_bad, StatusCode::BAD_REQUEST);

    let missing_id = Uuid::new_v4();
    for uri in [
        format!("/finance-reports/cashbook?cashAccountId={missing_id}"),
        format!("/finance-reports/fund-cashbook?fundId={missing_id}"),
        format!("/finance-reports/general-ledger?accountId={missing_id}"),
        format!("/finance-reports/trial-balance?fundId={missing_id}"),
        format!("/finance-reports/cash-flow?fundId={missing_id}"),
    ] {
        let (st_nf, _) = send_req(&app, Method::GET, &uri, Some("rep"), None).await?;
        assert_eq!(st_nf, StatusCode::NOT_FOUND, "uri={uri}");
    }

    let fail_adm_state = build_state(
        pool,
        vec![("rep".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: None,
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(StubStudentLookup {
            fail: false,
            students: Vec::new(),
            enrollments: Vec::new(),
        }),
        Arc::new(StubAdmissionLookup {
            fail: true,
            apps: Vec::new(),
        }),
    )?;
    let fail_adm_app = build_router(fail_adm_state);
    let (st, arr_fs) = send_req(
        &fail_adm_app,
        Method::GET,
        "/finance-reports/arrears?asOfDate=2026-12-15&payerKind=APPLICANT&search=FailSoft",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "arr_fs={arr_fs}");
    assert_eq!(arr_fs["data"]["totals"]["payerCount"], json!(1));
    assert_eq!(
        arr_fs["data"]["items"][0]["payerName"],
        json!("Calon FailSoft")
    );
    Ok(())
}

#[derive(Default)]
struct StudentLookupCounters {
    search_calls: AtomicUsize,
    by_user_calls: AtomicUsize,
    by_ids_calls: AtomicUsize,
    in_flight_by_user: AtomicUsize,
    max_in_flight_by_user: AtomicUsize,
}

impl StudentLookupCounters {
    fn reset(&self) {
        self.search_calls.store(0, Ordering::SeqCst);
        self.by_user_calls.store(0, Ordering::SeqCst);
        self.by_ids_calls.store(0, Ordering::SeqCst);
        self.in_flight_by_user.store(0, Ordering::SeqCst);
        self.max_in_flight_by_user.store(0, Ordering::SeqCst);
    }
}

struct CountingStudentLookup {
    fail_search: bool,
    fail_by_user: bool,
    fail_by_ids: bool,
    search_cap: Option<usize>,
    by_user_delay: Duration,
    students: Vec<StudentLookupRef>,
    counters: Arc<StudentLookupCounters>,
}

#[async_trait]
impl StudentLookupPort for CountingStudentLookup {
    async fn search_students(
        &self,
        query: &StudentSearchQuery,
    ) -> Result<Vec<StudentLookupRef>, AppError> {
        self.counters.search_calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_search {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        let needle = query.search.as_deref().map(str::to_ascii_lowercase);
        let mut rows: Vec<StudentLookupRef> = self
            .students
            .iter()
            .filter(|s| query.status.is_none_or(|st| s.status == st))
            .filter(|s| {
                needle.as_ref().is_none_or(|n| {
                    s.nis.to_ascii_lowercase().contains(n)
                        || s.full_name
                            .as_deref()
                            .unwrap_or_default()
                            .to_ascii_lowercase()
                            .contains(n)
                })
            })
            .cloned()
            .collect();
        if let Some(cap) = self.search_cap {
            rows.truncate(cap);
        }
        Ok(rows)
    }

    async fn list_students(
        &self,
        _query: &StudentSearchQuery,
        _page: NormalizedPagination,
    ) -> Result<Page<StudentLookupRef>, AppError> {
        Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
    }

    async fn find_student_id_by_user_id(&self, user_id: Uuid) -> Result<Option<Uuid>, AppError> {
        self.counters.by_user_calls.fetch_add(1, Ordering::SeqCst);
        let current = self
            .counters
            .in_flight_by_user
            .fetch_add(1, Ordering::SeqCst)
            + 1;
        let mut prev = self.counters.max_in_flight_by_user.load(Ordering::SeqCst);
        while current > prev {
            match self.counters.max_in_flight_by_user.compare_exchange_weak(
                prev,
                current,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => break,
                Err(actual) => prev = actual,
            }
        }
        if !self.by_user_delay.is_zero() {
            tokio::time::sleep(self.by_user_delay).await;
        }
        self.counters
            .in_flight_by_user
            .fetch_sub(1, Ordering::SeqCst);
        if self.fail_by_user {
            return Err(AppError::service_unavailable("UPSTREAM_UNREACHABLE"));
        }
        Ok(self
            .students
            .iter()
            .find(|s| s.user_id == user_id)
            .map(|s| s.id))
    }

    async fn list_by_ids(&self, ids: &[Uuid]) -> Result<Vec<StudentRef>, AppError> {
        self.counters.by_ids_calls.fetch_add(1, Ordering::SeqCst);
        if self.fail_by_ids {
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

#[sqlx::test(migrations = "./migrations")]
async fn arrears_and_savings_recap_short_circuit_student_outage_without_fallback_calls(
    pool: PgPool,
) -> TestResult {
    let actor = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let u1 = Uuid::new_v4();
    let s1 = Uuid::new_v4();
    let u2 = Uuid::new_v4();
    let s2 = Uuid::new_v4();
    let perms: &[&str] = &[
        "finance-reports.read",
        "finance-bills.create",
        "finance-savings.transact",
    ];
    let students = vec![
        StudentLookupRef {
            id: s1,
            user_id: u1,
            nis: "2410701".to_owned(),
            nisn: "0010701".to_owned(),
            status: StudentStatusFilter::Active,
            grade_id: None,
            grade_name: Some("Kelas 7".to_owned()),
            full_name: Some("Santri Satu".to_owned()),
        },
        StudentLookupRef {
            id: s2,
            user_id: u2,
            nis: "2410702".to_owned(),
            nisn: "0010702".to_owned(),
            status: StudentStatusFilter::Active,
            grade_id: None,
            grade_name: Some("Kelas 7".to_owned()),
            full_name: Some("Santri Dua".to_owned()),
        },
    ];
    let seed_state = build_state(
        pool.clone(),
        vec![("rep".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: None,
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(StubStudentLookup {
            fail: false,
            students: students.clone(),
            enrollments: Vec::new(),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: Vec::new(),
        }),
    )?;
    let seed_app = build_router(seed_state);
    let cash_id = lookup_id(&pool, "cash_accounts", "KAS_TUNAI").await?;
    let ft_spp = lookup_id(&pool, "fee_types", "SPP_BULANAN").await?;

    for uid in [u1, u2] {
        let (st, _) = send_req(
            &seed_app,
            Method::POST,
            "/finance-bills",
            Some("rep"),
            Some(json!({
                "payerKind": "STUDENT",
                "payerUserId": uid,
                "feeTypeId": ft_spp,
                "academicYearId": ay_id,
                "issueDate": "2026-12-01",
                "dueDate": "2026-12-10",
                "amount": 150_000
            })),
        )
        .await?;
        assert_eq!(st, StatusCode::CREATED);

        let (st, _) = send_req(
            &seed_app,
            Method::POST,
            "/finance-savings/deposit",
            Some("rep"),
            Some(json!({
                "userId": uid,
                "cashAccountId": cash_id,
                "transactionDate": "2026-12-05",
                "amount": 50_000
            })),
        )
        .await?;
        assert_eq!(st, StatusCode::CREATED);
    }

    let counters = Arc::new(StudentLookupCounters::default());
    let outage_state = build_state(
        pool,
        vec![("rep".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: None,
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(CountingStudentLookup {
            fail_search: true,
            fail_by_user: true,
            fail_by_ids: true,
            search_cap: None,
            by_user_delay: Duration::ZERO,
            students,
            counters: Arc::clone(&counters),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: Vec::new(),
        }),
    )?;
    let outage_app = build_router(outage_state);

    let (st, arr) = send_req(
        &outage_app,
        Method::GET,
        "/finance-reports/arrears?asOfDate=2026-12-15",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "arr={arr}");
    assert_eq!(arr["data"]["totals"]["payerCount"], json!(2));
    assert_eq!(counters.search_calls.load(Ordering::SeqCst), 1);
    assert_eq!(counters.by_ids_calls.load(Ordering::SeqCst), 0);
    assert_eq!(counters.by_user_calls.load(Ordering::SeqCst), 0);

    counters.reset();
    let (st, arr_status) = send_req(
        &outage_app,
        Method::GET,
        "/finance-reports/arrears?asOfDate=2026-12-15&studentStatus=ACTIVE",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "arr_status={arr_status}");
    assert_eq!(counters.search_calls.load(Ordering::SeqCst), 1);
    assert_eq!(counters.by_ids_calls.load(Ordering::SeqCst), 0);
    assert_eq!(counters.by_user_calls.load(Ordering::SeqCst), 0);

    counters.reset();
    let (st, sr) = send_req(
        &outage_app,
        Method::GET,
        "/finance-reports/savings-recap?asOfDate=2026-12-31",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "sr={sr}");
    assert_eq!(sr["data"]["totals"]["accountCount"], json!(2));
    assert_eq!(counters.search_calls.load(Ordering::SeqCst), 1);
    assert_eq!(counters.by_ids_calls.load(Ordering::SeqCst), 0);
    assert_eq!(counters.by_user_calls.load(Ordering::SeqCst), 0);

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn arrears_and_savings_recap_resolve_clamped_students_via_bounded_fallback_without_fabricating_status(
    pool: PgPool,
) -> TestResult {
    let actor = Uuid::new_v4();
    let ay_id = Uuid::new_v4();
    let perms: &[&str] = &[
        "finance-reports.read",
        "finance-bills.create",
        "finance-savings.transact",
    ];

    let mut students = Vec::with_capacity(25);
    for idx in 0..25_usize {
        let status = if idx == 1 {
            StudentStatusFilter::Graduated
        } else {
            StudentStatusFilter::Active
        };
        students.push(StudentLookupRef {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            nis: format!("24108{idx:02}"),
            nisn: format!("00108{idx:02}"),
            status,
            grade_id: None,
            grade_name: Some("Kelas 7".to_owned()),
            full_name: Some(format!("Santri Clamp {idx:02}")),
        });
    }

    let seed_state = build_state(
        pool.clone(),
        vec![("rep".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: None,
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(StubStudentLookup {
            fail: false,
            students: students.clone(),
            enrollments: Vec::new(),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: Vec::new(),
        }),
    )?;
    let seed_app = build_router(seed_state);
    let cash_id = lookup_id(&pool, "cash_accounts", "KAS_TUNAI").await?;
    let ft_spp = lookup_id(&pool, "fee_types", "SPP_BULANAN").await?;

    for stu in students.iter().take(2) {
        let (st, _) = send_req(
            &seed_app,
            Method::POST,
            "/finance-bills",
            Some("rep"),
            Some(json!({
                "payerKind": "STUDENT",
                "payerUserId": stu.user_id,
                "feeTypeId": ft_spp,
                "academicYearId": ay_id,
                "issueDate": "2026-12-01",
                "dueDate": "2026-12-10",
                "amount": 100_000
            })),
        )
        .await?;
        assert_eq!(st, StatusCode::CREATED);
    }

    for stu in &students {
        let (st, _) = send_req(
            &seed_app,
            Method::POST,
            "/finance-savings/deposit",
            Some("rep"),
            Some(json!({
                "userId": stu.user_id,
                "cashAccountId": cash_id,
                "transactionDate": "2026-12-05",
                "amount": 25_000
            })),
        )
        .await?;
        assert_eq!(st, StatusCode::CREATED);
    }

    let counters = Arc::new(StudentLookupCounters::default());
    let clamped_state = build_state(
        pool.clone(),
        vec![("rep".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: None,
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(CountingStudentLookup {
            fail_search: false,
            fail_by_user: false,
            fail_by_ids: false,
            search_cap: Some(1),
            by_user_delay: Duration::from_millis(15),
            students: students.clone(),
            counters: Arc::clone(&counters),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: Vec::new(),
        }),
    )?;
    let clamped_app = build_router(clamped_state);

    let (st, sr) = send_req(
        &clamped_app,
        Method::GET,
        "/finance-reports/savings-recap?asOfDate=2026-12-31",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "sr={sr}");
    assert_eq!(sr["data"]["totals"]["accountCount"], json!(25));
    let sr_items = sr["data"]["items"].as_array().ok_or("items array")?;
    assert_eq!(sr_items.len(), 25);
    for item in sr_items {
        assert!(item["studentName"].as_str().is_some(), "item={item}");
        assert!(item["nis"].as_str().is_some(), "item={item}");
    }
    assert_eq!(counters.search_calls.load(Ordering::SeqCst), 1);
    assert_eq!(counters.by_user_calls.load(Ordering::SeqCst), 24);
    assert_eq!(counters.by_ids_calls.load(Ordering::SeqCst), 1);
    let max_conc = counters.max_in_flight_by_user.load(Ordering::SeqCst);
    assert!(
        (2..=20).contains(&max_conc),
        "expected bounded concurrency in 2..=20, got {max_conc}"
    );

    counters.reset();
    let (st, arr) = send_req(
        &clamped_app,
        Method::GET,
        "/finance-reports/arrears?asOfDate=2026-12-15",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "arr={arr}");
    assert_eq!(arr["data"]["totals"]["payerCount"], json!(2));
    let arr_items = arr["data"]["items"].as_array().ok_or("arr items")?;
    let active_item = arr_items
        .iter()
        .find(|i| i["payerUserId"] == json!(students[0].user_id))
        .ok_or("active student item")?;
    assert_eq!(active_item["studentStatus"], json!("ACTIVE"));
    assert_eq!(active_item["gradeName"], json!("Kelas 7"));
    let grad_item = arr_items
        .iter()
        .find(|i| i["payerUserId"] == json!(students[1].user_id))
        .ok_or("graduated student item")?;
    assert_eq!(grad_item["payerName"], json!("Santri Clamp 01"));
    assert_eq!(grad_item["nis"], json!("2410801"));
    assert_eq!(grad_item["studentStatus"], json!(null));

    counters.reset();
    let (st, arr_active) = send_req(
        &clamped_app,
        Method::GET,
        "/finance-reports/arrears?asOfDate=2026-12-15&studentStatus=ACTIVE",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "arr_active={arr_active}");
    assert_eq!(arr_active["data"]["totals"]["payerCount"], json!(1));
    assert_eq!(
        arr_active["data"]["items"][0]["payerUserId"],
        json!(students[0].user_id)
    );

    let mid_outage_counters = Arc::new(StudentLookupCounters::default());
    let mid_outage_state = build_state(
        pool,
        vec![("rep".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: None,
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(CountingStudentLookup {
            fail_search: false,
            fail_by_user: true,
            fail_by_ids: false,
            search_cap: Some(1),
            by_user_delay: Duration::from_millis(5),
            students,
            counters: Arc::clone(&mid_outage_counters),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: Vec::new(),
        }),
    )?;
    let mid_outage_app = build_router(mid_outage_state);
    let (st, sr_mid) = send_req(
        &mid_outage_app,
        Method::GET,
        "/finance-reports/savings-recap?asOfDate=2026-12-31",
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK, "sr_mid={sr_mid}");
    assert_eq!(sr_mid["data"]["totals"]["accountCount"], json!(25));
    let by_user_mid = mid_outage_counters.by_user_calls.load(Ordering::SeqCst);
    assert!(
        (1..=20).contains(&by_user_mid),
        "expected chunk-1 short-circuit (1..=20 calls), got {by_user_mid}"
    );
    assert_eq!(mid_outage_counters.by_ids_calls.load(Ordering::SeqCst), 0);

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn savings_card_propagates_503_when_account_missing_and_stays_fail_soft_when_account_exists(
    pool: PgPool,
) -> TestResult {
    let actor = Uuid::new_v4();
    let existing_user = Uuid::new_v4();
    let existing_student_id = Uuid::new_v4();
    let missing_user = Uuid::new_v4();
    let perms: &[&str] = &["finance-reports.read", "finance-savings.transact"];

    let seed_state = build_state(
        pool.clone(),
        vec![("rep".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: None,
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(StubStudentLookup {
            fail: false,
            students: vec![StudentLookupRef {
                id: existing_student_id,
                user_id: existing_user,
                nis: "2410999".to_owned(),
                nisn: "0010999".to_owned(),
                status: StudentStatusFilter::Active,
                grade_id: None,
                grade_name: Some("Kelas 8".to_owned()),
                full_name: Some("Santri Tabungan".to_owned()),
            }],
            enrollments: Vec::new(),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: Vec::new(),
        }),
    )?;
    let seed_app = build_router(seed_state);
    let cash_id = lookup_id(&pool, "cash_accounts", "KAS_TUNAI").await?;

    let (st_dep, _) = send_req(
        &seed_app,
        Method::POST,
        "/finance-savings/deposit",
        Some("rep"),
        Some(json!({
            "userId": existing_user,
            "cashAccountId": cash_id,
            "transactionDate": "2026-12-10",
            "amount": 125_000
        })),
    )
    .await?;
    assert_eq!(st_dep, StatusCode::CREATED);

    let (st_not_found, _) = send_req(
        &seed_app,
        Method::GET,
        &format!("/finance-reports/savings-card/{missing_user}?asOfDate=2026-12-31"),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st_not_found, StatusCode::NOT_FOUND);

    let outage_state = build_state(
        pool,
        vec![("rep".to_owned(), identity_with(actor, perms))],
        Arc::new(StubAcademicLookup {
            fail: false,
            active_year: None,
            semesters: Vec::new(),
            classrooms: Vec::new(),
        }),
        Arc::new(StubStudentLookup {
            fail: true,
            students: Vec::new(),
            enrollments: Vec::new(),
        }),
        Arc::new(StubAdmissionLookup {
            fail: false,
            apps: Vec::new(),
        }),
    )?;
    let outage_app = build_router(outage_state);

    let (st_outage_missing, _) = send_req(
        &outage_app,
        Method::GET,
        &format!("/finance-reports/savings-card/{missing_user}?asOfDate=2026-12-31"),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(st_outage_missing, StatusCode::SERVICE_UNAVAILABLE);

    let (st_outage_existing, body_existing) = send_req(
        &outage_app,
        Method::GET,
        &format!("/finance-reports/savings-card/{existing_user}?asOfDate=2026-12-31"),
        Some("rep"),
        None,
    )
    .await?;
    assert_eq!(
        st_outage_existing,
        StatusCode::OK,
        "body_existing={body_existing}"
    );
    assert_eq!(body_existing["data"]["currentBalance"], json!(125_000));
    assert_eq!(
        body_existing["data"]["transactions"]
            .as_array()
            .map(Vec::len),
        Some(1)
    );
    Ok(())
}
