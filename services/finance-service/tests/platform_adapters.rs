use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use finance_service::platform::academic_lookup::{
    AcademicLookupPort, ClassroomListQuery, HttpAcademicLookup,
};
use finance_service::platform::admission_lookup::{
    AdmissionLookupPort, AdmissionSearchQuery, AdmissionStatusFilter, HttpAdmissionLookup,
};
use finance_service::platform::admission_payments::{
    AdmissionPaymentStatus, AdmissionPaymentsPort, AdmissionPaymentsQuery, HttpAdmissionPayments,
};
use finance_service::platform::identity_lookup::{HttpIdentityLookup, IdentityLookupPort};
use finance_service::platform::payroll_runs::{
    HttpPayrollRuns, PayrollRunKind, PayrollRunStatus, PayrollRunsPort, PayrollRunsQuery,
};
use finance_service::platform::student_lookup::{
    EnrollmentSearchQuery, HttpStudentLookup, StudentLookupPort, StudentSearchQuery,
    StudentStatusFilter,
};
use platform_core::error::AppError;
use platform_core::pagination::{NormalizedPagination, PaginationParams};
use platform_core::service_client::ServiceClient;
use serde_json::json;
use uuid::Uuid;
use wiremock::matchers::{body_partial_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TOKEN: &str = "prov-secret";

fn make_client() -> Result<ServiceClient, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    Ok(ServiceClient::new(
        http,
        TOKEN.to_owned(),
        Duration::from_secs(2),
    ))
}

#[tokio::test]
async fn identity_lookup_fetches_school_profile_and_chunks_profiles_batch() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/school-units/profile"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "name": "MTs Persis 241 Al-Ikhlash", "npsn": "20278001" }
        })))
        .mount(&server)
        .await;

    let u1 = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "userId": u1, "name": "Ahmad Fauzi" }]
        })))
        .expect(2)
        .mount(&server)
        .await;

    let adapter = HttpIdentityLookup::new(make_client()?, server.uri());
    let profile = adapter
        .get_school_profile()
        .await?
        .ok_or("expected profile")?;
    assert_eq!(profile.name, "MTs Persis 241 Al-Ikhlash");
    assert_eq!(profile.npsn.as_deref(), Some("20278001"));

    let mut ids = vec![u1];
    ids.extend((0..204).map(|_| Uuid::new_v4()));
    let resolved = adapter.resolve_profiles(&ids).await?;
    assert_eq!(
        resolved.get(&u1).map(|p| p.name.as_str()),
        Some("Ahmad Fauzi")
    );
    Ok(())
}

async fn mount_academic_mocks(server: &MockServer, ay_id: Uuid, grade_id: Uuid) {
    Mock::given(method("GET"))
        .and(path("/academic-years/active"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": ay_id, "name": "2026/2027" }
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/academic-years/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ay_id, "name": "2026/2027" }]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/semesters/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": Uuid::new_v4(), "academicYearId": ay_id, "isActive": true, "sequence": 1
            }]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/grades/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": grade_id, "level": 7, "name": "Kelas VII" }]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/classrooms/list"))
        .and(query_param("academicYearId", ay_id.to_string()))
        .and(query_param("gradeId", grade_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": Uuid::new_v4(), "code": "7A", "gradeId": grade_id,
                "academicYearId": ay_id, "capacity": 32
            }]
        })))
        .mount(server)
        .await;
}

#[tokio::test]
async fn academic_lookup_fetches_all_endpoints_and_fails_closed_on_500() -> TestResult {
    let server = MockServer::start().await;
    let (ay_id, grade_id) = (Uuid::new_v4(), Uuid::new_v4());
    mount_academic_mocks(&server, ay_id, grade_id).await;

    let adapter = HttpAcademicLookup::new(make_client()?, server.uri());
    assert_eq!(
        adapter
            .active_academic_year()
            .await?
            .ok_or("missing year")?
            .id,
        ay_id
    );
    assert_eq!(adapter.list_academic_years().await?.len(), 1);
    assert_eq!(adapter.list_semesters().await?.len(), 1);
    assert_eq!(adapter.list_grades().await?.len(), 1);
    let classes = adapter
        .list_classrooms(&ClassroomListQuery {
            academic_year_id: Some(ay_id),
            grade_id: Some(grade_id),
        })
        .await?;
    assert_eq!(classes[0].code, "7A");

    let broken = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/grades/active"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&broken)
        .await;
    let err = HttpAcademicLookup::new(make_client()?, broken.uri())
        .list_grades()
        .await
        .err()
        .ok_or("expected 503")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

fn first_page() -> Result<NormalizedPagination, AppError> {
    PaginationParams {
        page: None,
        limit: None,
    }
    .validated()
}

async fn mount_student_mocks(
    student_srv: &MockServer,
    identity_srv: &MockServer,
    student_id: Uuid,
    user_id: Uuid,
    class_id: Uuid,
    sem_id: Uuid,
) {
    Mock::given(method("GET"))
        .and(path("/students/options"))
        .and(query_param("status", "ACTIVE"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": student_id, "userId": user_id, "nis": "241001",
                "nisn": "0099001122", "status": "ACTIVE", "name": null
            }],
            "meta": { "total": 1, "page": 1, "limit": 100 }
        })))
        .mount(student_srv)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/by-user-ids"))
        .and(body_partial_json(json!({ "userIds": [user_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": student_id, "userId": user_id, "nis": "241001",
                "nisn": "0099001122", "status": "GRADUATED", "name": null
            }]
        })))
        .mount(student_srv)
        .await;
    Mock::given(method("POST"))
        .and(path("/student-enrollments/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": Uuid::new_v4(), "studentId": student_id, "classroomId": class_id,
                "semesterId": sem_id, "studentUserId": user_id, "studentName": null
            }]
        })))
        .mount(student_srv)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "userId": user_id, "name": "Siti Aisyah" }]
        })))
        .mount(identity_srv)
        .await;
}

#[tokio::test]
async fn student_lookup_enriches_missing_names_via_identity_service() -> TestResult {
    let (student_srv, identity_srv) = (MockServer::start().await, MockServer::start().await);
    let ids = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    mount_student_mocks(&student_srv, &identity_srv, ids.0, ids.1, ids.2, ids.3).await;
    let client = make_client()?;
    let identity_lookup = Arc::new(HttpIdentityLookup::new(client.clone(), identity_srv.uri()));
    let adapter = HttpStudentLookup::new(client, student_srv.uri(), identity_lookup);

    let students = adapter
        .search_students(&StudentSearchQuery {
            status: Some(StudentStatusFilter::Active),
            ..StudentSearchQuery::default()
        })
        .await?;
    assert_eq!(students[0].full_name.as_deref(), Some("Siti Aisyah"));
    let student = adapter.find_by_user_id(ids.1).await?.ok_or("no student")?;
    assert_eq!(student.full_name.as_deref(), Some("Siti Aisyah"));
    assert_eq!(student.status, StudentStatusFilter::Graduated);
    let bad = adapter
        .search_enrollments(&EnrollmentSearchQuery::default())
        .await
        .err()
        .ok_or("expected 400")?;
    assert_eq!(bad.status_code(), StatusCode::BAD_REQUEST);
    let enrollments = adapter
        .search_enrollments(&EnrollmentSearchQuery {
            classroom_id: Some(ids.2),
            semester_id: Some(ids.3),
            ..EnrollmentSearchQuery::default()
        })
        .await?;
    assert_eq!(enrollments[0].student_name.as_deref(), Some("Siti Aisyah"));
    Ok(())
}

#[tokio::test]
async fn payroll_runs_deserializes_integer_i64_totals() -> TestResult {
    let server = MockServer::start().await;
    let run_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/payroll/internal/runs"))
        .and(query_param("year", "2026"))
        .and(query_param("status", "APPROVED"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": run_id, "year": 2026, "month": 11, "kind": "ORIGINAL",
                "sequence": 1, "status": "APPROVED", "createdAt": "2026-11-25T03:00:00Z",
                "totals": {
                    "employeeCount": 24, "gross": 48_500_000,
                    "deductions": 1_500_000, "net": 47_000_000
                }
            }]
        })))
        .mount(&server)
        .await;

    let adapter = HttpPayrollRuns::new(make_client()?, server.uri());
    let runs = adapter
        .list_runs(&PayrollRunsQuery {
            year: Some(2026),
            status: Some(PayrollRunStatus::Approved),
        })
        .await?;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].kind, PayrollRunKind::Original);
    assert_eq!(runs[0].totals.gross, 48_500_000);
    assert_eq!(runs[0].totals.deductions, 1_500_000);
    assert_eq!(runs[0].totals.net, 47_000_000);
    Ok(())
}

#[tokio::test]
async fn payroll_runs_rejects_malformed_json_with_503() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/payroll/internal/runs"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": Uuid::new_v4(), "year": 2026, "month": 11, "kind": "ORIGINAL",
                "sequence": 1, "status": "APPROVED", "createdAt": "2026-11-25T03:00:00Z",
                "totals": { "employeeCount": 1, "gross": "bad", "deductions": 0, "net": 0 }
            }]
        })))
        .mount(&server)
        .await;
    let err = HttpPayrollRuns::new(make_client()?, server.uri())
        .list_runs(&PayrollRunsQuery::default())
        .await
        .err()
        .ok_or("expected 503")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn admission_adapters_return_503_when_optional_url_unset() -> TestResult {
    let client = make_client()?;
    let lookup_err = HttpAdmissionLookup::new(client.clone(), None)
        .list_applications(&AdmissionSearchQuery::default(), first_page()?)
        .await
        .err()
        .ok_or("expected 503")?;
    assert_eq!(lookup_err.status_code(), StatusCode::SERVICE_UNAVAILABLE);

    let payments_err = HttpAdmissionPayments::new(client, None)
        .list_payments(&AdmissionPaymentsQuery::default())
        .await
        .err()
        .ok_or("expected 503")?;
    assert_eq!(payments_err.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn admission_lookup_fetches_applications_and_batch_by_users() -> TestResult {
    let server = MockServer::start().await;
    let (app_id, user_id, wave_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let row = json!({
        "id": app_id, "userId": user_id, "registrationNumber": "PPDB-2026-001",
        "fullName": "Zaid Bin Tsabit", "status": "VERIFIED", "waveId": wave_id
    });
    Mock::given(method("GET"))
        .and(path("/admissions/internal/applications"))
        .and(query_param("status", "VERIFIED"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [row], "meta": { "total": 1, "page": 1, "limit": 20 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/admissions/internal/applications/by-users"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [row] })))
        .mount(&server)
        .await;

    let lookup = HttpAdmissionLookup::new(make_client()?, Some(server.uri()));
    let apps = lookup
        .list_applications(
            &AdmissionSearchQuery {
                status: Some(AdmissionStatusFilter::Verified),
                ..AdmissionSearchQuery::default()
            },
            first_page()?,
        )
        .await?;
    assert_eq!(apps.data[0].registration_number, "PPDB-2026-001");
    assert_eq!(lookup.find_by_user_ids(&[user_id]).await?.len(), 1);
    Ok(())
}

#[tokio::test]
async fn admission_payments_parses_exact_rupiah_and_rejects_fractions_or_500() -> TestResult {
    let server = MockServer::start().await;
    let app_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/admissions/internal/payments"))
        .and(query_param("statuses", "VERIFIED,PENDING"))
        .and(query_param("limit", "1000"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "paymentId": Uuid::new_v4(), "applicationId": app_id,
                    "registrationNumber": "PPDB-1", "applicantName": "Zaid",
                    "waveName": "G1", "amount": 100_000, "status": "VERIFIED"
                },
                {
                    "paymentId": Uuid::new_v4(), "applicationId": app_id,
                    "registrationNumber": "PPDB-2", "applicantName": "Umar",
                    "waveName": "G1", "amount": 150_000.0, "status": "VERIFIED"
                },
                {
                    "paymentId": Uuid::new_v4(), "applicationId": app_id,
                    "registrationNumber": "PPDB-3", "applicantName": "Ali",
                    "waveName": "G1", "amount": "200000.00", "status": "PENDING"
                }
            ]
        })))
        .mount(&server)
        .await;

    let client = make_client()?;
    let payments = HttpAdmissionPayments::new(client.clone(), Some(server.uri()))
        .list_payments(&AdmissionPaymentsQuery {
            statuses: vec![
                AdmissionPaymentStatus::Verified,
                AdmissionPaymentStatus::Pending,
            ],
            limit: Some(1000),
        })
        .await?;
    assert_eq!(payments[0].amount, 100_000);
    assert_eq!(payments[1].amount, 150_000);
    assert_eq!(payments[2].amount, 200_000);
    Ok(())
}

#[tokio::test]
async fn admission_payments_rejects_fractional_amount_and_upstream_500() -> TestResult {
    let client = make_client()?;
    let app_id = Uuid::new_v4();
    let bad = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/admissions/internal/payments"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "paymentId": Uuid::new_v4(), "applicationId": app_id,
                "registrationNumber": "PPDB-4", "applicantName": "Bad",
                "waveName": "G1", "amount": 100_000.5, "status": "VERIFIED"
            }]
        })))
        .mount(&bad)
        .await;
    let frac_err = HttpAdmissionPayments::new(client.clone(), Some(bad.uri()))
        .list_payments(&AdmissionPaymentsQuery::default())
        .await
        .err()
        .ok_or("expected 503 on fractional amount")?;
    assert_eq!(frac_err.status_code(), StatusCode::SERVICE_UNAVAILABLE);

    let down = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/admissions/internal/payments"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&down)
        .await;
    let err_500 = HttpAdmissionPayments::new(client, Some(down.uri()))
        .list_payments(&AdmissionPaymentsQuery::default())
        .await
        .err()
        .ok_or("expected 503 on 500")?;
    assert_eq!(err_500.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn four_hundred_students_take_two_requests() -> TestResult {
    let (student_srv, identity_srv) = (MockServer::start().await, MockServer::start().await);
    Mock::given(method("POST"))
        .and(path("/students/by-user-ids"))
        .respond_with(|request: &wiremock::Request| {
            let asked: serde_json::Value = request.body_json().unwrap_or_default();
            let ids = asked["userIds"].as_array().cloned().unwrap_or_default();
            let rows: Vec<_> = ids
                .iter()
                .map(|id| {
                    json!({
                        "id": id, "userId": id, "nis": "1", "nisn": "1",
                        "status": "ACTIVE", "name": "Siti"
                    })
                })
                .collect();
            ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
        })
        .expect(2)
        .mount(&student_srv)
        .await;
    let client = make_client()?;
    let identity_lookup = Arc::new(HttpIdentityLookup::new(client.clone(), identity_srv.uri()));
    let adapter = HttpStudentLookup::new(client, student_srv.uri(), identity_lookup);

    let mut asked: Vec<Uuid> = (0..400).map(|_| Uuid::new_v4()).collect();
    asked.push(asked[0]);
    assert_eq!(adapter.find_by_user_ids(&asked).await?.len(), 400);
    assert_eq!(adapter.find_by_user_ids(&[]).await?, Vec::new());
    let names = identity_srv.received_requests().await.unwrap_or_default();
    assert!(names.is_empty(), "the names came with the students");
    Ok(())
}
