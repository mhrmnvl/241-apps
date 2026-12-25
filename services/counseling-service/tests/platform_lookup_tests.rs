use std::time::Duration;

use axum::http::StatusCode;
use counseling_service::platform::academic_lookup::{AcademicLookupPort, HttpAcademicLookup};
use counseling_service::platform::employee_lookup::{EmployeeLookupPort, HttpEmployeeLookup};
use counseling_service::platform::profile_lookup::{HttpProfileLookup, ProfileLookupPort};
use counseling_service::platform::student_lookup::{
    HttpStudentLookup, StudentLookupPort, StudentSearchQuery,
};
use platform_core::service_client::ServiceClient;
use serde_json::json;
use uuid::Uuid;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn make_client() -> Result<ServiceClient, Box<dyn std::error::Error>> {
    Ok(ServiceClient::new(
        ServiceClient::build_http_client()?,
        "prov-token".to_owned(),
        Duration::from_secs(3),
    ))
}

#[tokio::test]
async fn student_lookup_search_directory_and_by_ids() -> TestResult {
    let server = MockServer::start().await;
    let (student_id, user_id, classroom_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());

    Mock::given(method("GET"))
        .and(path("/students/internal/search"))
        .and(query_param("search", "Ahmad Fauzi"))
        .and(query_param("limit", "10"))
        .and(header("x-provisioning-token", "prov-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": student_id, "userId": user_id, "nis": "241001", "nisn": "009911", "status": "ACTIVE", "fullName": "Ahmad Fauzi" }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/students/directory"))
        .and(query_param("status", "ACTIVE"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": student_id, "userId": user_id, "nis": "241001", "nisn": "009911", "activeClassroomId": classroom_id }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .and(body_json(json!({ "ids": [student_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": student_id, "userId": user_id, "nis": "241001" }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let adapter = HttpStudentLookup::new(make_client()?, server.uri());
    let searched = adapter
        .search(StudentSearchQuery {
            search: Some("Ahmad Fauzi".to_owned()),
            limit: Some(10),
        })
        .await?;
    assert_eq!(searched[0].full_name.as_deref(), Some("Ahmad Fauzi"));
    assert_eq!(
        adapter.list_active_directory().await?[0].active_classroom_id,
        Some(classroom_id)
    );
    assert_eq!(adapter.by_ids(&[]).await?, vec![]);
    assert_eq!(adapter.by_ids(&[student_id]).await?[0].nis, "241001");
    Ok(())
}

#[tokio::test]
async fn student_lookup_personal_data_parses_father_mother_and_guardian() -> TestResult {
    let server = MockServer::start().await;
    let (student_id, user_id) = (Uuid::new_v4(), Uuid::new_v4());

    Mock::given(method("POST"))
        .and(path("/students/personal-data/by-ids"))
        .and(header("x-provisioning-token", "prov-token"))
        .and(body_json(json!({ "ids": [student_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": student_id,
                "userId": user_id,
                "father": { "name": "H. Abdullah", "occupation": "Wiraswasta" },
                "mother": { "name": "Hj. Fatimah", "occupation": "Ibu Rumah Tangga" },
                "guardian": { "name": "Ustadz Hasan", "occupation": null }
            }]
        })))
        .mount(&server)
        .await;

    let adapter = HttpStudentLookup::new(make_client()?, server.uri());
    assert_eq!(adapter.personal_data_by_ids(&[]).await?, vec![]);
    let rows = adapter.personal_data_by_ids(&[student_id]).await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].father.as_ref().map(|p| p.name.as_str()),
        Some("H. Abdullah")
    );
    assert_eq!(
        rows[0].mother.as_ref().map(|p| p.name.as_str()),
        Some("Hj. Fatimah")
    );
    assert_eq!(
        rows[0].guardian.as_ref().map(|p| p.name.as_str()),
        Some("Ustadz Hasan")
    );
    Ok(())
}

#[tokio::test]
async fn student_lookup_personal_data_fails_closed_with_503() -> TestResult {
    let student_id = Uuid::new_v4();
    let err_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/students/personal-data/by-ids"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&err_server)
        .await;
    let failing = HttpStudentLookup::new(make_client()?, err_server.uri());
    let err = failing
        .personal_data_by_ids(&[student_id])
        .await
        .err()
        .ok_or("expected 503 on upstream 500")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);

    let bad_json = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/students/personal-data/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{not-json"))
        .mount(&bad_json)
        .await;
    let bad = HttpStudentLookup::new(make_client()?, bad_json.uri());
    let err = bad
        .personal_data_by_ids(&[student_id])
        .await
        .err()
        .ok_or("expected 503 on malformed json")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn academic_lookup_fetches_active_semester_list_and_classrooms() -> TestResult {
    let server = MockServer::start().await;
    let (semester_id, year_id, classroom_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());

    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .and(header("x-provisioning-token", "prov-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": semester_id, "academicYearId": year_id, "academicYearName": "2026/2027", "typeName": "Ganjil", "isActive": true, "startDate": "2026-07-13", "endDate": "2026-12-19" }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/semesters/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": semester_id, "academicYearId": year_id, "academicYearName": "2026/2027", "typeName": "Ganjil", "isActive": true }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/classrooms/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": classroom_id, "code": "8A", "name": null, "academicYearId": year_id, "gradeLevel": 8, "gradeName": "Kelas 8" }]
        })))
        .mount(&server)
        .await;

    let acad = HttpAcademicLookup::new(make_client()?, server.uri());
    let active = acad
        .active_semester()
        .await?
        .ok_or("expected active semester")?;
    assert_eq!(active.id, semester_id);
    assert_eq!(active.name, "Ganjil 2026/2027");
    assert_eq!(active.academic_year_id, Some(year_id));
    assert_eq!(acad.list_semesters().await?.len(), 1);
    assert_eq!(acad.list_classrooms().await?[0].name, "8A");
    Ok(())
}

#[tokio::test]
async fn employee_lookup_fetches_directory_and_fails_closed() -> TestResult {
    let server = MockServer::start().await;
    let (emp_id, user_id) = (Uuid::new_v4(), Uuid::new_v4());

    Mock::given(method("GET"))
        .and(path("/employees/directory"))
        .and(header("x-provisioning-token", "prov-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": emp_id, "userId": user_id, "nip": "198501012010011001", "positions": ["Guru BK"] }]
        })))
        .mount(&server)
        .await;

    let employee = HttpEmployeeLookup::new(make_client()?, server.uri());
    let rows = employee.list_directory().await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, emp_id);
    assert_eq!(rows[0].positions, vec!["Guru BK".to_owned()]);

    let err_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/employees/directory"))
        .respond_with(ResponseTemplate::new(502))
        .mount(&err_server)
        .await;
    let failing = HttpEmployeeLookup::new(make_client()?, err_server.uri());
    let err = failing
        .list_directory()
        .await
        .err()
        .ok_or("expected 503 on upstream 502")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn profile_lookup_resolves_cached_names() -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();

    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "userId": user_id, "name": "Ustadzah Aisyah" }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let prof = HttpProfileLookup::new(make_client()?, server.uri(), Duration::from_secs(60));
    assert_eq!(
        prof.resolve_names(&[user_id])
            .await?
            .get(&user_id)
            .map(String::as_str),
        Some("Ustadzah Aisyah")
    );
    assert_eq!(
        prof.resolve_names(&[user_id])
            .await?
            .get(&user_id)
            .map(String::as_str),
        Some("Ustadzah Aisyah")
    );
    Ok(())
}

#[tokio::test]
async fn profile_lookup_fetches_school_profile_and_null() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/school-units/profile"))
        .and(header("x-provisioning-token", "prov-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "name": "MTs Persis 241 Al-Ikhlash",
                "email": "info@mts241.sch.id",
                "phone": "022-5940123",
                "nsm": "121232040123",
                "npsn": "20278901",
                "address": "Bandung, Jawa Barat"
            }
        })))
        .mount(&server)
        .await;

    let prof = HttpProfileLookup::new(make_client()?, server.uri(), Duration::from_secs(60));
    let school = prof
        .get_school_profile()
        .await?
        .ok_or("expected school profile")?;
    assert_eq!(school.name, "MTs Persis 241 Al-Ikhlash");
    assert_eq!(school.nsm.as_deref(), Some("121232040123"));

    let null_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/school-units/profile"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&null_server)
        .await;
    let empty_prof =
        HttpProfileLookup::new(make_client()?, null_server.uri(), Duration::from_secs(60));
    assert!(empty_prof.get_school_profile().await?.is_none());
    Ok(())
}
