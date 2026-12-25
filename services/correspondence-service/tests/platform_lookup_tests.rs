use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use correspondence_service::platform::LookupOutcome;
use correspondence_service::platform::academic_lookup::{
    AcademicLookupPort, ActiveAcademicYearRef, ClassroomRef, HttpAcademicLookup,
};
use correspondence_service::platform::employee_lookup::{
    EmployeeDirectoryRow, EmployeeLookupPort, HttpEmployeeLookup,
};
use correspondence_service::platform::identity_lookup::{
    HttpIdentityLookup, IdentityLookupPort, PersonProfileRef, SchoolProfileRef,
};
use correspondence_service::platform::student_lookup::{
    HttpStudentLookup, StudentDirectoryRow, StudentLookupPort,
};
use platform_core::cache::TtlCache;
use platform_core::service_client::ServiceClient;
use serde_json::{Value, json};
use uuid::Uuid;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TOKEN: &str = "prov-token";
const CACHE_TTL: Duration = Duration::from_secs(60);

fn make_client(timeout: Duration) -> Result<ServiceClient, Box<dyn std::error::Error>> {
    Ok(ServiceClient::new(
        ServiceClient::build_http_client()?,
        TOKEN.to_owned(),
        timeout,
    ))
}

struct BatchProfileResponder {
    chunk_sizes: Arc<Mutex<Vec<usize>>>,
    fail_after_first: bool,
}

impl Respond for BatchProfileResponder {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let Ok(payload) = serde_json::from_slice::<Value>(&request.body) else {
            return ResponseTemplate::new(400);
        };
        let Some(ids) = payload.get("userIds").and_then(Value::as_array) else {
            return ResponseTemplate::new(400);
        };
        let call_index = {
            let Ok(mut sizes) = self.chunk_sizes.lock() else {
                return ResponseTemplate::new(500);
            };
            sizes.push(ids.len());
            sizes.len()
        };
        if self.fail_after_first && call_index > 1 {
            return ResponseTemplate::new(500);
        }
        let rows: Vec<Value> = ids
            .iter()
            .filter_map(Value::as_str)
            .enumerate()
            .map(|(idx, uid)| {
                json!({
                    "userId": uid,
                    "name": format!("Santri {idx}"),
                    "gender": "L",
                    "birthPlace": "Bandung",
                    "birthDate": "2012-05-14",
                    "nik": "3204000000000001",
                    "noKk": "3204000000000002",
                    "npwp": "123456789012345",
                    "phone": "08123456789",
                    "email": "secret@mts241.sch.id"
                })
            })
            .collect();
        ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
    }
}

#[tokio::test]
async fn ttl_cache_evicts_oldest_and_drops_expired_entries() {
    let cache = TtlCache::new(Duration::from_secs(60), 2);
    cache.insert("k1", "v1").await;
    tokio::time::sleep(Duration::from_millis(5)).await;
    cache.insert("k2", "v2").await;
    tokio::time::sleep(Duration::from_millis(5)).await;
    cache.insert("k3", "v3").await;

    assert_eq!(cache.get(&"k1").await, None);
    assert_eq!(cache.get(&"k2").await, Some("v2"));
    assert_eq!(cache.get(&"k3").await, Some("v3"));

    tokio::time::sleep(Duration::from_millis(5)).await;
    cache.insert("k2", "v2-refreshed").await;
    tokio::time::sleep(Duration::from_millis(5)).await;
    cache.insert("k4", "v4").await;
    assert_eq!(cache.get(&"k3").await, None);
    assert_eq!(cache.get(&"k2").await, Some("v2-refreshed"));
    assert_eq!(cache.get(&"k4").await, Some("v4"));

    let (hits, missing) = cache.get_many(&["k2", "k2", "k9", "k9"]).await;
    assert_eq!(hits.get("k2"), Some(&"v2-refreshed"));
    assert_eq!(missing, vec!["k9"]);

    let short = TtlCache::new(Duration::from_millis(20), 4);
    short.insert("ephemeral", 42_u32).await;
    assert_eq!(short.get(&"ephemeral").await, Some(42));
    tokio::time::sleep(Duration::from_millis(35)).await;
    assert_eq!(short.get(&"ephemeral").await, None);

    let disabled_cap = TtlCache::new(Duration::from_secs(60), 0);
    disabled_cap.insert("a", 1_u8).await;
    assert_eq!(disabled_cap.get(&"a").await, None);

    let disabled_ttl = TtlCache::new(Duration::ZERO, 4);
    disabled_ttl.insert("a", 1_u8).await;
    assert_eq!(disabled_ttl.get(&"a").await, None);
}

async fn assert_identity_school_cache(client: ServiceClient) -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/school-units/profile"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "name": "MTs Persis 241 Al-Ikhlash",
                "email": "info@mts241.sch.id",
                "phone": "022-5940123",
                "nsm": "121232040123",
                "npsn": "20278901",
                "address": "Bandung"
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let adapter = HttpIdentityLookup::new(client, server.uri(), CACHE_TTL);
    let expected = SchoolProfileRef {
        name: "MTs Persis 241 Al-Ikhlash".to_owned(),
        email: Some("info@mts241.sch.id".to_owned()),
        phone: Some("022-5940123".to_owned()),
        nsm: Some("121232040123".to_owned()),
        npsn: Some("20278901".to_owned()),
        address: Some("Bandung".to_owned()),
    };
    assert_eq!(
        adapter.get_school_profile().await,
        LookupOutcome::ok(Some(expected.clone()))
    );
    assert_eq!(
        adapter.get_school_profile().await,
        LookupOutcome::ok(Some(expected))
    );
    Ok(())
}

async fn assert_identity_school_null_cache(client: ServiceClient) -> TestResult {
    let null_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/school-units/profile"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&null_server)
        .await;
    let null_adapter = HttpIdentityLookup::new(client, null_server.uri(), CACHE_TTL);
    assert_eq!(
        null_adapter.get_school_profile().await,
        LookupOutcome::ok(None)
    );
    assert_eq!(
        null_adapter.get_school_profile().await,
        LookupOutcome::ok(None)
    );
    Ok(())
}

async fn assert_identity_profiles_cache(client: ServiceClient) -> TestResult {
    let server = MockServer::start().await;
    let found_id = Uuid::new_v4();
    let missing_id = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "userId": found_id,
                "name": "Ustadz Ahmad",
                "gender": "L",
                "birthPlace": "Garut",
                "birthDate": "1990-01-02"
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let adapter = HttpIdentityLookup::new(client, server.uri(), CACHE_TTL);
    let first = adapter.resolve_profiles(&[found_id, missing_id]).await;
    let second = adapter.resolve_profiles(&[found_id, missing_id]).await;
    assert!(!first.degraded);
    assert_eq!(first, second);
    assert_eq!(first.data.len(), 1);
    assert_eq!(
        first.data.get(&found_id).map(|p| p.name.as_str()),
        Some("Ustadz Ahmad")
    );
    Ok(())
}

async fn assert_academic_year_cache(client: ServiceClient) -> TestResult {
    let server = MockServer::start().await;
    let year_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": year_id, "name": "2026/2027" }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let adapter = HttpAcademicLookup::new(client.clone(), Some(server.uri()), CACHE_TTL);
    let expected = ActiveAcademicYearRef {
        id: year_id,
        name: "2026/2027".to_owned(),
    };
    assert_eq!(
        adapter.get_active_academic_year().await,
        LookupOutcome::ok(Some(expected.clone()))
    );
    assert_eq!(
        adapter.get_active_academic_year().await,
        LookupOutcome::ok(Some(expected))
    );

    let null_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .expect(1)
        .mount(&null_server)
        .await;
    let null_adapter = HttpAcademicLookup::new(client, Some(null_server.uri()), CACHE_TTL);
    assert_eq!(
        null_adapter.get_active_academic_year().await,
        LookupOutcome::ok(None)
    );
    assert_eq!(
        null_adapter.get_active_academic_year().await,
        LookupOutcome::ok(None)
    );
    Ok(())
}

async fn assert_academic_classrooms_cache(client: ServiceClient) -> TestResult {
    let server = MockServer::start().await;
    let year_id = Uuid::new_v4();
    let class_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/by-academic-year/{year_id}")))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": class_id,
                "code": "7A",
                "name": "VII-A",
                "gradeLevel": 7,
                "gradeName": "Kelas 7"
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let adapter = HttpAcademicLookup::new(client, Some(server.uri()), CACHE_TTL);
    let expected = vec![ClassroomRef {
        id: class_id,
        code: "7A".to_owned(),
        name: Some("VII-A".to_owned()),
        grade_level: Some(7),
        grade_name: Some("Kelas 7".to_owned()),
    }];
    assert_eq!(
        adapter.list_classrooms(year_id).await,
        LookupOutcome::ok(expected.clone())
    );
    assert_eq!(
        adapter.list_classrooms(year_id).await,
        LookupOutcome::ok(expected)
    );
    Ok(())
}

async fn assert_employee_cache(client: ServiceClient) -> TestResult {
    let server = MockServer::start().await;
    let (emp_id, emp_user_id) = (Uuid::new_v4(), Uuid::new_v4());
    Mock::given(method("GET"))
        .and(path("/employees/directory"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": emp_id,
                "userId": emp_user_id,
                "nip": "198501012010011001",
                "positions": ["Kepala Madrasah", "Guru Fiqih"]
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let employee = HttpEmployeeLookup::new(client, Some(server.uri()), CACHE_TTL);
    let expected = vec![EmployeeDirectoryRow {
        id: emp_id,
        user_id: emp_user_id,
        nip: Some("198501012010011001".to_owned()),
        positions: vec!["Kepala Madrasah".to_owned(), "Guru Fiqih".to_owned()],
    }];
    assert_eq!(
        employee.list_employees().await,
        LookupOutcome::ok(expected.clone())
    );
    assert_eq!(employee.list_employees().await, LookupOutcome::ok(expected));
    Ok(())
}

async fn assert_student_cache(client: ServiceClient) -> TestResult {
    let server = MockServer::start().await;
    let (stu_id, stu_user_id, class_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    Mock::given(method("GET"))
        .and(path("/students/directory"))
        .and(query_param("status", "ACTIVE"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": stu_id,
                "userId": stu_user_id,
                "nis": "241001",
                "nisn": "0099112233",
                "activeClassroomId": class_id
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let student = HttpStudentLookup::new(client, Some(server.uri()), CACHE_TTL);
    let expected = vec![StudentDirectoryRow {
        id: stu_id,
        user_id: stu_user_id,
        nis: "241001".to_owned(),
        nisn: "0099112233".to_owned(),
        active_classroom_id: Some(class_id),
    }];
    assert_eq!(
        student.list_active_students().await,
        LookupOutcome::ok(expected.clone())
    );
    assert_eq!(
        student.list_active_students().await,
        LookupOutcome::ok(expected)
    );
    Ok(())
}

#[tokio::test]
async fn http_adapters_send_provisioning_token_and_cache_hits() -> TestResult {
    let client = make_client(Duration::from_secs(3))?;
    assert_identity_school_cache(client.clone()).await?;
    assert_identity_school_null_cache(client.clone()).await?;
    assert_identity_profiles_cache(client.clone()).await?;
    assert_academic_year_cache(client.clone()).await?;
    assert_academic_classrooms_cache(client.clone()).await?;
    assert_employee_cache(client.clone()).await?;
    assert_student_cache(client).await?;
    Ok(())
}

async fn assert_missing_urls_degrade(client: ServiceClient) {
    let year_id = Uuid::new_v4();
    let uid = Uuid::new_v4();

    let id_empty = HttpIdentityLookup::new(client.clone(), "   ".to_owned(), CACHE_TTL);
    assert_eq!(
        id_empty.get_school_profile().await,
        LookupOutcome::degraded(None)
    );
    assert!(id_empty.resolve_profiles(&[uid]).await.degraded);

    let acad_none = HttpAcademicLookup::new(client.clone(), None, CACHE_TTL);
    assert_eq!(
        acad_none.get_active_academic_year().await,
        LookupOutcome::degraded(None)
    );
    assert_eq!(
        acad_none.list_classrooms(year_id).await,
        LookupOutcome::degraded(Vec::new())
    );

    let employee_blank = HttpEmployeeLookup::new(client.clone(), Some("  ".to_owned()), CACHE_TTL);
    assert_eq!(
        employee_blank.list_employees().await,
        LookupOutcome::degraded(Vec::new())
    );

    let stu_none = HttpStudentLookup::new(client, None, CACHE_TTL);
    assert_eq!(
        stu_none.list_active_students().await,
        LookupOutcome::degraded(Vec::new())
    );
}

async fn assert_all_adapters_degrade_against(client: ServiceClient, uri: &str) {
    let year_id = Uuid::new_v4();
    let uid = Uuid::new_v4();
    let identity = HttpIdentityLookup::new(client.clone(), uri.to_owned(), CACHE_TTL);
    let academic = HttpAcademicLookup::new(client.clone(), Some(uri.to_owned()), CACHE_TTL);
    let employee = HttpEmployeeLookup::new(client.clone(), Some(uri.to_owned()), CACHE_TTL);
    let student = HttpStudentLookup::new(client, Some(uri.to_owned()), CACHE_TTL);

    assert_eq!(
        identity.get_school_profile().await,
        LookupOutcome::degraded(None)
    );
    let profiles = identity.resolve_profiles(&[uid]).await;
    assert!(profiles.degraded);
    assert!(profiles.data.is_empty());

    assert_eq!(
        academic.get_active_academic_year().await,
        LookupOutcome::degraded(None)
    );
    assert_eq!(
        academic.list_classrooms(year_id).await,
        LookupOutcome::degraded(Vec::new())
    );
    assert_eq!(
        employee.list_employees().await,
        LookupOutcome::degraded(Vec::new())
    );
    assert_eq!(
        student.list_active_students().await,
        LookupOutcome::degraded(Vec::new())
    );
}

#[tokio::test]
async fn adapters_degrade_gracefully_on_missing_url_500_invalid_json_and_timeout() -> TestResult {
    let normal_client = make_client(Duration::from_secs(3))?;
    assert_missing_urls_degrade(normal_client.clone()).await;

    let server_500 = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(ResponseTemplate::new(500))
        .mount(&server_500)
        .await;
    assert_all_adapters_degrade_against(normal_client.clone(), &server_500.uri()).await;

    let bad_json_server = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(ResponseTemplate::new(200).set_body_string("{not-json"))
        .mount(&bad_json_server)
        .await;
    assert_all_adapters_degrade_against(normal_client.clone(), &bad_json_server.uri()).await;

    let slow_server = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(200))
                .set_body_json(json!({ "data": [] })),
        )
        .mount(&slow_server)
        .await;
    let fast_timeout_client = make_client(Duration::from_millis(50))?;
    assert_all_adapters_degrade_against(fast_timeout_client, &slow_server.uri()).await;

    let recovery_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/employees/directory"))
        .respond_with(ResponseTemplate::new(500))
        .up_to_n_times(1)
        .mount(&recovery_server)
        .await;
    Mock::given(method("GET"))
        .and(path("/employees/directory"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .expect(1)
        .mount(&recovery_server)
        .await;
    let employee = HttpEmployeeLookup::new(normal_client, Some(recovery_server.uri()), CACHE_TTL);
    assert!(employee.list_employees().await.degraded);
    assert_eq!(
        employee.list_employees().await,
        LookupOutcome::ok(Vec::new())
    );
    Ok(())
}

fn assert_profile_strips_sensitive_fields(profile: &PersonProfileRef) -> TestResult {
    let serialized = serde_json::to_value(profile)?;
    let obj = serialized
        .as_object()
        .ok_or("serialized PersonProfileRef must be an object")?;
    let keys: BTreeSet<&str> = obj.keys().map(String::as_str).collect();
    let expected: BTreeSet<&str> = ["birthDate", "birthPlace", "gender", "name", "userId"]
        .into_iter()
        .collect();
    assert_eq!(keys, expected);
    for forbidden in ["nik", "noKk", "npwp", "phone", "email"] {
        assert!(!obj.contains_key(forbidden));
    }
    Ok(())
}

async fn assert_partial_chunk_degrades(ids: &[Uuid], ttl: Duration) -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(BatchProfileResponder {
            chunk_sizes: Arc::default(),
            fail_after_first: true,
        })
        .expect(2)
        .mount(&server)
        .await;
    let adapter = HttpIdentityLookup::new(make_client(Duration::from_secs(3))?, server.uri(), ttl);
    let partial = adapter.resolve_profiles(ids).await;
    assert!(partial.degraded);
    assert_eq!(partial.data.len(), 200);
    Ok(())
}

#[tokio::test]
async fn resolve_profiles_chunks_above_200_and_strips_sensitive_fields() -> TestResult {
    let server = MockServer::start().await;
    let chunk_sizes = Arc::new(Mutex::new(Vec::new()));
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(BatchProfileResponder {
            chunk_sizes: Arc::clone(&chunk_sizes),
            fail_after_first: false,
        })
        .expect(2)
        .mount(&server)
        .await;

    let ids: Vec<Uuid> = (0..205).map(|_| Uuid::new_v4()).collect();
    let adapter = HttpIdentityLookup::new(
        make_client(Duration::from_secs(3))?,
        server.uri(),
        CACHE_TTL,
    );
    let first = adapter.resolve_profiles(&ids).await;
    assert!(!first.degraded);
    assert_eq!(first.data.len(), 205);
    let sample = first.data.get(&ids[0]).ok_or("missing first profile")?;
    assert_eq!(sample.gender.as_deref(), Some("L"));
    assert_eq!(sample.birth_place.as_deref(), Some("Bandung"));
    assert_eq!(sample.birth_date.as_deref(), Some("2012-05-14"));
    assert_profile_strips_sensitive_fields(sample)?;

    let second = adapter.resolve_profiles(&ids).await;
    assert!(!second.degraded);
    assert_eq!(second.data.len(), 205);
    let recorded = chunk_sizes
        .lock()
        .map_err(|_| "chunk_sizes mutex poisoned")?
        .clone();
    assert_eq!(recorded, vec![200, 5]);

    assert_partial_chunk_degrades(&ids, CACHE_TTL).await?;
    assert_partial_chunk_degrades(&ids, Duration::ZERO).await?;
    Ok(())
}
