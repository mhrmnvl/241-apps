mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use assessment_service::platform::academic_lookup::{
    AcademicLookupPort, HttpAcademicLookup, LessonScope, PassingScoreQuery,
};
use assessment_service::platform::enrollment_lookup::{
    EnrollmentLookupPort, EnrollmentSearchQuery, HttpEnrollmentLookup,
};
use assessment_service::platform::hr_lookup::{HrLookupPort, HttpHrLookup};
use assessment_service::platform::presence_lookup::{
    HttpPresenceLookup, PresenceDayStatus, PresenceLookupPort,
};
use assessment_service::platform::profile_lookup::{HttpProfileLookup, ProfileLookupPort};
use assessment_service::platform::student_identity::{HttpStudentIdentity, StudentIdentityPort};
use chrono::{TimeZone, Utc};
use common::{PROVISIONING_TOKEN as TOKEN, TestResult, make_service_client as make_client};
use platform_core::error::AppError;
use reqwest::StatusCode;
use serde_json::{Value, json};
use uuid::Uuid;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

fn assert_status<T>(result: Result<T, AppError>, expected: StatusCode) -> TestResult {
    match result {
        Err(err) => {
            assert_eq!(err.status_code(), expected);
            Ok(())
        }
        Ok(_) => Err(format!("expected error status {expected}, got Ok").into()),
    }
}

async fn mount_json(server: &MockServer, verb: &str, uri_path: &str, data: Value) {
    Mock::given(method(verb))
        .and(path(uri_path))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
        .mount(server)
        .await;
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
                    "identifier": format!("u-{idx}"),
                    "isActive": true,
                    "name": format!("Nama {idx}"),
                    "gender": "MALE",
                    "nik": format!("320401010110{idx:04}"),
                    "avatarStorageKey": null,
                    "birthPlace": "Bandung",
                    "birthDate": "2011-04-12",
                    "email": null,
                    "phone": null,
                    "religionName": "Islam"
                })
            })
            .collect();
        ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
    }
}

struct BatchAddressResponder {
    chunk_sizes: Arc<Mutex<Vec<usize>>>,
    primary_user: Uuid,
    fallback_user: Uuid,
    empty_user: Uuid,
}

impl Respond for BatchAddressResponder {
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
            .map(|uid| address_entry_for(uid, self))
            .collect();
        ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
    }
}

fn address_row(
    street: &str,
    rt: &str,
    rw: &str,
    village: &str,
    city: &str,
    postal: &str,
    is_primary: bool,
) -> Value {
    json!({
        "id": Uuid::new_v4(),
        "street": street,
        "rt": rt,
        "rw": rw,
        "village": village,
        "district": village,
        "city": city,
        "province": "Jawa Barat",
        "country": "Indonesia",
        "postalCode": postal,
        "isPrimary": is_primary
    })
}

fn address_entry_for(uid: &str, cfg: &BatchAddressResponder) -> Value {
    if uid == cfg.primary_user.to_string() {
        json!({
            "userId": uid,
            "addresses": [
                address_row("Jl. Lama", "09", "08", "Desa Lama", "Kab Lama", "40000", false),
                address_row("Jl. Pesantren No. 1", "01", "02", "Cileunyi", "Kab. Bandung", "40622", true)
            ]
        })
    } else if uid == cfg.fallback_user.to_string() {
        json!({
            "userId": uid,
            "addresses": [address_row("Kp. Baru", "", "", "Ciparay", "Kab. Bandung", "40381", false)]
        })
    } else if uid == cfg.empty_user.to_string() {
        json!({ "userId": uid, "addresses": [] })
    } else {
        json!({
            "userId": uid,
            "addresses": [address_row("Jl. Contoh", "03", "04", "Desa", "Kota", "40111", true)]
        })
    }
}

#[tokio::test]
async fn profile_lookup_addresses_chunks_250_users_at_200_and_formats_primary_address() -> TestResult
{
    let server = MockServer::start().await;
    let chunk_sizes = Arc::new(Mutex::new(Vec::new()));
    let mut user_ids: Vec<Uuid> = (0..250).map(|_| Uuid::new_v4()).collect();
    let (primary_user, fallback_user, empty_user) = (user_ids[0], user_ids[200], user_ids[249]);
    user_ids.push(primary_user);

    Mock::given(method("POST"))
        .and(path("/addresses/by-user-ids"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(BatchAddressResponder {
            chunk_sizes: Arc::clone(&chunk_sizes),
            primary_user,
            fallback_user,
            empty_user,
        })
        .mount(&server)
        .await;

    let adapter = HttpProfileLookup::new(
        make_client(Duration::from_secs(3))?,
        server.uri(),
        Duration::from_secs(60),
    );
    assert!(adapter.find_addresses_by_user_ids(&[]).await?.is_empty());

    let map = adapter.find_addresses_by_user_ids(&user_ids).await?;
    let recorded = chunk_sizes.lock().map_err(|_| "mutex poisoned")?.clone();
    assert_eq!(recorded, vec![200, 50]);
    assert_eq!(map.len(), 249);
    assert_eq!(
        map.get(&primary_user).map(String::as_str),
        Some(
            "Jl. Pesantren No. 1, RT 01/RW 02, Cileunyi, Cileunyi, Kab. Bandung, Jawa Barat, 40622"
        )
    );
    assert_eq!(
        map.get(&fallback_user).map(String::as_str),
        Some("Kp. Baru, Ciparay, Ciparay, Kab. Bandung, Jawa Barat, 40381")
    );
    assert!(!map.contains_key(&empty_user));
    Ok(())
}

#[tokio::test]
async fn profile_lookup_caches_batches_sweeps_expired_and_resolves_role() -> TestResult {
    let server = MockServer::start().await;
    let chunk_sizes = Arc::new(Mutex::new(Vec::new()));
    let missing_id = Uuid::new_v4();
    mount_profile_and_role_mocks(&server, &chunk_sizes, missing_id).await;

    let adapter = HttpProfileLookup::with_max_entries(
        make_client(Duration::from_secs(3))?,
        server.uri(),
        Duration::from_secs(60),
        2000,
    );
    let mut ids: Vec<Uuid> = (0..204).map(|_| Uuid::new_v4()).collect();
    ids.push(missing_id);
    let first = adapter.find_by_user_ids(&ids).await?;
    assert_eq!(first.len(), 204);
    assert!(!first.contains_key(&missing_id));
    assert_eq!(
        chunk_sizes.lock().map_err(|_| "mutex poisoned")?.clone(),
        vec![200, 5]
    );

    let cached = adapter.find_by_user_ids(&[ids[0], missing_id]).await?;
    assert_eq!(cached.len(), 1);
    assert_eq!(
        cached.get(&ids[0]).and_then(|p| p.religion_name.as_deref()),
        Some("Islam")
    );
    assert_eq!(chunk_sizes.lock().map_err(|_| "mutex poisoned")?.len(), 2);
    assert_eq!(
        adapter.find_user_ids_by_role("   ").await?,
        Vec::<Uuid>::new()
    );
    assert_eq!(
        adapter.find_user_ids_by_role("..").await?,
        Vec::<Uuid>::new()
    );

    verify_profile_expiry_eviction_and_zero_ttl(&server.uri(), &chunk_sizes).await
}

async fn mount_profile_and_role_mocks(
    server: &MockServer,
    chunk_sizes: &Arc<Mutex<Vec<usize>>>,
    missing_id: Uuid,
) {
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(BatchProfileResponder {
            chunk_sizes: Arc::clone(chunk_sizes),
            missing_id: Some(missing_id),
        })
        .mount(server)
        .await;
}

async fn verify_profile_expiry_eviction_and_zero_ttl(
    uri: &str,
    chunk_sizes: &Arc<Mutex<Vec<usize>>>,
) -> TestResult {
    chunk_sizes.lock().map_err(|_| "mutex poisoned")?.clear();
    let short_ttl = HttpProfileLookup::with_max_entries(
        make_client(Duration::from_secs(3))?,
        uri.to_owned(),
        Duration::from_millis(30),
        2,
    );
    let (u1, u2, u3) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let _ = short_ttl.find_by_user_ids(&[u1]).await?;
    let _ = short_ttl.find_by_user_ids(&[u2]).await?;
    let _ = short_ttl.find_by_user_ids(&[u3]).await?;
    assert_eq!(chunk_sizes.lock().map_err(|_| "mutex poisoned")?.len(), 3);
    assert_eq!(short_ttl.find_by_user_ids(&[u2, u3]).await?.len(), 2);
    assert_eq!(chunk_sizes.lock().map_err(|_| "mutex poisoned")?.len(), 3);

    tokio::time::sleep(Duration::from_millis(45)).await;
    assert_eq!(short_ttl.find_by_user_ids(&[u2]).await?.len(), 1);
    assert_eq!(chunk_sizes.lock().map_err(|_| "mutex poisoned")?.len(), 4);

    let zero_ttl = HttpProfileLookup::with_max_entries(
        make_client(Duration::from_secs(3))?,
        uri.to_owned(),
        Duration::ZERO,
        200,
    );
    let _ = zero_ttl.find_by_user_ids(&[u1]).await?;
    let _ = zero_ttl.find_by_user_ids(&[u1]).await?;
    assert_eq!(chunk_sizes.lock().map_err(|_| "mutex poisoned")?.len(), 6);
    Ok(())
}

async fn mount_role_hr_and_student_mocks(
    server: &MockServer,
    user_id: Uuid,
    emp_id: Uuid,
    student_id: Uuid,
    role_uid: Uuid,
) {
    mount_json(
        server,
        "GET",
        "/profiles/by-role/HEAD_OF_SCHOOL",
        json!([role_uid]),
    )
    .await;
    mount_json(
        server,
        "GET",
        &format!("/employees/by-user/{user_id}"),
        json!({ "employeeId": emp_id }),
    )
    .await;
    mount_json(
        server,
        "GET",
        &format!("/employees/by-user/{user_id}/numbers"),
        json!({ "nip": "19800101", "nuptk": null }),
    )
    .await;
    mount_json(
        server,
        "GET",
        &format!("/employees/{emp_id}/exists"),
        json!({ "exists": true }),
    )
    .await;
    mount_json(
        server,
        "GET",
        &format!("/students/by-user/{user_id}"),
        json!({ "studentId": student_id, "status": "ACTIVE" }),
    )
    .await;
}

#[tokio::test]
async fn profile_lookup_role_holder_and_hr_and_student_identity_match_contract() -> TestResult {
    let server = MockServer::start().await;
    let (user_id, emp_id, student_id, role_uid) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    mount_role_hr_and_student_mocks(&server, user_id, emp_id, student_id, role_uid).await;

    let profiles = HttpProfileLookup::new(
        make_client(Duration::from_secs(3))?,
        server.uri(),
        Duration::ZERO,
    );
    assert_eq!(
        profiles.find_user_ids_by_role("HEAD_OF_SCHOOL").await?,
        vec![role_uid]
    );

    let hr = HttpHrLookup::new(make_client(Duration::from_secs(3))?, server.uri());
    assert_eq!(hr.find_employee_id_by_user_id(user_id).await?, Some(emp_id));
    let numbers = hr.find_numbers(user_id).await?;
    assert_eq!(
        (numbers.nip.as_deref(), numbers.nuptk.as_deref()),
        (Some("19800101"), None)
    );
    assert!(hr.employee_exists(emp_id).await?);

    verify_student_identity_and_biodata_chunks(&server, user_id, student_id).await
}

async fn mount_biodata_responder(
    server: &MockServer,
    chunk_sizes: Arc<Mutex<Vec<usize>>>,
    user_id: Uuid,
) {
    Mock::given(method("POST"))
        .and(path("/students/biodata/by-ids"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(move |req: &Request| {
            let Ok(v) = serde_json::from_slice::<Value>(&req.body) else {
                return ResponseTemplate::new(400);
            };
            let Some(ids) = v.get("ids").and_then(Value::as_array) else {
                return ResponseTemplate::new(400);
            };
            if let Ok(mut guard) = chunk_sizes.lock() {
                guard.push(ids.len());
            }
            let rows: Vec<Value> = ids
                .iter()
                .filter_map(Value::as_str)
                .map(|id| {
                    json!({
                        "id": id,
                        "userId": user_id,
                        "childOrder": 2,
                        "familyStatus": "Anak Kandung",
                        "previousSchoolName": "SDN 1",
                        "admittedAt": "2024-07-15",
                        "admittedGradeName": "Kelas 7",
                        "father": { "name": "Ayah", "occupation": "Guru" },
                        "mother": null,
                        "guardian": null
                    })
                })
                .collect();
            ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
        })
        .mount(server)
        .await;
}

async fn verify_student_identity_and_biodata_chunks(
    server: &MockServer,
    user_id: Uuid,
    student_id: Uuid,
) -> TestResult {
    let chunk_sizes = Arc::new(Mutex::new(Vec::new()));
    mount_biodata_responder(server, Arc::clone(&chunk_sizes), user_id).await;

    let students = HttpStudentIdentity::new(make_client(Duration::from_secs(3))?, server.uri());
    assert_eq!(
        students.find_student_id_by_user_id(user_id).await?,
        Some(student_id)
    );
    assert_eq!(students.find_biodata_by_student_ids(&[]).await?, Vec::new());

    let ids: Vec<Uuid> = (0..520).map(|_| Uuid::new_v4()).collect();
    let rows = students.find_biodata_by_student_ids(&ids).await?;
    assert_eq!(rows.len(), 520);
    assert_eq!(
        chunk_sizes.lock().map_err(|_| "mutex poisoned")?.clone(),
        vec![500, 20]
    );
    assert_eq!(rows[0].child_order, Some(2));
    assert_eq!(
        rows[0].father.as_ref().map(|f| f.name.as_str()),
        Some("Ayah")
    );
    Ok(())
}

#[tokio::test]
async fn enrollment_lookup_covers_all_7_endpoints_and_empty_short_circuits() -> TestResult {
    let server = MockServer::start().await;
    let (enr_id, student_id, class_id, sem_id, user_id) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    mount_enrollment_mocks_part_1(&server, enr_id, student_id, class_id, sem_id, user_id).await;
    mount_enrollment_mocks_part_2(&server, enr_id, student_id, class_id, sem_id, user_id).await;

    let adapter = HttpEnrollmentLookup::new(make_client(Duration::from_secs(3))?, server.uri());
    assert_eq!(adapter.count_by_classrooms(&[], sem_id).await?, Vec::new());
    assert_eq!(adapter.list_by_ids(&[]).await?, Vec::new());
    assert_eq!(adapter.count_active(&[]).await?, 0);

    let sum = adapter
        .find_summary(enr_id)
        .await?
        .ok_or("expected summary")?;
    assert_eq!(sum.student_nisn.as_deref(), Some("0011223344"));
    assert_eq!(
        adapter
            .find_active_by_student(student_id, Some(sem_id))
            .await?
            .map(|r| r.id),
        Some(enr_id)
    );
    assert_enrollment_list_and_count_calls(&adapter, enr_id, student_id, class_id, sem_id).await
}

async fn assert_enrollment_list_and_count_calls(
    adapter: &HttpEnrollmentLookup,
    enr_id: Uuid,
    student_id: Uuid,
    class_id: Uuid,
    sem_id: Uuid,
) -> TestResult {
    assert_eq!(
        adapter
            .search(&EnrollmentSearchQuery {
                student_id: Some(student_id),
                limit: Some(50),
                ..EnrollmentSearchQuery::default()
            })
            .await?
            .len(),
        1
    );
    assert_eq!(
        adapter.count_by_classrooms(&[class_id], sem_id).await?[0].count,
        30
    );
    assert_eq!(
        adapter
            .list_by_classroom(class_id, Some(sem_id), Some(100))
            .await?
            .len(),
        1
    );
    assert_eq!(adapter.list_by_ids(&[enr_id]).await?.len(), 1);
    assert_eq!(adapter.count_active(&[enr_id]).await?, 1);
    Ok(())
}

fn enrollment_row_json(
    enr_id: Uuid,
    student_id: Uuid,
    class_id: Uuid,
    sem_id: Uuid,
    user_id: Uuid,
) -> Value {
    json!({
        "id": enr_id, "studentId": student_id, "classroomId": class_id, "semesterId": sem_id,
        "status": "ACTIVE", "studentUserId": user_id, "studentNis": "241001",
        "studentNisn": "0011223344", "studentGender": "MALE", "studentName": "Ahmad"
    })
}

async fn mount_enrollment_mocks_part_1(
    server: &MockServer,
    enr_id: Uuid,
    student_id: Uuid,
    class_id: Uuid,
    sem_id: Uuid,
    user_id: Uuid,
) {
    let row = enrollment_row_json(enr_id, student_id, class_id, sem_id, user_id);
    mount_json(
        server,
        "GET",
        &format!("/student-enrollments/summary/{enr_id}"),
        row.clone(),
    )
    .await;
    Mock::given(method("GET"))
        .and(path(format!("/student-enrollments/active/{student_id}")))
        .and(query_param("semesterId", sem_id.to_string()))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": row })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/student-enrollments/search"))
        .and(body_json(json!({ "studentId": student_id, "limit": 50 })))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [row] })))
        .mount(server)
        .await;
}

async fn mount_enrollment_mocks_part_2(
    server: &MockServer,
    enr_id: Uuid,
    student_id: Uuid,
    class_id: Uuid,
    sem_id: Uuid,
    user_id: Uuid,
) {
    let row = enrollment_row_json(enr_id, student_id, class_id, sem_id, user_id);
    Mock::given(method("POST"))
        .and(path("/student-enrollments/count-by-classrooms"))
        .and(body_json(
            json!({ "classroomIds": [class_id], "semesterId": sem_id }),
        ))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": [{ "classroomId": class_id, "count": 30 }] })),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/student-enrollments/by-classroom/{class_id}"
        )))
        .and(query_param("semesterId", sem_id.to_string()))
        .and(query_param("limit", "100"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [row] })))
        .mount(server)
        .await;
    mount_json(server, "POST", "/student-enrollments/by-ids", json!([row])).await;
    mount_json(
        server,
        "POST",
        "/student-enrollments/count-active",
        json!({ "count": 1 }),
    )
    .await;
}

#[tokio::test]
async fn presence_lookup_posts_users_and_date_and_parses_gate_suggestions() -> TestResult {
    let server = MockServer::start().await;
    let (u1, u2) = (Uuid::new_v4(), Uuid::new_v4());
    let target_date = Utc
        .with_ymd_and_hms(2026, 10, 1, 0, 0, 0)
        .single()
        .ok_or("invalid test date")?;

    Mock::given(method("POST"))
        .and(path("/daily-presences/by-users"))
        .and(header("x-provisioning-token", TOKEN))
        .and(body_json(json!({
            "userIds": [u1, u2],
            "date": "2026-10-01T00:00:00Z"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                {
                    "userId": u1,
                    "status": "PRESENT",
                    "checkInAt": "2026-10-01T00:10:00Z",
                    "lateMinutes": 0
                },
                {
                    "userId": u2,
                    "status": "LATE",
                    "checkInAt": null,
                    "lateMinutes": 12
                }
            ]
        })))
        .mount(&server)
        .await;

    let adapter = HttpPresenceLookup::new(make_client(Duration::from_secs(3))?, server.uri());
    assert_eq!(
        adapter.find_by_users_and_date(&[], target_date).await?,
        Vec::new()
    );
    let rows = adapter
        .find_by_users_and_date(&[u1, u2], target_date)
        .await?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].status, PresenceDayStatus::Present);
    assert!(rows[0].check_in_at.is_some());
    assert_eq!(rows[1].status, PresenceDayStatus::Late);
    assert_eq!(rows[1].late_minutes, 12);
    Ok(())
}

struct AcademicIds {
    year: Uuid,
    semester: Uuid,
    classroom: Uuid,
    grade: Uuid,
    subject: Uuid,
    employee: Uuid,
    user: Uuid,
    ta: Uuid,
    schedule: Uuid,
    slot: Uuid,
    extra: Uuid,
    enrollment: Uuid,
}

impl AcademicIds {
    fn random() -> Self {
        Self {
            year: Uuid::new_v4(),
            semester: Uuid::new_v4(),
            classroom: Uuid::new_v4(),
            grade: Uuid::new_v4(),
            subject: Uuid::new_v4(),
            employee: Uuid::new_v4(),
            user: Uuid::new_v4(),
            ta: Uuid::new_v4(),
            schedule: Uuid::new_v4(),
            slot: Uuid::new_v4(),
            extra: Uuid::new_v4(),
            enrollment: Uuid::new_v4(),
        }
    }
}

async fn mount_academic_settings_and_years(server: &MockServer, ids: &AcademicIds) {
    mount_json(
        server,
        "GET",
        "/academic-settings/summary",
        json!({
            "defaultPassingScore": 75,
            "weeklyHolidays": [0],
            "schoolName": "MTs Persis 241",
            "schoolAddress": "Garut"
        }),
    )
    .await;
    mount_json(
        server,
        "POST",
        "/curriculum-subjects/passing-scores",
        json!([{
            "gradeId": ids.grade,
            "academicYearId": ids.year,
            "subjectId": ids.subject,
            "passingScore": 78
        }]),
    )
    .await;
    mount_json(
        server,
        "GET",
        "/academic-years/active",
        json!({ "id": ids.year, "name": "2026/2027" }),
    )
    .await;
}

async fn mount_academic_semesters(server: &MockServer, ids: &AcademicIds) {
    let sem_ctx = json!({
        "id": ids.semester,
        "academicYearId": ids.year,
        "academicYearName": "2026/2027",
        "typeId": Uuid::new_v4(),
        "typeName": "Ganjil",
        "isActive": true,
        "sequence": 1,
        "startDate": "2026-07-01",
        "endDate": "2026-12-31"
    });
    mount_json(server, "GET", "/semesters/active", sem_ctx.clone()).await;
    mount_json(
        server,
        "GET",
        &format!("/semesters/{}/context", ids.semester),
        sem_ctx.clone(),
    )
    .await;
    mount_json(server, "POST", "/semesters/by-ids", json!([sem_ctx])).await;
    mount_json(
        server,
        "GET",
        &format!("/semesters/{}/summary", ids.semester),
        json!({ "id": ids.semester, "typeName": "Ganjil", "academicYearName": "2026/2027" }),
    )
    .await;
}

fn teaching_assignment_json(ids: &AcademicIds) -> Value {
    json!({
        "id": ids.ta,
        "employeeId": ids.employee,
        "classroomId": ids.classroom,
        "subjectId": ids.subject,
        "semesterId": ids.semester,
        "subjectCode": "MTK",
        "subjectName": "Matematika",
        "classroomCode": "VII-A",
        "classroomName": "Kelas 7A",
        "classroomGradeId": ids.grade,
        "classroomAcademicYearId": ids.year,
        "passingScore": 78,
        "employeeUserId": ids.user
    })
}

async fn mount_academic_teaching_exists_and_ids(server: &MockServer, ids: &AcademicIds) {
    let ta_json = teaching_assignment_json(ids);
    Mock::given(method("GET"))
        .and(path(format!("/teaching-assignments/{}/exists", ids.ta)))
        .and(query_param("employeeId", ids.employee.to_string()))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": { "exists": true } })),
        )
        .mount(server)
        .await;
    mount_json(
        server,
        "GET",
        &format!("/teaching-assignments/{}/exists", ids.ta),
        json!({ "exists": true }),
    )
    .await;
    mount_json(
        server,
        "POST",
        "/teaching-assignments/by-ids",
        json!([ta_json]),
    )
    .await;
}

async fn mount_academic_teaching_queries(server: &MockServer, ids: &AcademicIds) {
    let ta_json = teaching_assignment_json(ids);
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/find"))
        .and(query_param("classroomId", ids.classroom.to_string()))
        .and(query_param("subjectId", ids.subject.to_string()))
        .and(query_param("semesterId", ids.semester.to_string()))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "id": ids.ta } })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/by-employee"))
        .and(query_param("employeeId", ids.employee.to_string()))
        .and(query_param("semesterId", ids.semester.to_string()))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [ta_json] })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/load"))
        .and(query_param("employeeId", ids.employee.to_string()))
        .and(query_param("semesterId", ids.semester.to_string()))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "classroomCount": 3, "subjectCount": 2 } })),
        )
        .mount(server)
        .await;
}

async fn mount_academic_classrooms(server: &MockServer, ids: &AcademicIds) {
    let class_detail = json!({
        "id": ids.classroom, "code": "VII-A", "name": "Kelas 7A",
        "gradeId": ids.grade, "academicYearId": ids.year, "capacity": 30,
        "gradeLevel": 7, "gradeName": "Kelas 7"
    });
    mount_json(
        server,
        "GET",
        &format!("/classrooms/by-academic-year/{}", ids.year),
        json!([class_detail]),
    )
    .await;
    mount_json(server, "POST", "/classrooms/by-ids", json!([class_detail])).await;
    mount_json(
        server,
        "GET",
        &format!("/classrooms/{}/summary", ids.classroom),
        json!({ "id": ids.classroom, "code": "VII-A", "name": "Kelas 7A" }),
    )
    .await;
    mount_json(
        server,
        "GET",
        "/classrooms/supervises",
        json!({ "supervises": true }),
    )
    .await;
    mount_json(
        server,
        "GET",
        "/classrooms/supervised",
        json!([{
            "id": ids.classroom, "code": "VII-A", "name": "Kelas 7A",
            "gradeId": ids.grade, "gradeName": "Kelas 7", "gradeLevel": 7
        }]),
    )
    .await;
}

async fn mount_academic_classroom_context(server: &MockServer, ids: &AcademicIds) {
    Mock::given(method("GET"))
        .and(path(format!("/classrooms/{}/context", ids.classroom)))
        .and(query_param("semesterId", ids.semester.to_string()))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "classroom": {
                    "id": ids.classroom, "code": "VII-A", "name": "Kelas 7A", "displayName": "7A",
                    "gradeId": ids.grade, "academicYearId": ids.year, "capacity": 30, "isActive": true,
                    "grade": { "id": ids.grade, "level": 7, "name": "Kelas 7", "isActive": true },
                    "academicYear": { "id": ids.year, "name": "2026/2027", "isActive": true },
                    "classroomSupervisors": []
                },
                "structure": null,
                "supervisor": {
                    "id": Uuid::new_v4(),
                    "classroomId": ids.classroom,
                    "employeeId": ids.employee,
                    "semesterId": ids.semester,
                    "classroom": { "id": ids.classroom, "gradeId": ids.grade, "academicYearId": ids.year, "code": "VII-A", "name": "Kelas 7A", "capacity": 30, "isActive": true },
                    "semester": { "id": ids.semester, "academicYearId": ids.year, "typeId": Uuid::new_v4(), "startDate": null, "endDate": null, "isActive": true, "academicYear": { "id": ids.year, "name": "2026/2027", "isActive": true } },
                    "employee": { "id": ids.employee, "userId": ids.user, "nip": null, "user": null }
                },
                "subjects": []
            }
        })))
        .mount(server)
        .await;
}

async fn mount_academic_lessons_and_extras(server: &MockServer, ids: &AcademicIds) {
    mount_json(
        server,
        "GET",
        "/extracurriculars/rosters",
        json!([{
            "id": ids.extra,
            "name": "Pramuka",
            "supervisorEmployeeId": ids.employee,
            "enrollmentIds": [ids.enrollment]
        }]),
    )
    .await;
    mount_json(
        server,
        "POST",
        "/schedules/by-ids",
        json!([{ "id": ids.schedule, "teachingAssignmentId": ids.ta, "timeSlotId": ids.slot }]),
    )
    .await;
    Mock::given(method("GET"))
        .and(path("/schedules/lessons"))
        .and(query_param("day", "MONDAY"))
        .and(query_param("classroomId", ids.classroom.to_string()))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": ids.schedule,
                "startTime": "07:00",
                "endTime": "07:45",
                "order": 1,
                "subjectName": "Matematika",
                "classroomCode": "VII-A",
                "classroomGradeName": "Kelas 7",
                "employeeUserId": ids.user,
                "room": "R1"
            }]
        })))
        .mount(server)
        .await;
}

async fn mount_academic_achievements_and_subjects(server: &MockServer, ids: &AcademicIds) {
    mount_json(
        server,
        "POST",
        "/achievements/by-enrollments",
        json!([{
            "id": Uuid::new_v4(),
            "enrollmentId": ids.enrollment,
            "semesterId": ids.semester,
            "name": "Olimpiade MTK",
            "fieldName": "Sains",
            "levelName": "Kabupaten",
            "rank": "Juara 1"
        }]),
    )
    .await;
    mount_json(
        server,
        "GET",
        &format!("/subject-layouts/by-grade/{}", ids.grade),
        json!([{ "subjectId": ids.subject, "parentLabel": null, "sortOrder": 1 }]),
    )
    .await;
    mount_json(
        server,
        "POST",
        "/subjects/by-ids",
        json!([{ "id": ids.subject, "code": "MTK", "name": "Matematika" }]),
    )
    .await;
}

#[tokio::test]
async fn academic_lookup_covers_all_24_endpoints_and_short_circuits_empty_batches() -> TestResult {
    let server = MockServer::start().await;
    let ids = AcademicIds::random();
    mount_academic_settings_and_years(&server, &ids).await;
    mount_academic_semesters(&server, &ids).await;
    mount_academic_teaching_exists_and_ids(&server, &ids).await;
    mount_academic_teaching_queries(&server, &ids).await;
    mount_academic_classrooms(&server, &ids).await;
    mount_academic_classroom_context(&server, &ids).await;
    mount_academic_lessons_and_extras(&server, &ids).await;
    mount_academic_achievements_and_subjects(&server, &ids).await;

    let acad = HttpAcademicLookup::new(make_client(Duration::from_secs(3))?, server.uri());
    assert_academic_empty_batches(&acad, ids.semester).await?;
    assert_academic_settings_and_ta(&acad, &ids).await?;
    assert_academic_teaching_details(&acad, &ids).await?;
    assert_academic_classrooms_and_lessons(&acad, &ids).await?;
    assert_academic_periods(&acad, &ids).await?;
    assert_academic_refs(&acad, &ids).await
}

async fn assert_academic_empty_batches(acad: &HttpAcademicLookup, sem_id: Uuid) -> TestResult {
    assert_eq!(acad.find_passing_scores(&[]).await?, Vec::new());
    assert_eq!(acad.list_teaching_assignments(&[]).await?, Vec::new());
    assert_eq!(acad.list_schedules(&[]).await?, Vec::new());
    assert_eq!(acad.list_achievements(sem_id, &[]).await?, Vec::new());
    assert_eq!(acad.list_subjects(&[]).await?, Vec::new());
    assert_eq!(acad.list_classrooms(&[]).await?, Vec::new());
    assert_eq!(acad.list_semesters(&[]).await?, Vec::new());
    Ok(())
}

async fn assert_academic_settings_and_ta(
    acad: &HttpAcademicLookup,
    ids: &AcademicIds,
) -> TestResult {
    let setting = acad.find_setting().await?.ok_or("expected setting")?;
    assert_eq!(setting.default_passing_score, Some(75));
    let passing = acad
        .find_passing_scores(&[PassingScoreQuery {
            grade_id: ids.grade,
            academic_year_id: ids.year,
            subject_id: ids.subject,
        }])
        .await?;
    assert_eq!(passing[0].passing_score, 78);
    assert!(acad.teaching_assignment_exists(ids.ta).await?);
    assert!(
        acad.teaching_assignment_belongs_to(ids.ta, ids.employee)
            .await?
    );
    Ok(())
}

async fn assert_academic_teaching_details(
    acad: &HttpAcademicLookup,
    ids: &AcademicIds,
) -> TestResult {
    assert_eq!(acad.list_teaching_assignments(&[ids.ta]).await?.len(), 1);
    assert_eq!(
        acad.list_extracurricular_rosters(ids.semester).await?.len(),
        1
    );
    assert_eq!(
        acad.find_teaching_assignment_id(ids.classroom, ids.subject, ids.semester)
            .await?,
        Some(ids.ta)
    );
    assert_eq!(
        acad.list_teaching_assignments_by_employee(ids.employee, ids.semester)
            .await?
            .len(),
        1
    );
    assert_eq!(acad.list_schedules(&[ids.schedule]).await?.len(), 1);
    let load = acad
        .summarize_teaching_load(ids.employee, ids.semester)
        .await?;
    assert_eq!((load.classroom_count, load.subject_count), (3, 2));
    Ok(())
}

async fn assert_academic_classrooms_and_lessons(
    acad: &HttpAcademicLookup,
    ids: &AcademicIds,
) -> TestResult {
    assert!(
        acad.supervises_classroom(ids.employee, ids.classroom, ids.semester)
            .await?
    );
    let sup = acad
        .find_homeroom_supervisor(ids.classroom, ids.semester)
        .await?
        .ok_or("expected supervisor")?;
    assert_eq!((sup.employee_id, sup.user_id), (ids.employee, ids.user));
    assert_eq!(
        acad.list_supervised_classrooms(ids.employee, ids.semester)
            .await?
            .len(),
        1
    );
    assert_eq!(acad.list_semester_classrooms(ids.semester).await?.len(), 1);
    assert_eq!(
        acad.list_lessons(LessonScope::Classroom(ids.classroom), "MONDAY")
            .await?[0]
            .subject_name,
        "Matematika"
    );
    Ok(())
}

async fn assert_academic_periods(acad: &HttpAcademicLookup, ids: &AcademicIds) -> TestResult {
    assert_eq!(acad.find_active_academic_year_id().await?, Some(ids.year));
    assert_eq!(
        acad.find_active_semester().await?.and_then(|s| s.type_name),
        Some("Ganjil".to_owned())
    );
    assert_eq!(acad.list_semesters(&[ids.semester]).await?.len(), 1);
    assert_eq!(
        acad.find_semester(ids.semester)
            .await?
            .and_then(|s| s.type_name),
        Some("Ganjil".to_owned())
    );
    Ok(())
}

async fn assert_academic_refs(acad: &HttpAcademicLookup, ids: &AcademicIds) -> TestResult {
    assert_eq!(
        acad.list_achievements(ids.semester, &[ids.enrollment])
            .await?
            .len(),
        1
    );
    assert_eq!(acad.list_subject_layout(ids.grade).await?.len(), 1);
    assert_eq!(acad.list_subjects(&[ids.subject]).await?.len(), 1);
    assert_eq!(acad.list_classrooms(&[ids.classroom]).await?.len(), 1);
    assert_eq!(
        acad.find_classroom(ids.classroom)
            .await?
            .and_then(|c| c.code),
        Some("VII-A".to_owned())
    );
    Ok(())
}

#[tokio::test]
async fn academic_edge_cases_null_semester_and_incomplete_supervisor_behave_correctly() -> TestResult
{
    let server = MockServer::start().await;
    let (classroom_id, semester_id) = (Uuid::new_v4(), Uuid::new_v4());
    mount_json(
        &server,
        "GET",
        &format!("/semesters/{semester_id}/context"),
        Value::Null,
    )
    .await;
    mount_json(
        &server,
        "GET",
        &format!("/classrooms/{classroom_id}/context"),
        json!({
            "classroom": {},
            "supervisor": {
                "employeeId": Uuid::new_v4(),
                "employee": null
            }
        }),
    )
    .await;

    let acad = HttpAcademicLookup::new(make_client(Duration::from_secs(3))?, server.uri());
    assert_eq!(
        acad.list_semester_classrooms(semester_id).await?,
        Vec::new()
    );
    assert_status(
        acad.find_homeroom_supervisor(classroom_id, semester_id)
            .await,
        StatusCode::SERVICE_UNAVAILABLE,
    )
}

#[tokio::test]
async fn adapters_fail_closed_with_503_on_upstream_500_invalid_json_and_timeout() -> TestResult {
    let err_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&err_server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(502))
        .mount(&err_server)
        .await;

    let client = make_client(Duration::from_secs(3))?;
    let uid = Uuid::new_v4();
    assert_status(
        HttpAcademicLookup::new(client.clone(), err_server.uri())
            .find_setting()
            .await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;
    assert_status(
        HttpEnrollmentLookup::new(client.clone(), err_server.uri())
            .find_summary(uid)
            .await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;
    assert_status(
        HttpStudentIdentity::new(client.clone(), err_server.uri())
            .find_student_id_by_user_id(uid)
            .await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;
    assert_status(
        HttpHrLookup::new(client.clone(), err_server.uri())
            .find_numbers(uid)
            .await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;
    assert_status(
        HttpProfileLookup::new(client.clone(), err_server.uri(), Duration::from_secs(60))
            .find_addresses_by_user_ids(&[uid])
            .await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;

    verify_malformed_and_timeout_503(uid).await
}

async fn verify_malformed_and_timeout_503(uid: Uuid) -> TestResult {
    let bad_server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{not-json"))
        .mount(&bad_server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": "wrong" })))
        .mount(&bad_server)
        .await;

    let client = make_client(Duration::from_secs(3))?;
    assert_status(
        HttpHrLookup::new(client.clone(), bad_server.uri())
            .employee_exists(uid)
            .await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;
    let target_date = Utc
        .with_ymd_and_hms(2026, 10, 1, 0, 0, 0)
        .single()
        .ok_or("invalid test date")?;
    assert_status(
        HttpPresenceLookup::new(client, bad_server.uri())
            .find_by_users_and_date(&[uid], target_date)
            .await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;

    let slow_server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(250))
                .set_body_json(json!({ "data": [] })),
        )
        .mount(&slow_server)
        .await;
    let short_client = make_client(Duration::from_millis(50))?;
    assert_status(
        HttpPresenceLookup::new(short_client.clone(), slow_server.uri())
            .find_by_users_and_date(&[uid], target_date)
            .await,
        StatusCode::SERVICE_UNAVAILABLE,
    )?;
    assert_status(
        HttpProfileLookup::new(short_client, slow_server.uri(), Duration::from_secs(60))
            .find_by_user_ids(&[uid])
            .await,
        StatusCode::SERVICE_UNAVAILABLE,
    )
}
