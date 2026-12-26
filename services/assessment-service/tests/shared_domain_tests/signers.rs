use std::time::Duration;

use crate::common::{TestResult, make_service_client as make_client};
use assessment_service::clients::academic_lookup::HttpAcademicLookup;
use assessment_service::clients::employee_lookup::HttpEmployeeLookup;
use assessment_service::clients::profile_lookup::HttpProfileLookup;
use assessment_service::shared::signers::{
    DEFAULT_PASSING_SCORE, resolve_default_passing_score, resolve_homeroom_semester,
    resolve_print_school_header, resolve_signers,
};
use assessment_service::shared::types::{PrintSchoolHeader, SignerDto, SignersDto};
use reqwest::StatusCode;
use serde_json::{Value, json};
use uuid::Uuid;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn signers_and_homeroom_helpers_resolve_and_fallback() -> TestResult {
    let server = MockServer::start().await;
    let cls_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let homeroom_user_id = Uuid::new_v4();
    mount_signer_mocks(&server, cls_id, sem_id, homeroom_user_id).await;

    let client = make_client(Duration::from_secs(3))?;
    let acad = HttpAcademicLookup::new(client.clone(), server.uri());
    let prof = HttpProfileLookup::new(client.clone(), server.uri(), Duration::ZERO);
    let employee = HttpEmployeeLookup::new(client, server.uri());
    verify_signers_cases(&acad, &prof, &employee, cls_id, sem_id).await?;
    verify_homeroom_and_header(&acad, &prof, sem_id).await
}

async fn verify_signers_cases(
    acad: &HttpAcademicLookup,
    prof: &HttpProfileLookup,
    employee: &HttpEmployeeLookup,
    cls_id: Uuid,
    sem_id: Uuid,
) -> TestResult {
    let blank = SignerDto {
        name: None,
        number_label: "NIP".to_owned(),
        number: None,
    };
    let signers = resolve_signers(acad, prof, employee, Some(cls_id), Some(sem_id)).await;
    assert_eq!(signers.homeroom.number_label, "NIP");
    assert_eq!(signers.homeroom.number.as_deref(), None);
    assert_eq!(signers.principal.name.as_deref(), Some("Ustadz Kepala"));
    assert_eq!(signers.principal.number_label, "NIP");
    assert_eq!(signers.principal.number.as_deref(), Some("197001"));

    let vacant = MockServer::start().await;
    mount_officials(&vacant, json!([])).await;
    let vacant_employee =
        HttpEmployeeLookup::new(make_client(Duration::from_secs(3))?, vacant.uri());
    let without_principal = resolve_signers(acad, prof, &vacant_employee, None, None).await;
    assert_eq!(without_principal.principal, blank);

    let err_server = MockServer::start().await;
    let err_client = make_client(Duration::from_secs(3))?;
    let err_signers = resolve_signers(
        &HttpAcademicLookup::new(err_client.clone(), err_server.uri()),
        &HttpProfileLookup::new(err_client.clone(), err_server.uri(), Duration::ZERO),
        &HttpEmployeeLookup::new(err_client, err_server.uri()),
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
    homeroom_user_id: Uuid,
) {
    mount_signer_profile_mocks(server, cls_id, homeroom_user_id).await;
    Mock::given(method("GET")).and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": sem_id, "academicYearId": Uuid::new_v4(), "typeCode": "EVEN", "typeName": "Genap", "academicYearName": "2026/2027" }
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

async fn mount_signer_profile_mocks(server: &MockServer, cls_id: Uuid, homeroom_user_id: Uuid) {
    Mock::given(method("GET"))
        .and(path("/school-units/profile"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "name": "MTs Persis 241", "address": "Jl. Satu, Garut" }
        })))
        .mount(server)
        .await;
    mount_officials(
        server,
        json!([{
            "code": "PRINCIPAL", "employeeId": Uuid::new_v4(), "name": "Ustadz Kepala",
            "title": "Kepala Madrasah", "nip": "197001"
        }]),
    )
    .await;
    Mock::given(method("GET")).and(path(format!("/classrooms/{cls_id}/context")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "classroom": {}, "supervisor": { "employeeId": Uuid::new_v4(), "employee": { "userId": homeroom_user_id } } }
        })))
        .mount(server).await;
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [{
            "userId": homeroom_user_id, "username": "id", "isActive": true, "name": "Ustadz Wali",
            "gender": "MALE", "nik": "1", "birthPlace": "Garut", "birthDate": "1980-01-01"
        }]})))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/employees/by-user/{homeroom_user_id}/numbers"
        )))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "nip": null, "nuptk": "7788" } })),
        )
        .mount(server)
        .await;
}

async fn mount_officials(server: &MockServer, officials: Value) {
    Mock::given(method("GET"))
        .and(path("/employees/officials"))
        .and(query_param("codes", "PRINCIPAL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": officials })))
        .mount(server)
        .await;
}

fn path_regex_missing_semester() -> wiremock::matchers::PathRegexMatcher {
    wiremock::matchers::path_regex(r"^/semesters/[0-9a-f-]+/context$")
}
