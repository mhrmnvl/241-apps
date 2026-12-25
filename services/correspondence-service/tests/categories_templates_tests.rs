use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{Method, Request, StatusCode};
use correspondence_service::clients::LookupOutcome;
use correspondence_service::clients::academic_lookup::{
    AcademicLookupPort, AcademicYearSummary, ClassroomDetail,
};
use correspondence_service::clients::employee_lookup::{EmployeeDirectoryRow, EmployeeLookupPort};
use correspondence_service::clients::identity_lookup::{
    IdentityLookupPort, PersonProfileRef, SchoolProfileRef,
};
use correspondence_service::clients::student_lookup::{StudentLookupPort, StudentRef};
use correspondence_service::modules::categories::{
    self, allocate_next_sequence, find_category_by_id,
};
use correspondence_service::modules::templates;
use correspondence_service::state::CorrespondenceState;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::{jakarta_tz, today_jakarta};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct FakeIdentityPort {
    actor_id: Uuid,
}

#[async_trait]
impl IdentityPort for FakeIdentityPort {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        let permissions = match access_token {
            "manage" => vec![
                "correspondence-categories.read".to_owned(),
                "correspondence-categories.manage".to_owned(),
            ],
            "read-categories" => vec!["correspondence-categories.read".to_owned()],
            "read-letters" => vec!["correspondence-letters.read".to_owned()],
            "no-perm" => Vec::new(),
            _ => return Ok(None),
        };
        Ok(Some(Identity {
            user_id: self.actor_id.to_string(),
            username: "tu@mts241.sch.id".to_owned(),
            session_id: "sess-cat-tpl".to_owned(),
            roles: Vec::new(),
            permissions,
        }))
    }
}

#[derive(Default)]
struct FakeAuditLog {
    entries: Mutex<Vec<AuditLogEntry>>,
}

impl FakeAuditLog {
    async fn actions(&self) -> Vec<(String, String)> {
        self.entries
            .lock()
            .await
            .iter()
            .map(|entry| (entry.action.clone(), entry.resource.clone()))
            .collect()
    }
}

#[async_trait]
impl AuditLogClient for FakeAuditLog {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        self.entries.lock().await.push(entry);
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
    async fn get_school_profile(&self) -> LookupOutcome<Option<SchoolProfileRef>> {
        LookupOutcome::ok(None)
    }

    async fn resolve_profiles(
        &self,
        _user_ids: &[Uuid],
    ) -> LookupOutcome<HashMap<Uuid, PersonProfileRef>> {
        LookupOutcome::ok(HashMap::new())
    }
}

struct StubAcademicLookup;

#[async_trait]
impl AcademicLookupPort for StubAcademicLookup {
    async fn get_active_academic_year(&self) -> LookupOutcome<Option<AcademicYearSummary>> {
        LookupOutcome::ok(None)
    }

    async fn list_classrooms(&self, _year: Uuid) -> LookupOutcome<Vec<ClassroomDetail>> {
        LookupOutcome::ok(Vec::new())
    }
}

struct StubEmployeeLookup;

#[async_trait]
impl EmployeeLookupPort for StubEmployeeLookup {
    async fn list_employees(&self) -> LookupOutcome<Vec<EmployeeDirectoryRow>> {
        LookupOutcome::ok(Vec::new())
    }
}

struct StubStudentLookup;

#[async_trait]
impl StudentLookupPort for StubStudentLookup {
    async fn list_active_students(&self) -> LookupOutcome<Vec<StudentRef>> {
        LookupOutcome::ok(Vec::new())
    }
}

struct TestHarness {
    actor_id: Uuid,
    app: Router,
    audit_log: Arc<FakeAuditLog>,
}

impl TestHarness {
    fn new(pool: PgPool) -> Self {
        let actor_id = Uuid::new_v4();
        let audit_log = Arc::new(FakeAuditLog::default());
        let state = CorrespondenceState {
            pool,
            tz: jakarta_tz(),
            provisioning_token: "test-prov".to_owned(),
            identity: Arc::new(FakeIdentityPort { actor_id }),
            audit_log: audit_log.clone(),
            storage: Arc::new(StubStorage),
            identity_lookup: Arc::new(StubIdentityLookup),
            academic_lookup: Arc::new(StubAcademicLookup),
            employee_lookup: Arc::new(StubEmployeeLookup),
            student_lookup: Arc::new(StubStudentLookup),
        };
        let app = categories::router()
            .merge(templates::router())
            .with_state(state);
        Self {
            actor_id,
            app,
            audit_log,
        }
    }
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"));
    let payload = if let Some(val) = body {
        req = req.header(CONTENT_TYPE, "application/json");
        Body::from(serde_json::to_vec(&val)?)
    } else {
        Body::empty()
    };
    let resp = app.clone().oneshot(req.body(payload)?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?;
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, json))
}

fn str_field<'a>(val: &'a Value, field: &str) -> Result<&'a str, Box<dyn std::error::Error>> {
    val.get(field)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string field {field}").into())
}

fn array_field<'a>(val: &'a Value, field: &str) -> Result<&'a [Value], Box<dyn std::error::Error>> {
    val.get(field)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("missing array field {field}").into())
}

async fn seeded_category_id(pool: &PgPool, code: &str) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM letter_categories WHERE code = $1 AND deleted_at IS NULL")
        .bind(code)
        .fetch_one(pool)
        .await
}

fn valid_decree_json() -> Value {
    json!({
        "headerTitle": "SURAT KEPUTUSAN KEPALA MADRASAH",
        "aboutTitle": "PEMBENTUKAN PANITIA UJIAN",
        "considering": ["Bahwa perlu dibentuk panitia ujian."],
        "recalling": ["Undang-Undang Sisdiknas."],
        "noticing": ["Hasil rapat dewan guru."],
        "decisions": [
            { "ordinal": "KESATU", "content": "Membentuk panitia ujian madrasah." }
        ],
        "copies": ["Arsip TU"]
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn list_categories_returns_12_seeded_ordered_with_year_counters(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let expected_year = i32::from(today_jakarta(&jakarta_tz()).year());

    let (forbidden, _) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/categories",
        "no-perm",
        None,
    )
    .await?;
    assert_eq!(forbidden, StatusCode::FORBIDDEN);

    let (bad_year, _) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/categories?year=1999",
        "read-categories",
        None,
    )
    .await?;
    assert_eq!(bad_year, StatusCode::BAD_REQUEST);

    let (status, body) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/categories",
        "read-letters",
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let items = array_field(&body, "data")?;
    assert_eq!(items.len(), 12);
    let codes: Vec<&str> = items
        .iter()
        .filter_map(|item| item.get("code").and_then(Value::as_str))
        .collect();
    assert_eq!(
        codes,
        vec![
            "SKep", "SKet", "SLeg", "SPOr", "SPem", "SPer", "BOS", "SPny", "SPnS", "SPrm", "STug",
            "SUnd",
        ]
    );
    assert_eq!(items[0]["defaultLayout"], "DECREE");
    assert_eq!(items[0]["sequenceYear"], expected_year);
    assert_eq!(items[0]["lastNumber"], 0);
    assert_eq!(items[0]["numberPattern"], Value::Null);

    let sket_id = seeded_category_id(&pool, "SKet").await?;
    let (set_status, _) = send_json(
        &h.app,
        Method::PUT,
        &format!("/correspondence/categories/{sket_id}/sequence"),
        "manage",
        Some(json!({ "year": 2025, "lastNumber": 14 })),
    )
    .await?;
    assert_eq!(set_status, StatusCode::OK);

    let (y2025_status, y2025_body) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/categories?year=2025",
        "read-categories",
        None,
    )
    .await?;
    assert_eq!(y2025_status, StatusCode::OK);
    let sket_2025 = array_field(&y2025_body, "data")?
        .iter()
        .find(|item| item["code"] == "SKet")
        .ok_or("missing SKet")?;
    assert_eq!(sket_2025["sequenceYear"], 2025);
    assert_eq!(sket_2025["lastNumber"], 14);

    let (patch_status, _) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/correspondence/categories/{sket_id}"),
        "manage",
        Some(json!({ "isActive": false })),
    )
    .await?;
    assert_eq!(patch_status, StatusCode::OK);

    let (_, active_only) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/categories",
        "read-categories",
        None,
    )
    .await?;
    assert_eq!(array_field(&active_only, "data")?.len(), 11);

    let (_, with_inactive) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/categories?includeInactive=true",
        "read-categories",
        None,
    )
    .await?;
    assert_eq!(array_field(&with_inactive, "data")?.len(), 12);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_category_enforces_active_code_uniqueness_and_allows_reuse_after_soft_delete(
    pool: PgPool,
) -> TestResult {
    let h = TestHarness::new(pool.clone());

    let (forbidden, _) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/categories",
        "read-categories",
        Some(json!({ "name": "Dispensasi", "code": "SDis" })),
    )
    .await?;
    assert_eq!(forbidden, StatusCode::FORBIDDEN);

    let (created_status, created) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/categories",
        "manage",
        Some(json!({
            "name": "  Dispensasi  ",
            "code": "  SDis  ",
            "numberPattern": "   ",
            "description": "  Surat dispensasi kegiatan  ",
            "sequencePadding": 4,
            "sortOrder": 20
        })),
    )
    .await?;
    assert_eq!(created_status, StatusCode::CREATED);
    let cat_id = Uuid::parse_str(str_field(&created["data"], "id")?)?;
    assert_eq!(created["data"]["name"], "Dispensasi");
    assert_eq!(created["data"]["code"], "SDis");
    assert_eq!(created["data"]["defaultLayout"], "FORMAL_LETTER");
    assert_eq!(created["data"]["numberPattern"], Value::Null);
    assert_eq!(created["data"]["description"], "Surat dispensasi kegiatan");
    assert_eq!(created["data"]["sequencePadding"], 4);
    assert_eq!(created["data"]["sortOrder"], 20);
    assert!(find_category_by_id(&pool, cat_id).await?.is_some());

    let (dup_status, dup_body) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/categories",
        "manage",
        Some(json!({ "name": "Duplikat", "code": "SDis" })),
    )
    .await?;
    assert_eq!(dup_status, StatusCode::CONFLICT);
    assert_eq!(dup_body["code"], "CATEGORY_CODE_EXISTS");

    let (patch_dup, patch_dup_body) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/correspondence/categories/{cat_id}"),
        "manage",
        Some(json!({ "code": "SKep" })),
    )
    .await?;
    assert_eq!(patch_dup, StatusCode::CONFLICT);
    assert_eq!(patch_dup_body["code"], "CATEGORY_CODE_EXISTS");

    let (patch_ok, patched) = send_json(
        &h.app,
        Method::PATCH,
        &format!("/correspondence/categories/{cat_id}"),
        "manage",
        Some(json!({
            "numberPattern": "{seq}/{code}/{year}",
            "description": "   "
        })),
    )
    .await?;
    assert_eq!(patch_ok, StatusCode::OK);
    assert_eq!(patched["data"]["numberPattern"], "{seq}/{code}/{year}");
    assert_eq!(patched["data"]["description"], Value::Null);

    let (del_status, _) = send_json(
        &h.app,
        Method::DELETE,
        &format!("/correspondence/categories/{cat_id}"),
        "manage",
        None,
    )
    .await?;
    assert_eq!(del_status, StatusCode::NO_CONTENT);
    assert!(find_category_by_id(&pool, cat_id).await?.is_none());

    let (del_again, _) = send_json(
        &h.app,
        Method::DELETE,
        &format!("/correspondence/categories/{cat_id}"),
        "manage",
        None,
    )
    .await?;
    assert_eq!(del_again, StatusCode::NOT_FOUND);

    let (recreated_status, recreated) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/categories",
        "manage",
        Some(json!({ "name": "Dispensasi Baru", "code": "SDis" })),
    )
    .await?;
    assert_eq!(recreated_status, StatusCode::CREATED);
    assert_ne!(str_field(&recreated["data"], "id")?, cat_id.to_string());
    assert_eq!(
        h.audit_log.actions().await,
        vec![
            (
                "correspondence-categories.create".to_owned(),
                "correspondence-categories".to_owned()
            ),
            (
                "correspondence-categories.update".to_owned(),
                "correspondence-categories".to_owned()
            ),
            (
                "correspondence-categories.delete".to_owned(),
                "correspondence-categories".to_owned()
            ),
            (
                "correspondence-categories.create".to_owned(),
                "correspondence-categories".to_owned()
            ),
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn set_sequence_rejects_value_below_max_used_sequence(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let category_id = seeded_category_id(&pool, "SPem").await?;

    sqlx::query(
        "INSERT INTO outgoing_letters (
            category_id, mode, status, layout_type, letter_year, sequence_number,
            letter_number, letter_date, city, subject, created_by_id
         ) VALUES (
            $1, 'RESERVED_ONLY', 'RESERVED', 'FORMAL_LETTER', 2026, 10,
            '010/PPI-MTs/SPem/XII/2026', DATE '2026-12-08', 'Bandung', '', $2
         )",
    )
    .bind(category_id)
    .bind(h.actor_id)
    .execute(&pool)
    .await?;

    let uri = format!("/correspondence/categories/{category_id}/sequence");
    let (below_status, below_body) = send_json(
        &h.app,
        Method::PUT,
        &uri,
        "manage",
        Some(json!({ "year": 2026, "lastNumber": 9 })),
    )
    .await?;
    assert_eq!(below_status, StatusCode::CONFLICT);
    assert_eq!(below_body["code"], "SEQUENCE_BELOW_USED");

    let (eq_status, eq_body) = send_json(
        &h.app,
        Method::PUT,
        &uri,
        "manage",
        Some(json!({ "year": 2026, "lastNumber": 10 })),
    )
    .await?;
    assert_eq!(eq_status, StatusCode::OK);
    assert_eq!(eq_body["data"]["categoryId"], category_id.to_string());
    assert_eq!(eq_body["data"]["year"], 2026);
    assert_eq!(eq_body["data"]["lastNumber"], 10);

    let (higher_status, higher_body) = send_json(
        &h.app,
        Method::PUT,
        &uri,
        "manage",
        Some(json!({ "year": 2026, "lastNumber": 25 })),
    )
    .await?;
    assert_eq!(higher_status, StatusCode::OK);
    assert_eq!(higher_body["data"]["lastNumber"], 25);

    let mut tx = pool.begin().await?;
    let next_26 = allocate_next_sequence(&mut tx, category_id, 2026).await?;
    let next_27 = allocate_next_sequence(&mut tx, category_id, 2026).await?;
    let fresh_year = allocate_next_sequence(&mut tx, category_id, 2027).await?;
    tx.commit().await?;
    assert_eq!(next_26, 26);
    assert_eq!(next_27, 27);
    assert_eq!(fresh_year, 1);

    let (bad_num, _) = send_json(
        &h.app,
        Method::PUT,
        &uri,
        "manage",
        Some(json!({ "year": 2026, "lastNumber": -1 })),
    )
    .await?;
    assert_eq!(bad_num, StatusCode::BAD_REQUEST);

    let (missing_cat, _) = send_json(
        &h.app,
        Method::PUT,
        &format!("/correspondence/categories/{}/sequence", Uuid::new_v4()),
        "manage",
        Some(json!({ "year": 2026, "lastNumber": 5 })),
    )
    .await?;
    assert_eq!(missing_cat, StatusCode::NOT_FOUND);

    assert_eq!(
        h.audit_log.actions().await,
        vec![
            (
                "correspondence-categories.set-sequence".to_owned(),
                "correspondence-categories".to_owned()
            ),
            (
                "correspondence-categories.set-sequence".to_owned(),
                "correspondence-categories".to_owned()
            ),
        ]
    );
    Ok(())
}

fn assert_sanitized_template_fields(
    data: &Value,
    actor_id: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let tpl_id = Uuid::parse_str(str_field(data, "id")?)?;
    let body_html = str_field(data, "bodyHtml")?;
    assert!(!body_html.contains("<style"));
    assert!(!body_html.contains("display:none"));
    assert!(!body_html.contains("onerror"));
    assert!(body_html.contains("rel=\"noopener noreferrer\""));
    let recipient_html = str_field(data, "defaultRecipientHtml")?;
    assert!(!recipient_html.contains("<script"));
    assert!(!recipient_html.contains("javascript:"));
    let appendix_html = str_field(data, "appendixHtml")?;
    assert!(!appendix_html.contains("<iframe"));
    assert_eq!(data["decreeSections"], Value::Null);
    assert_eq!(data["appendixTitle"], "Lampiran Satu");
    assert_eq!(data["createdById"], actor_id.to_string());
    Ok(tpl_id)
}

async fn assert_template_sanitization_and_null_decree(
    h: &TestHarness,
    pool: &PgPool,
    spem_id: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (status, created) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/templates",
        "manage",
        Some(json!({
            "categoryId": spem_id,
            "name": "Template Sanitasi",
            "layoutType": "FORMAL_LETTER",
            "defaultSubject": "Perihal Sanitasi",
            "defaultRecipientHtml": "<p>Yth.</p><script>alert(1)</script><a href=\"javascript:alert(1)\">x</a>",
            "bodyHtml": "<style>body{display:none}</style><p>Halo <a href=\"https://mts241.sch.id\">web</a><img src=\"https://mts241.sch.id/a.png\" onerror=\"alert(1)\"></p>",
            "decreeSections": valid_decree_json(),
            "hasAppendix": true,
            "appendixTitle": "  Lampiran Satu  ",
            "appendixHtml": "<p>Tabel</p><iframe src=\"https://evil.test\"></iframe>"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let tpl_id = assert_sanitized_template_fields(&created["data"], h.actor_id)?;

    sqlx::query("UPDATE letter_templates SET decree_sections = 'null'::jsonb WHERE id = $1")
        .bind(tpl_id)
        .execute(pool)
        .await?;
    let (get_status, fetched) = send_json(
        &h.app,
        Method::GET,
        &format!("/correspondence/templates/{tpl_id}"),
        "read-letters",
        None,
    )
    .await?;
    assert_eq!(get_status, StatusCode::OK);
    assert_eq!(fetched["data"]["decreeSections"], Value::Null);
    Ok(tpl_id)
}

async fn patch_template(
    h: &TestHarness,
    tpl_id: Uuid,
    body: Value,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(
        &h.app,
        Method::PATCH,
        &format!("/correspondence/templates/{tpl_id}"),
        "manage",
        Some(body),
    )
    .await
}

async fn assert_template_patch_decree_transitions(h: &TestHarness, tpl_id: Uuid) -> TestResult {
    let (bad_switch, bad_switch_body) =
        patch_template(h, tpl_id, json!({ "layoutType": "DECREE" })).await?;
    assert_eq!(bad_switch, StatusCode::BAD_REQUEST);
    assert_eq!(bad_switch_body["code"], "DECREE_SECTIONS_INVALID");

    let (ok_decree, decree_body) = patch_template(
        h,
        tpl_id,
        json!({
            "layoutType": "DECREE",
            "decreeSections": valid_decree_json(),
            "bodyHtml": "<p>Baru</p><script>bad()</script>",
            "appendixTitle": "   "
        }),
    )
    .await?;
    assert_eq!(ok_decree, StatusCode::OK);
    assert!(!str_field(&decree_body["data"], "bodyHtml")?.contains("<script"));
    assert_eq!(decree_body["data"]["appendixTitle"], Value::Null);
    assert_eq!(
        decree_body["data"]["decreeSections"]["headerTitle"],
        "SURAT KEPUTUSAN KEPALA MADRASAH"
    );

    let (clear_decree, clear_body) =
        patch_template(h, tpl_id, json!({ "decreeSections": null })).await?;
    assert_eq!(clear_decree, StatusCode::BAD_REQUEST);
    assert_eq!(clear_body["code"], "DECREE_SECTIONS_INVALID");

    let (back_formal, formal_body) =
        patch_template(h, tpl_id, json!({ "layoutType": "FORMAL_LETTER" })).await?;
    assert_eq!(back_formal, StatusCode::OK);
    assert_eq!(formal_body["data"]["decreeSections"], Value::Null);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn template_create_sanitizes_html_validates_decree_and_handles_jsonb_null(
    pool: PgPool,
) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let spem_id = seeded_category_id(&pool, "SPem").await?;
    let skep_id = seeded_category_id(&pool, "SKep").await?;

    let (list_status, list_body) = send_json(
        &h.app,
        Method::GET,
        "/correspondence/templates",
        "read-categories",
        None,
    )
    .await?;
    assert_eq!(list_status, StatusCode::OK);
    assert_eq!(array_field(&list_body, "data")?.len(), 4);

    let (missing_cat, _) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/templates",
        "manage",
        Some(json!({
            "categoryId": Uuid::new_v4(),
            "name": "Invalid Cat",
            "layoutType": "FORMAL_LETTER",
            "defaultSubject": "Perihal"
        })),
    )
    .await?;
    assert_eq!(missing_cat, StatusCode::NOT_FOUND);

    let (missing_decree, missing_decree_body) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/templates",
        "manage",
        Some(json!({
            "categoryId": skep_id,
            "name": "SK Tanpa Struktur",
            "layoutType": "DECREE",
            "defaultSubject": "SK"
        })),
    )
    .await?;
    assert_eq!(missing_decree, StatusCode::BAD_REQUEST);
    assert_eq!(missing_decree_body["code"], "DECREE_SECTIONS_INVALID");

    let (empty_decisions, empty_decisions_body) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/templates",
        "manage",
        Some(json!({
            "categoryId": skep_id,
            "name": "SK Tanpa Diktum",
            "layoutType": "DECREE",
            "defaultSubject": "SK",
            "decreeSections": {
                "headerTitle": "SK",
                "aboutTitle": "Tentang",
                "decisions": []
            }
        })),
    )
    .await?;
    assert_eq!(empty_decisions, StatusCode::BAD_REQUEST);
    assert_eq!(empty_decisions_body["code"], "DECREE_DECISION_REQUIRED");

    let tpl_id = assert_template_sanitization_and_null_decree(&h, &pool, spem_id).await?;
    assert_template_patch_decree_transitions(&h, tpl_id).await?;

    let (search_status, search_body) = send_json(
        &h.app,
        Method::GET,
        &format!("/correspondence/templates?categoryId={spem_id}&layoutType=FORMAL_LETTER&search=Sanitasi"),
        "read-letters",
        None,
    )
    .await?;
    assert_eq!(search_status, StatusCode::OK);
    assert_eq!(array_field(&search_body, "data")?.len(), 1);

    let (del_status, _) = send_json(
        &h.app,
        Method::DELETE,
        &format!("/correspondence/templates/{tpl_id}"),
        "manage",
        None,
    )
    .await?;
    assert_eq!(del_status, StatusCode::NO_CONTENT);

    let (after_del, _) = send_json(
        &h.app,
        Method::GET,
        &format!("/correspondence/templates/{tpl_id}"),
        "read-letters",
        None,
    )
    .await?;
    assert_eq!(after_del, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn duplicate_template_appends_salinan_and_truncates_to_150_chars(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let skep_id = seeded_category_id(&pool, "SKep").await?;
    let long_name = "A".repeat(150);

    let (created_status, created) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/templates",
        "manage",
        Some(json!({
            "categoryId": skep_id,
            "name": long_name,
            "layoutType": "DECREE",
            "entitySource": "EMPLOYEES_MULTI",
            "defaultSubject": "SK Panjang",
            "decreeSections": valid_decree_json(),
            "hasAppendix": true,
            "appendixTitle": "Lampiran",
            "appendixHtml": "<p>Isi</p>"
        })),
    )
    .await?;
    assert_eq!(created_status, StatusCode::CREATED);
    let source_id = str_field(&created["data"], "id")?.to_owned();

    let (dup_status, dup) = send_json(
        &h.app,
        Method::POST,
        &format!("/correspondence/templates/{source_id}/duplicate"),
        "manage",
        None,
    )
    .await?;
    assert_eq!(dup_status, StatusCode::CREATED);
    let dup_name = str_field(&dup["data"], "name")?;
    assert_ne!(str_field(&dup["data"], "id")?, source_id);
    assert!(dup_name.ends_with(" (Salinan)"));
    assert!(dup_name.chars().count() <= 150);
    assert_eq!(dup_name.chars().count(), 150);
    assert_eq!(dup["data"]["layoutType"], "DECREE");
    assert_eq!(dup["data"]["entitySource"], "EMPLOYEES_MULTI");
    assert_eq!(
        dup["data"]["decreeSections"]["headerTitle"],
        "SURAT KEPUTUSAN KEPALA MADRASAH"
    );
    assert_eq!(dup["data"]["createdById"], h.actor_id.to_string());

    let (del_cat, _) = send_json(
        &h.app,
        Method::DELETE,
        &format!("/correspondence/categories/{skep_id}"),
        "manage",
        None,
    )
    .await?;
    assert_eq!(del_cat, StatusCode::NO_CONTENT);

    let (dup_missing_cat, _) = send_json(
        &h.app,
        Method::POST,
        &format!("/correspondence/templates/{source_id}/duplicate"),
        "manage",
        None,
    )
    .await?;
    assert_eq!(dup_missing_cat, StatusCode::NOT_FOUND);

    let actions = h.audit_log.actions().await;
    assert!(actions.contains(&(
        "correspondence-templates.duplicate".to_owned(),
        "correspondence-templates".to_owned()
    )));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn set_sequence_concurrent_with_allocate_and_outgoing_insert_avoids_deadlock(
    pool: PgPool,
) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let category_id = seeded_category_id(&pool, "SPem").await?;
    let uri = format!("/correspondence/categories/{category_id}/sequence");

    let (init_status, _) = send_json(
        &h.app,
        Method::PUT,
        &uri,
        "manage",
        Some(json!({ "year": 2026, "lastNumber": 10 })),
    )
    .await?;
    assert_eq!(init_status, StatusCode::OK);

    let mut tx1 = pool.begin().await?;
    let allocated = allocate_next_sequence(&mut tx1, category_id, 2026).await?;
    assert_eq!(allocated, 11);

    let app_clone = h.app.clone();
    let uri_clone = uri.clone();
    let set_task = tokio::spawn(async move {
        send_json(
            &app_clone,
            Method::PUT,
            &uri_clone,
            "manage",
            Some(json!({ "year": 2026, "lastNumber": 10 })),
        )
        .await
        .map_err(|err| err.to_string())
    });

    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    sqlx::query(
        "INSERT INTO outgoing_letters (
            category_id, mode, status, layout_type, letter_year, sequence_number,
            letter_number, letter_date, city, subject, created_by_id
         ) VALUES (
            $1, 'RESERVED_ONLY', 'RESERVED', 'FORMAL_LETTER', 2026, $2,
            '011/PPI-MTs/SPem/XII/2026', DATE '2026-12-08', 'Bandung', '', $3
         )",
    )
    .bind(category_id)
    .bind(allocated)
    .bind(h.actor_id)
    .execute(&mut *tx1)
    .await?;
    tx1.commit().await?;

    let (status, body) = set_task.await??;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "SEQUENCE_BELOW_USED");
    let current_last: i32 = sqlx::query_scalar(
        "SELECT last_number FROM letter_sequence_counters WHERE category_id = $1 AND year = 2026",
    )
    .bind(category_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(current_last, 11);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_template_patch_preserves_layout_decree_invariant(pool: PgPool) -> TestResult {
    let h = TestHarness::new(pool.clone());
    let skep_id = seeded_category_id(&pool, "SKep").await?;
    let spem_id = seeded_category_id(&pool, "SPem").await?;

    let (created_status, created) = send_json(
        &h.app,
        Method::POST,
        "/correspondence/templates",
        "manage",
        Some(json!({
            "categoryId": skep_id,
            "name": "SK Konkuren",
            "layoutType": "DECREE",
            "defaultSubject": "SK Konkuren",
            "decreeSections": valid_decree_json()
        })),
    )
    .await?;
    assert_eq!(created_status, StatusCode::CREATED);
    let tpl_id = Uuid::parse_str(str_field(&created["data"], "id")?)?;

    let (missing_cat, _) =
        patch_template(&h, tpl_id, json!({ "categoryId": Uuid::new_v4() })).await?;
    assert_eq!(missing_cat, StatusCode::NOT_FOUND);

    let (moved_cat, _) = patch_template(&h, tpl_id, json!({ "categoryId": spem_id })).await?;
    assert_eq!(moved_cat, StatusCode::OK);

    let (res_a, res_b) = tokio::join!(
        patch_template(&h, tpl_id, json!({ "layoutType": "FORMAL_LETTER" })),
        patch_template(&h, tpl_id, json!({ "decreeSections": valid_decree_json() }))
    );
    assert_eq!(res_a?.0, StatusCode::OK);
    assert_eq!(res_b?.0, StatusCode::OK);

    let (layout_type, decree_sections): (String, Option<Value>) =
        sqlx::query_as("SELECT layout_type, decree_sections FROM letter_templates WHERE id = $1")
            .bind(tpl_id)
            .fetch_one(&pool)
            .await?;
    assert!(
        (layout_type == "FORMAL_LETTER" && decree_sections.is_none())
            || (layout_type == "DECREE" && decree_sections.is_some()),
        "invariant broken: layout_type={layout_type}, decree_sections={decree_sections:?}"
    );
    Ok(())
}
