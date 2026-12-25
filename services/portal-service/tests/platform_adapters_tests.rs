use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{Method, Request, StatusCode};
use axum::routing::post;
use jiff::Timestamp;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::auth::HasIdentityPort;
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::middleware::DEFAULT_BODY_LIMIT_BYTES;
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use utoipa::ToSchema;
use uuid::Uuid;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request as WiremockRequest, Respond, ResponseTemplate};

use platform_core::cache::TtlCache;
use platform_core::profiles::{NameProfile, ProfileBatchClient, ProfileLookup};
use portal_service::app::{build_router, build_router_with_routes};
use portal_service::clients::school_snapshot::{
    HttpSchoolSnapshot, SchoolAcademicSnapshot, SchoolEmployeeSnapshot, SchoolIdentitySnapshot,
    SchoolLiveSnapshotDto, SchoolSnapshot, SchoolSnapshotPort, SchoolStudentSnapshot,
};
use portal_service::config::PortalConfig;
use portal_service::shared::public_cache::PublicCache;
use portal_service::shared::upload::MAX_UPLOAD_BODY_BYTES;
use portal_service::state::{PortalState, S3PresignConfig};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TOKEN: &str = "synthetic-portal-provisioning-token-for-tests";

struct NoopIdentity;

#[async_trait]
impl IdentityPort for NoopIdentity {
    async fn resolve(&self, _access_token: &str) -> Result<Option<Identity>, AppError> {
        Ok(None)
    }
}

struct NoopAudit;

#[async_trait]
impl AuditLogClient for NoopAudit {
    async fn create(&self, _entry: AuditLogEntry) -> Result<(), AppError> {
        Ok(())
    }
}

struct NoopStorage;

#[async_trait]
impl ObjectStoragePort for NoopStorage {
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

struct BatchProfileResponder {
    chunk_sizes: Arc<Mutex<Vec<usize>>>,
    missing_id: Uuid,
}

impl Respond for BatchProfileResponder {
    fn respond(&self, request: &WiremockRequest) -> ResponseTemplate {
        let Ok(payload) = serde_json::from_slice::<Value>(&request.body) else {
            return ResponseTemplate::new(400);
        };
        let Some(ids) = payload.get("userIds").and_then(Value::as_array) else {
            return ResponseTemplate::new(400);
        };
        if let Ok(mut sizes) = self.chunk_sizes.lock() {
            sizes.push(ids.len());
        }
        let rows: Vec<Value> = ids
            .iter()
            .filter_map(Value::as_str)
            .filter(|raw| raw != &self.missing_id.to_string())
            .enumerate()
            .map(|(idx, uid)| {
                json!({
                    "userId": uid,
                    "username": format!("241{idx:04}"),
                    "isActive": true,
                    "name": format!("Pengguna {idx}"),
                    "gender": "MALE",
                    "nik": "3204000000000001",
                    "avatarStorageKey": null,
                    "birthPlace": "Bandung",
                    "birthDate": "1990-01-01",
                    "email": null,
                    "phone": null,
                    "religionName": null
                })
            })
            .collect();
        ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
    }
}

fn make_client(timeout: Duration) -> Result<ServiceClient, Box<dyn std::error::Error>> {
    Ok(ServiceClient::new(
        ServiceClient::build_http_client()?,
        TOKEN.to_owned(),
        timeout,
    ))
}

fn sample_identity_json() -> Value {
    json!({
        "name": "MTs Persis 241 Al-Ikhlash",
        "email": "info@mts241alikhlash.sch.id",
        "phone": "022-5940123",
        "nsm": "121232040241",
        "npsn": "20278241",
        "address": "Jl. Pesantren No. 241",
        "surname": "Al-Ikhlash",
        "status": "PRIVATE",
        "typeName": "MTs",
        "website": "https://mts241alikhlash.sch.id",
        "latitude": -7.123,
        "longitude": 107.456,
        "addressParts": {
            "street": "Pesantren No. 241",
            "rt": "01",
            "rw": "02",
            "village": "Cikancung",
            "district": "Cikancung",
            "city": "Kabupaten Bandung",
            "province": "Jawa Barat",
            "postalCode": "40396"
        },
        "socialMedias": [
            {
                "name": "Instagram",
                "baseUrl": "https://instagram.com/",
                "username": "mts241"
            }
        ]
    })
}

fn sample_academic_json() -> Value {
    let grade_id = Uuid::new_v4();
    let ext_id = Uuid::new_v4();
    json!({
        "academicYear": { "name": "2026/2027" },
        "curricula": ["Kurikulum Merdeka"],
        "primaryCurriculumName": "Kurikulum Merdeka",
        "classroomCount": 6,
        "classrooms": ["VII-A", "VII-B"],
        "subjectCount": 14,
        "grades": [{
            "id": grade_id,
            "name": "Kelas 7",
            "level": 7,
            "curriculumName": "Kurikulum Merdeka",
            "subjectGroups": [{
                "label": "Wajib",
                "subjects": [{ "code": "PAI", "name": "Pendidikan Agama Islam" }]
            }]
        }],
        "extracurriculars": [{
            "id": ext_id,
            "name": "Tahfidz",
            "description": "Program hafalan Al-Qur'an"
        }]
    })
}

fn sample_employee_json(leader_a: Uuid, leader_b: Uuid) -> Value {
    json!({
        "totalEmployees": 32,
        "teacherCount": 24,
        "staffCount": 8,
        "leadership": [
            { "userId": leader_a, "positionName": "Kepala Madrasah" },
            { "userId": leader_b, "positionName": "Wakamad Kurikulum" }
        ]
    })
}

fn sample_student_json() -> Value {
    json!({
        "activeStudentCount": 240,
        "graduatedStudentCount": 820
    })
}

async fn mount_get_data_mock(
    server: &MockServer,
    endpoint: &str,
    data: Value,
    expected_calls: u64,
    delay: Duration,
) {
    Mock::given(method("GET"))
        .and(path(endpoint))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(delay)
                .set_body_json(json!({ "data": data })),
        )
        .expect(expected_calls)
        .mount(server)
        .await;
}

async fn mount_all_snapshot_mocks(
    server: &MockServer,
    leader_a: Uuid,
    leader_b: Uuid,
    expected_calls: u64,
    delay: Duration,
) {
    let gets = [
        ("/school-units/profile", sample_identity_json()),
        ("/academic-public/summary", sample_academic_json()),
        (
            "/employees/public-summary",
            sample_employee_json(leader_a, leader_b),
        ),
        ("/students/public-summary", sample_student_json()),
    ];
    for (endpoint, data) in gets {
        mount_get_data_mock(server, endpoint, data, expected_calls, delay).await;
    }
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(delay)
                .set_body_json(json!({
                    "data": [{
                        "userId": leader_a,
                        "username": "19850101",
                        "name": "Ustadz Ahmad"
                    }]
                })),
        )
        .expect(expected_calls)
        .mount(server)
        .await;
}

#[tokio::test]
async fn ttl_cache_evicts_expires_and_clears() {
    let cache = TtlCache::new(Duration::from_secs(60), 2);
    cache.insert("a", 1_u8).await;
    tokio::time::sleep(Duration::from_millis(5)).await;
    cache.insert("b", 2_u8).await;
    tokio::time::sleep(Duration::from_millis(5)).await;
    cache.insert("c", 3_u8).await;
    assert_eq!(cache.get(&"a").await, None);
    assert_eq!(cache.get(&"b").await, Some(2));
    assert_eq!(cache.get(&"c").await, Some(3));

    let (hits, missing) = cache.get_many(&["b", "b", "z", "z"]).await;
    assert_eq!(hits.get("b"), Some(&2));
    assert_eq!(missing, vec!["z"]);

    cache.clear().await;
    assert_eq!(cache.get(&"b").await, None);

    let short = TtlCache::new(Duration::from_millis(20), 4);
    short.insert("x", 9_u8).await;
    tokio::time::sleep(Duration::from_millis(35)).await;
    assert_eq!(short.get(&"x").await, None);

    let max_ttl = TtlCache::new(Duration::MAX, 2);
    max_ttl.insert("m", 1_u8).await;
    assert_eq!(max_ttl.get(&"m").await, None);
}

async fn assert_profile_lookup_outage_503() -> TestResult {
    let fail_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&fail_server)
        .await;
    let failing = ProfileBatchClient::<NameProfile>::with_max_entries(
        make_client(Duration::from_secs(3))?,
        fail_server.uri(),
        Duration::from_secs(60),
        1_000,
    );
    let err = failing
        .find_by_user_ids(&[Uuid::new_v4()])
        .await
        .err()
        .ok_or("expected 503 error on outage")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn profile_lookup_chunks_over_200_caches_positive_and_negative_and_returns_503_on_outage()
-> TestResult {
    let server = MockServer::start().await;
    let ids: Vec<Uuid> = (0..205).map(|_| Uuid::new_v4()).collect();
    let missing_id = ids[204];
    let chunk_sizes = Arc::new(Mutex::new(Vec::new()));

    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(BatchProfileResponder {
            chunk_sizes: Arc::clone(&chunk_sizes),
            missing_id,
        })
        .expect(2)
        .mount(&server)
        .await;

    let adapter = ProfileBatchClient::<NameProfile>::with_max_entries(
        make_client(Duration::from_secs(3))?,
        server.uri(),
        Duration::from_secs(60),
        1_000,
    );

    assert!(adapter.find_by_user_ids(&[]).await?.is_empty());

    let mut req_with_dups = ids.clone();
    req_with_dups.push(ids[0]);
    let first = adapter.find_by_user_ids(&req_with_dups).await?;
    assert_eq!(first.len(), 204);
    assert!(!first.contains_key(&missing_id));
    let sample: &NameProfile = first.get(&ids[0]).ok_or("missing first profile")?;
    assert_eq!(sample.user_id, ids[0]);
    assert_ne!(sample.username, "");
    assert_ne!(sample.name, "");

    let second = adapter.find_by_user_ids(&ids).await?;
    assert_eq!(second, first);
    assert!(adapter.find_by_user_ids(&[missing_id]).await?.is_empty());

    let recorded = chunk_sizes.lock().map_err(|_| "mutex poisoned")?.clone();
    assert_eq!(recorded, vec![200, 5]);
    assert_profile_lookup_outage_503().await
}

fn assert_snapshot_slices_populated(snap: &SchoolSnapshot) -> TestResult {
    let identity: &SchoolIdentitySnapshot = snap.identity.as_ref().ok_or("missing identity")?;
    assert_eq!(identity.name, "MTs Persis 241 Al-Ikhlash");
    assert_eq!(
        identity
            .address_parts
            .as_ref()
            .map(|p| p.postal_code.as_str()),
        Some("40396")
    );
    assert_eq!(identity.social_medias.len(), 1);

    let academic: &SchoolAcademicSnapshot = snap.academic.as_ref().ok_or("missing academic")?;
    assert_eq!(academic.classroom_count, 6);
    assert_eq!(academic.grades.len(), 1);
    assert_eq!(academic.grades[0].subject_groups[0].subjects.len(), 1);

    let employee: &SchoolEmployeeSnapshot = snap.employee.as_ref().ok_or("missing employee")?;
    assert_eq!(employee.total_employees, 32);
    assert_eq!(employee.leadership.len(), 2);
    assert_eq!(employee.leadership[0].name.as_deref(), Some("Ustadz Ahmad"));
    assert_eq!(employee.leadership[1].name, None);

    let student: &SchoolStudentSnapshot = snap.student.as_ref().ok_or("missing student")?;
    assert_eq!(student.active_student_count, 240);
    assert_eq!(student.graduated_student_count, 820);
    Ok(())
}

#[tokio::test]
async fn school_snapshot_aggregates_four_upstreams_and_enriches_employee_leadership() -> TestResult
{
    let server = MockServer::start().await;
    let leader_a = Uuid::new_v4();
    let leader_b = Uuid::new_v4();
    mount_all_snapshot_mocks(&server, leader_a, leader_b, 1, Duration::ZERO).await;

    let client = make_client(Duration::from_secs(3))?;
    let profiles: Arc<dyn ProfileLookup<NameProfile>> =
        Arc::new(ProfileBatchClient::<NameProfile>::with_max_entries(
            client.clone(),
            server.uri(),
            Duration::from_secs(60),
            1_000,
        ));
    let snapshot_port = HttpSchoolSnapshot::new(
        client,
        server.uri(),
        Some(server.uri()),
        Some(server.uri()),
        Some(server.uri()),
        profiles,
        Duration::from_secs(300),
    );

    let before = Timestamp::now();
    let snap: SchoolSnapshot = snapshot_port.get_snapshot().await;
    let after = Timestamp::now();
    assert!(snap.synced_at >= before && snap.synced_at <= after);
    assert_snapshot_slices_populated(&snap)?;

    let dto: SchoolLiveSnapshotDto = snap.clone();
    let encoded = serde_json::to_value(&dto)?;
    assert!(encoded.get("syncedAt").is_some());
    assert!(encoded["employee"]["leadership"][0]["positionName"].is_string());
    let _schema = <SchoolLiveSnapshotDto as ToSchema>::name();
    assert_eq!(snapshot_port.get_snapshot().await, snap);
    Ok(())
}

async fn mount_ok_then_500(server: &MockServer, endpoint: &str, data: Value) {
    Mock::given(method("GET"))
        .and(path(endpoint))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
        .up_to_n_times(1)
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(endpoint))
        .respond_with(ResponseTemplate::new(500))
        .mount(server)
        .await;
}

async fn mount_stale_recovery_mocks(server: &MockServer, leader_a: Uuid, leader_b: Uuid) {
    mount_get_data_mock(
        server,
        "/school-units/profile",
        sample_identity_json(),
        2,
        Duration::ZERO,
    )
    .await;
    mount_ok_then_500(server, "/academic-public/summary", sample_academic_json()).await;
    mount_ok_then_500(
        server,
        "/employees/public-summary",
        sample_employee_json(leader_a, leader_b),
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "userId": leader_a, "username": "19850101", "name": "Ustadz Ahmad" }]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/students/public-summary"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(server)
        .await;
}

fn assert_stale_snapshot_values(
    first: &SchoolSnapshot,
    cached_hit: &SchoolSnapshot,
    degraded: &SchoolSnapshot,
) {
    assert!(first.identity.is_some());
    assert!(first.academic.is_some());
    assert!(first.employee.is_some());
    assert_eq!(first.student, None);
    assert_eq!(cached_hit, first);
    assert!(degraded.identity.is_some());
    assert_eq!(degraded.academic, first.academic);
    assert_eq!(degraded.employee, first.employee);
    assert_eq!(degraded.student, None);
}

async fn assert_stale_if_error_recovery_and_employee_profile_fallback() -> TestResult {
    let server = MockServer::start().await;
    mount_stale_recovery_mocks(&server, Uuid::new_v4(), Uuid::new_v4()).await;

    let client = make_client(Duration::from_secs(3))?;
    let profiles: Arc<dyn ProfileLookup<NameProfile>> =
        Arc::new(ProfileBatchClient::<NameProfile>::with_max_entries(
            client.clone(),
            server.uri(),
            Duration::from_secs(60),
            1_000,
        ));
    let snapshot_port = HttpSchoolSnapshot::new(
        client,
        server.uri(),
        Some(server.uri()),
        Some(server.uri()),
        None,
        profiles,
        Duration::from_millis(35),
    );

    let first = snapshot_port.get_snapshot().await;
    let cached_hit = snapshot_port.get_snapshot().await;
    tokio::time::sleep(Duration::from_millis(55)).await;
    let degraded = snapshot_port.get_snapshot().await;
    assert_stale_snapshot_values(&first, &cached_hit, &degraded);
    Ok(())
}

async fn mount_profile_ok_then_500(server: &MockServer, leader_a: Uuid) {
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "userId": leader_a, "username": "19850101", "name": "Ustadz Ahmad" }]
        })))
        .up_to_n_times(1)
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(500))
        .mount(server)
        .await;
}

async fn assert_stale_employee_preserved_on_profile_batch_outage() -> TestResult {
    let server = MockServer::start().await;
    let leader_a = Uuid::new_v4();
    let leader_b = Uuid::new_v4();
    mount_get_data_mock(
        &server,
        "/school-units/profile",
        Value::Null,
        2,
        Duration::ZERO,
    )
    .await;
    mount_get_data_mock(
        &server,
        "/employees/public-summary",
        sample_employee_json(leader_a, leader_b),
        2,
        Duration::ZERO,
    )
    .await;
    mount_profile_ok_then_500(&server, leader_a).await;

    let client = make_client(Duration::from_secs(3))?;
    let profiles: Arc<dyn ProfileLookup<NameProfile>> =
        Arc::new(ProfileBatchClient::<NameProfile>::with_max_entries(
            client.clone(),
            server.uri(),
            Duration::ZERO,
            1_000,
        ));
    let snapshot_port = HttpSchoolSnapshot::new(
        client,
        server.uri(),
        None,
        Some(server.uri()),
        None,
        profiles,
        Duration::from_millis(20),
    );
    let first = snapshot_port.get_snapshot().await;
    tokio::time::sleep(Duration::from_millis(35)).await;
    let second = snapshot_port.get_snapshot().await;
    assert_eq!(second.employee, first.employee);
    assert_eq!(
        second
            .employee
            .as_ref()
            .and_then(|h| h.leadership[0].name.as_deref()),
        Some("Ustadz Ahmad")
    );
    Ok(())
}

async fn assert_stale_expiry_drops_to_null() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/school-units/profile"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/students/public-summary"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": sample_student_json() })),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/students/public-summary"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;

    let client = make_client(Duration::from_secs(3))?;
    let profiles: Arc<dyn ProfileLookup<NameProfile>> =
        Arc::new(ProfileBatchClient::<NameProfile>::with_max_entries(
            client.clone(),
            server.uri(),
            Duration::from_secs(60),
            1_000,
        ));
    let snapshot_port = HttpSchoolSnapshot::new(
        client,
        server.uri(),
        None,
        None,
        Some(server.uri()),
        profiles,
        Duration::from_millis(30),
    )
    .with_stale_ttl(Duration::from_millis(250));

    let first = snapshot_port.get_snapshot().await;
    assert!(first.student.is_some());

    tokio::time::sleep(Duration::from_millis(50)).await;
    let within_stale = snapshot_port.get_snapshot().await;
    assert_eq!(within_stale.student, first.student);

    tokio::time::sleep(Duration::from_millis(230)).await;
    let expired_stale = snapshot_port.get_snapshot().await;
    assert_eq!(expired_stale.student, None);
    Ok(())
}

#[tokio::test]
async fn school_snapshot_degrades_unconfigured_to_null_and_uses_stale_if_error_on_outage()
-> TestResult {
    assert_stale_if_error_recovery_and_employee_profile_fallback().await?;
    assert_stale_employee_preserved_on_profile_batch_outage().await?;
    assert_stale_expiry_drops_to_null().await?;

    let employee_fail_server = MockServer::start().await;
    let (leader_a, leader_b) = (Uuid::new_v4(), Uuid::new_v4());
    Mock::given(method("GET"))
        .and(path("/school-units/profile"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&employee_fail_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/employees/public-summary"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": sample_employee_json(leader_a, leader_b) })),
        )
        .mount(&employee_fail_server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&employee_fail_server)
        .await;

    let client = make_client(Duration::from_secs(3))?;
    let profiles: Arc<dyn ProfileLookup<NameProfile>> =
        Arc::new(ProfileBatchClient::<NameProfile>::with_max_entries(
            client.clone(),
            employee_fail_server.uri(),
            Duration::from_secs(60),
            1_000,
        ));
    let snapshot_port = HttpSchoolSnapshot::new(
        client,
        employee_fail_server.uri(),
        None,
        Some(employee_fail_server.uri()),
        Some("   ".to_owned()),
        profiles,
        Duration::from_millis(10),
    )
    .with_stale_ttl(Duration::from_millis(40));

    let fresh_only = snapshot_port.get_snapshot().await;
    assert_eq!(fresh_only.identity, None);
    assert_eq!(fresh_only.academic, None);
    assert_eq!(fresh_only.student, None);
    let employee = fresh_only
        .employee
        .ok_or("expected degraded employee slice")?;
    assert_eq!(employee.total_employees, 32);
    assert!(employee.leadership.iter().all(|m| m.name.is_none()));
    Ok(())
}

#[tokio::test]
async fn school_snapshot_coalesces_concurrent_inflight_requests() -> TestResult {
    let server = MockServer::start().await;
    let leader_a = Uuid::new_v4();
    let leader_b = Uuid::new_v4();
    mount_all_snapshot_mocks(&server, leader_a, leader_b, 1, Duration::from_millis(50)).await;

    let client = make_client(Duration::from_secs(3))?;
    let profiles: Arc<dyn ProfileLookup<NameProfile>> =
        Arc::new(ProfileBatchClient::<NameProfile>::with_max_entries(
            client.clone(),
            server.uri(),
            Duration::from_secs(60),
            1_000,
        ));
    let snapshot_port = Arc::new(HttpSchoolSnapshot::new(
        client,
        server.uri(),
        Some(server.uri()),
        Some(server.uri()),
        Some(server.uri()),
        profiles,
        Duration::from_secs(300),
    ));

    let mut handles = Vec::with_capacity(5);
    for _ in 0..5 {
        let port = Arc::clone(&snapshot_port);
        handles.push(tokio::spawn(async move { port.get_snapshot().await }));
    }
    let mut results = Vec::with_capacity(5);
    for handle in handles {
        results.push(handle.await?);
    }
    for item in &results[1..] {
        assert_eq!(item, &results[0]);
    }
    assert!(results[0].identity.is_some());
    assert!(results[0].academic.is_some());
    assert!(results[0].employee.is_some());
    assert!(results[0].student.is_some());
    Ok(())
}

fn build_test_state(pool: PgPool) -> Result<PortalState, Box<dyn std::error::Error>> {
    let env = HashMap::from([
        (
            "DATABASE_URL",
            "postgresql://u:p@localhost:5432/portal".to_owned(),
        ),
        ("IDENTITY_SERVICE_URL", "http://127.0.0.1:4100".to_owned()),
        ("PROVISIONING_SERVICE_TOKEN", TOKEN.to_owned()),
        ("S3_ENDPOINT", "http://127.0.0.1:9000".to_owned()),
        ("S3_BUCKET", "portal".to_owned()),
        ("S3_ACCESS_KEY_ID", "ak".to_owned()),
        ("S3_SECRET_ACCESS_KEY", "sk".to_owned()),
    ]);
    let cfg = PortalConfig::from_env_with(|k| env.get(k).cloned())?;
    let client = make_client(Duration::from_secs(3))?;
    let profile_lookup: Arc<dyn ProfileLookup<NameProfile>> =
        Arc::new(ProfileBatchClient::<NameProfile>::with_max_entries(
            client.clone(),
            cfg.platform.identity_service_url.clone(),
            cfg.profile_lookup_cache_ttl,
            cfg.profile_lookup_cache_max_entries,
        ));
    let school_snapshot: Arc<dyn SchoolSnapshotPort> = Arc::new(HttpSchoolSnapshot::new(
        client,
        cfg.platform.identity_service_url.clone(),
        cfg.academic_service_url.clone(),
        cfg.employee_service_url.clone(),
        cfg.student_service_url.clone(),
        Arc::clone(&profile_lookup),
        cfg.school_snapshot_cache_ttl,
    ));
    Ok(PortalState {
        pool,
        tz: jakarta_tz(),
        identity: Arc::new(NoopIdentity),
        audit_log: Arc::new(NoopAudit),
        storage: Arc::new(NoopStorage),
        s3_presign_cfg: S3PresignConfig::from_portal_config(&cfg),
        profile_lookup,
        school_snapshot,
        public_cache: PublicCache::new(cfg.portal_public_cache_ttl, 512),
        portal_base_url: cfg.portal_base_url,
        portal_dist_path: cfg.portal_dist_path,
        cache_html: cfg.portal_cache_html,
    })
}

async fn echo_bytes(body: Bytes) -> StatusCode {
    let _ = body.len();
    StatusCode::OK
}

async fn send_probe_bytes(
    app: &Router,
    uri: &str,
    content_type: &str,
    payload: Vec<u8>,
) -> Result<StatusCode, Box<dyn std::error::Error>> {
    let resp = app
        .clone()
        .oneshot(
            Request::post(uri)
                .header(CONTENT_TYPE, content_type)
                .header(CONTENT_LENGTH, payload.len())
                .body(Body::from(payload))?,
        )
        .await?;
    Ok(resp.status())
}

async fn assert_tiered_body_limits(state: PortalState) -> TestResult {
    let json_routes = Router::new().route("/_probe/json", post(echo_bytes));
    let upload_routes = Router::new().route("/_probe/upload", post(echo_bytes));
    let tiered_app = build_router_with_routes(state, json_routes, upload_routes);

    assert_eq!(
        send_probe_bytes(
            &tiered_app,
            "/_probe/json",
            "application/json",
            br#"{"ok":true}"#.to_vec(),
        )
        .await?,
        StatusCode::OK
    );
    assert_eq!(
        send_probe_bytes(
            &tiered_app,
            "/_probe/json",
            "application/json",
            vec![b'x'; DEFAULT_BODY_LIMIT_BYTES + 128],
        )
        .await?,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    assert_eq!(
        send_probe_bytes(
            &tiered_app,
            "/_probe/upload",
            "application/octet-stream",
            vec![b'u'; 3 * 1024 * 1024],
        )
        .await?,
        StatusCode::OK
    );
    assert_eq!(
        send_probe_bytes(
            &tiered_app,
            "/_probe/upload",
            "application/octet-stream",
            vec![b'u'; MAX_UPLOAD_BODY_BYTES + 128],
        )
        .await?,
        StatusCode::PAYLOAD_TOO_LARGE
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn router_health_endpoint_works_and_json_body_limit_enforced(pool: PgPool) -> TestResult {
    let state = build_test_state(pool)?;
    let _cloned = state.clone();
    let _id_port = state.identity_port();

    let app = build_router(state.clone());
    let health_resp = app
        .clone()
        .oneshot(Request::get("/health").body(Body::empty())?)
        .await?;
    assert_eq!(health_resp.status(), StatusCode::OK);
    assert!(health_resp.headers().contains_key("x-request-id"));
    let body_bytes = to_bytes(health_resp.into_body(), 64 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(parsed["status"], "ok");
    assert_eq!(parsed["info"]["database"]["status"], "up");

    let oversized_health = vec![b'a'; DEFAULT_BODY_LIMIT_BYTES + 1];
    let health_413 = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/health")
                .header(CONTENT_LENGTH, oversized_health.len())
                .body(Body::from(oversized_health))?,
        )
        .await?;
    assert_eq!(health_413.status(), StatusCode::PAYLOAD_TOO_LARGE);

    assert_tiered_body_limits(state).await
}
