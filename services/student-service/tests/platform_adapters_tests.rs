mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::NaiveDate;
use common::{
    MockIdentityPort, PROVISIONING_TOKEN as TOKEN, TestResult, build_single_server_state,
    make_http_client, make_service_client as make_client, sample_profile_summary,
};
use platform_core::auth::HasIdentityPort;
use platform_core::error::AppError;
use platform_core::provisioning::HasProvisioningToken;
use reqwest::StatusCode;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use student_service::platform::academic_lookup::{AcademicLookupPort, HttpAcademicLookup};
use student_service::platform::account_provisioning::{
    AccountLookupInput, AccountProvisioningPort, HttpAccountProvisioning, PersonAddressInput,
    ProvisionAccountInput, ProvisionAccountProfileInput, UpdateAccountProfileInput,
};
use student_service::platform::profile_lookup::{HttpProfileLookup, ProfileLookupPort};
use student_service::platform::report_card_lookup::{HttpReportCardLookup, ReportCardLookupPort};
use uuid::Uuid;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

fn make_account_adapter(
    base_url: &str,
    timeout: Duration,
) -> Result<HttpAccountProvisioning, Box<dyn std::error::Error>> {
    Ok(HttpAccountProvisioning::new(
        make_http_client()?,
        base_url,
        TOKEN.to_owned(),
        timeout,
    ))
}

fn sample_provision_input() -> ProvisionAccountInput {
    let birth_date = NaiveDate::from_ymd_opt(2011, 4, 12).unwrap_or(NaiveDate::MIN);
    ProvisionAccountInput {
        identifier: "241001".to_owned(),
        password_hash: "$argon2id$v=19$m=19456,t=2,p=1$salt$hash".to_owned(),
        role_code: Some("STUDENT".to_owned()),
        profile: Some(ProvisionAccountProfileInput {
            name: "Ahmad Fauzi".to_owned(),
            nik: "3204011204110001".to_owned(),
            gender: "MALE".to_owned(),
            birth_place: "Bandung".to_owned(),
            birth_date,
            email: Some("ahmad@mts241.sch.id".to_owned()),
            phone: Some("08123456789".to_owned()),
            address: None,
        }),
    }
}

fn sample_address_input() -> PersonAddressInput {
    PersonAddressInput {
        street: "Jl. Pesantren No. 1".to_owned(),
        rt: "01".to_owned(),
        rw: "02".to_owned(),
        village: "Cileunyi".to_owned(),
        district: "Cileunyi".to_owned(),
        city: "Kab. Bandung".to_owned(),
        province: "Jawa Barat".to_owned(),
        country: Some("Indonesia".to_owned()),
        postal_code: "40622".to_owned(),
    }
}

fn assert_status<T>(result: Result<T, AppError>, expected: StatusCode) -> TestResult {
    match result {
        Err(err) => {
            assert_eq!(err.status_code(), expected);
            Ok(())
        }
        Ok(_) => Err(format!("expected error status {expected}, got Ok").into()),
    }
}

struct BatchProfileResponder {
    chunk_sizes: Arc<Mutex<Vec<usize>>>,
    missing_id: Option<Uuid>,
}

impl Respond for BatchProfileResponder {
    fn respond(&self, request: &Request) -> ResponseTemplate {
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
            .filter(|uid| {
                self.missing_id
                    .is_none_or(|missing| missing.to_string() != *uid)
            })
            .enumerate()
            .map(|(idx, uid)| {
                json!({
                    "userId": uid,
                    "identifier": format!("siswa-{idx}"),
                    "isActive": true,
                    "name": format!("Santri {idx}"),
                    "nik": format!("320401010110{idx:04}"),
                    "gender": "MALE",
                    "birthPlace": "Bandung",
                    "birthDate": "2011-05-14",
                    "email": null,
                    "phone": null,
                    "avatarStorageKey": null
                })
            })
            .collect();
        ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
    }
}

#[tokio::test]
async fn account_provisioning_forwards_409_and_fails_closed_503_on_500_or_malformed_json()
-> TestResult {
    let input = sample_provision_input();
    let user_id = Uuid::new_v4();

    let conflict_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "code": "IDENTIFIER_TAKEN",
            "message": "Identifier sudah digunakan"
        })))
        .mount(&conflict_server)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{user_id}/profile")))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(409))
        .mount(&conflict_server)
        .await;

    let adapter = make_account_adapter(&conflict_server.uri(), Duration::from_secs(3))?;
    assert_status(adapter.provision(&input).await, StatusCode::CONFLICT)?;
    assert_status(
        adapter
            .update_profile(
                user_id,
                &UpdateAccountProfileInput {
                    name: Some("Budi".to_owned()),
                    ..UpdateAccountProfileInput::default()
                },
            )
            .await,
        StatusCode::CONFLICT,
    )?;

    verify_provision_503_cases(&input).await
}

async fn verify_provision_503_cases(input: &ProvisionAccountInput) -> TestResult {
    let err_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&err_server)
        .await;
    let failing = make_account_adapter(&err_server.uri(), Duration::from_secs(3))?;
    assert_status(
        failing.provision(input).await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;

    let bad_json_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_string("{not-json"))
        .mount(&bad_json_server)
        .await;
    let bad = make_account_adapter(&bad_json_server.uri(), Duration::from_secs(3))?;
    assert_status(bad.provision(input).await, StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(())
}

#[tokio::test]
async fn account_provisioning_set_active_parses_record_without_password_hash() -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();

    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{user_id}")))
        .and(header("x-provisioning-token", TOKEN))
        .and(body_json(json!({ "isActive": false })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": user_id,
                "identifier": "241001",
                "passwordHash": "$argon2id$must-be-dropped",
                "isActive": false,
                "lastLoginAt": "2026-01-10T08:30:00Z",
                "createdAt": "2026-01-01T00:00:00Z",
                "updatedAt": "2026-01-11T00:00:00Z"
            }
        })))
        .mount(&server)
        .await;

    let adapter = make_account_adapter(&server.uri(), Duration::from_secs(3))?;
    let record = adapter.set_active(user_id, false).await?;
    assert_eq!(record.id, user_id);
    assert_eq!(record.identifier, "241001");
    assert!(!record.is_active);
    assert!(record.last_login_at.is_some());

    let serialized = serde_json::to_value(&record)?;
    assert!(serialized.get("passwordHash").is_none());
    assert_eq!(serialized["identifier"], "241001");
    assert_eq!(serialized["isActive"], false);
    Ok(())
}

async fn mount_account_lifecycle_mocks(server: &MockServer, user_id: Uuid) {
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(
            ResponseTemplate::new(201).set_body_json(json!({ "data": { "id": user_id } })),
        )
        .mount(server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{user_id}")))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(204))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("identifier", "241001"))
        .and(query_param("nik", "3204011204110001"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(
                json!({ "data": { "identifierTaken": true, "nikOwnerId": user_id } }),
            ),
        )
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/accounts/{user_id}/roles")))
        .and(header("x-provisioning-token", TOKEN))
        .and(body_json(json!({ "roleCode": "STUDENT" })))
        .respond_with(ResponseTemplate::new(204))
        .mount(server)
        .await;
}

async fn mount_address_and_profile_mocks(server: &MockServer, user_id: Uuid, profile_id: Uuid) {
    Mock::given(method("POST"))
        .and(path("/addresses"))
        .and(header("x-provisioning-token", TOKEN))
        .and(body_json(json!({
            "userId": user_id, "street": "Jl. Pesantren No. 1", "rt": "01", "rw": "02",
            "village": "Cileunyi", "district": "Cileunyi", "city": "Kab. Bandung",
            "province": "Jawa Barat", "country": "Indonesia", "postalCode": "40622"
        })))
        .respond_with(ResponseTemplate::new(201))
        .mount(server)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{user_id}/profile")))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": profile_id, "userId": user_id, "name": "Ahmad Baru",
                "nik": "3204011204110001", "gender": "MALE", "birthPlace": "Bandung",
                "birthDate": "2011-04-12", "email": null, "phone": null
            }
        })))
        .mount(server)
        .await;
}

#[tokio::test]
async fn account_provisioning_supports_provision_deprovision_lookup_role_and_address() -> TestResult
{
    let server = MockServer::start().await;
    let (user_id, profile_id) = (Uuid::new_v4(), Uuid::new_v4());
    mount_account_lifecycle_mocks(&server, user_id).await;
    mount_address_and_profile_mocks(&server, user_id, profile_id).await;

    let adapter = make_account_adapter(&server.uri(), Duration::from_secs(3))?;
    assert_eq!(
        adapter.provision(&sample_provision_input()).await?.id,
        user_id
    );
    adapter.deprovision(user_id).await?;
    let lookup = adapter
        .lookup(&AccountLookupInput {
            identifier: Some("241001".to_owned()),
            nik: Some("3204011204110001".to_owned()),
        })
        .await?;
    assert!(lookup.identifier_taken);
    assert_eq!(lookup.nik_owner_id, Some(user_id));
    adapter.assign_role(user_id, "STUDENT").await?;
    adapter
        .record_address(user_id, &sample_address_input())
        .await?;
    let updated = adapter
        .update_profile(
            user_id,
            &UpdateAccountProfileInput {
                name: Some("Ahmad Baru".to_owned()),
                ..UpdateAccountProfileInput::default()
            },
        )
        .await?;
    assert_eq!(updated.id, profile_id);
    assert_eq!(updated.name, "Ahmad Baru");
    Ok(())
}

#[tokio::test]
async fn profile_lookup_chunks_by_200_caches_positive_and_negative_hits_and_evicts_oldest()
-> TestResult {
    let server = MockServer::start().await;
    let chunk_sizes = Arc::new(Mutex::new(Vec::new()));
    let missing_id = Uuid::new_v4();

    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(BatchProfileResponder {
            chunk_sizes: Arc::clone(&chunk_sizes),
            missing_id: Some(missing_id),
        })
        .mount(&server)
        .await;

    let mut ids: Vec<Uuid> = (0..404).map(|_| Uuid::new_v4()).collect();
    ids.push(missing_id);
    ids.push(ids[0]);

    let adapter = HttpProfileLookup::new(
        make_client(Duration::from_secs(3))?,
        server.uri(),
        Duration::from_secs(60),
    );
    let first = adapter.find_by_user_ids(&ids).await?;
    assert_eq!(first.len(), 404);
    assert!(!first.contains_key(&missing_id));
    let recorded = chunk_sizes.lock().map_err(|_| "mutex poisoned")?.clone();
    assert_eq!(recorded, vec![200, 200, 5]);

    let second = adapter.find_by_user_ids(&[ids[0], missing_id]).await?;
    assert_eq!(second.len(), 1);
    assert!(second.contains_key(&ids[0]));
    assert!(!second.contains_key(&missing_id));
    let recorded_after = chunk_sizes.lock().map_err(|_| "mutex poisoned")?.clone();
    assert_eq!(recorded_after, vec![200, 200, 5]);

    verify_profile_cache_oldest_eviction(&server.uri(), &chunk_sizes).await
}

fn recorded_count(
    chunk_sizes: &Arc<Mutex<Vec<usize>>>,
) -> Result<usize, Box<dyn std::error::Error>> {
    Ok(chunk_sizes.lock().map_err(|_| "mutex poisoned")?.len())
}

async fn verify_profile_cache_oldest_eviction(
    uri: &str,
    chunk_sizes: &Arc<Mutex<Vec<usize>>>,
) -> TestResult {
    chunk_sizes.lock().map_err(|_| "mutex poisoned")?.clear();
    let bounded = HttpProfileLookup::with_max_entries(
        make_client(Duration::from_secs(3))?,
        uri.to_owned(),
        Duration::from_secs(60),
        2,
    );
    let (id1, id2, id3) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let _ = bounded.find_by_user_ids(&[id1]).await?;
    tokio::time::sleep(Duration::from_millis(10)).await;
    let _ = bounded.find_by_user_ids(&[id2]).await?;
    tokio::time::sleep(Duration::from_millis(10)).await;
    let _ = bounded.find_by_user_ids(&[id3]).await?;
    assert_eq!(recorded_count(chunk_sizes)?, 3);

    let cached_pair = bounded.find_by_user_ids(&[id2, id3]).await?;
    assert_eq!(cached_pair.len(), 2);
    assert_eq!(recorded_count(chunk_sizes)?, 3);

    let refetched = bounded.find_by_user_ids(&[id1]).await?;
    assert_eq!(refetched.len(), 1);
    assert_eq!(recorded_count(chunk_sizes)?, 4);
    Ok(())
}

#[tokio::test]
async fn profile_lookup_bypasses_cache_when_ttl_zero_and_fails_closed_503_on_upstream_error()
-> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "userId": user_id,
                "identifier": "241001",
                "isActive": true,
                "name": "Ahmad",
                "nik": "3204011204110001",
                "gender": "MALE",
                "birthPlace": "Bandung",
                "birthDate": "2011-04-12",
                "email": null,
                "phone": null
            }]
        })))
        .expect(2)
        .mount(&server)
        .await;

    let adapter = HttpProfileLookup::with_max_entries(
        make_client(Duration::from_secs(3))?,
        server.uri(),
        Duration::ZERO,
        2000,
    );
    assert_eq!(adapter.find_by_user_ids(&[user_id]).await?.len(), 1);
    assert_eq!(adapter.find_by_user_ids(&[user_id]).await?.len(), 1);

    let err_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(502))
        .mount(&err_server)
        .await;
    let failing = HttpProfileLookup::new(
        make_client(Duration::from_secs(3))?,
        err_server.uri(),
        Duration::from_secs(60),
    );
    assert_status(
        failing.find_by_user_ids(&[user_id]).await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;
    Ok(())
}

#[tokio::test]
async fn academic_lookup_short_circuits_empty_batches_and_fails_closed_503_on_bad_schema()
-> TestResult {
    let empty_server = MockServer::start().await;
    let adapter = HttpAcademicLookup::new(make_client(Duration::from_secs(3))?, empty_server.uri());
    assert_eq!(adapter.list_academic_years(&[]).await?, Vec::new());
    assert_eq!(adapter.list_semesters_by_ids(&[]).await?, Vec::new());
    assert_eq!(adapter.list_classrooms_by_ids(&[]).await?, Vec::new());
    assert_eq!(adapter.list_grades_by_ids(&[]).await?, Vec::new());
    assert_eq!(adapter.list_occupations_by_ids(&[]).await?, Vec::new());
    assert_eq!(adapter.list_educations_by_ids(&[]).await?, Vec::new());
    let received = empty_server.received_requests().await.unwrap_or_default();
    assert!(received.is_empty());

    let bad_server = MockServer::start().await;
    let some_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "bad": 1 } })))
        .mount(&bad_server)
        .await;
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "not-array" })))
        .mount(&bad_server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/{some_id}/context")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "wrong": null })))
        .mount(&bad_server)
        .await;

    let bad = HttpAcademicLookup::new(make_client(Duration::from_secs(3))?, bad_server.uri());
    assert_status(
        bad.find_active_academic_year().await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;
    assert_status(
        bad.list_classrooms_by_ids(&[some_id]).await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;
    assert_status(
        bad.find_classroom_context(some_id, None, None).await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;
    Ok(())
}

#[tokio::test]
async fn report_card_lookup_parses_averages_and_fails_closed_503_on_timeout() -> TestResult {
    let server = MockServer::start().await;
    let (e1, e2) = (Uuid::new_v4(), Uuid::new_v4());

    Mock::given(method("POST"))
        .and(path("/report-cards/averages"))
        .and(header("x-provisioning-token", TOKEN))
        .and(body_json(json!({ "enrollmentIds": [e1, e2] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "enrollmentId": e1, "totalAverage": 88.5 },
                { "enrollmentId": e2, "totalAverage": null }
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let adapter = HttpReportCardLookup::new(make_client(Duration::from_secs(3))?, server.uri());
    assert_eq!(
        adapter.find_averages_by_enrollment_ids(&[]).await?,
        Vec::new()
    );
    let rows = adapter.find_averages_by_enrollment_ids(&[e1, e2]).await?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].enrollment_id, e1);
    assert_eq!(rows[0].total_average, Some(88.5));
    assert_eq!(rows[1].enrollment_id, e2);
    assert_eq!(rows[1].total_average, None);

    let slow_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/report-cards/averages"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(300))
                .set_body_json(json!({ "data": [] })),
        )
        .mount(&slow_server)
        .await;
    let timed =
        HttpReportCardLookup::new(make_client(Duration::from_millis(60))?, slow_server.uri());
    assert_status(
        timed.find_averages_by_enrollment_ids(&[e1]).await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;
    Ok(())
}

async fn mount_json_data(server: &MockServer, verb: &str, uri_path: &str, data: Value) {
    Mock::given(method(verb))
        .and(path(uri_path))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
        .mount(server)
        .await;
}

async fn mount_academic_year_and_semester_mocks(
    server: &MockServer,
    year_id: Uuid,
    semester_id: Uuid,
) {
    let year_json = json!({ "id": year_id, "name": "2026/2027" });
    let sem_json = json!({
        "id": semester_id, "academicYearId": year_id, "academicYearName": "2026/2027",
        "typeId": null, "typeName": "Ganjil", "isActive": true, "sequence": 1
    });
    mount_json_data(server, "GET", "/academic-years/active", year_json.clone()).await;
    mount_json_data(
        server,
        "GET",
        &format!("/academic-years/{year_id}/summary"),
        Value::Null,
    )
    .await;
    mount_json_data(server, "POST", "/academic-years/by-ids", json!([year_json])).await;
    mount_json_data(server, "GET", "/semesters/active", sem_json.clone()).await;
    mount_json_data(
        server,
        "GET",
        &format!("/semesters/{semester_id}/context"),
        sem_json.clone(),
    )
    .await;
    mount_json_data(
        server,
        "GET",
        &format!("/semesters/by-academic-year/{year_id}"),
        json!([sem_json]),
    )
    .await;
    mount_json_data(server, "POST", "/semesters/by-ids", json!([sem_json])).await;
}

async fn mount_classroom_mocks(
    server: &MockServer,
    year_id: Uuid,
    classroom_id: Uuid,
    grade_id: Uuid,
) {
    let detail = json!({
        "id": classroom_id, "code": "VII A", "name": "Kelas 7A",
        "gradeId": grade_id, "academicYearId": year_id, "capacity": 32,
        "gradeLevel": 7, "gradeName": "Kelas 7"
    });
    let summary = json!({ "id": classroom_id, "code": "VII A", "name": "Kelas 7A" });
    mount_json_data(
        server,
        "GET",
        &format!("/classrooms/{classroom_id}/detail"),
        detail.clone(),
    )
    .await;
    mount_json_data(
        server,
        "GET",
        &format!("/classrooms/by-academic-year/{year_id}"),
        json!([detail]),
    )
    .await;
    mount_json_data(server, "POST", "/classrooms/by-ids", json!([detail])).await;
    mount_json_data(
        server,
        "GET",
        &format!("/classrooms/{classroom_id}/summary"),
        summary.clone(),
    )
    .await;
    mount_json_data(server, "GET", "/classrooms/by-code/VII%20A", summary).await;
    mount_json_data(server, "GET", "/classrooms/codes", json!(["VII A"])).await;
}

async fn mount_classroom_query_mocks(
    server: &MockServer,
    year_id: Uuid,
    semester_id: Uuid,
    classroom_id: Uuid,
    grade_id: Uuid,
) {
    let context = json!({
        "classroom": {
            "id": classroom_id, "code": "VII A", "name": "Kelas 7A", "displayName": "7A",
            "gradeId": grade_id, "academicYearId": year_id, "capacity": 32
        },
        "structure": null, "supervisor": null, "subjects": []
    });
    Mock::given(method("GET"))
        .and(path("/classrooms/grade-levels"))
        .and(query_param("academicYearId", year_id.to_string()))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "level": 7, "name": "Kelas 7" }] })),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/{classroom_id}/context")))
        .and(query_param("semesterId", semester_id.to_string()))
        .and(query_param("subjectLimit", "60"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": context })))
        .mount(server)
        .await;
}

async fn mount_grade_mocks(server: &MockServer, grade_id: Uuid) {
    let grade = json!({ "id": grade_id, "level": 7, "name": "Kelas 7" });
    mount_json_data(server, "POST", "/grades/by-ids", json!([grade])).await;
    mount_json_data(server, "GET", "/grades/levels", json!([7, 8, 9])).await;
    mount_json_data(server, "GET", "/grades/by-level/7", grade).await;
}

async fn mount_occupation_and_education_mocks(server: &MockServer, occ_id: Uuid, edu_id: Uuid) {
    let occ = json!({ "id": occ_id, "name": "Wiraswasta", "isActive": true });
    let edu = json!({ "id": edu_id, "name": "S1" });
    Mock::given(method("GET"))
        .and(path(format!("/occupations/{occ_id}/summary")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": occ })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/occupations/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [occ] })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/educations/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [edu] })))
        .mount(server)
        .await;
}

async fn assert_classroom_lookups(
    acad: &HttpAcademicLookup,
    year_id: Uuid,
    semester_id: Uuid,
    classroom_id: Uuid,
) -> TestResult {
    let detail = acad.find_classroom_detail(classroom_id).await?;
    assert_eq!(detail.map(|c| c.capacity), Some(32));
    assert_eq!(
        acad.list_classrooms_by_academic_year(year_id).await?.len(),
        1
    );
    assert_eq!(acad.list_classrooms_by_ids(&[classroom_id]).await?.len(), 1);
    let summary = acad.find_classroom(classroom_id).await?;
    assert_eq!(summary.map(|c| c.code), Some("VII A".to_owned()));
    let by_code = acad.find_classroom_by_code("VII A").await?;
    assert_eq!(by_code.map(|c| c.id), Some(classroom_id));
    assert_eq!(acad.list_classroom_codes().await?, vec!["VII A".to_owned()]);
    let ctx = acad
        .find_classroom_context(classroom_id, Some(semester_id), Some(60))
        .await?
        .ok_or("expected classroom context")?;
    assert_eq!(ctx.classroom.id, classroom_id);
    Ok(())
}

async fn assert_grade_and_ref_lookups(
    acad: &HttpAcademicLookup,
    year_id: Uuid,
    grade_id: Uuid,
    occ_id: Uuid,
    edu_id: Uuid,
) -> TestResult {
    assert_eq!(acad.list_grade_levels_for_year(year_id).await?[0].level, 7);
    assert_eq!(acad.list_grades_by_ids(&[grade_id]).await?.len(), 1);
    assert_eq!(acad.list_grade_levels().await?, vec![7, 8, 9]);
    let by_level = acad.find_grade_by_level(7).await?;
    assert_eq!(by_level.map(|g| g.id), Some(grade_id));
    let occ = acad.find_occupation(occ_id).await?;
    assert_eq!(occ.map(|o| o.is_active), Some(true));
    assert_eq!(acad.list_occupations_by_ids(&[occ_id]).await?.len(), 1);
    assert_eq!(acad.list_educations_by_ids(&[edu_id]).await?.len(), 1);
    Ok(())
}

#[tokio::test]
async fn academic_lookup_covers_all_21_endpoints_and_null_responses() -> TestResult {
    let server = MockServer::start().await;
    let (year_id, semester_id, classroom_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (grade_id, occ_id, edu_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    mount_academic_year_and_semester_mocks(&server, year_id, semester_id).await;
    mount_classroom_mocks(&server, year_id, classroom_id, grade_id).await;
    mount_classroom_query_mocks(&server, year_id, semester_id, classroom_id, grade_id).await;
    mount_grade_mocks(&server, grade_id).await;
    mount_occupation_and_education_mocks(&server, occ_id, edu_id).await;

    let acad = HttpAcademicLookup::new(make_client(Duration::from_secs(3))?, server.uri());
    let active_year = acad.find_active_academic_year().await?;
    assert_eq!(active_year.map(|y| y.id), Some(year_id));
    assert!(acad.find_academic_year(year_id).await?.is_none());
    assert_eq!(acad.list_academic_years(&[year_id]).await?.len(), 1);
    let active_sem = acad.find_active_semester().await?;
    assert_eq!(active_sem.map(|s| s.sequence), Some(1));
    let sem_ctx = acad.find_semester_context(semester_id).await?;
    assert_eq!(sem_ctx.map(|s| s.id), Some(semester_id));
    assert_eq!(
        acad.list_semesters_by_academic_year(year_id).await?.len(),
        1
    );
    assert_eq!(acad.list_semesters_by_ids(&[semester_id]).await?.len(), 1);
    assert_classroom_lookups(&acad, year_id, semester_id, classroom_id).await?;
    assert_grade_and_ref_lookups(&acad, year_id, grade_id, occ_id, edu_id).await
}

#[tokio::test]
async fn student_state_exposes_identity_and_provisioning_token() -> TestResult {
    let user_id = Uuid::new_v4();
    let identity =
        Arc::new(MockIdentityPort::new().with_user("tok-1", user_id, &["students.read"]));
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy("postgresql://mts241:mts241@127.0.0.1:5433/student")?;
    let state = build_single_server_state(pool, "http://127.0.0.1:9", identity)?;

    assert_eq!(state.provisioning_token(), TOKEN);
    let resolved = state
        .identity_port()
        .resolve("tok-1")
        .await?
        .ok_or("expected mock identity")?;
    assert_eq!(resolved.user_id, user_id.to_string());
    assert_eq!(resolved.permissions, vec!["students.read".to_owned()]);
    assert!(state.identity_port().resolve("unknown").await?.is_none());

    let profile = sample_profile_summary(user_id, "Ahmad");
    assert_eq!(profile.user_id, user_id);
    assert_eq!(profile.name, "Ahmad");
    Ok(())
}

#[tokio::test]
async fn academic_lookup_rejects_dot_segment_classroom_codes_without_network_call() -> TestResult {
    let server = MockServer::start().await;
    let classroom_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/classrooms/"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/classrooms/by-code/"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;
    mount_json_data(
        &server,
        "GET",
        "/classrooms/by-code/7%2EA",
        json!({ "id": classroom_id, "code": "7.A", "name": "Kelas 7.A" }),
    )
    .await;

    let acad = HttpAcademicLookup::new(make_client(Duration::from_secs(3))?, server.uri());
    assert!(acad.find_classroom_by_code("..").await?.is_none());
    assert!(acad.find_classroom_by_code(".").await?.is_none());
    assert!(acad.find_classroom_by_code("  ..  ").await?.is_none());
    assert!(acad.find_classroom_by_code("   ").await?.is_none());

    let dotted = acad.find_classroom_by_code("7.A").await?;
    assert_eq!(dotted.map(|c| c.id), Some(classroom_id));
    server.verify().await;
    Ok(())
}
