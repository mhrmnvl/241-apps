use std::net::TcpListener;
use std::time::Duration;

use admission_service::clients::account_provisioning::{
    AccountLookupResult, AccountProvisioningPort, HttpAccountProvisioning, ProvisionAccountInput,
};
use admission_service::clients::option_lists::OptionListKey;
use admission_service::clients::reference_lookup::{
    AcademicTimeline, GradeRef, HttpReferenceLookup, NamedRef, ReferenceLookupPort,
};
use admission_service::clients::region_lookup::{
    HttpRegionLookup, RegionLevel, RegionLookupPort, RegionRef,
};
use admission_service::clients::student_enrollment::{
    EnrollAddressPayload, EnrollParentPayload, EnrollProfilePayload, EnrollStudentPayload,
    HttpStudentEnrollment, StudentEnrollmentPort, StudentNis,
};
use admission_service::shared::enums::ParentRelation;
use http::StatusCode;
use serde_json::json;
use service_kit::error::Refusal;
use service_kit::gender::UserGender;
use service_kit::service_client::ServiceClient;
use uuid::Uuid;
use wiremock::matchers::{
    bearer_token, body_json, body_partial_json, header, method, path, query_param,
};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PROV_TOKEN: &str = "prov-secret";

fn unused_local_url() -> Result<String, Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;
    drop(listener);
    Ok(format!("http://{addr}"))
}

fn service_client() -> Result<ServiceClient, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    Ok(ServiceClient::new(
        http,
        PROV_TOKEN.to_owned(),
        Duration::from_secs(2),
    ))
}

fn account_client(base_url: &str) -> Result<HttpAccountProvisioning, Box<dyn std::error::Error>> {
    Ok(HttpAccountProvisioning::new(service_client()?, base_url))
}

fn reference_client(
    academic_url: &str,
    identity_url: &str,
) -> Result<HttpReferenceLookup, Box<dyn std::error::Error>> {
    Ok(HttpReferenceLookup::new(
        service_client()?,
        academic_url,
        identity_url,
    ))
}

fn region_client(identity_url: &str) -> Result<HttpRegionLookup, Box<dyn std::error::Error>> {
    Ok(HttpRegionLookup::new(service_client()?, identity_url))
}

fn enrollment_client(
    base_url: Option<String>,
) -> Result<HttpStudentEnrollment, Box<dyn std::error::Error>> {
    Ok(HttpStudentEnrollment::new(service_client()?, base_url))
}

fn sample_provision_input() -> ProvisionAccountInput {
    ProvisionAccountInput {
        username: "calon@mts241.sch.id".to_owned(),
        password_hash: "$argon2id$v=19$m=19456,t=2,p=1$salt$hash".to_owned(),
        role_code: Some("APPLICANT".to_owned()),
    }
}

fn sample_enroll_profile() -> EnrollProfilePayload {
    let student_birth = jiff::civil::date(2013, 5, 10);
    EnrollProfilePayload {
        name: "Ahmad Fauzi".to_owned(),
        nik: "3204011005130001".to_owned(),
        gender: UserGender::Male,
        birth_place: "Garut".to_owned(),
        birth_date: student_birth,
        email: Some("ahmad@example.com".to_owned()),
        phone: Some("081234567890".to_owned()),
        religion_id: None,
    }
}

fn sample_enroll_parent(occ_id: Uuid, edu_id: Uuid) -> EnrollParentPayload {
    let parent_birth = jiff::civil::date(1985, 3, 2);
    EnrollParentPayload {
        name: "Budi Fauzi".to_owned(),
        nik: "3204010203850002".to_owned(),
        birth_place: "Bandung".to_owned(),
        birth_date: parent_birth,
        email: None,
        phone: Some("081299998888".to_owned()),
        occupation_id: occ_id,
        education_id: Some(edu_id),
        income: Some("BETWEEN_1M_2M".to_owned()),
        relation: ParentRelation::Father,
        is_primary: true,
    }
}

fn sample_enroll_address() -> EnrollAddressPayload {
    EnrollAddressPayload {
        street: "Jl. Merdeka No. 1".to_owned(),
        rt: "01".to_owned(),
        rw: "02".to_owned(),
        village: "Sukamaju".to_owned(),
        district: "Tarogong".to_owned(),
        city: "Garut".to_owned(),
        province: "Jawa Barat".to_owned(),
        country: None,
        postal_code: "44151".to_owned(),
    }
}

fn sample_enroll_payload(
    app_id: Uuid,
    user_id: Uuid,
    grade_id: Uuid,
    occ_id: Uuid,
    edu_id: Uuid,
) -> EnrollStudentPayload {
    EnrollStudentPayload {
        application_id: Some(app_id),
        user_id,
        nis: "262707001".to_owned(),
        nisn: "0131234567".to_owned(),
        grade_id: Some(grade_id),
        classroom_id: None,
        profile: sample_enroll_profile(),
        parents: vec![sample_enroll_parent(occ_id, edu_id)],
        address: Some(sample_enroll_address()),
        child_order: Some(1),
        sibling_count: Some(2),
        previous_school_name: Some("SDN 1".to_owned()),
        previous_school_npsn: Some("20201234".to_owned()),
        previous_school_address: Some("Garut".to_owned()),
    }
}

#[tokio::test]
async fn account_provision_sends_applicant_role() -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    let input = sample_provision_input();
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .and(header("x-provisioning-token", PROV_TOKEN))
        .and(body_partial_json(json!({
            "username": "calon@mts241.sch.id",
            "passwordHash": "$argon2id$v=19$m=19456,t=2,p=1$salt$hash",
            "roleCode": "APPLICANT"
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "data": { "id": user_id }
        })))
        .mount(&server)
        .await;

    let created = account_client(&server.uri())?.provision(&input).await?;
    assert_eq!(created.id, user_id);
    Ok(())
}

#[tokio::test]
async fn account_provision_maps_409_conflict_and_missing_id_to_503() -> TestResult {
    let server = MockServer::start().await;
    let input = sample_provision_input();
    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "code": "DUPLICATE_USERNAME",
            "message": "Duplicate username"
        })))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    let client = account_client(&server.uri())?;
    let conflict = client
        .provision(&input)
        .await
        .err()
        .ok_or("expected 409 conflict")?;
    assert_eq!(conflict.status_code(), StatusCode::CONFLICT);
    assert_eq!(conflict.into_refusal().code, "EMAIL_ALREADY_REGISTERED");

    Mock::given(method("POST"))
        .and(path("/accounts"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "data": {}
        })))
        .mount(&server)
        .await;
    let missing_id = client
        .provision(&input)
        .await
        .err()
        .ok_or("expected 503 on missing id")?;
    assert_eq!(missing_id.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn account_lookup_and_find_summary_handle_found_and_404() -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    let missing_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("username", "calon+1@mts241.sch.id"))
        .and(header("x-provisioning-token", PROV_TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "usernameTaken": true, "nikOwnerId": null }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/accounts/{user_id}")))
        .and(header("x-provisioning-token", PROV_TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "id": user_id.to_string(),
                "username": "calon+1@mts241.sch.id",
                "lastLoginAt": "2026-07-01T10:00:00Z"
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/accounts/{missing_id}")))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;

    let client = account_client(&server.uri())?;
    assert_eq!(
        client.lookup("calon+1@mts241.sch.id").await?,
        AccountLookupResult {
            username_taken: true,
            nik_owner_id: None,
        }
    );
    let summary = client
        .find_summary(user_id)
        .await?
        .ok_or("expected account summary")?;
    assert_eq!(summary.id, user_id);
    assert_eq!(summary.username, "calon+1@mts241.sch.id");
    assert!(summary.last_login_at.is_some());
    assert_eq!(client.find_summary(missing_id).await?, None);
    Ok(())
}

#[tokio::test]
async fn account_deprovision_and_unreachable_server_map_to_503() -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{user_id}")))
        .and(header("x-provisioning-token", PROV_TOKEN))
        .respond_with(ResponseTemplate::new(204))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    let client = account_client(&server.uri())?;
    client.deprovision(user_id).await?;
    Mock::given(method("DELETE"))
        .and(path(format!("/accounts/{user_id}/take-back")))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    client.take_back(user_id).await?;

    let down = account_client(&unused_local_url()?)?;
    for err in [
        down.provision(&sample_provision_input()).await.err(),
        down.lookup("a@b.id").await.err(),
        down.find_summary(user_id).await.err(),
        down.deprovision(user_id).await.err(),
    ] {
        assert_eq!(
            err.map(|e| e.status_code()),
            Some(StatusCode::SERVICE_UNAVAILABLE)
        );
    }
    Ok(())
}

#[tokio::test]
async fn reference_lookup_years_and_first_semester_selects_lowest_sequence() -> TestResult {
    let academic = MockServer::start().await;
    let identity = MockServer::start().await;
    let y1 = Uuid::new_v4();
    let y2 = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/academic-years/by-ids"))
        .and(header("x-provisioning-token", PROV_TOKEN))
        .and(body_json(json!({ "ids": [y1, y2] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": y1, "name": "2026/2027" }]
        })))
        .mount(&academic)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{y1}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": Uuid::new_v4(), "academicYearId": Uuid::new_v4(), "typeCode": "EVEN", "sequence": 2, "academicYearName": "2026/2027", "startDate": "2027-01-04", "endDate": "2027-06-19" },
                { "id": Uuid::new_v4(), "academicYearId": Uuid::new_v4(), "typeCode": "ODD", "sequence": 1, "academicYearName": "2026/2027", "startDate": "2026-07-13", "endDate": null }
            ]
        })))
        .mount(&academic)
        .await;

    let client = reference_client(&academic.uri(), &identity.uri())?;
    assert_eq!(
        client.list_academic_years(&[y1, y1, y2]).await?,
        vec![NamedRef {
            id: y1,
            name: "2026/2027".to_owned()
        }]
    );
    assert_eq!(
        client.list_academic_years(&[]).await?,
        Vec::<NamedRef>::new()
    );
    assert_eq!(
        client.first_semester_of(y1).await?,
        Some(AcademicTimeline {
            year_id: y1,
            year_name: Some("2026/2027".to_owned()),
            start_date: Some(jiff::civil::date(2026, 7, 13)),
            end_date: None,
        })
    );
    Ok(())
}

#[tokio::test]
async fn reference_lookup_semester_empty_and_bad_date_behave_cleanly() -> TestResult {
    let academic = MockServer::start().await;
    let identity = MockServer::start().await;
    let y_empty = Uuid::new_v4();
    let y_bad = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{y_empty}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(&academic)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/semesters/by-academic-year/{y_bad}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": Uuid::new_v4(), "academicYearId": Uuid::new_v4(), "typeCode": "ODD", "sequence": 1, "startDate": "not-a-date", "endDate": null }]
        })))
        .mount(&academic)
        .await;

    let client = reference_client(&academic.uri(), &identity.uri())?;
    assert_eq!(client.first_semester_of(y_empty).await?, None);
    assert_eq!(
        client
            .first_semester_of(y_bad)
            .await
            .err()
            .map(|e| e.status_code()),
        Some(StatusCode::SERVICE_UNAVAILABLE)
    );
    Ok(())
}

#[tokio::test]
async fn reference_lookup_grades_route_correctly() -> TestResult {
    let academic = MockServer::start().await;
    let identity = MockServer::start().await;
    let grade_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/grades/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": grade_id, "level": 7, "name": "VII" }]
        })))
        .mount(&academic)
        .await;
    Mock::given(method("POST"))
        .and(path("/grades/by-ids"))
        .and(body_json(json!({ "ids": [grade_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": grade_id, "level": 7, "name": null }]
        })))
        .mount(&academic)
        .await;

    let client = reference_client(&academic.uri(), &identity.uri())?;
    assert_eq!(
        client.active_grades().await?,
        vec![GradeRef {
            id: grade_id,
            level: 7,
            name: Some("VII".to_owned())
        }]
    );
    assert_eq!(
        client.list_grades(&[grade_id, grade_id]).await?,
        vec![GradeRef {
            id: grade_id,
            level: 7,
            name: None
        }]
    );
    assert_eq!(client.list_grades(&[]).await?, Vec::<GradeRef>::new());
    Ok(())
}

#[tokio::test]
async fn reference_lookup_religions_route_to_identity_service() -> TestResult {
    let academic = MockServer::start().await;
    let identity = MockServer::start().await;
    let religion_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/religions/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": religion_id.to_string(), "name": "Islam", "isActive": true }]
        })))
        .mount(&identity)
        .await;
    Mock::given(method("POST"))
        .and(path("/religions/by-ids"))
        .and(body_json(json!({ "ids": [religion_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": religion_id.to_string(), "name": "Islam", "isActive": true }]
        })))
        .mount(&identity)
        .await;

    let client = reference_client(&academic.uri(), &identity.uri())?;
    assert_eq!(client.active_religions().await?.len(), 1);
    assert_eq!(
        client.list_religions(&[religion_id, religion_id]).await?,
        vec![NamedRef {
            id: religion_id,
            name: "Islam".to_owned()
        }]
    );
    assert_eq!(client.list_religions(&[]).await?, Vec::<NamedRef>::new());
    Ok(())
}

#[tokio::test]
async fn reference_lookup_occupations_and_educations_dedup_and_short_circuit() -> TestResult {
    let academic = MockServer::start().await;
    let identity = MockServer::start().await;
    let occ_id = Uuid::new_v4();
    let edu_id = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/occupations/by-ids"))
        .and(body_json(json!({ "ids": [occ_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": occ_id, "name": "Petani", "isActive": true }]
        })))
        .mount(&academic)
        .await;
    Mock::given(method("POST"))
        .and(path("/educations/by-ids"))
        .and(body_json(json!({ "ids": [edu_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": edu_id, "name": "S1", "isActive": true }]
        })))
        .mount(&academic)
        .await;

    let client = reference_client(&academic.uri(), &identity.uri())?;
    assert_eq!(
        client.list_occupations(&[occ_id, occ_id]).await?,
        vec![NamedRef {
            id: occ_id,
            name: "Petani".to_owned()
        }]
    );
    assert_eq!(
        client.list_educations(&[edu_id, edu_id]).await?,
        vec![NamedRef {
            id: edu_id,
            name: "S1".to_owned()
        }]
    );
    assert_eq!(client.list_occupations(&[]).await?, Vec::<NamedRef>::new());
    assert_eq!(client.list_educations(&[]).await?, Vec::<NamedRef>::new());
    Ok(())
}

#[tokio::test]
async fn reference_lookup_handles_all_17_option_lists() -> TestResult {
    let academic = MockServer::start().await;
    let identity = MockServer::start().await;
    let item_id = Uuid::new_v4();

    for key in OptionListKey::ALL {
        let slug = key.slug();
        Mock::given(method("GET"))
            .and(path(format!("/{slug}/active")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "id": item_id, "name": slug, "isActive": true }]
            })))
            .mount(&academic)
            .await;
        Mock::given(method("POST"))
            .and(path(format!("/{slug}/by-ids")))
            .and(body_json(json!({ "ids": [item_id] })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "id": item_id, "name": slug, "isActive": false }]
            })))
            .mount(&academic)
            .await;
    }

    let client = reference_client(&academic.uri(), &identity.uri())?;
    for key in OptionListKey::ALL {
        let active = client.active_options(key).await?;
        assert_eq!(active.len(), 1);
        assert!(active[0].is_active);
        let by_ids = client.options_by_ids(key, &[item_id, item_id]).await?;
        assert_eq!(by_ids.len(), 1);
        assert!(!by_ids[0].is_active);
        assert_eq!(client.options_by_ids(key, &[]).await?.len(), 0);
    }
    Ok(())
}

#[tokio::test]
async fn reference_lookup_maps_non_2xx_and_invalid_json_to_503() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/grades/active"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/religions/active"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{not-json"))
        .mount(&server)
        .await;

    let client = reference_client(&server.uri(), &server.uri())?;
    assert_eq!(
        client.active_grades().await.err().map(|e| e.status_code()),
        Some(StatusCode::SERVICE_UNAVAILABLE)
    );
    assert_eq!(
        client
            .active_religions()
            .await
            .err()
            .map(|e| e.status_code()),
        Some(StatusCode::SERVICE_UNAVAILABLE)
    );
    Ok(())
}

#[tokio::test]
async fn region_lookup_dedups_short_circuits_empty_and_maps_503() -> TestResult {
    let identity = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/regions/by-codes"))
        .and(header("x-provisioning-token", PROV_TOKEN))
        .and(body_json(json!({ "codes": ["32", "32.05"] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "code": "32", "name": "JAWA BARAT", "level": "PROVINCE", "parentCode": null },
                { "code": "32.05", "name": "KAB. GARUT", "level": "REGENCY", "parentCode": "32" }
            ]
        })))
        .up_to_n_times(1)
        .mount(&identity)
        .await;

    let client = region_client(&identity.uri())?;
    assert_eq!(client.by_codes(&[]).await?, Vec::<RegionRef>::new());
    assert_eq!(identity.received_requests().await.map(|r| r.len()), Some(0));

    let rows = client
        .by_codes(&["32".to_owned(), "32".to_owned(), "32.05".to_owned()])
        .await?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].level, RegionLevel::Province);
    assert_eq!(rows[1].parent_code.as_deref(), Some("32"));

    Mock::given(method("POST"))
        .and(path("/regions/by-codes"))
        .respond_with(ResponseTemplate::new(400))
        .mount(&identity)
        .await;
    assert_eq!(
        client
            .by_codes(&["99".to_owned()])
            .await
            .err()
            .map(|e| e.status_code()),
        Some(StatusCode::SERVICE_UNAVAILABLE)
    );
    Ok(())
}

fn expected_enroll_json(
    app_id: Uuid,
    user_id: Uuid,
    grade_id: Uuid,
    occ_id: Uuid,
    edu_id: Uuid,
) -> serde_json::Value {
    json!({
        "applicationId": app_id,
        "userId": user_id,
        "nis": "262707001",
        "nisn": "0131234567",
        "gradeId": grade_id,
        "profile": {
            "name": "Ahmad Fauzi",
            "nik": "3204011005130001",
            "gender": "MALE",
            "birthPlace": "Garut",
            "birthDate": "2013-05-10",
            "email": "ahmad@example.com",
            "phone": "081234567890"
        },
        "parents": [{
            "name": "Budi Fauzi",
            "nik": "3204010203850002",
            "birthPlace": "Bandung",
            "birthDate": "1985-03-02",
            "phone": "081299998888",
            "occupationId": occ_id,
            "educationId": edu_id,
            "income": "BETWEEN_1M_2M",
            "relation": "FATHER",
            "isPrimary": true
        }],
        "address": {
            "street": "Jl. Merdeka No. 1",
            "rt": "01",
            "rw": "02",
            "village": "Sukamaju",
            "district": "Tarogong",
            "city": "Garut",
            "province": "Jawa Barat",
            "postalCode": "44151"
        },
        "childOrder": 1,
        "siblingCount": 2,
        "previousSchoolName": "SDN 1",
        "previousSchoolNpsn": "20201234",
        "previousSchoolAddress": "Garut"
    })
}

#[tokio::test]
async fn student_enroll_forwards_bearer_and_education_id() -> TestResult {
    let server = MockServer::start().await;
    let app_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();
    let occ_id = Uuid::new_v4();
    let edu_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let payload = sample_enroll_payload(app_id, user_id, grade_id, occ_id, edu_id);

    Mock::given(method("POST"))
        .and(path("/students/enroll"))
        .and(bearer_token("admin-jwt"))
        .and(body_json(expected_enroll_json(
            app_id, user_id, grade_id, occ_id, edu_id,
        )))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "statusCode": 201,
            "data": {
                "studentId": student_id,
                "parentsLinked": 1,
                "enrollmentCreated": false,
                "alreadyEnrolled": false
            }
        })))
        .mount(&server)
        .await;

    let result = enrollment_client(Some(server.uri()))?
        .enroll(&payload, "admin-jwt")
        .await?;
    assert_eq!(result.student_id, student_id);
    assert_eq!(result.parents_linked, 1);
    Ok(())
}

#[tokio::test]
async fn student_enroll_returns_503_when_unconfigured_or_unreachable() -> TestResult {
    let payload = sample_enroll_payload(
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    for url in [None, Some(unused_local_url()?)] {
        let refused = enrollment_client(url)?.enroll(&payload, "admin-jwt").await;
        assert_eq!(
            refused.err().map(|e| e.status_code()),
            Some(StatusCode::SERVICE_UNAVAILABLE)
        );
    }
    Ok(())
}

#[tokio::test]
async fn student_enroll_propagates_400_403_404_409_and_save_nis_sends_the_list_with_bearer()
-> TestResult {
    let server = MockServer::start().await;
    let payload = sample_enroll_payload(
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let client = enrollment_client(Some(server.uri()))?;

    for (status, code) in [
        (400_u16, "FIELD_INVALID"),
        (403_u16, "PERMISSION_REQUIRED"),
        (404_u16, "CLASSROOM_NOT_FOUND"),
        (409_u16, "NIS_CONFLICT"),
    ] {
        let body = json!({ "code": code, "data": { "value": "2627" } });
        Mock::given(method("POST"))
            .and(path("/students/enroll"))
            .respond_with(ResponseTemplate::new(status).set_body_json(body))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        let err = client
            .enroll(&payload, "tok")
            .await
            .err()
            .ok_or("expected upstream error")?;
        assert_eq!(err.status_code().as_u16(), status);
        let expected = Refusal::new(code).with("value", "2627");
        assert_eq!(err.into_refusal(), expected);
    }

    let student_id = Uuid::new_v4();
    let entries = [StudentNis {
        student_id,
        nis: "262707002".to_owned(),
    }];
    Mock::given(method("PUT"))
        .and(path("/students/nis"))
        .and(bearer_token("tok"))
        .and(body_json(json!({
            "students": [{ "studentId": student_id, "nis": "262707002" }]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": [student_id]
        })))
        .mount(&server)
        .await;
    assert_eq!(client.save_nis(&entries, "tok").await?, [student_id]);
    Ok(())
}

#[tokio::test]
async fn student_save_nis_handles_missing_url_and_conflict() -> TestResult {
    let server = MockServer::start().await;
    let entries = [StudentNis {
        student_id: Uuid::new_v4(),
        nis: "262707002".to_owned(),
    }];
    Mock::given(method("PUT"))
        .and(path("/students/nis"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "statusCode": 409,
            "code": "NIS_CONFLICT"
        })))
        .mount(&server)
        .await;

    let err = enrollment_client(Some(server.uri()))?
        .save_nis(&entries, "tok")
        .await
        .err()
        .ok_or("expected 409")?;
    assert_eq!(err.status_code(), StatusCode::CONFLICT);
    assert_eq!(err.into_refusal().code, "NIS_CONFLICT");

    let unconfigured = enrollment_client(None)?
        .save_nis(&entries, "tok")
        .await
        .err()
        .ok_or("expected 503")?;
    assert_eq!(unconfigured.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}
