#[path = "common/audit.rs"]
mod audit;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use academic_service::platform::employee_lookup::{
    EmployeeLookupPort, EmployeeRef, HttpEmployeeLookup,
};
use academic_service::platform::profile_lookup::{
    HttpProfileLookup, ProfileLookupPort, ProfileSummary,
};
use academic_service::platform::student_lookup::{
    HttpStudentLookup, RolloverCounts, StudentLookupPort, StudentRef,
};
use academic_service::shared::person_refs::{
    EmployeePersonRef, StudentPersonRef, UserProfileNameDto, UserRefDto, resolve_employee_refs,
    resolve_student_refs,
};
use academic_service::state::AcademicState;
use async_trait::async_trait;
use axum::http::StatusCode;
use platform_core::auth::HasIdentityPort;
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use platform_core::provisioning::HasProvisioningToken;
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use utoipa::PartialSchema;
use uuid::Uuid;
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PROV_TOKEN: &str = "prov-token";

fn make_client(timeout: Duration) -> Result<ServiceClient, Box<dyn std::error::Error>> {
    Ok(ServiceClient::new(
        ServiceClient::build_http_client()?,
        PROV_TOKEN.to_owned(),
        timeout,
    ))
}

fn default_client() -> Result<ServiceClient, Box<dyn std::error::Error>> {
    make_client(Duration::from_secs(3))
}

fn profile_json(user_id: Uuid, username: &str, name: &str) -> Value {
    json!({
        "userId": user_id,
        "username": username,
        "isActive": true,
        "name": name,
        "nik": "3204010101010001"
    })
}

async fn mount_get(server: &MockServer, endpoint: &str, data: Value) {
    Mock::given(method("GET"))
        .and(path(endpoint))
        .and(header("x-provisioning-token", PROV_TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
        .mount(server)
        .await;
}

async fn mount_post_expect(
    server: &MockServer,
    endpoint: &str,
    req_body: Value,
    data: Value,
    expected_calls: u64,
) {
    Mock::given(method("POST"))
        .and(path(endpoint))
        .and(header("x-provisioning-token", PROV_TOKEN))
        .and(body_json(req_body))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
        .expect(expected_calls)
        .mount(server)
        .await;
}

async fn assert_profile_503(resp: ResponseTemplate, user_id: Uuid) -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(resp)
        .mount(&server)
        .await;
    let adapter = HttpProfileLookup::new(default_client()?, server.uri(), Duration::from_secs(60));
    let err = adapter
        .find_by_user_ids(&[user_id])
        .await
        .err()
        .ok_or("expected 503 error")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

async fn assert_profile_pos_neg_cache() -> TestResult {
    let server = MockServer::start().await;
    let (u_found, u_missing) = (Uuid::new_v4(), Uuid::new_v4());
    mount_post_expect(
        &server,
        "/profiles/names",
        json!({ "userIds": [u_found, u_missing] }),
        json!([profile_json(u_found, "guru01", "Ustadz Ahmad")]),
        1,
    )
    .await;
    let adapter = HttpProfileLookup::new(default_client()?, server.uri(), Duration::from_secs(60));
    let first = adapter.find_by_user_ids(&[u_found, u_missing]).await?;
    assert_eq!(first.len(), 1);
    assert_eq!(
        first.get(&u_found),
        Some(&ProfileSummary {
            user_id: u_found,
            username: "guru01".to_owned(),
            is_active: true,
            name: "Ustadz Ahmad".to_owned(),
        })
    );
    assert_eq!(
        adapter.find_by_user_ids(&[u_found, u_missing]).await?,
        first
    );
    Ok(())
}

async fn mount_eviction_profiles(server: &MockServer, u1: Uuid, u2: Uuid, u3: Uuid) {
    mount_post_expect(
        server,
        "/profiles/names",
        json!({ "userIds": [u1] }),
        json!([profile_json(u1, "i1", "Satu")]),
        2,
    )
    .await;
    mount_post_expect(
        server,
        "/profiles/names",
        json!({ "userIds": [u2] }),
        json!([profile_json(u2, "i2", "Dua")]),
        1,
    )
    .await;
    mount_post_expect(
        server,
        "/profiles/names",
        json!({ "userIds": [u3] }),
        json!([profile_json(u3, "i3", "Tiga")]),
        1,
    )
    .await;
}

async fn assert_profile_max_entries_eviction() -> TestResult {
    let server = MockServer::start().await;
    let (u1, u2, u3) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    mount_eviction_profiles(&server, u1, u2, u3).await;
    let bounded = HttpProfileLookup::with_max_entries(
        default_client()?,
        server.uri(),
        Duration::from_secs(60),
        2,
    );
    let mut counts = Vec::new();
    for ids in [&[u1][..], &[u2][..], &[u3][..], &[u2, u3][..], &[u1][..]] {
        counts.push(bounded.find_by_user_ids(ids).await?.len());
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(counts, vec![1, 1, 1, 2, 1]);
    Ok(())
}

#[tokio::test]
async fn profile_lookup_caches_positive_and_negative_and_evicts_at_max_entries() -> TestResult {
    assert_profile_pos_neg_cache().await?;
    assert_profile_max_entries_eviction().await?;
    Ok(())
}

#[tokio::test]
async fn profile_lookup_disables_cache_and_fails_closed_503() -> TestResult {
    let server = MockServer::start().await;
    let u1 = Uuid::new_v4();
    mount_post_expect(
        &server,
        "/profiles/names",
        json!({ "userIds": [u1] }),
        json!([profile_json(u1, "i1", "Satu")]),
        4,
    )
    .await;

    let zero_ttl = HttpProfileLookup::new(default_client()?, server.uri(), Duration::ZERO);
    assert_eq!(zero_ttl.find_by_user_ids(&[u1]).await?.len(), 1);
    assert_eq!(zero_ttl.find_by_user_ids(&[u1]).await?.len(), 1);

    let zero_cap = HttpProfileLookup::with_max_entries(
        default_client()?,
        server.uri(),
        Duration::from_secs(60),
        0,
    );
    assert_eq!(zero_cap.find_by_user_ids(&[u1]).await?.len(), 1);
    assert_eq!(zero_cap.find_by_user_ids(&[u1]).await?.len(), 1);

    assert_profile_503(ResponseTemplate::new(500), u1).await?;
    assert_profile_503(ResponseTemplate::new(200).set_body_string("{bad"), u1).await?;
    Ok(())
}

#[tokio::test]
async fn profile_lookup_expires_ttl_and_chunks_by_200() -> TestResult {
    let server = MockServer::start().await;
    let ids: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
    mount_post_expect(
        &server,
        "/profiles/names",
        json!({ "userIds": &ids[..200] }),
        json!([profile_json(ids[0], "u0", "Nama 0")]),
        1,
    )
    .await;
    mount_post_expect(
        &server,
        "/profiles/names",
        json!({ "userIds": &ids[200..] }),
        json!([profile_json(ids[200], "u200", "Nama 200")]),
        1,
    )
    .await;

    let adapter = HttpProfileLookup::new(default_client()?, server.uri(), Duration::from_secs(60));
    assert!(adapter.find_by_user_ids(&[]).await?.is_empty());
    assert_eq!(adapter.find_by_user_ids(&ids).await?.len(), 2);

    let ttl_server = MockServer::start().await;
    let u = Uuid::new_v4();
    mount_post_expect(
        &ttl_server,
        "/profiles/names",
        json!({ "userIds": [u] }),
        json!([profile_json(u, "u", "Short")]),
        2,
    )
    .await;
    let short_ttl = HttpProfileLookup::new(
        default_client()?,
        ttl_server.uri(),
        Duration::from_millis(20),
    );
    assert_eq!(short_ttl.find_by_user_ids(&[u]).await?.len(), 1);
    tokio::time::sleep(Duration::from_millis(35)).await;
    assert_eq!(short_ttl.find_by_user_ids(&[u]).await?.len(), 1);
    Ok(())
}

async fn mount_employee_mocks(
    server: &MockServer,
    user_id: Uuid,
    missing_user: Uuid,
    emp_id: Uuid,
) {
    let by_user = format!("/employees/by-user/{user_id}");
    let by_missing = format!("/employees/by-user/{missing_user}");
    let exists_path = format!("/employees/{emp_id}/exists");
    mount_get(server, &by_user, json!({ "employeeId": emp_id })).await;
    mount_get(server, &by_missing, json!({ "employeeId": null })).await;
    mount_get(server, &exists_path, json!({ "exists": true })).await;
    mount_post_expect(
        server,
        "/employees/by-ids",
        json!({ "ids": [emp_id] }),
        json!([{ "id": emp_id, "userId": user_id, "nip": "198501012010011001" }]),
        1,
    )
    .await;
}

#[tokio::test]
async fn employee_lookup_endpoints_and_fail_closed_503() -> TestResult {
    let server = MockServer::start().await;
    let (user_id, missing_user, emp_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    mount_employee_mocks(&server, user_id, missing_user, emp_id).await;

    let employee = HttpEmployeeLookup::new(default_client()?, server.uri());
    assert_eq!(
        employee.find_employee_id_by_user_id(user_id).await?,
        Some(emp_id)
    );
    assert_eq!(
        employee.find_employee_id_by_user_id(missing_user).await?,
        None
    );
    assert!(employee.employee_exists(emp_id).await?);
    assert_eq!(employee.list_employees_by_ids(&[]).await?, vec![]);
    assert_eq!(
        employee.list_employees_by_ids(&[emp_id, emp_id]).await?,
        vec![EmployeeRef {
            id: emp_id,
            user_id,
            nip: Some("198501012010011001".to_owned()),
        }]
    );

    let err_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/employees/{emp_id}/exists")))
        .respond_with(ResponseTemplate::new(502))
        .mount(&err_server)
        .await;
    let failing = HttpEmployeeLookup::new(default_client()?, err_server.uri());
    let err = failing
        .employee_exists(emp_id)
        .await
        .err()
        .ok_or("expected 503 on upstream 502")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn employee_lookup_chunks_by_500() -> TestResult {
    let server = MockServer::start().await;
    let ids: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    let (u0, u500) = (Uuid::new_v4(), Uuid::new_v4());
    mount_post_expect(
        &server,
        "/employees/by-ids",
        json!({ "ids": &ids[..500] }),
        json!([{ "id": ids[0], "userId": u0, "nip": null }]),
        1,
    )
    .await;
    mount_post_expect(
        &server,
        "/employees/by-ids",
        json!({ "ids": &ids[500..] }),
        json!([{ "id": ids[500], "userId": u500, "nip": "999" }]),
        1,
    )
    .await;

    let employee = HttpEmployeeLookup::new(default_client()?, server.uri());
    let rows = employee.list_employees_by_ids(&ids).await?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].nip, None);
    assert_eq!(rows[1].nip.as_deref(), Some("999"));
    Ok(())
}

struct StudentFixture {
    user_id: Uuid,
    student_id: Uuid,
    inactive_student: Uuid,
    classroom_id: Uuid,
    sem_a: Uuid,
    sem_b: Uuid,
    occ_id: Uuid,
}

async fn mount_student_read_mocks(server: &MockServer, fx: &StudentFixture) {
    let by_user = format!("/students/by-user/{}", fx.user_id);
    let active_ok = format!("/student-enrollments/active/{}", fx.student_id);
    let active_none = format!("/student-enrollments/active/{}", fx.inactive_student);
    let by_class = format!(
        "/student-enrollments/count-by-classroom/{}",
        fx.classroom_id
    );
    let by_sem = format!("/student-enrollments/count-by-semester/{}", fx.sem_a);
    let by_occ = format!("/parents/count-by-occupation/{}", fx.occ_id);
    mount_get(
        server,
        &by_user,
        json!({ "studentId": fx.student_id, "status": "ACTIVE" }),
    )
    .await;
    mount_get(
        server,
        &active_ok,
        json!({ "classroomId": fx.classroom_id }),
    )
    .await;
    mount_get(server, &active_none, Value::Null).await;
    mount_get(server, &by_class, json!({ "count": 32 })).await;
    mount_get(server, &by_sem, json!({ "count": 128 })).await;
    mount_get(server, &by_occ, json!({ "count": 9 })).await;
    mount_post_expect(
        server,
        "/students/by-ids",
        json!({ "ids": [fx.student_id] }),
        json!([{ "id": fx.student_id, "userId": fx.user_id, "nis": "241001" }]),
        1,
    )
    .await;
    mount_post_expect(
        server,
        "/student-enrollments/count-by-semesters",
        json!({ "semesterIds": [fx.sem_a] }),
        json!([{ "semesterId": fx.sem_a, "count": 128 }]),
        1,
    )
    .await;
}

async fn mount_student_delay_mocks(
    server: &MockServer,
    fx: &StudentFixture,
    map: &HashMap<Uuid, Uuid>,
) {
    Mock::given(method("POST"))
        .and(path("/student-enrollments/rollover"))
        .and(header("x-provisioning-token", PROV_TOKEN))
        .and(body_json(json!({
            "sourceSemesterId": fx.sem_a,
            "targetSemesterId": fx.sem_b,
            "classroomIdMap": map,
        })))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(250))
                .set_body_json(json!({ "data": { "created": 120, "skipped": 8 } })),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/student-enrollments/count-by-semester/{}",
            fx.sem_b
        )))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(250))
                .set_body_json(json!({ "data": { "count": 1 } })),
        )
        .mount(server)
        .await;
}

async fn assert_student_identity_and_active(
    adapter: &HttpStudentLookup,
    fx: &StudentFixture,
) -> TestResult {
    assert_eq!(
        adapter.find_student_id_by_user_id(fx.user_id).await?,
        Some(fx.student_id)
    );
    assert_eq!(adapter.list_students_by_ids(&[]).await?, vec![]);
    assert_eq!(
        adapter.list_students_by_ids(&[fx.student_id]).await?,
        vec![StudentRef {
            id: fx.student_id,
            user_id: fx.user_id,
            nis: "241001".to_owned(),
        }]
    );
    assert_eq!(
        adapter.find_active_classroom_id(fx.student_id).await?,
        Some(fx.classroom_id)
    );
    assert_eq!(
        adapter
            .find_active_classroom_id(fx.inactive_student)
            .await?,
        None
    );
    Ok(())
}

async fn assert_student_counts(adapter: &HttpStudentLookup, fx: &StudentFixture) -> TestResult {
    assert_eq!(
        adapter
            .count_enrollments_by_classroom(fx.classroom_id)
            .await?,
        32
    );
    assert_eq!(adapter.count_enrollments_by_semester(fx.sem_a).await?, 128);
    assert!(
        adapter
            .count_enrollments_by_semesters(&[])
            .await?
            .is_empty()
    );
    let sem_counts = adapter.count_enrollments_by_semesters(&[fx.sem_a]).await?;
    assert_eq!(sem_counts.get(&fx.sem_a), Some(&128));
    assert_eq!(adapter.count_parents_by_occupation(fx.occ_id).await?, 9);
    Ok(())
}

async fn assert_student_read_methods(
    adapter: &HttpStudentLookup,
    fx: &StudentFixture,
) -> TestResult {
    assert_student_identity_and_active(adapter, fx).await?;
    assert_student_counts(adapter, fx).await
}

#[tokio::test]
async fn student_lookup_endpoints_and_separate_rollover_timeout() -> TestResult {
    let server = MockServer::start().await;
    let fx = StudentFixture {
        user_id: Uuid::new_v4(),
        student_id: Uuid::new_v4(),
        inactive_student: Uuid::new_v4(),
        classroom_id: Uuid::new_v4(),
        sem_a: Uuid::new_v4(),
        sem_b: Uuid::new_v4(),
        occ_id: Uuid::new_v4(),
    };
    let classroom_map = HashMap::from([(fx.classroom_id, fx.classroom_id)]);
    mount_student_read_mocks(&server, &fx).await;
    mount_student_delay_mocks(&server, &fx, &classroom_map).await;

    let adapter = HttpStudentLookup::new(
        make_client(Duration::from_millis(100))?,
        make_client(Duration::from_secs(2))?,
        server.uri(),
    );
    assert_student_read_methods(&adapter, &fx).await?;
    assert_eq!(
        adapter
            .rollover_enrollments(fx.sem_a, fx.sem_b, &classroom_map)
            .await?,
        RolloverCounts {
            created: 120,
            skipped: 8,
        }
    );
    let timed_out = adapter
        .count_enrollments_by_semester(fx.sem_b)
        .await
        .err()
        .ok_or("expected normal client timeout 503")?;
    assert_eq!(timed_out.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn student_lookup_chunks_by_500_and_200() -> TestResult {
    let server = MockServer::start().await;
    let student_ids: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
    let sem_ids: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
    let u0 = Uuid::new_v4();

    mount_post_expect(
        &server,
        "/students/by-ids",
        json!({ "ids": &student_ids[..500] }),
        json!([{ "id": student_ids[0], "userId": u0, "nis": "001" }]),
        1,
    )
    .await;
    mount_post_expect(
        &server,
        "/students/by-ids",
        json!({ "ids": &student_ids[500..] }),
        json!([]),
        1,
    )
    .await;
    mount_post_expect(
        &server,
        "/student-enrollments/count-by-semesters",
        json!({ "semesterIds": &sem_ids[..200] }),
        json!([{ "semesterId": sem_ids[0], "count": 10 }]),
        1,
    )
    .await;
    mount_post_expect(
        &server,
        "/student-enrollments/count-by-semesters",
        json!({ "semesterIds": &sem_ids[200..] }),
        json!([{ "semesterId": sem_ids[200], "count": 20 }]),
        1,
    )
    .await;

    let adapter = HttpStudentLookup::new(default_client()?, default_client()?, server.uri());
    assert_eq!(adapter.list_students_by_ids(&student_ids).await?.len(), 1);
    let counts = adapter.count_enrollments_by_semesters(&sem_ids).await?;
    assert_eq!(counts.get(&sem_ids[0]), Some(&10));
    assert_eq!(counts.get(&sem_ids[200]), Some(&20));
    Ok(())
}

#[tokio::test]
async fn student_lookup_fails_closed_503() -> TestResult {
    let occ_id = Uuid::new_v4();
    let err_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/parents/count-by-occupation/{occ_id}")))
        .respond_with(ResponseTemplate::new(500))
        .mount(&err_server)
        .await;
    let failing = HttpStudentLookup::new(default_client()?, default_client()?, err_server.uri());
    let err = failing
        .count_parents_by_occupation(occ_id)
        .await
        .err()
        .ok_or("expected 503 on upstream 500")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);

    let bad_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(format!("/students/by-user/{occ_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_string("{not-json"))
        .mount(&bad_server)
        .await;
    let bad = HttpStudentLookup::new(default_client()?, default_client()?, bad_server.uri());
    let err = bad
        .find_student_id_by_user_id(occ_id)
        .await
        .err()
        .ok_or("expected 503 on bad json")?;
    assert_eq!(err.status_code(), StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[tokio::test]
async fn person_refs_resolves_employees() -> TestResult {
    let server = MockServer::start().await;
    let [emp1, emp2, u1, u2] = std::array::from_fn(|_| Uuid::new_v4());
    mount_post_expect(
        &server,
        "/employees/by-ids",
        json!({ "ids": [emp1, emp2] }),
        json!([
            { "id": emp1, "userId": u1, "nip": "198501" },
            { "id": emp2, "userId": u2, "nip": null }
        ]),
        1,
    )
    .await;
    mount_post_expect(
        &server,
        "/profiles/names",
        json!({ "userIds": [u1, u2] }),
        json!([profile_json(u1, "guru01", "Ustadz Ali")]),
        1,
    )
    .await;

    let employee = HttpEmployeeLookup::new(default_client()?, server.uri());
    let profile = HttpProfileLookup::new(default_client()?, server.uri(), Duration::from_secs(60));
    assert!(
        resolve_employee_refs(&[], &employee, &profile)
            .await?
            .is_empty()
    );

    let map = resolve_employee_refs(&[emp1, emp2], &employee, &profile).await?;
    assert_eq!(
        map.get(&emp1),
        Some(&EmployeePersonRef {
            id: emp1,
            user_id: u1,
            nip: Some("198501".to_owned()),
            user: Some(UserRefDto {
                id: u1,
                username: "guru01".to_owned(),
                is_active: true,
                profile: UserProfileNameDto {
                    name: "Ustadz Ali".to_owned(),
                },
            }),
        })
    );
    assert_eq!(map.get(&emp2).and_then(|e| e.user.as_ref()), None);
    Ok(())
}

fn assert_student_json_and_schemas(stu_ref: &StudentPersonRef, stu1: Uuid, u1: Uuid) -> TestResult {
    assert_eq!(
        serde_json::to_value(stu_ref)?,
        json!({
            "id": stu1,
            "userId": u1,
            "nis": "241009",
            "user": {
                "id": u1,
                "username": "241009",
                "isActive": true,
                "profile": { "name": "Zaid" }
            }
        })
    );
    let _ = (
        EmployeePersonRef::schema(),
        StudentPersonRef::schema(),
        UserRefDto::schema(),
        UserProfileNameDto::schema(),
    );
    Ok(())
}

#[tokio::test]
async fn person_refs_resolves_students_with_camel_case_json() -> TestResult {
    let server = MockServer::start().await;
    let (stu1, stu2, u1, u2) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    mount_post_expect(
        &server,
        "/students/by-ids",
        json!({ "ids": [stu1, stu2] }),
        json!([
            { "id": stu1, "userId": u1, "nis": "241009" },
            { "id": stu2, "userId": u2, "nis": "241010" }
        ]),
        1,
    )
    .await;
    mount_post_expect(
        &server,
        "/profiles/names",
        json!({ "userIds": [u1, u2] }),
        json!([profile_json(u1, "241009", "Zaid")]),
        1,
    )
    .await;

    let student = HttpStudentLookup::new(default_client()?, default_client()?, server.uri());
    let profile = HttpProfileLookup::new(default_client()?, server.uri(), Duration::from_secs(60));
    assert!(
        resolve_student_refs(&[], &student, &profile)
            .await?
            .is_empty()
    );

    let map = resolve_student_refs(&[stu1, stu2], &student, &profile).await?;
    let stu_ref = map.get(&stu1).ok_or("missing student ref")?;
    assert_eq!(
        stu_ref.user.as_ref().map(|u| u.profile.name.as_str()),
        Some("Zaid")
    );
    assert_eq!(map.get(&stu2).and_then(|s| s.user.as_ref()), None);
    assert_student_json_and_schemas(stu_ref, stu1, u1)
}

struct DummyIdentity;

#[async_trait]
impl IdentityPort for DummyIdentity {
    async fn resolve(&self, _token: &str) -> Result<Option<Identity>, AppError> {
        Ok(None)
    }
}

#[tokio::test]
async fn academic_state_implements_identity_and_provisioning_traits() -> TestResult {
    let pool =
        PgPoolOptions::new().connect_lazy("postgresql://mts241:mts241@127.0.0.1:5433/postgres")?;
    let client = default_client()?;
    let state = AcademicState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: PROV_TOKEN.to_owned(),
        rollover_request_timeout: Duration::from_secs(60),
        identity: Arc::new(DummyIdentity),
        audit_log: audit::RecordedAuditLog::shared(),
        profile_lookup: Arc::new(HttpProfileLookup::new(
            client.clone(),
            "http://127.0.0.1:1".to_owned(),
            Duration::from_secs(60),
        )),
        employee_lookup: Arc::new(HttpEmployeeLookup::new(
            client.clone(),
            "http://127.0.0.1:1".to_owned(),
        )),
        student_lookup: Arc::new(HttpStudentLookup::new(
            client.clone(),
            client,
            "http://127.0.0.1:1".to_owned(),
        )),
    };
    let cloned = state.clone();
    assert_eq!(cloned.provisioning_token(), PROV_TOKEN);
    assert!(cloned.identity_port().resolve("tok").await?.is_none());
    Ok(())
}
