use std::time::Duration;

use crate::common::{TestResult, make_service_client as make_client};
use assessment_service::platform::academic_lookup::HttpAcademicLookup;
use assessment_service::platform::hr_lookup::HttpHrLookup;
use assessment_service::platform::profile_lookup::HttpProfileLookup;
use assessment_service::shared::signers::{
    DEFAULT_PASSING_SCORE, resolve_default_passing_score, resolve_homeroom_semester,
    resolve_print_school_header, resolve_signers,
};
use assessment_service::shared::types::{PrintSchoolHeader, SignerDto, SignersDto};
use reqwest::StatusCode;
use serde_json::{Value, json};
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn signers_and_homeroom_helpers_resolve_and_fallback() -> TestResult {
    let server = MockServer::start().await;
    let cls_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let principal_uid = Uuid::new_v4();
    let wali_uid = Uuid::new_v4();
    mount_signer_mocks(&server, cls_id, sem_id, principal_uid, wali_uid).await;

    let client = make_client(Duration::from_secs(3))?;
    let acad = HttpAcademicLookup::new(client.clone(), server.uri());
    let prof = HttpProfileLookup::new(client.clone(), server.uri(), Duration::ZERO);
    let hr = HttpHrLookup::new(client, server.uri());
    verify_signers_cases(&acad, &prof, &hr, cls_id, sem_id).await?;
    verify_homeroom_and_header(&acad, &prof, sem_id).await
}

async fn verify_signers_cases(
    acad: &HttpAcademicLookup,
    prof: &HttpProfileLookup,
    hr: &HttpHrLookup,
    cls_id: Uuid,
    sem_id: Uuid,
) -> TestResult {
    let blank = SignerDto {
        name: None,
        number_label: "NIP".to_owned(),
        number: None,
    };
    let no_role = resolve_signers(acad, prof, hr, None, Some(cls_id), Some(sem_id)).await;
    assert_eq!(no_role.principal, blank);
    assert_eq!(no_role.homeroom.number_label, "NIP");
    assert_eq!(no_role.homeroom.number.as_deref(), None);
    let with_role = resolve_signers(
        acad,
        prof,
        hr,
        Some("HEAD_ROLE"),
        Some(cls_id),
        Some(sem_id),
    )
    .await;
    assert_eq!(with_role.principal.name.as_deref(), Some("Kepala Madrasah"));
    assert_eq!(with_role.principal.number_label, "NIP");
    assert_eq!(with_role.principal.number.as_deref(), Some("197001"));

    let err_server = MockServer::start().await;
    let err_client = make_client(Duration::from_secs(3))?;
    let err_signers = resolve_signers(
        &HttpAcademicLookup::new(err_client.clone(), err_server.uri()),
        &HttpProfileLookup::new(err_client.clone(), err_server.uri(), Duration::ZERO),
        &HttpHrLookup::new(err_client, err_server.uri()),
        Some("HEAD_ROLE"),
        Some(cls_id),
        Some(sem_id),
    )
    .await;
    assert_eq!(
        err_signers,
        SignersDto {
            principal: blank.clone(),
            homeroom: blank
        }
    );
    Ok(())
}

async fn verify_homeroom_and_header(
    acad: &HttpAcademicLookup,
    prof: &HttpProfileLookup,
    sem_id: Uuid,
) -> TestResult {
    let sem = resolve_homeroom_semester(acad, None).await?;
    assert_eq!(sem.id, sem_id);
    assert!(sem.is_even);
    let missing = resolve_homeroom_semester(acad, Some(Uuid::new_v4())).await;
    assert!(missing.is_err_and(|err| err.status_code() == StatusCode::NOT_FOUND));
    assert_eq!(
        resolve_default_passing_score(acad).await?,
        DEFAULT_PASSING_SCORE
    );
    assert_eq!(
        resolve_print_school_header(prof).await?,
        PrintSchoolHeader {
            name: Some("MTs Persis 241".to_owned()),
            address_lines: vec!["Jl. Satu, Garut".to_owned()],
        }
    );
    Ok(())
}

async fn mount_signer_mocks(
    server: &MockServer,
    cls_id: Uuid,
    sem_id: Uuid,
    principal_uid: Uuid,
    wali_uid: Uuid,
) {
    mount_signer_profile_mocks(server, cls_id, principal_uid, wali_uid).await;
    Mock::given(method("GET")).and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": sem_id, "academicYearId": Uuid::new_v4(), "typeName": "Genap", "academicYearName": "2026/2027" }
        })))
        .mount(server).await;
    Mock::given(method("GET"))
        .and(path_regex_missing_semester())
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/academic-settings/summary"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "defaultPassingScore": null, "weeklyHolidays": [5] }
        })))
        .mount(server)
        .await;
}

async fn mount_signer_profile_mocks(
    server: &MockServer,
    cls_id: Uuid,
    principal_uid: Uuid,
    wali_uid: Uuid,
) {
    Mock::given(method("GET"))
        .and(path("/school-units/profile"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "name": "MTs Persis 241", "address": "Jl. Satu, Garut" }
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/profiles/by-role/HEAD_ROLE"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [principal_uid] })))
        .mount(server)
        .await;
    Mock::given(method("GET")).and(path(format!("/classrooms/{cls_id}/context")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "classroom": {}, "supervisor": { "employeeId": Uuid::new_v4(), "employee": { "userId": wali_uid } } }
        })))
        .mount(server).await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(move |req: &wiremock::Request| {
            let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let uid = body["userIds"][0].as_str().unwrap_or("");
            let name = if uid == principal_uid.to_string() {
                "Kepala Madrasah"
            } else {
                "Ustadz Wali"
            };
            ResponseTemplate::new(200).set_body_json(json!({ "data": [{
                "userId": uid, "username": "id", "isActive": true, "name": name,
                "gender": "MALE", "nik": "1", "birthPlace": "Garut", "birthDate": "1980-01-01"
            }]}))
        })
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{principal_uid}/numbers")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "nip": "197001", "nuptk": "99" } })),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{wali_uid}/numbers")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "nip": null, "nuptk": "7788" } })),
        )
        .mount(server)
        .await;
}

fn path_regex_missing_semester() -> wiremock::matchers::PathRegexMatcher {
    wiremock::matchers::path_regex(r"^/semesters/[0-9a-f-]+/context$")
}
