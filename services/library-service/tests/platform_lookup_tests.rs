use std::time::Duration;

use library_service::clients::academic_lookup::{AcademicLookupPort, HttpAcademicLookup};
use library_service::clients::employee_lookup::{EmployeeLookupPort, HttpEmployeeLookup};
use library_service::clients::profile_lookup::{HttpProfileLookup, ProfileLookupPort};
use library_service::clients::student_lookup::{
    HttpStudentLookup, StudentLookupPort, StudentSearchQuery,
};
use platform_core::service_client::ServiceClient;
use serde_json::json;
use uuid::Uuid;
use wiremock::matchers::{header, method, path, query_param};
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
async fn student_lookup_resolves_by_user_and_search() -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();

    Mock::given(method("GET"))
        .and(path(format!("/students/by-user/{user_id}")))
        .and(header("x-provisioning-token", "prov-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "studentId": student_id, "status": "ACTIVE" }
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/students/options"))
        .and(query_param("search", "Ahmad"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": student_id, "userId": user_id, "nis": "241001", "status": "ACTIVE", "name": "Ahmad" }]
        })))
        .mount(&server)
        .await;

    let adapter = HttpStudentLookup::new(make_client()?, server.uri());
    let by_user = adapter
        .find_by_user_id(user_id)
        .await?
        .ok_or("expected student")?;
    assert_eq!(by_user.student_id, student_id);
    assert_eq!(by_user.status, "ACTIVE");

    let found = adapter
        .search(StudentSearchQuery {
            search: Some("Ahmad".to_owned()),
            limit: Some(10),
        })
        .await?;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].nis, "241001");
    Ok(())
}

#[tokio::test]
async fn student_lookup_lists_active_by_classroom_and_semester() -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    let student_id = Uuid::new_v4();
    let classroom_id = Uuid::new_v4();
    let semester_id = Uuid::new_v4();

    Mock::given(method("GET"))
        .and(path(format!("/student-enrollments/by-classroom/{classroom_id}")))
        .and(query_param("semesterId", semester_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": Uuid::new_v4(), "classroomId": classroom_id, "semesterId": semester_id, "studentId": student_id, "studentUserId": user_id, "studentNis": "241001", "studentName": "Ahmad" }]
        })))
        .mount(&server)
        .await;

    let adapter = HttpStudentLookup::new(make_client()?, server.uri());
    let enrolled = adapter
        .list_active_by_classroom(classroom_id, semester_id)
        .await?;
    assert_eq!(enrolled.len(), 1);
    assert_eq!(enrolled[0].user_id, user_id);
    Ok(())
}

#[tokio::test]
async fn employee_lookup_fetches_by_user_and_roster() -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    let employee_id = Uuid::new_v4();

    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{user_id}")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "employeeId": employee_id } })),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/employees/directory"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "id": employee_id, "userId": user_id }] })),
        )
        .mount(&server)
        .await;

    let emp = HttpEmployeeLookup::new(make_client()?, server.uri());
    assert_eq!(emp.find_by_user_id(user_id).await?, Some(employee_id));
    assert_eq!(emp.list_roster_user_ids().await?, vec![user_id]);
    Ok(())
}

#[tokio::test]
async fn academic_lookup_matches_real_internal_contracts() -> TestResult {
    let server = MockServer::start().await;
    let semester_id = Uuid::new_v4();
    let classroom_id = Uuid::new_v4();
    let year_id = Uuid::new_v4();

    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": semester_id, "academicYearId": year_id, "academicYearName": "2026/2027", "typeId": null, "typeCode": "ODD", "typeName": "Ganjil", "isActive": true, "startDate": "2026-07-13", "endDate": "2026-12-19", "sequence": 1 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/semesters/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": semester_id, "academicYearId": year_id, "academicYearName": "2026/2027", "typeId": null, "typeCode": "ODD", "typeName": "Ganjil", "isActive": true, "startDate": "2026-07-13", "endDate": "2026-12-19", "sequence": 1 }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/classrooms/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": classroom_id, "code": "7A", "name": "Al-Farabi", "displayName": "7A (Al-Farabi)", "gradeId": year_id, "academicYearId": year_id, "capacity": 32, "gradeLevel": 7, "gradeName": "Kelas 7" }]
        })))
        .mount(&server)
        .await;

    let acad = HttpAcademicLookup::new(make_client()?, server.uri());
    assert_eq!(acad.active_semester_id().await?, Some(semester_id));
    assert_eq!(acad.list_semesters().await?[0].name, "Ganjil 2026/2027");
    assert_eq!(acad.list_classrooms().await?[0].name, "7A (Al-Farabi)");
    Ok(())
}

#[tokio::test]
async fn profile_lookup_batches_and_caches_names() -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "userId": user_id, "username": "user", "isActive": true, "name": "Ustadz Budi" }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let prof = HttpProfileLookup::new(make_client()?, server.uri(), Duration::from_secs(60));
    let first = prof.resolve_names(&[user_id]).await?;
    let second = prof.resolve_names(&[user_id]).await?;
    assert_eq!(first.get(&user_id).map(String::as_str), Some("Ustadz Budi"));
    assert_eq!(
        second.get(&user_id).map(String::as_str),
        Some("Ustadz Budi")
    );
    Ok(())
}

async fn resolve_one(
    prof: &HttpProfileLookup,
    uid: Uuid,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    Ok(prof.resolve_names(&[uid]).await?.remove(&uid))
}

#[tokio::test]
async fn profile_lookup_bounds_cache_and_evicts_oldest() -> TestResult {
    let server = MockServer::start().await;
    let (u1, u2, u3) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    for (uid, name, expected_calls) in [
        (u1, "Pegawai 1", 2),
        (u2, "Pegawai 2", 1),
        (u3, "Pegawai 3", 1),
    ] {
        Mock::given(method("POST"))
            .and(path("/profiles/names"))
            .and(wiremock::matchers::body_partial_json(
                json!({ "userIds": [uid] }),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [{ "userId": uid, "username": "user", "isActive": true, "name": name }]
            })))
            .expect(expected_calls)
            .mount(&server)
            .await;
    }

    let prof = HttpProfileLookup::with_max_entries(
        make_client()?,
        server.uri(),
        Duration::from_secs(60),
        2,
    );
    assert_eq!(resolve_one(&prof, u1).await?.as_deref(), Some("Pegawai 1"));
    tokio::time::sleep(Duration::from_millis(15)).await;
    assert_eq!(resolve_one(&prof, u2).await?.as_deref(), Some("Pegawai 2"));
    tokio::time::sleep(Duration::from_millis(15)).await;
    assert_eq!(resolve_one(&prof, u3).await?.as_deref(), Some("Pegawai 3"));
    assert_eq!(resolve_one(&prof, u2).await?.as_deref(), Some("Pegawai 2"));
    assert_eq!(resolve_one(&prof, u3).await?.as_deref(), Some("Pegawai 3"));
    assert_eq!(resolve_one(&prof, u1).await?.as_deref(), Some("Pegawai 1"));
    Ok(())
}
