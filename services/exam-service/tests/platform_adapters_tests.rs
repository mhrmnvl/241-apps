use std::time::Duration;

use axum::http::StatusCode;
use exam_service::clients::academic::{AcademicLookupPort, HttpAcademicLookup};
use exam_service::clients::assessment::{HttpScorePublisher, PublishOutcome, ScorePublisherPort};
use exam_service::clients::employee::{EmployeeLookupPort, HttpEmployeeLookup};
use exam_service::clients::identity::{HttpIdentityDirectory, IdentityDirectoryPort};
use exam_service::clients::student::{HttpStudentLookup, StudentLookupPort};
use jiff::Timestamp;
use platform_core::cache::TtlCache;
use platform_core::provisioning::PROVISIONING_HEADER;
use platform_core::service_client::ServiceClient;
use serde_json::{Value, json};
use service_clients::assessment::ReceiveExamScoreRequest;
use uuid::Uuid;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TOKEN: &str = "prov-test-token-123456";

fn service_client() -> Result<ServiceClient, reqwest::Error> {
    Ok(ServiceClient::new(
        ServiceClient::build_http_client()?,
        TOKEN.to_owned(),
        Duration::from_secs(2),
    ))
}

fn envelope(data: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "statusCode": 200,
        "message": "Success",
        "data": data,
    }))
}

#[tokio::test]
async fn academic_semester_and_teaching_pairs_deduplicate_by_subject_and_grade() -> TestResult {
    let server = MockServer::start().await;
    let (sem_id, ay_id, emp_id, subj_id, grade_id) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .and(header(PROVISIONING_HEADER, TOKEN))
        .respond_with(envelope(
            &json!({"id": sem_id, "academicYearId": ay_id, "typeCode": "ODD"}),
        ))
        .mount(&server)
        .await;
    let row = |room: Uuid| {
        json!({
            "id": Uuid::new_v4(),
            "employeeId": emp_id,
            "classroomId": room,
            "subjectId": subj_id,
            "semesterId": sem_id,
            "subjectName": "Matematika",
            "classroomCode": "7A",
            "classroomGradeId": grade_id,
            "classroomAcademicYearId": ay_id
        })
    };
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/by-employee"))
        .and(query_param("employeeId", emp_id.to_string()))
        .and(query_param("semesterId", sem_id.to_string()))
        .respond_with(envelope(&json!([row(Uuid::new_v4()), row(Uuid::new_v4())])))
        .mount(&server)
        .await;

    let adapter = HttpAcademicLookup::new(service_client()?, server.uri());
    let sem = adapter.active_semester().await?.ok_or("missing semester")?;
    assert_eq!(sem.id, sem_id);
    assert_eq!(
        adapter.teaching_assignments_of(emp_id, sem_id).await?.len(),
        2
    );
    let pairs = adapter.teaching_pairs_of(emp_id).await?;
    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0].subject_name, "Matematika");
    Ok(())
}

#[tokio::test]
async fn academic_classrooms_grades_and_subjects_lookup() -> TestResult {
    let server = MockServer::start().await;
    let (ay_id, grade_id, subj_id, room_id) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let room_json = json!([{"id": room_id, "gradeId": grade_id, "academicYearId": ay_id, "code": "7A", "name": "VII-A"}]);
    Mock::given(method("POST"))
        .and(path("/classrooms/by-ids"))
        .and(body_json(json!({"ids": [room_id]})))
        .respond_with(envelope(&room_json))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/by-academic-year/{ay_id}")))
        .respond_with(envelope(&room_json))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/grades/by-ids"))
        .and(body_json(json!({"ids": [grade_id]})))
        .respond_with(envelope(
            &json!([{"id": grade_id, "level": 7, "name": "Kelas 7"}]),
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/subjects/by-ids"))
        .and(body_json(json!({"ids": [subj_id]})))
        .respond_with(envelope(&json!([{"id": subj_id, "name": "Matematika"}])))
        .mount(&server)
        .await;

    let adapter = HttpAcademicLookup::new(service_client()?, server.uri());
    assert_eq!(adapter.classrooms_by_ids(&[]).await?, Vec::new());
    assert_eq!(adapter.classrooms_by_ids(&[room_id]).await?.len(), 1);
    assert_eq!(adapter.classrooms_of_year(ay_id).await?.len(), 1);
    assert_eq!(adapter.grades_by_ids(&[grade_id]).await?[0].level, 7);
    assert_eq!(
        adapter.subjects_by_ids(&[subj_id]).await?[0].name,
        "Matematika"
    );
    Ok(())
}

#[tokio::test]
async fn employee_adapter_covers_3_endpoints_and_caches_employee_by_user() -> TestResult {
    let server = MockServer::start().await;
    let (user_id, emp_id) = (Uuid::new_v4(), Uuid::new_v4());
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{user_id}")))
        .and(header(PROVISIONING_HEADER, TOKEN))
        .respond_with(envelope(&json!({"employeeId": emp_id})))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/employees/{emp_id}/exists")))
        .respond_with(envelope(&json!({"exists": true})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/employees/by-ids"))
        .and(body_json(json!({"ids": [emp_id]})))
        .respond_with(envelope(
            &json!([{"id": emp_id, "userId": user_id, "nip": "19800101"}]),
        ))
        .mount(&server)
        .await;

    let adapter = HttpEmployeeLookup::with_cache(
        service_client()?,
        server.uri(),
        Duration::from_secs(60),
        10,
    );
    assert_eq!(
        adapter.find_employee_id_by_user_id(user_id).await?,
        Some(emp_id)
    );
    assert_eq!(
        adapter.find_employee_id_by_user_id(user_id).await?,
        Some(emp_id)
    );
    assert!(adapter.employee_exists(emp_id).await?);
    assert_eq!(
        adapter.employees_by_ids(&[emp_id]).await?[0].user_id,
        user_id
    );
    Ok(())
}

#[tokio::test]
async fn employee_by_user_cache_refetches_after_ttl() -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{user_id}")))
        .respond_with(envelope(&json!({"employeeId": null})))
        .expect(2)
        .mount(&server)
        .await;
    let adapter = HttpEmployeeLookup::with_cache(
        service_client()?,
        server.uri(),
        Duration::from_millis(20),
        10,
    );
    assert_eq!(adapter.find_employee_id_by_user_id(user_id).await?, None);
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert_eq!(adapter.find_employee_id_by_user_id(user_id).await?, None);
    Ok(())
}

#[tokio::test]
async fn identity_adapter_covers_profiles_lookup_and_chunks_password_reset_by_25() -> TestResult {
    let server = MockServer::start().await;
    let u1 = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .and(body_json(json!({"userIds": [u1]})))
        .respond_with(envelope(
            &json!([{"userId": u1, "name": "Ustadz Ahmad", "gender": "MALE"}]),
        ))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("nik", "3201010101010001"))
        .respond_with(envelope(&json!({"usernameTaken": true, "nikOwnerId": u1})))
        .mount(&server)
        .await;
    let reset_ids: Vec<Uuid> = (0..60).map(|_| Uuid::new_v4()).collect();
    for chunk in reset_ids.chunks(25) {
        let rows: Vec<Value> = chunk
            .iter()
            .enumerate()
            .map(|(i, id)| {
                json!({"userId": id, "username": format!("s-{i}"), "password": "secret-pw"})
            })
            .collect();
        Mock::given(method("POST"))
            .and(path("/accounts/passwords/reset"))
            .and(body_json(json!({"userIds": chunk, "actorId": Uuid::nil()})))
            .respond_with(envelope(&Value::Array(rows)))
            .expect(1)
            .mount(&server)
            .await;
    }

    let adapter = HttpIdentityDirectory::new(service_client()?, server.uri());
    assert_eq!(
        adapter.profiles_by_user_ids(&[u1, u1]).await?[0].name,
        "Ustadz Ahmad"
    );
    assert_eq!(
        adapter.find_user_id_by_nik("3201010101010001").await?,
        Some(u1)
    );
    let issued = adapter.reset_passwords(&reset_ids, Uuid::nil()).await?;
    assert_eq!(issued.len(), 60);
    assert!(!format!("{:?}", issued[0]).contains("secret-pw"));
    Ok(())
}

#[tokio::test]
async fn student_directory_endpoints_match_contracts() -> TestResult {
    let server = MockServer::start().await;
    let (user_id, student_id) = (Uuid::new_v4(), Uuid::new_v4());
    Mock::given(method("GET"))
        .and(path(format!("/students/by-user/{user_id}")))
        .respond_with(envelope(&json!({"studentId": student_id})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .and(body_json(json!({"ids": [student_id]})))
        .respond_with(envelope(
            &json!([{"id": student_id, "userId": user_id, "nis": "241001"}]),
        ))
        .mount(&server)
        .await;

    let adapter = HttpStudentLookup::new(service_client()?, server.uri());
    assert_eq!(
        adapter.find_student_id_by_user_id(user_id).await?,
        Some(student_id)
    );
    assert_eq!(
        adapter.students_by_ids(&[student_id]).await?[0].nis,
        "241001"
    );
    Ok(())
}

#[tokio::test]
async fn student_enrollment_endpoints_match_contracts() -> TestResult {
    let server = MockServer::start().await;
    let [student_id, sem_id, room_id, enroll_id] = [(); 4].map(|()| Uuid::new_v4());
    let enroll = json!({"id": enroll_id, "studentId": student_id, "classroomId": room_id, "semesterId": sem_id});
    Mock::given(method("GET"))
        .and(path(format!(
            "/student-enrollments/active/by-student/{student_id}"
        )))
        .and(query_param("semesterId", sem_id.to_string()))
        .respond_with(envelope(&enroll))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/student-enrollments/by-classroom/{room_id}")))
        .and(query_param("semesterId", sem_id.to_string()))
        .and(query_param("limit", "500"))
        .respond_with(envelope(&json!([enroll])))
        .mount(&server)
        .await;

    let adapter = HttpStudentLookup::new(service_client()?, server.uri());
    assert_eq!(
        adapter
            .find_active_enrollment(student_id, Some(sem_id))
            .await?
            .map(|e| e.id),
        Some(enroll_id)
    );
    assert_eq!(
        adapter
            .list_active_enrollments_by_classroom(room_id, sem_id)
            .await?
            .len(),
        1
    );
    Ok(())
}

#[tokio::test]
async fn student_participant_number_single_and_issue_endpoints() -> TestResult {
    let server = MockServer::start().await;
    let (student_id, sem_id) = (Uuid::new_v4(), Uuid::new_v4());
    Mock::given(method("GET"))
        .and(path(format!(
            "/students/by-id/{student_id}/participant-number"
        )))
        .and(query_param("semesterId", sem_id.to_string()))
        .respond_with(envelope(&json!({"number": "26-07-001"})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/participant-numbers/issue"))
        .and(body_json(json!({"semesterId": sem_id})))
        .respond_with(envelope(&json!({"issued": 42, "skipped": [student_id]})))
        .mount(&server)
        .await;

    let adapter = HttpStudentLookup::new(service_client()?, server.uri());
    assert_eq!(
        adapter
            .find_participant_number(student_id, sem_id)
            .await?
            .as_deref(),
        Some("26-07-001")
    );
    let issued = adapter.issue_participant_numbers(sem_id).await?;
    assert_eq!(issued.issued, 42);
    assert_eq!(issued.skipped, vec![student_id]);
    Ok(())
}

#[tokio::test]
async fn student_participant_number_lookup_chunks_by_500() -> TestResult {
    let server = MockServer::start().await;
    let sem_id = Uuid::new_v4();
    let many_ids: Vec<Uuid> = (0..1_050).map(|_| Uuid::new_v4()).collect();
    for (idx, chunk) in many_ids.chunks(500).enumerate() {
        let rows: Vec<Value> = chunk
            .iter()
            .enumerate()
            .map(|(i, id)| json!({"studentId": id, "number": format!("P-{idx}-{i}")}))
            .collect();
        Mock::given(method("POST"))
            .and(path("/students/participant-numbers/lookup"))
            .and(body_json(
                json!({"semesterId": sem_id, "studentIds": chunk}),
            ))
            .respond_with(envelope(&Value::Array(rows)))
            .expect(1)
            .mount(&server)
            .await;
    }

    let adapter = HttpStudentLookup::new(service_client()?, server.uri());
    let map = adapter
        .lookup_participant_numbers(&many_ids, sem_id)
        .await?;
    assert_eq!(map.len(), 1_050);
    Ok(())
}

fn sample_score_payload() -> ReceiveExamScoreRequest {
    ReceiveExamScoreRequest {
        exam_session_id: Uuid::new_v4(),
        enrollment_id: Uuid::new_v4(),
        student_id: Uuid::new_v4(),
        student_name: Some("Budi".to_owned()),
        student_nis: Some("241002".to_owned()),
        subject_id: Uuid::new_v4(),
        grade_id: Uuid::new_v4(),
        classroom_id: Uuid::new_v4(),
        semester_id: Uuid::new_v4(),
        exam_title: "UH 1".to_owned(),
        event_id: None,
        event_name: None,
        exam_type: Some("DAILY".to_owned()),
        raw_score: 8.0,
        max_score: 10.0,
        score: 80.0,
        graded_at: Timestamp::UNIX_EPOCH,
    }
}

#[tokio::test]
async fn assessment_score_publisher_classifies_statuses_and_network_error() -> TestResult {
    let payload = sample_score_payload();
    for (code, expected) in [
        (200_u16, "sent"),
        (201_u16, "sent"),
        (429_u16, "retry"),
        (500_u16, "retry"),
        (503_u16, "retry"),
        (409_u16, "retry"),
        (400_u16, "rejected"),
        (422_u16, "rejected"),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/exam-scores"))
            .and(header(PROVISIONING_HEADER, TOKEN))
            .respond_with(ResponseTemplate::new(code).set_body_json(json!({
                "code": "SCORE_ABOVE_MAXIMUM", "message": "Score above maximum", "data": null
            })))
            .expect(1)
            .mount(&server)
            .await;
        let publisher = HttpScorePublisher::new(service_client()?, server.uri());
        let outcome = publisher.publish(&payload).await;
        match expected {
            "sent" => assert_eq!(outcome, PublishOutcome::Sent, "status {code}"),
            "retry" => {
                let expected = format!("answered {code} SCORE_ABOVE_MAXIMUM: Score above maximum");
                assert!(
                    matches!(outcome, PublishOutcome::Retry(reason) if reason.ends_with(&expected)),
                    "status {code}"
                );
            }
            _ => {
                let expected =
                    format!("refused with {code} SCORE_ABOVE_MAXIMUM: Score above maximum");
                assert!(
                    matches!(outcome, PublishOutcome::Rejected(reason) if reason.ends_with(&expected))
                );
            }
        }
    }
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let dead_addr = listener.local_addr()?;
    drop(listener);
    let dead = HttpScorePublisher::new(service_client()?, format!("http://{dead_addr}"));
    assert!(matches!(
        dead.publish(&payload).await,
        PublishOutcome::Retry(_)
    ));
    Ok(())
}

#[tokio::test]
async fn ttl_cache_enforces_capacity_eviction_and_expiry() {
    let cache = TtlCache::new(Duration::from_millis(40), 2);
    cache.insert("k1", 1_i32).await;
    cache.insert("k2", 2_i32).await;
    assert_eq!(cache.get(&"k1").await, Some(1));
    assert_eq!(cache.get(&"k2").await, Some(2));
    cache.insert("k3", 3_i32).await;
    assert_eq!(cache.get(&"k1").await, None);
    assert_eq!(cache.get(&"k2").await, Some(2));
    cache.invalidate(&"k2").await;
    assert_eq!(cache.get(&"k2").await, None);
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert_eq!(cache.get(&"k3").await, None);
}

#[tokio::test]
async fn all_lookup_adapters_fail_closed_with_503() -> TestResult {
    let down = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(502))
        .mount(&down)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(502))
        .mount(&down)
        .await;

    let ac_err = HttpAcademicLookup::new(service_client()?, down.uri())
        .active_semester()
        .await
        .err()
        .ok_or("expected academic 503")?;
    assert_eq!(ac_err.status_code(), StatusCode::SERVICE_UNAVAILABLE);

    let employee_err = HttpEmployeeLookup::new(service_client()?, down.uri())
        .find_employee_id_by_user_id(Uuid::new_v4())
        .await
        .err()
        .ok_or("expected employee 503")?;
    assert_eq!(employee_err.status_code(), StatusCode::SERVICE_UNAVAILABLE);

    let id_err = HttpIdentityDirectory::new(service_client()?, down.uri())
        .find_user_id_by_nik("12345")
        .await
        .err()
        .ok_or("expected identity 503")?;
    assert_eq!(id_err.status_code(), StatusCode::SERVICE_UNAVAILABLE);

    let st_err = HttpStudentLookup::new(service_client()?, down.uri())
        .issue_participant_numbers(Uuid::new_v4())
        .await
        .err()
        .ok_or("expected student 503")?;
    assert_eq!(st_err.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn identity_profiles_batch_deduplicates_and_chunks_by_200() -> TestResult {
    let server = MockServer::start().await;
    let unique: Vec<Uuid> = (0..450).map(|_| Uuid::new_v4()).collect();
    let mut with_dups = unique.clone();
    with_dups.push(unique[0]);
    with_dups.push(unique[200]);

    for (idx, chunk) in unique.chunks(200).enumerate() {
        let rows: Vec<Value> = chunk
            .iter()
            .enumerate()
            .map(|(i, id)| json!({"userId": id, "name": format!("User-{idx}-{i}")}))
            .collect();
        Mock::given(method("POST"))
            .and(path("/profiles/by-ids"))
            .and(body_json(json!({"userIds": chunk})))
            .respond_with(envelope(&Value::Array(rows)))
            .expect(1)
            .mount(&server)
            .await;
    }

    let adapter = HttpIdentityDirectory::new(service_client()?, server.uri());
    let profiles = adapter.profiles_by_user_ids(&with_dups).await?;
    assert_eq!(profiles.len(), 450);
    Ok(())
}

#[tokio::test]
async fn student_by_ids_deduplicates_and_chunks_by_500() -> TestResult {
    let server = MockServer::start().await;
    let unique: Vec<Uuid> = (0..1_050).map(|_| Uuid::new_v4()).collect();
    let mut with_dups = unique.clone();
    with_dups.push(unique[0]);
    with_dups.push(unique[500]);

    for (idx, chunk) in unique.chunks(500).enumerate() {
        let rows: Vec<Value> = chunk
            .iter()
            .enumerate()
            .map(|(i, id)| json!({"id": id, "userId": Uuid::new_v4(), "nis": format!("N-{idx}-{i}")}))
            .collect();
        Mock::given(method("POST"))
            .and(path("/students/by-ids"))
            .and(body_json(json!({"ids": chunk})))
            .respond_with(envelope(&Value::Array(rows)))
            .expect(1)
            .mount(&server)
            .await;
    }

    let adapter = HttpStudentLookup::new(service_client()?, server.uri());
    let students = adapter.students_by_ids(&with_dups).await?;
    assert_eq!(students.len(), 1_050);
    Ok(())
}

#[tokio::test]
async fn employee_and_academic_by_ids_deduplicate_and_chunk_to_peer_caps() -> TestResult {
    let server = MockServer::start().await;
    let emp_ids: Vec<Uuid> = (0..550).map(|_| Uuid::new_v4()).collect();
    let mut emp_dups = emp_ids.clone();
    emp_dups.push(emp_ids[0]);
    for chunk in emp_ids.chunks(500) {
        let rows: Vec<Value> = chunk
            .iter()
            .map(|id| json!({"id": id, "userId": Uuid::new_v4()}))
            .collect();
        Mock::given(method("POST"))
            .and(path("/employees/by-ids"))
            .and(body_json(json!({"ids": chunk})))
            .respond_with(envelope(&Value::Array(rows)))
            .expect(1)
            .mount(&server)
            .await;
    }
    let subj_ids: Vec<Uuid> = (0..550).map(|_| Uuid::new_v4()).collect();
    for chunk in subj_ids.chunks(500) {
        let rows: Vec<Value> = chunk
            .iter()
            .map(|id| json!({"id": id, "name": "Mapel"}))
            .collect();
        Mock::given(method("POST"))
            .and(path("/subjects/by-ids"))
            .and(body_json(json!({"ids": chunk})))
            .respond_with(envelope(&Value::Array(rows)))
            .expect(1)
            .mount(&server)
            .await;
    }

    let employee = HttpEmployeeLookup::new(service_client()?, server.uri());
    assert_eq!(employee.employees_by_ids(&emp_dups).await?.len(), 550);

    let academic = HttpAcademicLookup::new(service_client()?, server.uri());
    assert_eq!(academic.subjects_by_ids(&subj_ids).await?.len(), 550);
    Ok(())
}
