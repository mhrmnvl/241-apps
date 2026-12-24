use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use counseling_service::app::build_router;
use counseling_service::platform::academic_lookup::HttpAcademicLookup;
use counseling_service::platform::hr_lookup::HttpHrLookup;
use counseling_service::platform::profile_lookup::HttpProfileLookup;
use counseling_service::platform::student_lookup::HttpStudentLookup;
use counseling_service::state::CounselingState;
use jiff::civil::Date;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use platform_core::time::today_jakarta;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Default)]
struct DummyStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
}

#[async_trait]
impl ObjectStoragePort for DummyStorage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        self.objects.lock().await.insert(
            key.to_owned(),
            StoredObject {
                bytes,
                content_type: content_type.to_owned(),
            },
        );
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<StoredObject, AppError> {
        self.objects
            .lock()
            .await
            .get(key)
            .cloned()
            .ok_or_else(|| AppError::not_found("FILE_NOT_FOUND"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        self.objects.lock().await.remove(key);
        Ok(())
    }
}

struct DashIds {
    dash_user: Uuid,
    other_user: Uuid,
    counselor_user: Uuid,
    sem_active: Uuid,
    sem_active_2: Uuid,
    sem_old: Uuid,
    classroom_id: Uuid,
    stu_a: Uuid,
    stu_a_user: Uuid,
    stu_b: Uuid,
    stu_c: Uuid,
    stu_d: Uuid,
    stu_e: Uuid,
}

impl DashIds {
    fn generate() -> Self {
        Self {
            dash_user: Uuid::new_v4(),
            other_user: Uuid::new_v4(),
            counselor_user: Uuid::new_v4(),
            sem_active: Uuid::new_v4(),
            sem_active_2: Uuid::new_v4(),
            sem_old: Uuid::new_v4(),
            classroom_id: Uuid::new_v4(),
            stu_a: Uuid::new_v4(),
            stu_a_user: Uuid::new_v4(),
            stu_b: Uuid::new_v4(),
            stu_c: Uuid::new_v4(),
            stu_d: Uuid::new_v4(),
            stu_e: Uuid::new_v4(),
        }
    }
}

fn make_app(pool: PgPool, mock_uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    let state = CounselingState {
        pool,
        tz: jakarta_tz(),
        provisioning_token: "prov-123".to_owned(),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            IdentityCacheConfig {
                ttl: Duration::ZERO,
                ..IdentityCacheConfig::default()
            },
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http,
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        storage: Arc::new(DummyStorage::default()),
        student_lookup: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri.to_owned())),
        hr_lookup: Arc::new(HttpHrLookup::new(client.clone(), mock_uri.to_owned())),
        profile_lookup: Arc::new(HttpProfileLookup::new(
            client,
            mock_uri.to_owned(),
            Duration::ZERO,
        )),
    };
    Ok(build_router(state))
}

async fn mount_identity(server: &MockServer, token: &str, user_id: Uuid, perms: &[&str]) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(body_json(json!({ "token": token })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": user_id.to_string(),
                "username": "staff@mts241",
                "sessionId": "sess-1",
                "roles": [],
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn mount_semesters_and_classrooms(server: &MockServer, ids: &DashIds) {
    mount_identity(
        server,
        "tok-dash",
        ids.dash_user,
        &["counseling-dashboard.read"],
    )
    .await;
    mount_identity(
        server,
        "tok-other",
        ids.other_user,
        &["counseling-ethics.read"],
    )
    .await;
    Mock::given(method("GET"))
        .and(path("/semesters/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "id": ids.sem_active, "academicYearId": Uuid::new_v4(), "academicYearName": "2026/2027", "typeName": "Ganjil", "isActive": true },
                { "id": ids.sem_active_2, "academicYearId": Uuid::new_v4(), "academicYearName": "2026/2027", "typeName": "Genap", "isActive": false },
                { "id": ids.sem_old, "academicYearId": Uuid::new_v4(), "academicYearName": "2025/2026", "typeName": "Genap", "isActive": false }
            ]
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/classrooms/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.classroom_id, "code": "8A", "name": "VIII-A", "gradeId": Uuid::new_v4(), "academicYearId": Uuid::new_v4() }]
        })))
        .mount(server)
        .await;
}

async fn mount_semesters_and_lookups(server: &MockServer, ids: &DashIds) {
    mount_semesters_and_classrooms(server, ids).await;
    Mock::given(method("GET"))
        .and(path("/students/directory"))
        .and(query_param("status", "ACTIVE"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.stu_a, "userId": ids.stu_a_user, "nis": "241001", "activeClassroomId": ids.classroom_id }]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .and(body_json(json!({ "ids": [ids.stu_a] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": ids.stu_a, "userId": ids.stu_a_user, "nis": "241001" }]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [
                { "userId": ids.stu_a_user, "name": "Ahmad Fauzi" },
                { "userId": ids.counselor_user, "name": "Guru BK Utama" }
            ]
        })))
        .mount(server)
        .await;
}

async fn send_get(
    app: &Router,
    uri: &str,
    bearer: Option<&str>,
) -> Result<(StatusCode, String), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(Method::GET).uri(uri);
    if let Some(tok) = bearer {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    let resp = app.clone().oneshot(req.body(Body::empty())?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    Ok((status, String::from_utf8(bytes.to_vec())?))
}

async fn insert_incident(
    pool: &PgPool,
    student: (Uuid, Uuid, &str),
    semester_id: Uuid,
    kind_status: (&str, &str),
    occurred_on: Date,
    points: i32,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO student_incidents
            (kind, student_id, student_user_id, student_nis_snapshot, student_name_snapshot,
             classroom_name_snapshot, semester_id, occurred_on, occurred_time, severity,
             points, summary, status, reported_by_user_id, recorded_by_user_id)
         VALUES ($1, $2, $3, '241001', $4, 'VIII-A', $5, $6, '07:15', 'LIGHT', $7, 'Insiden', $8, $3, $3)
         RETURNING id",
    )
    .bind(kind_status.0)
    .bind(student.0)
    .bind(student.1)
    .bind(student.2)
    .bind(semester_id)
    .bind(jiff_sqlx::Date::from(occurred_on))
    .bind(points)
    .bind(kind_status.1)
    .fetch_one(pool)
    .await
}

async fn insert_warning(
    pool: &PgPool,
    student: (Uuid, &str),
    scope: (Option<Uuid>, Option<&str>),
    status_level: (&str, i16),
    letter_date: Date,
    num: Option<&str>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO counseling_letters
            (letter_type, warning_level, status, semester_id, academic_year_label, letter_year,
             letter_number, letter_date, city, subject, subject_kind, student_id,
             student_name_snapshot, body_text, created_by_user_id)
         VALUES ('WARNING_LETTER', $1, $2, $3, $4, 2026, $5, $6, 'Bandung', $7, 'STUDENT', $8, $9, 'Isi', $8)
         RETURNING id",
    )
    .bind(status_level.1)
    .bind(status_level.0)
    .bind(scope.0)
    .bind(scope.1)
    .bind(num)
    .bind(jiff_sqlx::Date::from(letter_date))
    .bind(format!("SP {}", status_level.1))
    .bind(student.0)
    .bind(student.1)
    .fetch_one(pool)
    .await
}

async fn seed_dashboard_violations(
    pool: &PgPool,
    ids: &DashIds,
    today: Date,
    prev_month: Date,
) -> Result<(), sqlx::Error> {
    let a = (ids.stu_a, ids.stu_a_user, "Ahmad Fauzi");
    for (st, pts) in [("OPEN", 10), ("FOLLOW_UP", 15), ("RESOLVED", 5)] {
        insert_incident(pool, a, ids.sem_active, ("VIOLATION", st), today, pts).await?;
    }
    let e = (ids.stu_e, Uuid::new_v4(), "Santri E");
    insert_incident(pool, e, ids.sem_old, ("VIOLATION", "OPEN"), prev_month, 10).await?;
    Ok(())
}

async fn seed_dashboard_tardiness(
    pool: &PgPool,
    ids: &DashIds,
    today: Date,
    prev_month: Date,
) -> Result<(), sqlx::Error> {
    let b = (ids.stu_b, Uuid::new_v4(), "Santri B");
    for _ in 0..3 {
        insert_incident(pool, b, ids.sem_active, ("TARDINESS", "OPEN"), today, 2).await?;
    }
    let e = (ids.stu_e, Uuid::new_v4(), "Santri E");
    insert_incident(pool, e, ids.sem_old, ("TARDINESS", "OPEN"), prev_month, 2).await?;
    let a = (ids.stu_a, ids.stu_a_user, "Ahmad Fauzi");
    let del_inc = insert_incident(pool, a, ids.sem_active, ("TARDINESS", "OPEN"), today, 2).await?;
    sqlx::query("UPDATE student_incidents SET deleted_at = now() WHERE id = $1")
        .bind(del_inc)
        .execute(pool)
        .await?;
    Ok(())
}

async fn seed_dashboard_warnings(
    pool: &PgPool,
    ids: &DashIds,
    today: Date,
    prev_month: Date,
) -> Result<(), sqlx::Error> {
    let c = (ids.stu_c, "Santri C");
    let d = (ids.stu_d, "Santri D");
    let e = (ids.stu_e, "Santri E");
    insert_warning(
        pool,
        c,
        (Some(ids.sem_active_2), Some("2026/2027")),
        ("ISSUED", 2),
        today,
        Some("001/SP"),
    )
    .await?;
    insert_warning(
        pool,
        d,
        (None, Some("2026/2027")),
        ("SIGNED_ARCHIVED", 1),
        today,
        Some("002/SP"),
    )
    .await?;
    insert_warning(
        pool,
        e,
        (Some(ids.sem_active), Some("2026/2027")),
        ("VOID", 3),
        today,
        Some("003/SP"),
    )
    .await?;
    insert_warning(
        pool,
        e,
        (Some(ids.sem_old), Some("2025/2026")),
        ("ISSUED", 3),
        prev_month,
        Some("004/SP"),
    )
    .await?;
    Ok(())
}

async fn seed_dashboard_cases_letters_passes(
    pool: &PgPool,
    ids: &DashIds,
    today: Date,
    prev_month: Date,
) -> Result<(), sqlx::Error> {
    for (idx, st) in ["OPEN", "IN_PROGRESS", "MONITORING", "RESOLVED"]
        .iter()
        .enumerate()
    {
        sqlx::query("INSERT INTO counseling_cases (case_number, student_id, student_user_id, student_name_snapshot, semester_id, category, source, title, status, opened_on, created_by_user_id) VALUES ($1, $2, $3, 'Ahmad Fauzi', $4, 'DISCIPLINE', 'HOMEROOM_REFERRAL', 'Kasus', $5, $6, $3)")
            .bind(format!("BK-2026-000{idx}")).bind(ids.stu_a).bind(ids.stu_a_user).bind(ids.sem_active).bind(st).bind(jiff_sqlx::Date::from(today)).execute(pool).await?;
    }
    seed_dashboard_warnings(pool, ids, today, prev_month).await?;
    sqlx::query("INSERT INTO counseling_letters (letter_type, status, semester_id, academic_year_label, letter_year, letter_number, letter_date, city, subject, subject_kind, student_id, student_name_snapshot, body_text, created_by_user_id) VALUES ('DISPENSATION', 'SIGNED_ARCHIVED', $1, '2026/2027', 2026, '001/SDIS', $2, 'Bandung', 'Dispensasi', 'STUDENT', $3, 'Ahmad Fauzi', 'Isi', $3)")
        .bind(ids.sem_active).bind(jiff_sqlx::Date::from(today)).bind(ids.stu_a).execute(pool).await?;
    sqlx::query("INSERT INTO counseling_letters (letter_type, status, semester_id, academic_year_label, letter_year, letter_date, city, subject, subject_kind, student_id, student_name_snapshot, body_text, created_by_user_id) VALUES ('PARENT_SUMMONS', 'DRAFT', $1, '2026/2027', 2026, $2, 'Bandung', 'Draft', 'STUDENT', $3, 'Ahmad Fauzi', 'Isi', $3)")
        .bind(ids.sem_active).bind(jiff_sqlx::Date::from(today)).bind(ids.stu_a).execute(pool).await?;
    for (idx, (d, st)) in [
        (today, "OUT"),
        (today, "OUT"),
        (today, "RETURNED"),
        (prev_month, "OUT"),
    ]
    .iter()
    .enumerate()
    {
        sqlx::query("INSERT INTO student_gate_passes (pass_number, student_id, student_user_id, student_name_snapshot, semester_id, pass_date, direction, reason_category, reason, departure_time, status, approved_by_user_id) VALUES ($1, $2, $3, 'Ahmad Fauzi', $4, $5, 'EXIT_RETURN', 'FAMILY', 'Izin', '09:00', $6, $3)")
            .bind(format!("IZ-2026-000{idx}")).bind(ids.stu_a).bind(ids.stu_a_user).bind(ids.sem_active).bind(jiff_sqlx::Date::from(*(d))).bind(st).execute(pool).await?;
    }
    for idx in 1..=6 {
        sqlx::query("INSERT INTO student_activities (title, category, semester_id, start_date, end_date, status, created_by_user_id) VALUES ($1, 'LDKS', $2, $3, $3, 'PLANNED', $4)")
            .bind(format!("Kegiatan {idx}")).bind(ids.sem_active).bind(jiff_sqlx::Date::from(today)).bind(ids.dash_user).execute(pool).await?;
    }
    Ok(())
}

async fn seed_dashboard_data(pool: &PgPool, ids: &DashIds, today: Date) -> Result<(), sqlx::Error> {
    let prev_month = if today.month() == 1 {
        Date::new(today.year() - 1, 12, 15).unwrap_or(today)
    } else {
        Date::new(today.year(), today.month() - 1, 15).unwrap_or(today)
    };
    seed_dashboard_violations(pool, ids, today, prev_month).await?;
    seed_dashboard_tardiness(pool, ids, today, prev_month).await?;
    seed_dashboard_cases_letters_passes(pool, ids, today, prev_month).await
}

#[sqlx::test(migrations = "./migrations")]
async fn dashboard_summary_kpis_and_attention_students(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let ids = DashIds::generate();
    mount_semesters_and_lookups(&server, &ids).await;
    let today = today_jakarta(&jakarta_tz());
    seed_dashboard_data(&pool, &ids, today).await?;
    let app = make_app(pool, &server.uri())?;

    let (unauth, _) = send_get(&app, "/counseling-dashboard/summary", None).await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);
    let (forb, _) = send_get(&app, "/counseling-dashboard/summary", Some("tok-other")).await?;
    assert_eq!(forb, StatusCode::FORBIDDEN);

    let (st, raw) = send_get(&app, "/counseling-dashboard/summary", Some("tok-dash")).await?;
    assert_eq!(st, StatusCode::OK);
    let body: Value = serde_json::from_str(&raw)?;
    let d = &body["data"];
    assert_eq!(d["semesterId"], ids.sem_active.to_string());
    assert_eq!(d["academicYearLabel"], "2026/2027");
    assert_eq!(d["openIncidentsCount"], 2);
    assert_eq!(d["monthlyTardinessCount"], 3);
    assert_eq!(d["activeCasesCount"], 3);
    assert_eq!(d["issuedLettersCount"], 1);
    assert_eq!(d["studentsCurrentlyOutCount"], 2);
    assert_eq!(d["recentActivities"].as_array().map(Vec::len), Some(5));

    let att = d["attentionStudents"]
        .as_array()
        .ok_or("missing attention")?;
    let att_ids: Vec<&str> = att.iter().filter_map(|r| r["studentId"].as_str()).collect();
    assert_eq!(
        att_ids,
        vec![
            ids.stu_c.to_string(),
            ids.stu_d.to_string(),
            ids.stu_a.to_string(),
            ids.stu_b.to_string(),
        ]
    );
    assert_eq!(att[0]["activeWarningLevel"], 2);
    assert_eq!(att[2]["violationCount"], 3);
    assert_eq!(att[2]["totalPoints"], 30);

    let (old_st, old_raw) = send_get(
        &app,
        &format!("/counseling-dashboard/summary?semesterId={}", ids.sem_old),
        Some("tok-dash"),
    )
    .await?;
    assert_eq!(old_st, StatusCode::OK);
    let old_body: Value = serde_json::from_str(&old_raw)?;
    assert_eq!(old_body["data"]["openIncidentsCount"], 1);
    assert_eq!(old_body["data"]["issuedLettersCount"], 1);
    Ok(())
}

async fn seed_profile_incidents_and_warnings(
    pool: &PgPool,
    ids: &DashIds,
    today: Date,
) -> Result<(), sqlx::Error> {
    let stu = (ids.stu_a, ids.stu_a_user, "Ahmad Fauzi");
    insert_incident(pool, stu, ids.sem_active, ("VIOLATION", "OPEN"), today, 20).await?;
    insert_incident(pool, stu, ids.sem_old, ("TARDINESS", "RESOLVED"), today, 5).await?;
    let p = (ids.stu_a, "Ahmad Fauzi");
    insert_warning(
        pool,
        p,
        (Some(ids.sem_old), Some("2025/2026")),
        ("ISSUED", 1),
        today,
        Some("100/SP"),
    )
    .await?;
    insert_warning(
        pool,
        p,
        (Some(ids.sem_active), Some("2026/2027")),
        ("SIGNED_ARCHIVED", 2),
        today,
        Some("101/SP"),
    )
    .await?;
    insert_warning(
        pool,
        p,
        (Some(ids.sem_active), Some("2026/2027")),
        ("VOID", 3),
        today,
        Some("102/SP"),
    )
    .await?;
    insert_warning(
        pool,
        p,
        (Some(ids.sem_active), Some("2026/2027")),
        ("DRAFT", 3),
        today,
        None,
    )
    .await?;
    Ok(())
}

async fn seed_profile_dataset(
    pool: &PgPool,
    ids: &DashIds,
    today: Date,
) -> Result<(), sqlx::Error> {
    seed_profile_incidents_and_warnings(pool, ids, today).await?;
    let disp_id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_letters
            (letter_type, status, semester_id, academic_year_label, letter_year, letter_number,
             letter_date, city, subject, subject_kind, body_text, created_by_user_id)
         VALUES ('DISPENSATION', 'ISSUED', $1, '2026/2027', 2026, '201/SDIS', $2, 'Bandung',
                 'Dispensasi POSPEDA', 'STUDENT', 'Isi', $3)
         RETURNING id",
    )
    .bind(ids.sem_active)
    .bind(jiff_sqlx::Date::from(today))
    .bind(ids.dash_user)
    .fetch_one(pool)
    .await?;
    sqlx::query("INSERT INTO counseling_letter_subjects (letter_id, student_id, student_user_id, name_snapshot) VALUES ($1, $2, $3, 'Ahmad Fauzi')")
        .bind(disp_id).bind(ids.stu_a).bind(ids.stu_a_user).execute(pool).await?;

    let case_id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_cases
            (case_number, student_id, student_user_id, student_name_snapshot, semester_id,
             category, source, title, summary, status, assigned_counselor_user_id, opened_on, created_by_user_id)
         VALUES ('BK-2026-0099', $1, $2, 'Ahmad Fauzi', $3, 'DISCIPLINE', 'COUNSELOR_INITIATIVE',
                 'Pendampingan', 'Ringkasan publik', 'IN_PROGRESS', $4, $5, $4)
         RETURNING id",
    )
    .bind(ids.stu_a).bind(ids.stu_a_user).bind(ids.sem_active).bind(ids.counselor_user).bind(jiff_sqlx::Date::from(today))
    .fetch_one(pool)
    .await?;
    sqlx::query(
        "INSERT INTO counseling_sessions
            (case_id, session_date, method, confidential_notes, assessment, action_plan, counselor_user_id)
         VALUES ($1, $2, 'INDIVIDUAL', 'RAHASIA_KLINIS_999', 'ASESMEN_RAHASIA_888', 'RENCANA_RAHASIA_777', $3)",
    )
    .bind(case_id).bind(jiff_sqlx::Date::from(today)).bind(ids.counselor_user).execute(pool).await?;

    sqlx::query("INSERT INTO student_gate_passes (pass_number, student_id, student_user_id, student_name_snapshot, semester_id, pass_date, direction, reason_category, reason, departure_time, status, approved_by_user_id) VALUES ('IZ-2026-0099', $1, $2, 'Ahmad Fauzi', $3, $4, 'EXIT_EARLY', 'FAMILY', 'Izin', '10:00', 'COMPLETED', $2)")
        .bind(ids.stu_a).bind(ids.stu_a_user).bind(ids.sem_old).bind(jiff_sqlx::Date::from(today)).execute(pool).await?;
    Ok(())
}

async fn verify_profile_semester_filter(app: &Router, ids: &DashIds) -> TestResult {
    let (sem_st, sem_raw) = send_get(
        app,
        &format!(
            "/counseling-students/{}/profile?semesterId={}",
            ids.stu_a, ids.sem_old
        ),
        Some("tok-dash"),
    )
    .await?;
    assert_eq!(sem_st, StatusCode::OK);
    let sem_body: Value = serde_json::from_str(&sem_raw)?;
    let sd = &sem_body["data"];
    assert_eq!(sd["semesterId"], ids.sem_old.to_string());
    assert_eq!(sd["semesterPoints"], 5);
    assert_eq!(sd["cumulativePoints"], 25);
    assert_eq!(sd["violationCount"], 0);
    assert_eq!(sd["tardinessCount"], 1);
    assert_eq!(sd["incidents"].as_array().map(Vec::len), Some(1));
    assert_eq!(sd["cases"].as_array().map(Vec::len), Some(0));
    assert_eq!(sd["letters"].as_array().map(Vec::len), Some(1));
    assert_eq!(sd["gatePasses"].as_array().map(Vec::len), Some(1));
    assert_eq!(sd["activeWarningLevel"], 2);
    assert_eq!(sd["warningHistory"].as_array().map(Vec::len), Some(4));
    Ok(())
}

async fn verify_profile_not_found(app: &Router, server: &MockServer) -> TestResult {
    let missing_id = Uuid::new_v4();
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .and(body_json(json!({ "ids": [missing_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(server)
        .await;
    let (not_found, _) = send_get(
        app,
        &format!("/counseling-students/{missing_id}/profile"),
        Some("tok-dash"),
    )
    .await?;
    assert_eq!(not_found, StatusCode::NOT_FOUND);
    Ok(())
}

async fn mount_empty_semesters_and_alum(server: &MockServer, dash_user: Uuid, alum_id: Uuid) {
    mount_identity(
        server,
        "tok-dash",
        dash_user,
        &["counseling-dashboard.read"],
    )
    .await;
    Mock::given(method("GET"))
        .and(path("/semesters/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/students/by-ids"))
        .and(body_json(json!({ "ids": [alum_id] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
        .mount(server)
        .await;
}

#[sqlx::test(migrations = "./migrations")]
async fn profile_falls_back_to_snapshot_and_dashboard_handles_empty_semesters(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let ids = DashIds::generate();
    let alum_id = Uuid::new_v4();
    mount_empty_semesters_and_alum(&server, ids.dash_user, alum_id).await;

    let today = today_jakarta(&jakarta_tz());
    let disp_id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_letters
            (letter_type, status, letter_year, letter_number, letter_date, city, subject, subject_kind, body_text, created_by_user_id)
         VALUES ('DISPENSATION', 'ISSUED', 2026, '500/SDIS', $1, 'Bandung', 'Dispensasi Alumni', 'STUDENT', 'Isi', $2)
         RETURNING id",
    )
    .bind(jiff_sqlx::Date::from(today))
    .bind(ids.dash_user)
    .fetch_one(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO counseling_letter_subjects (letter_id, student_id, student_nis_snapshot, name_snapshot, class_or_role_snapshot)
         VALUES ($1, $2, '2024999', 'Alumni Teladan', 'IX-B')",
    )
    .bind(disp_id)
    .bind(alum_id)
    .execute(&pool)
    .await?;

    let app = make_app(pool, &server.uri())?;
    let (sum_st, sum_raw) =
        send_get(&app, "/counseling-dashboard/summary", Some("tok-dash")).await?;
    assert_eq!(sum_st, StatusCode::OK);
    let sum_body: Value = serde_json::from_str(&sum_raw)?;
    assert!(sum_body["data"]["semesterId"].is_null());
    assert!(sum_body["data"]["academicYearLabel"].is_null());

    let (prof_st, prof_raw) = send_get(
        &app,
        &format!("/counseling-students/{alum_id}/profile"),
        Some("tok-dash"),
    )
    .await?;
    assert_eq!(prof_st, StatusCode::OK);
    let prof_body: Value = serde_json::from_str(&prof_raw)?;
    assert_eq!(prof_body["data"]["studentName"], "Alumni Teladan");
    assert_eq!(prof_body["data"]["studentNis"], "2024999");
    assert_eq!(prof_body["data"]["classroomName"], "IX-B");
    assert_eq!(
        prof_body["data"]["letters"].as_array().map(Vec::len),
        Some(1)
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn student_360_profile_privacy_warnings_dispensation_and_semester_filter(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let ids = DashIds::generate();
    mount_semesters_and_lookups(&server, &ids).await;
    let today = today_jakarta(&jakarta_tz());
    seed_profile_dataset(&pool, &ids, today).await?;
    let app = make_app(pool, &server.uri())?;

    let (st, raw) = send_get(
        &app,
        &format!("/counseling-students/{}/profile", ids.stu_a),
        Some("tok-dash"),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert!(!raw.contains("RAHASIA_KLINIS_999"));
    assert!(!raw.contains("ASESMEN_RAHASIA_888"));
    assert!(!raw.contains("RENCANA_RAHASIA_777"));

    let body: Value = serde_json::from_str(&raw)?;
    let d = &body["data"];
    assert_eq!(d["studentName"], "Ahmad Fauzi");
    assert_eq!(d["classroomName"], "VIII-A");
    assert_eq!(d["activeWarningLevel"], 2);
    assert_eq!(d["warningHistory"].as_array().map(Vec::len), Some(4));
    assert_eq!(d["semesterPoints"], 20);
    assert_eq!(d["cumulativePoints"], 25);
    assert_eq!(d["violationCount"], 1);
    assert_eq!(d["tardinessCount"], 1);
    assert_eq!(d["cases"][0]["sessionCount"], 1);
    assert_eq!(d["cases"][0]["assignedCounselorName"], "Guru BK Utama");
    assert_eq!(d["letters"].as_array().map(Vec::len), Some(5));
    assert!(
        d["letters"]
            .as_array()
            .is_some_and(|ls| ls.iter().any(|l| l["letterType"] == "DISPENSATION"))
    );

    verify_profile_semester_filter(&app, &ids).await?;
    verify_profile_not_found(&app, &server).await
}

#[sqlx::test(migrations = "./migrations")]
async fn references_allow_module_permissions_and_forbid_zero_permissions(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let ids = DashIds::generate();
    mount_semesters_and_lookups(&server, &ids).await;
    mount_identity(
        &server,
        "tok-inc-create",
        Uuid::new_v4(),
        &["counseling-incidents.create"],
    )
    .await;
    mount_identity(&server, "tok-zero", Uuid::new_v4(), &[]).await;
    Mock::given(method("GET"))
        .and(path("/students/options"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": ids.stu_a,
                "userId": ids.stu_a_user,
                "nis": "241001",
                "status": "ACTIVE",
                "name": "Ahmad Fauzi"
            }]
        })))
        .mount(&server)
        .await;
    let app = make_app(pool, &server.uri())?;

    let (stu_200, stu_raw) = send_get(
        &app,
        "/counseling-references/students",
        Some("tok-inc-create"),
    )
    .await?;
    assert_eq!(stu_200, StatusCode::OK);
    let stu_body: Value = serde_json::from_str(&stu_raw)?;
    assert_eq!(stu_body["data"][0]["fullName"], "Ahmad Fauzi");

    let (cls_200, cls_raw) = send_get(
        &app,
        "/counseling-references/classrooms",
        Some("tok-inc-create"),
    )
    .await?;
    assert_eq!(cls_200, StatusCode::OK);
    let cls_body: Value = serde_json::from_str(&cls_raw)?;
    assert_eq!(cls_body["data"][0]["name"], "VIII-A");

    let (stu_403, _) = send_get(&app, "/counseling-references/students", Some("tok-zero")).await?;
    assert_eq!(stu_403, StatusCode::FORBIDDEN);
    let (cls_403, _) =
        send_get(&app, "/counseling-references/classrooms", Some("tok-zero")).await?;
    assert_eq!(cls_403, StatusCode::FORBIDDEN);
    Ok(())
}
