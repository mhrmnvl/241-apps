use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use chrono::NaiveDate;
use hr_service::platform::academic_lookup::{AcademicLookupPort, HttpAcademicLookup};
use hr_service::platform::account_provisioning::{
    AccountLookupResult, AccountProfile, AccountProvisioningPort, AccountRecord,
    EMPLOYEE_ROLE_CODE, HttpAccountProvisioning, ProvisionAccountInput,
    ProvisionAccountProfileInput, UpdateAccountProfileInput,
};
use hr_service::platform::presence_lookup::{
    HttpPresenceLookup, MonthlyPresenceSummary, PresenceLookupPort,
};
use hr_service::platform::profile_lookup::{HttpProfileLookup, ProfileLookupPort, ProfileSummary};
use hr_service::shared::password::PasswordHasher;
use http::StatusCode;
use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde_json::{Value, json};
use uuid::Uuid;
use wiremock::matchers::{body_partial_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TOKEN: &str = "prov-secret-token";

fn make_service_client(timeout: Duration) -> Result<ServiceClient, Box<dyn std::error::Error>> {
    Ok(ServiceClient::new(
        ServiceClient::build_http_client()?,
        TOKEN.to_owned(),
        timeout,
    ))
}

fn make_provisioning(
    base_url: String,
    timeout: Duration,
) -> Result<HttpAccountProvisioning, Box<dyn std::error::Error>> {
    Ok(HttpAccountProvisioning::new(
        ServiceClient::build_http_client()?,
        base_url,
        TOKEN,
        timeout,
    ))
}

fn date_1980() -> Result<NaiveDate, Box<dyn std::error::Error>> {
    Ok(NaiveDate::from_ymd_opt(1980, 6, 15).ok_or("valid date")?)
}

fn sample_provision_input(
    password_hash: String,
    email: Option<String>,
    phone: Option<String>,
) -> Result<ProvisionAccountInput, Box<dyn std::error::Error>> {
    Ok(ProvisionAccountInput {
        identifier: "198006152005011001".to_owned(),
        password_hash,
        role_code: EMPLOYEE_ROLE_CODE.to_owned(),
        profile: ProvisionAccountProfileInput {
            name: "Budi Santoso".to_owned(),
            nik: "3578010101700001".to_owned(),
            gender: "MALE".to_owned(),
            birth_place: "Surabaya".to_owned(),
            birth_date: date_1980()?,
            email,
            phone,
        },
    })
}

fn profile_json(user_id: Uuid, name: &str, birth_date: &str) -> Value {
    json!({
        "userId": user_id,
        "identifier": format!("emp-{user_id}"),
        "isActive": true,
        "name": name,
        "nik": "3578010101700001",
        "gender": "MALE",
        "birthPlace": "Surabaya",
        "birthDate": birth_date,
        "email": "budi@example.com",
        "phone": "08123456789"
    })
}

fn assert_status(err: &AppError, expected: StatusCode) {
    assert_eq!(err.status_code(), expected, "unexpected error: {err}");
}

struct BatchProfileResponder;

impl Respond for BatchProfileResponder {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let Ok(body) = serde_json::from_slice::<Value>(&request.body) else {
            return ResponseTemplate::new(400);
        };
        let Some(ids) = body.get("userIds").and_then(Value::as_array) else {
            return ResponseTemplate::new(400);
        };
        let rows: Vec<Value> = ids
            .iter()
            .enumerate()
            .filter_map(|(idx, val)| {
                let uid = val.as_str().and_then(|s| Uuid::parse_str(s).ok())?;
                let date = if idx % 2 == 0 {
                    "1980-06-15"
                } else {
                    "1980-06-15T00:00:00.000Z"
                };
                Some(profile_json(uid, &format!("Pegawai {idx}"), date))
            })
            .collect();
        ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
    }
}

struct FlipNameResponder {
    user_id: Uuid,
    calls: Arc<AtomicUsize>,
}

impl Respond for FlipNameResponder {
    fn respond(&self, _request: &Request) -> ResponseTemplate {
        let n = self.calls.fetch_add(1, Ordering::SeqCst);
        let name = if n == 0 { "Nama Lama" } else { "Nama Baru" };
        ResponseTemplate::new(200).set_body_json(json!({
            "data": [profile_json(self.user_id, name, "1980-06-15")]
        }))
    }
}

#[tokio::test]
async fn account_provision_sends_exact_wire_payload_and_returns_uuid() -> TestResult {
    let server = MockServer::start().await;
    let created_id = Uuid::new_v4();
    let hash = PasswordHasher::new(1)
        .hash("Rahasia123!".to_owned())
        .await?;

    Mock::given(method("POST"))
        .and(path("/accounts"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(
            ResponseTemplate::new(201).set_body_json(json!({ "data": { "id": created_id } })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let adapter = make_provisioning(server.uri(), Duration::from_secs(3))?;
    let returned = adapter
        .provision(sample_provision_input(hash, None, None)?)
        .await?;
    assert_eq!(returned, created_id);

    let reqs = server.received_requests().await.ok_or("missing requests")?;
    assert_eq!(reqs.len(), 1);
    let body: Value = serde_json::from_slice(&reqs[0].body)?;
    assert_eq!(body["identifier"], "198006152005011001");
    assert_eq!(body["roleCode"], "EMPLOYEE");
    let wire_hash = body["passwordHash"].as_str().ok_or("passwordHash string")?;
    assert!(wire_hash.starts_with("$argon2id$"), "hash={wire_hash}");
    let profile = body["profile"].as_object().ok_or("profile object")?;
    assert_eq!(profile.get("name"), Some(&json!("Budi Santoso")));
    assert_eq!(profile.get("nik"), Some(&json!("3578010101700001")));
    assert_eq!(profile.get("gender"), Some(&json!("MALE")));
    assert_eq!(profile.get("birthPlace"), Some(&json!("Surabaya")));
    assert_eq!(profile.get("birthDate"), Some(&json!("1980-06-15")));
    assert!(!profile.contains_key("email"));
    assert!(!profile.contains_key("phone"));
    Ok(())
}

#[tokio::test]
async fn account_provision_serializes_optional_email_and_phone_when_present() -> TestResult {
    let server = MockServer::start().await;
    let created_id = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(
            ResponseTemplate::new(201).set_body_json(json!({ "data": { "id": created_id } })),
        )
        .mount(&server)
        .await;

    let adapter = make_provisioning(server.uri(), Duration::from_secs(3))?;
    let input = sample_provision_input(
        "$argon2id$v=19$m=19456,t=2,p=1$salt$hash".to_owned(),
        Some("budi.santoso@email.com".to_owned()),
        Some("081298765432".to_owned()),
    )?;
    assert_eq!(adapter.provision(input).await?, created_id);

    let reqs = server.received_requests().await.ok_or("missing requests")?;
    let body: Value = serde_json::from_slice(&reqs[0].body)?;
    assert_eq!(body["profile"]["email"], "budi.santoso@email.com");
    assert_eq!(body["profile"]["phone"], "081298765432");
    Ok(())
}

#[tokio::test]
async fn account_provision_maps_409_to_conflict() -> TestResult {
    let cases = [
        (
            ResponseTemplate::new(409).set_body_json(json!({
                "code": "IDENTIFIER_EXISTS",
                "message": "Identifier sudah terdaftar"
            })),
            Some("IDENTIFIER_EXISTS"),
        ),
        (ResponseTemplate::new(409), Some("ACCOUNT_CONFLICT")),
    ];

    for (resp, expected_code) in cases {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/accounts"))
            .respond_with(resp)
            .mount(&server)
            .await;
        let adapter = make_provisioning(server.uri(), Duration::from_secs(3))?;
        let input = sample_provision_input(
            "$argon2id$v=19$m=19456,t=2,p=1$salt$hash".to_owned(),
            None,
            None,
        )?;
        let err = adapter
            .provision(input)
            .await
            .err()
            .ok_or("expected conflict")?;
        assert_status(&err, StatusCode::CONFLICT);
        assert!(
            matches!(err, AppError::Conflict { ref code, .. } if code.as_deref() == expected_code),
            "unexpected conflict code: {err:?}"
        );
    }
    Ok(())
}

#[tokio::test]
async fn account_provision_fails_closed_on_500_malformed_and_timeout() -> TestResult {
    let cases = [
        (ResponseTemplate::new(500), Duration::from_secs(3)),
        (
            ResponseTemplate::new(201).set_body_json(json!({ "data": {} })),
            Duration::from_secs(3),
        ),
        (
            ResponseTemplate::new(201).set_body_string("not-json"),
            Duration::from_secs(3),
        ),
        (
            ResponseTemplate::new(201)
                .set_delay(Duration::from_millis(200))
                .set_body_json(json!({ "data": { "id": Uuid::new_v4() } })),
            Duration::from_millis(50),
        ),
    ];

    for (resp, timeout) in cases {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/accounts"))
            .respond_with(resp)
            .mount(&server)
            .await;
        let adapter = make_provisioning(server.uri(), timeout)?;
        let input = sample_provision_input(
            "$argon2id$v=19$m=19456,t=2,p=1$salt$hash".to_owned(),
            None,
            None,
        )?;
        let err = adapter.provision(input).await.err().ok_or("expected 503")?;
        assert_status(&err, StatusCode::SERVICE_UNAVAILABLE);
    }
    Ok(())
}

#[tokio::test]
async fn account_deprovision_is_idempotent_on_204_and_404_and_fails_on_500_or_timeout() -> TestResult
{
    let user_id = Uuid::new_v4();
    for status in [204_u16, 404_u16] {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path(format!("/accounts/{user_id}")))
            .and(header("x-provisioning-token", TOKEN))
            .respond_with(ResponseTemplate::new(status))
            .expect(1)
            .mount(&server)
            .await;
        let adapter = make_provisioning(server.uri(), Duration::from_secs(3))?;
        adapter.deprovision(user_id).await?;
    }

    let fail_cases = [
        (ResponseTemplate::new(500), Duration::from_secs(3)),
        (
            ResponseTemplate::new(204).set_delay(Duration::from_millis(200)),
            Duration::from_millis(50),
        ),
    ];
    for (resp, timeout) in fail_cases {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path(format!("/accounts/{user_id}")))
            .respond_with(resp)
            .mount(&server)
            .await;
        let adapter = make_provisioning(server.uri(), timeout)?;
        let err = adapter
            .deprovision(user_id)
            .await
            .err()
            .ok_or("expected 503")?;
        assert_status(&err, StatusCode::SERVICE_UNAVAILABLE);
    }
    Ok(())
}

#[tokio::test]
async fn account_set_active_sends_patch_and_handles_failures() -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{user_id}")))
        .and(header("x-provisioning-token", TOKEN))
        .and(body_partial_json(json!({ "isActive": false })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": user_id, "identifier": "guru001", "isActive": false }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let adapter = make_provisioning(server.uri(), Duration::from_secs(3))?;
    let rec = adapter.set_active(user_id, false).await?;
    assert_eq!(
        rec,
        AccountRecord {
            id: user_id,
            identifier: "guru001".to_owned(),
            is_active: false,
        }
    );

    let err_server = MockServer::start().await;
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{user_id}")))
        .respond_with(ResponseTemplate::new(500))
        .mount(&err_server)
        .await;
    let err_adapter = make_provisioning(err_server.uri(), Duration::from_secs(3))?;
    let err = err_adapter
        .set_active(user_id, true)
        .await
        .err()
        .ok_or("expected 503")?;
    assert_status(&err, StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

fn account_profile_fixture(
    profile_id: Uuid,
    user_id: Uuid,
    birth_date: NaiveDate,
) -> AccountProfile {
    AccountProfile {
        id: profile_id,
        user_id,
        name: "Budi Baru".to_owned(),
        nik: "3578010101700001".to_owned(),
        gender: "MALE".to_owned(),
        birth_place: "Surabaya".to_owned(),
        birth_date,
        email: Some("baru@example.com".to_owned()),
        phone: None,
    }
}

#[tokio::test]
async fn account_update_profile_forwards_only_supported_fields() -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    let profile_id = Uuid::new_v4();
    Mock::given(method("PATCH"))
        .and(path(format!("/accounts/{user_id}/profile")))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": profile_id,
                "userId": user_id,
                "name": "Budi Baru",
                "nik": "3578010101700001",
                "gender": "MALE",
                "birthPlace": "Surabaya",
                "birthDate": "1980-06-15T00:00:00.000Z",
                "email": "baru@example.com",
                "phone": null
            }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let adapter = make_provisioning(server.uri(), Duration::from_secs(3))?;
    let updated = adapter
        .update_profile(
            user_id,
            UpdateAccountProfileInput {
                name: Some("Budi Baru".to_owned()),
                birth_date: Some(date_1980()?),
                email: Some("baru@example.com".to_owned()),
                ..UpdateAccountProfileInput::default()
            },
        )
        .await?;
    assert_eq!(
        updated,
        account_profile_fixture(profile_id, user_id, date_1980()?)
    );

    let reqs = server.received_requests().await.ok_or("missing requests")?;
    let body: Value = serde_json::from_slice(&reqs[0].body)?;
    assert_eq!(
        body,
        json!({ "name": "Budi Baru", "birthDate": "1980-06-15", "email": "baru@example.com" })
    );
    Ok(())
}

#[tokio::test]
async fn account_update_profile_maps_409_and_500() -> TestResult {
    let user_id = Uuid::new_v4();
    for (code, expected) in [
        (409_u16, StatusCode::CONFLICT),
        (500_u16, StatusCode::SERVICE_UNAVAILABLE),
    ] {
        let srv = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path(format!("/accounts/{user_id}/profile")))
            .respond_with(ResponseTemplate::new(code))
            .mount(&srv)
            .await;
        let err = make_provisioning(srv.uri(), Duration::from_secs(3))?
            .update_profile(user_id, UpdateAccountProfileInput::default())
            .await
            .err()
            .ok_or("expected error")?;
        assert_status(&err, expected);
    }
    Ok(())
}

#[tokio::test]
async fn account_lookup_sends_query_params_and_fails_closed() -> TestResult {
    let server = MockServer::start().await;
    let owner_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(header("x-provisioning-token", TOKEN))
        .and(query_param("identifier", "guru001"))
        .and(query_param("nik", "3578010101700001"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "identifierTaken": true, "nikOwnerId": owner_id }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let adapter = make_provisioning(server.uri(), Duration::from_secs(3))?;
    assert_eq!(
        adapter.lookup(None, None).await?,
        AccountLookupResult {
            identifier_taken: false,
            nik_owner_id: None,
        }
    );
    let found = adapter
        .lookup(Some("guru001"), Some("3578010101700001"))
        .await?;
    assert_eq!(
        found,
        AccountLookupResult {
            identifier_taken: true,
            nik_owner_id: Some(owner_id),
        }
    );

    let err_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&err_server)
        .await;
    let err = make_provisioning(err_server.uri(), Duration::from_secs(3))?
        .lookup(Some("guru001"), None)
        .await
        .err()
        .ok_or("expected 503 on null data")?;
    assert_status(&err, StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn profile_lookup_chunks_250_uuids_and_serves_second_call_from_cache() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(BatchProfileResponder)
        .expect(2)
        .mount(&server)
        .await;

    let ids: Vec<Uuid> = (0..250).map(|_| Uuid::new_v4()).collect();
    let adapter = HttpProfileLookup::new(
        make_service_client(Duration::from_secs(3))?,
        server.uri(),
        Duration::from_secs(60),
    );

    assert!(adapter.find_by_user_ids(&[]).await?.is_empty());
    let first = adapter.find_by_user_ids(&ids).await?;
    let second = adapter.find_by_user_ids(&ids).await?;
    assert_eq!(first.len(), 250);
    assert_eq!(second.len(), 250);
    assert_eq!(first[&ids[0]].birth_date, date_1980()?);
    assert_eq!(first[&ids[1]].birth_date, date_1980()?);

    let reqs = server.received_requests().await.ok_or("missing requests")?;
    assert_eq!(reqs.len(), 2);
    let c1: Value = serde_json::from_slice(&reqs[0].body)?;
    let c2: Value = serde_json::from_slice(&reqs[1].body)?;
    assert_eq!(c1["userIds"].as_array().map(Vec::len), Some(200));
    assert_eq!(c2["userIds"].as_array().map(Vec::len), Some(50));
    Ok(())
}

async fn lookup_one(
    adapter: &HttpProfileLookup,
    uid: Uuid,
) -> Result<Option<ProfileSummary>, Box<dyn std::error::Error>> {
    Ok(adapter.find_by_user_ids(&[uid]).await?.remove(&uid))
}

#[tokio::test]
async fn profile_lookup_evicts_oldest_when_max_entries_reached() -> TestResult {
    let server = MockServer::start().await;
    let (u1, u2, u3) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    for (uid, name, expected_calls) in [
        (u1, "Pegawai 1", 2),
        (u2, "Pegawai 2", 1),
        (u3, "Pegawai 3", 1),
    ] {
        Mock::given(method("POST"))
            .and(path("/profiles/batch"))
            .and(body_partial_json(json!({ "userIds": [uid] })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [profile_json(uid, name, "1980-06-15")]
            })))
            .expect(expected_calls)
            .mount(&server)
            .await;
    }

    let adapter = HttpProfileLookup::with_max_entries(
        make_service_client(Duration::from_secs(3))?,
        server.uri(),
        Duration::from_secs(60),
        2,
    );
    assert_eq!(
        lookup_one(&adapter, u1).await?.map(|p| p.name).as_deref(),
        Some("Pegawai 1")
    );
    tokio::time::sleep(Duration::from_millis(15)).await;
    assert_eq!(
        lookup_one(&adapter, u2).await?.map(|p| p.name).as_deref(),
        Some("Pegawai 2")
    );
    tokio::time::sleep(Duration::from_millis(15)).await;
    assert_eq!(
        lookup_one(&adapter, u3).await?.map(|p| p.name).as_deref(),
        Some("Pegawai 3")
    );
    assert_eq!(
        lookup_one(&adapter, u2).await?.map(|p| p.name).as_deref(),
        Some("Pegawai 2")
    );
    assert_eq!(
        lookup_one(&adapter, u3).await?.map(|p| p.name).as_deref(),
        Some("Pegawai 3")
    );
    assert_eq!(
        lookup_one(&adapter, u1).await?.map(|p| p.name).as_deref(),
        Some("Pegawai 1")
    );
    Ok(())
}

#[tokio::test]
async fn profile_lookup_caches_negative_lookup_until_invalidated() -> TestResult {
    let server = MockServer::start().await;
    let missing_id = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .and(body_partial_json(json!({ "userIds": [missing_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .expect(2)
        .mount(&server)
        .await;

    let adapter = HttpProfileLookup::new(
        make_service_client(Duration::from_secs(3))?,
        server.uri(),
        Duration::from_secs(60),
    );
    assert!(lookup_one(&adapter, missing_id).await?.is_none());
    assert!(lookup_one(&adapter, missing_id).await?.is_none());
    adapter.invalidate(missing_id).await;
    assert!(lookup_one(&adapter, missing_id).await?.is_none());
    Ok(())
}

#[tokio::test]
async fn profile_lookup_invalidate_forces_refetch_of_cached_profile() -> TestResult {
    let server = MockServer::start().await;
    let present_id = Uuid::new_v4();
    let calls = Arc::new(AtomicUsize::new(0));
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .and(body_partial_json(json!({ "userIds": [present_id] })))
        .respond_with(FlipNameResponder {
            user_id: present_id,
            calls: Arc::clone(&calls),
        })
        .expect(2)
        .mount(&server)
        .await;

    let adapter = HttpProfileLookup::new(
        make_service_client(Duration::from_secs(3))?,
        server.uri(),
        Duration::from_secs(60),
    );
    assert_eq!(
        lookup_one(&adapter, present_id)
            .await?
            .map(|p| p.name)
            .as_deref(),
        Some("Nama Lama")
    );
    assert_eq!(
        lookup_one(&adapter, present_id)
            .await?
            .map(|p| p.name)
            .as_deref(),
        Some("Nama Lama")
    );
    adapter.invalidate(present_id).await;
    assert_eq!(
        lookup_one(&adapter, present_id)
            .await?
            .map(|p| p.name)
            .as_deref(),
        Some("Nama Baru")
    );
    Ok(())
}

#[tokio::test]
async fn profile_lookup_disables_cache_when_ttl_or_max_entries_zero() -> TestResult {
    let uid = Uuid::new_v4();
    for (ttl, max_entries) in [(Duration::ZERO, 100), (Duration::from_secs(60), 0)] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/profiles/batch"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [profile_json(uid, "Uncached", "1980-06-15")]
            })))
            .expect(2)
            .mount(&server)
            .await;

        let adapter = HttpProfileLookup::with_max_entries(
            make_service_client(Duration::from_secs(3))?,
            server.uri(),
            ttl,
            max_entries,
        );
        assert!(lookup_one(&adapter, uid).await?.is_some());
        assert!(lookup_one(&adapter, uid).await?.is_some());
    }
    Ok(())
}

#[tokio::test]
async fn profile_lookup_fails_closed_on_500_and_invalid_json() -> TestResult {
    let uid = Uuid::new_v4();
    let cases = [
        ResponseTemplate::new(500),
        ResponseTemplate::new(200).set_body_string("{bad-json"),
        ResponseTemplate::new(200)
            .set_body_json(json!({ "data": [profile_json(uid, "Bad", "not-a-date")] })),
    ];
    for resp in cases {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/profiles/batch"))
            .respond_with(resp)
            .mount(&server)
            .await;
        let adapter = HttpProfileLookup::new(
            make_service_client(Duration::from_secs(3))?,
            server.uri(),
            Duration::from_secs(60),
        );
        let err = adapter
            .find_by_user_ids(&[uid])
            .await
            .err()
            .ok_or("expected 503")?;
        assert_status(&err, StatusCode::SERVICE_UNAVAILABLE);
    }
    Ok(())
}

#[tokio::test]
async fn academic_lookup_fetches_employee_ids_and_fails_closed() -> TestResult {
    let server = MockServer::start().await;
    let year_id = Uuid::new_v4();
    let e1 = Uuid::new_v4();
    let e2 = Uuid::new_v4();

    Mock::given(method("GET"))
        .and(path("/teaching-assignments/employee-ids"))
        .and(query_param("academicYearId", year_id.to_string()))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [e1, e2] })))
        .expect(1)
        .mount(&server)
        .await;

    let adapter =
        HttpAcademicLookup::new(make_service_client(Duration::from_secs(3))?, server.uri());
    assert_eq!(
        adapter.list_employee_ids_for_academic_year(year_id).await?,
        vec![e1, e2]
    );

    for resp in [
        ResponseTemplate::new(500),
        ResponseTemplate::new(200).set_body_json(json!({ "data": ["not-a-uuid"] })),
    ] {
        let srv = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/teaching-assignments/employee-ids"))
            .respond_with(resp)
            .mount(&srv)
            .await;
        let err = HttpAcademicLookup::new(make_service_client(Duration::from_secs(3))?, srv.uri())
            .list_employee_ids_for_academic_year(year_id)
            .await
            .err()
            .ok_or("expected 503")?;
        assert_status(&err, StatusCode::SERVICE_UNAVAILABLE);
    }
    Ok(())
}

#[tokio::test]
async fn presence_is_period_closed_queries_expected_path() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/presence/periods/2026/5/closed"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": { "closed": true } })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let adapter =
        HttpPresenceLookup::new(make_service_client(Duration::from_secs(3))?, server.uri());
    assert!(adapter.is_period_closed(2026, 5).await?);
    Ok(())
}

#[tokio::test]
async fn presence_summarize_month_short_circuits_empty_and_maps_counts() -> TestResult {
    let server = MockServer::start().await;
    let u1 = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/daily-presences/monthly-summary"))
        .and(header("x-provisioning-token", TOKEN))
        .and(body_partial_json(
            json!({ "userIds": [u1], "year": 2026, "month": 5 }),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "userId": u1,
                "presentDays": 20,
                "absentDays": 1,
                "lateCount": 2,
                "lateMinutes": 15,
                "earlyLeaveCount": 0,
                "leaveDays": 1,
                "officialDutyDays": 2
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let adapter =
        HttpPresenceLookup::new(make_service_client(Duration::from_secs(3))?, server.uri());
    assert_eq!(adapter.summarize_month(&[], 2026, 5).await?, Vec::new());
    let rows = adapter.summarize_month(&[u1], 2026, 5).await?;
    assert_eq!(
        rows,
        vec![MonthlyPresenceSummary {
            user_id: u1,
            present_days: 20,
            absent_days: 1,
            late_count: 2,
            late_minutes: 15,
            early_leave_count: 0,
            leave_days: 1,
            official_duty_days: 2,
        }]
    );
    Ok(())
}

#[tokio::test]
async fn presence_is_period_closed_fails_closed_on_error_and_invalid_schema() -> TestResult {
    for resp in [
        ResponseTemplate::new(500),
        ResponseTemplate::new(200).set_body_json(json!({ "data": { "closed": "yes" } })),
    ] {
        let srv = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/presence/periods/2026/5/closed"))
            .respond_with(resp)
            .mount(&srv)
            .await;
        let err = HttpPresenceLookup::new(make_service_client(Duration::from_secs(3))?, srv.uri())
            .is_period_closed(2026, 5)
            .await
            .err()
            .ok_or("expected 503")?;
        assert_status(&err, StatusCode::SERVICE_UNAVAILABLE);
    }
    Ok(())
}

#[tokio::test]
async fn presence_summarize_month_fails_closed_on_error_and_invalid_schema() -> TestResult {
    let u1 = Uuid::new_v4();
    for resp in [
        ResponseTemplate::new(500),
        ResponseTemplate::new(200).set_body_json(json!({ "data": [{ "userId": u1 }] })),
        ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "userId": u1,
                "presentDays": -1,
                "absentDays": 0,
                "lateCount": 0,
                "lateMinutes": 0,
                "earlyLeaveCount": 0,
                "leaveDays": 0,
                "officialDutyDays": 0
            }]
        })),
    ] {
        let srv = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/daily-presences/monthly-summary"))
            .respond_with(resp)
            .mount(&srv)
            .await;
        let err = HttpPresenceLookup::new(make_service_client(Duration::from_secs(3))?, srv.uri())
            .summarize_month(&[u1], 2026, 5)
            .await
            .err()
            .ok_or("expected 503")?;
        assert_status(&err, StatusCode::SERVICE_UNAVAILABLE);
    }
    Ok(())
}
