mod common;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use exam_service::clients::academic::HttpAcademicLookup;
use exam_service::clients::assessment::HttpScorePublisher;
use exam_service::clients::employee::HttpEmployeeLookup;
use exam_service::clients::identity::HttpIdentityDirectory;
use exam_service::clients::student::HttpStudentLookup;
use exam_service::modules::exam_packages::{
    ExamPackageStatus, ExamPackagesApi, PackageEdit, add_questions_atomic, bulk_router,
    find_package_detail, find_package_status, find_packages_by_ids, load_paper_sources_for_package,
    router as packages_router,
};
use exam_service::modules::questions::{
    BooleanAnswer, ChoiceKey, ItemResolution, NewQuestionInput, QuestionContent, QuestionPin,
    QuestionType, QuestionsApi, TrueFalseContent, find_pinned_versions, lookup_author_names,
    router as questions_router,
};
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use jiff::{SignedDuration, Timestamp};
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::cache::TtlCache;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::{PgPool, Row};
use tokio::sync::Semaphore;
use tower::ServiceExt;
use utoipa::OpenApi as _;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct NoopStorage;

#[async_trait]
impl ObjectStoragePort for NoopStorage {
    async fn put(&self, _key: &str, _bytes: Vec<u8>, _content_type: &str) -> Result<(), AppError> {
        Ok(())
    }
    async fn get(&self, _key: &str) -> Result<StoredObject, AppError> {
        Err(AppError::not_found("FILE_NOT_FOUND"))
    }
    async fn delete(&self, _key: &str) -> Result<(), AppError> {
        Ok(())
    }
}

fn make_state(pool: PgPool, mock_uri: &str) -> Result<ExamState, reqwest::Error> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    Ok(ExamState {
        pool,
        tz: jakarta_tz(),
        access_code_secret: "secret-at-least-thirty-two-chars!!".to_owned(),
        allowed_origins: vec!["https://exam.example".to_owned()],
        bulk_request_timeout: Duration::from_secs(60),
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
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        storage: Arc::new(NoopStorage),
        academic: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri.to_owned())),
        employee: Arc::new(HttpEmployeeLookup::new(client.clone(), mock_uri.to_owned())),
        student: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        identity_directory: Arc::new(HttpIdentityDirectory::new(client, mock_uri.to_owned())),
        score_publisher: Arc::new(HttpScorePublisher::new(
            ServiceClient::new(http, "prov-123".to_owned(), Duration::from_secs(3)),
            mock_uri,
        )),
        my_exams_cache: Arc::new(TtlCache::new(
            MY_EXAMS_CACHE_TTL,
            MY_EXAMS_CACHE_MAX_ENTRIES,
        )),
        excel_parse_semaphore: Arc::new(Semaphore::new(1)),
    })
}

fn make_app(state: ExamState) -> Router {
    Router::new()
        .merge(questions_router())
        .merge(packages_router())
        .merge(bulk_router())
        .with_state(state)
}

async fn mount_identity(server: &MockServer, token: &str, user_id: Uuid, perms: &[&str]) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(body_json(json!({ "token": token })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": user_id.to_string(),
                "username": "u@mts241",
                "sessionId": "sess-1",
                "roles": [],
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn mount_json(server: &MockServer, verb: &str, route: String, body: Value) {
    Mock::given(method(verb))
        .and(path(route))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(server)
        .await;
}

async fn mount_employee(server: &MockServer, user_id: Uuid, employee_id: Option<Uuid>) {
    let body = json!({ "data": { "employeeId": employee_id } });
    mount_json(server, "GET", format!("/employees/by-user/{user_id}"), body).await;
}

async fn mount_employee_exists(server: &MockServer, employee_id: Uuid, exists: bool) {
    let body = json!({ "data": { "exists": exists } });
    mount_json(
        server,
        "GET",
        format!("/employees/{employee_id}/exists"),
        body,
    )
    .await;
}

async fn mount_teaching_scope(
    server: &MockServer,
    semester_id: Uuid,
    employee_id: Uuid,
    subject_id: Uuid,
    grade_id: Uuid,
) {
    let semester = json!({
        "data": { "id": semester_id, "academicYearId": Uuid::new_v4(), "typeCode": "ODD" }
    });
    mount_json(server, "GET", "/semesters/active".to_owned(), semester).await;
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/by-employee"))
        .and(query_param("employeeId", employee_id.to_string()))
        .and(query_param("semesterId", semester_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [common::teaching_assignment(subject_id, Uuid::new_v4(), grade_id)]
        })))
        .mount(server)
        .await;
    let grades = json!({ "data": [{ "id": grade_id, "level": 7, "name": "Kelas 7" }] });
    mount_json(server, "POST", "/grades/by-ids".to_owned(), grades).await;
}

async fn mount_audit(server: &MockServer, status: u16) {
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(status).set_body_json(json!({
            "statusCode": status,
            "message": "Success",
            "data": null
        })))
        .mount(server)
        .await;
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: Option<&str>,
    payload: Option<&Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(tok) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let body = if let Some(val) = payload {
        req = req.header(header::CONTENT_TYPE, "application/json");
        Body::from(serde_json::to_vec(val)?)
    } else {
        Body::empty()
    };
    let resp = app.clone().oneshot(req.body(body)?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, parsed))
}

async fn audit_actions(server: &MockServer) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let reqs = server
        .received_requests()
        .await
        .ok_or("missing wiremock requests")?;
    let mut out = Vec::new();
    for req in reqs {
        if req.url.path() == "/audit-logs" {
            out.push(serde_json::from_slice(&req.body)?);
        }
    }
    Ok(out)
}

fn mc_question_body(correct: &str, html: &str) -> Value {
    json!({
        "type": "MULTIPLE_CHOICE",
        "bodyHtml": html,
        "content": {
            "choices": [
                { "key": "A", "html": "<p>Pilihan A</p>" },
                { "key": "B", "html": "<p>Pilihan B</p>" },
                { "key": "C", "html": "<p>Pilihan C</p>" }
            ],
            "answer": { "key": correct }
        },
        "points": 2.0
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn question_scope_and_best_effort_author_lookup(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let teacher_id = Uuid::new_v4();
    let admin_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let subject_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();

    mount_identity(&server, "tok-teacher", teacher_id, &["exam-packages.read"]).await;
    mount_identity(
        &server,
        "tok-admin",
        admin_id,
        &["exam-packages.read", "exam-questions.manage-all"],
    )
    .await;
    mount_identity(&server, "tok-none", Uuid::new_v4(), &[]).await;
    mount_employee(&server, teacher_id, Some(emp_id)).await;
    mount_employee(&server, admin_id, None).await;
    mount_teaching_scope(&server, sem_id, emp_id, subject_id, grade_id).await;

    let state = make_state(pool, &server.uri())?;
    let app = make_app(state.clone());

    assert_eq!(
        send_json(&app, Method::GET, "/exam-questions/scope", None, None)
            .await?
            .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send_json(
            &app,
            Method::GET,
            "/exam-questions/scope",
            Some("tok-none"),
            None,
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );

    let (status, scoped) = send_json(
        &app,
        Method::GET,
        "/exam-questions/scope",
        Some("tok-teacher"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        scoped["data"],
        json!({
            "all": false,
            "employeeId": emp_id,
            "pairs": [{
                "subjectId": subject_id,
                "subjectName": "Matematika",
                "gradeId": grade_id,
                "gradeLevel": 7,
                "gradeName": "Kelas 7"
            }]
        })
    );

    let (status, all_scope) = send_json(
        &app,
        Method::GET,
        "/exam-questions/scope",
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        all_scope["data"],
        json!({ "all": true, "employeeId": null, "pairs": [] })
    );

    Mock::given(method("POST"))
        .and(path("/employees/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": emp_id, "userId": teacher_id }]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "userId": teacher_id, "username": "user", "isActive": true, "name": "Ustadz Ahmad" }]
        })))
        .mount(&server)
        .await;
    let names = lookup_author_names(&*state.employee, &*state.identity_directory, &[emp_id]).await;
    assert_eq!(names, HashMap::from([(emp_id, "Ustadz Ahmad".to_owned())]));

    let down_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/employees/by-ids"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&down_server)
        .await;
    let down_state = make_state(state.pool.clone(), &down_server.uri())?;
    let empty = lookup_author_names(
        &*down_state.employee,
        &*down_state.identity_directory,
        &[emp_id],
    )
    .await;
    assert!(empty.is_empty());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn package_crud_visibility_filtering_and_soft_delete(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let t1 = Uuid::new_v4();
    let t2 = Uuid::new_v4();
    let admin = Uuid::new_v4();
    let emp1 = Uuid::new_v4();
    let emp2 = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let subj = Uuid::new_v4();
    let grade = Uuid::new_v4();
    let other_subj = Uuid::new_v4();

    let teacher_perms = [
        "exam-packages.read",
        "exam-packages.create",
        "exam-packages.update",
        "exam-packages.delete",
    ];
    mount_identity(&server, "tok-t1", t1, &teacher_perms).await;
    mount_identity(&server, "tok-t2", t2, &teacher_perms).await;
    mount_identity(
        &server,
        "tok-admin",
        admin,
        &[
            "exam-packages.read",
            "exam-packages.create",
            "exam-packages.update",
            "exam-packages.delete",
            "exam-questions.manage-all",
        ],
    )
    .await;
    mount_employee(&server, t1, Some(emp1)).await;
    mount_employee(&server, t2, Some(emp2)).await;
    mount_teaching_scope(&server, sem_id, emp1, subj, grade).await;
    mount_teaching_scope(&server, sem_id, emp2, subj, grade).await;

    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (status, _) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-t1"),
        Some(&json!({ "title": "   ", "subjectId": subj, "gradeId": grade })),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-t1"),
        Some(&json!({ "title": "Out of scope", "subjectId": other_subj, "gradeId": grade })),
    )
    .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, p1) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-t1"),
        Some(&json!({ "title": "UTS 100% Asli", "subjectId": subj, "gradeId": grade })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(p1["data"]["status"], "DRAFT");
    let p1_id = p1["data"]["id"].as_str().ok_or("missing p1 id")?;

    let (status, p2_draft) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-t2"),
        Some(&json!({ "title": "Draft Guru Lain", "subjectId": subj, "gradeId": grade })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let p2_draft_id = p2_draft["data"]["id"].as_str().ok_or("missing p2 id")?;

    let (status, p2_approved) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-t2"),
        Some(&json!({ "title": "Approved Guru Lain", "subjectId": subj, "gradeId": grade })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let p2_approved_id = p2_approved["data"]["id"].as_str().ok_or("missing p2a id")?;
    sqlx::query("UPDATE exam_packages SET status = 'APPROVED' WHERE id = $1")
        .bind(Uuid::parse_str(p2_approved_id)?)
        .execute(&pool)
        .await?;

    let (status, list_t1) = send_json(
        &app,
        Method::GET,
        &format!("/exam-packages?subjectId={subj}&gradeId={grade}"),
        Some("tok-t1"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let ids_t1: Vec<&str> = list_t1["data"]
        .as_array()
        .ok_or("array")?
        .iter()
        .filter_map(|v| v["id"].as_str())
        .collect();
    assert!(ids_t1.contains(&p1_id));
    assert!(ids_t1.contains(&p2_approved_id));
    assert!(!ids_t1.contains(&p2_draft_id));
    assert_eq!(list_t1["meta"]["total"], 2);

    let (status, list_admin) = send_json(
        &app,
        Method::GET,
        "/exam-packages?limit=10",
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list_admin["meta"]["total"], 3);

    let (status, search_pct) = send_json(
        &app,
        Method::GET,
        "/exam-packages?search=100%25",
        Some("tok-t1"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(search_pct["meta"]["total"], 1);
    assert_eq!(search_pct["data"][0]["id"], p1_id);

    assert_eq!(
        send_json(
            &app,
            Method::GET,
            &format!("/exam-packages/{p2_draft_id}"),
            Some("tok-t1"),
            None,
        )
        .await?
        .0,
        StatusCode::NOT_FOUND
    );

    assert_eq!(
        send_json(
            &app,
            Method::PATCH,
            &format!("/exam-packages/{p2_draft_id}"),
            Some("tok-t1"),
            Some(&json!({ "title": "Hijack" })),
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );

    let (status, renamed) = send_json(
        &app,
        Method::PATCH,
        &format!("/exam-packages/{p2_approved_id}"),
        Some("tok-t2"),
        Some(&json!({ "title": "Revisi Approved" })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(renamed["data"]["title"], "Revisi Approved");
    assert_eq!(renamed["data"]["status"], "DRAFT");

    sqlx::query("UPDATE exam_packages SET status = 'SUBMITTED' WHERE id = $1")
        .bind(Uuid::parse_str(p1_id)?)
        .execute(&pool)
        .await?;
    assert_eq!(
        send_json(
            &app,
            Method::DELETE,
            &format!("/exam-packages/{p1_id}"),
            Some("tok-t1"),
            None,
        )
        .await?
        .0,
        StatusCode::CONFLICT
    );

    assert_eq!(
        send_json(
            &app,
            Method::DELETE,
            &format!("/exam-packages/{p2_draft_id}"),
            Some("tok-t1"),
            None,
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );

    assert_eq!(
        send_json(
            &app,
            Method::DELETE,
            &format!("/exam-packages/{p2_draft_id}"),
            Some("tok-t2"),
            None,
        )
        .await?
        .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        send_json(
            &app,
            Method::GET,
            &format!("/exam-packages/{p2_draft_id}"),
            Some("tok-admin"),
            None,
        )
        .await?
        .0,
        StatusCode::NOT_FOUND
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn questions_crud_versioning_order_take_copy_and_print(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let teacher = Uuid::new_v4();
    let admin = Uuid::new_v4();
    let emp = Uuid::new_v4();
    let other_emp = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let subj = Uuid::new_v4();
    let grade = Uuid::new_v4();

    let perms = [
        "exam-packages.read",
        "exam-packages.create",
        "exam-packages.update",
        "exam-questions.approve",
    ];
    mount_identity(&server, "tok-t", teacher, &perms).await;
    mount_identity(
        &server,
        "tok-a",
        admin,
        &[
            "exam-packages.read",
            "exam-packages.create",
            "exam-packages.update",
            "exam-questions.manage-all",
            "exam-questions.approve",
        ],
    )
    .await;
    mount_employee(&server, teacher, Some(emp)).await;
    mount_employee(&server, admin, Some(emp)).await;
    mount_employee_exists(&server, other_emp, true).await;
    mount_teaching_scope(&server, sem_id, emp, subj, grade).await;
    mount_audit(&server, 201).await;

    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (_, created) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-t"),
        Some(&json!({ "title": "Paket Utama", "subjectId": subj, "gradeId": grade })),
    )
    .await?;
    let pkg_id = created["data"]["id"].as_str().ok_or("pkg_id")?;

    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/questions"),
        Some("tok-t"),
        Some(&json!({
            "authorEmployeeId": other_emp,
            "type": "TRUE_FALSE",
            "bodyHtml": "<p>Bumi bulat</p>",
            "content": { "answer": { "value": true } },
            "points": 1.0
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let (status, added1) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/questions"),
        Some("tok-t"),
        Some(&mc_question_body("B", "<p>Soal 1<script>x</script></p>")),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let q1_id = added1["data"]["items"][0]["questionId"]
        .as_str()
        .ok_or("q1_id")?
        .to_owned();

    let (status, added2) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/questions"),
        Some("tok-a"),
        Some(&json!({
            "authorEmployeeId": other_emp,
            "type": "SHORT_ANSWER",
            "bodyHtml": "<p>Ibu kota</p>",
            "content": { "answer": { "accepted": ["jakarta_tz()"], "ignoreCase": true, "ignoreHarakat": false } },
            "points": 3.0
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let q2_id = added2["data"]["items"][1]["questionId"]
        .as_str()
        .ok_or("q2_id")?
        .to_owned();

    let (status, added3) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/questions"),
        Some("tok-t"),
        Some(&json!({
            "type": "ESSAY",
            "bodyHtml": "<p>Jelaskan</p>",
            "content": { "guideHtml": "<p>Rubrik</p>" },
            "points": 5.0
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    let q3_id = added3["data"]["items"][2]["questionId"]
        .as_str()
        .ok_or("q3_id")?
        .to_owned();

    let (status, q1_detail) = send_json(
        &app,
        Method::GET,
        &format!("/exam-packages/{pkg_id}/questions/{q1_id}"),
        Some("tok-t"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(q1_detail["data"]["currentVersion"], 1);
    assert_eq!(q1_detail["data"]["current"]["bodyHtml"], "<p>Soal 1</p>");

    assert_eq!(
        send_json(
            &app,
            Method::PATCH,
            &format!("/exam-packages/{pkg_id}/questions/{q1_id}"),
            Some("tok-t"),
            Some(&json!({})),
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );

    let (status, patched) = send_json(
        &app,
        Method::PATCH,
        &format!("/exam-packages/{pkg_id}/questions/{q1_id}"),
        Some("tok-t"),
        Some(&json!({ "bodyHtml": "<p>Soal 1 Revisi</p>", "points": 4.0 })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(patched["data"]["items"][0]["questionVersion"], 2);

    let pinned_v1 = find_pinned_versions(
        &pool,
        &[QuestionPin {
            question_id: Uuid::parse_str(&q1_id)?,
            number: 1,
        }],
    )
    .await?;
    assert_eq!(pinned_v1.len(), 1);
    assert_eq!(pinned_v1[0].body_html, "<p>Soal 1</p>");

    let (status, reordered) = send_json(
        &app,
        Method::PUT,
        &format!("/exam-packages/{pkg_id}/questions/order"),
        Some("tok-t"),
        Some(&json!({ "questionIds": [q3_id, q1_id, q2_id] })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let ordered_ids: Vec<&str> = reordered["data"]["items"]
        .as_array()
        .ok_or("items")?
        .iter()
        .filter_map(|i| i["questionId"].as_str())
        .collect();
    assert_eq!(
        ordered_ids,
        vec![q3_id.as_str(), q1_id.as_str(), q2_id.as_str()]
    );

    let (status, removed) = send_json(
        &app,
        Method::DELETE,
        &format!("/exam-packages/{pkg_id}/questions/{q1_id}"),
        Some("tok-t"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(removed["data"]["items"].as_array().map(Vec::len), Some(2));
    assert_eq!(removed["data"]["items"][0]["position"], 1);
    assert_eq!(removed["data"]["items"][1]["position"], 2);

    assert_eq!(
        send_json(
            &app,
            Method::GET,
            &format!("/exam-packages/{pkg_id}/questions/{q1_id}"),
            Some("tok-t"),
            None,
        )
        .await?
        .0,
        StatusCode::NOT_FOUND
    );

    assert_eq!(
        send_json(
            &app,
            Method::POST,
            &format!("/exam-packages/{pkg_id}/copy"),
            Some("tok-t"),
            None,
        )
        .await?
        .0,
        StatusCode::CONFLICT
    );

    send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/submit"),
        Some("tok-t"),
        None,
    )
    .await?;
    send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/approve"),
        Some("tok-a"),
        Some(&json!({})),
    )
    .await?;

    let (status, copied) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/copy"),
        Some("tok-t"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(copied["data"]["title"], "Salinan Paket Utama");
    assert_eq!(copied["data"]["status"], "DRAFT");
    let copy_id = copied["data"]["id"].as_str().ok_or("copy_id")?;

    let (status, copy_view) = send_json(
        &app,
        Method::GET,
        &format!("/exam-packages/{copy_id}"),
        Some("tok-t"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(copy_view["data"]["items"][0]["marker"], "COPIED");

    let copied_q_id = copy_view["data"]["items"][0]["questionId"]
        .as_str()
        .ok_or("copied_q")?;
    send_json(
        &app,
        Method::PATCH,
        &format!("/exam-packages/{copy_id}/questions/{copied_q_id}"),
        Some("tok-t"),
        Some(&json!({ "bodyHtml": "<p>Diubah</p>" })),
    )
    .await?;
    let (_, copy_view_after) = send_json(
        &app,
        Method::GET,
        &format!("/exam-packages/{copy_id}"),
        Some("tok-t"),
        None,
    )
    .await?;
    assert_eq!(copy_view_after["data"]["items"][0]["marker"], "CHANGED");

    let (_, target) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-t"),
        Some(&json!({ "title": "Target Take", "subjectId": subj, "gradeId": grade })),
    )
    .await?;
    let target_id = target["data"]["id"].as_str().ok_or("target_id")?;
    let (status, taken) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{target_id}/questions/take"),
        Some("tok-t"),
        Some(&json!({ "sourcePackageId": pkg_id, "questionIds": [q2_id] })),
    )
    .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(taken["data"]["items"].as_array().map(Vec::len), Some(1));

    let (status, print_view) = send_json(
        &app,
        Method::GET,
        &format!("/exam-packages/{pkg_id}/print"),
        Some("tok-t"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        print_view["data"]["items"][0]["bodyHtml"],
        "<p>Jelaskan</p>"
    );
    assert_eq!(print_view["data"]["items"][0]["resolution"], "NORMAL");
    assert_eq!(
        print_view["data"]["items"][1]["bodyHtml"],
        "<p>Ibu kota</p>"
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn review_workflow_submit_return_approve_and_audit(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let author = Uuid::new_v4();
    let reviewer = Uuid::new_v4();
    let emp = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let subj = Uuid::new_v4();
    let grade = Uuid::new_v4();

    mount_identity(
        &server,
        "tok-author",
        author,
        &[
            "exam-packages.read",
            "exam-packages.create",
            "exam-packages.update",
            "exam-questions.approve",
        ],
    )
    .await;
    mount_identity(
        &server,
        "tok-rev",
        reviewer,
        &[
            "exam-packages.read",
            "exam-questions.approve",
            "exam-questions.manage-all",
        ],
    )
    .await;
    mount_employee(&server, author, Some(emp)).await;
    mount_teaching_scope(&server, sem_id, emp, subj, grade).await;
    mount_audit(&server, 201).await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [
            { "userId": author, "username": "user", "isActive": true, "name": "Ani" },
            { "userId": reviewer, "username": "user", "isActive": true, "name": "Budi" }
        ] })))
        .expect(1)
        .mount(&server)
        .await;

    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (_, created) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-author"),
        Some(&json!({ "title": "Paket Review", "subjectId": subj, "gradeId": grade })),
    )
    .await?;
    let pkg_id = created["data"]["id"].as_str().ok_or("pkg_id")?;

    let (status, empty_err) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/submit"),
        Some("tok-author"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(empty_err["code"], "EMPTY_PACKAGE");

    let (_, added) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/questions"),
        Some("tok-author"),
        Some(&mc_question_body("A", "<p>Q1</p>")),
    )
    .await?;
    let q1_id = added["data"]["items"][0]["questionId"]
        .as_str()
        .ok_or("q1_id")?;

    let (status, submitted) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/submit"),
        Some("tok-author"),
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(submitted["data"]["status"], "SUBMITTED");

    assert_eq!(
        send_json(
            &app,
            Method::POST,
            &format!("/exam-packages/{pkg_id}/approve"),
            Some("tok-author"),
            Some(&json!({})),
        )
        .await?
        .0,
        StatusCode::FORBIDDEN
    );

    assert_eq!(
        send_json(
            &app,
            Method::POST,
            &format!("/exam-packages/{pkg_id}/return"),
            Some("tok-rev"),
            Some(&json!({
                "note": "Salah",
                "questionNotes": [{ "questionId": Uuid::new_v4(), "note": "Tidak ada" }]
            })),
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );

    let (status, returned) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/return"),
        Some("tok-rev"),
        Some(&json!({
            "note": "Perbaiki soal nomor 1",
            "questionNotes": [{ "questionId": q1_id, "note": "Cek kunci" }]
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(returned["data"]["status"], "RETURNED");

    send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/submit"),
        Some("tok-author"),
        None,
    )
    .await?;

    let (status, approved) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/approve"),
        Some("tok-rev"),
        Some(&json!({ "note": "Siap pakai" })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(approved["data"]["status"], "APPROVED");

    let (_, view) = send_json(
        &app,
        Method::GET,
        &format!("/exam-packages/{pkg_id}"),
        Some("tok-rev"),
        None,
    )
    .await?;
    let reviews = view["data"]["reviews"].as_array().ok_or("reviews")?;
    let who: Vec<String> = reviews
        .iter()
        .map(|r| format!("{} {}", r["action"], r["actorName"]).replace('"', ""))
        .collect();
    let expected = "SUBMIT Ani, RETURN Budi, SUBMIT Ani, APPROVE Budi";
    assert_eq!(who.join(", "), expected);
    assert_eq!(view["data"]["createdByName"], "Ani");
    assert_eq!(
        view["data"]["reviews"][1]["questionNotes"][0]["questionId"],
        q1_id
    );

    let audits = audit_actions(&server).await?;
    let actions: Vec<&str> = audits.iter().filter_map(|v| v["action"].as_str()).collect();
    assert_eq!(
        actions,
        vec!["exam-packages.return", "exam-packages.approve"]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn adjust_key_rescores_finished_sessions_requeues_publications_and_audits(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin = Uuid::new_v4();
    let emp = Uuid::new_v4();
    let subj = Uuid::new_v4();
    let grade = Uuid::new_v4();

    mount_identity(
        &server,
        "tok-admin",
        admin,
        &[
            "exam-packages.read",
            "exam-packages.create",
            "exam-packages.update",
            "exam-packages.adjust-key",
            "exam-questions.manage-all",
        ],
    )
    .await;
    mount_employee(&server, admin, Some(emp)).await;
    mount_audit(&server, 201).await;

    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (_, pkg) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-admin"),
        Some(&json!({ "title": "Paket Adjust", "subjectId": subj, "gradeId": grade })),
    )
    .await?;
    let pkg_id = Uuid::parse_str(pkg["data"]["id"].as_str().ok_or("pkg_id")?)?;

    let (_, added) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/questions"),
        Some("tok-admin"),
        Some(&mc_question_body("B", "<p>Soal MC</p>")),
    )
    .await?;
    let q_mc = Uuid::parse_str(
        added["data"]["items"][0]["questionId"]
            .as_str()
            .ok_or("q_mc")?,
    )?;

    let (_, added_sa) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/questions"),
        Some("tok-admin"),
        Some(&json!({
            "type": "SHORT_ANSWER",
            "bodyHtml": "<p>Soal Isian</p>",
            "content": { "answer": { "accepted": ["jakarta"], "ignoreCase": true, "ignoreHarakat": false } },
            "points": 3.0
        })),
    )
    .await?;
    let q_sa = Uuid::parse_str(
        added_sa["data"]["items"][1]["questionId"]
            .as_str()
            .ok_or("q_sa")?,
    )?;

    sqlx::query("UPDATE exam_packages SET status = 'LOCKED', locked_at = now() WHERE id = $1")
        .bind(pkg_id)
        .execute(&pool)
        .await?;

    let item_mc_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM exam_package_items WHERE package_id = $1 AND question_id = $2",
    )
    .bind(pkg_id)
    .bind(q_mc)
    .fetch_one(&pool)
    .await?;

    let schedule_id = Uuid::new_v4();
    let now = Timestamp::now();
    sqlx::query(
        "INSERT INTO exam_schedules (id, package_id, classroom_id, semester_id, starts_at, ends_at, duration_minutes, created_by_id)
         VALUES ($1, $2, $3, $4, $5, $6, 60, $7)",
    )
    .bind(schedule_id)
    .bind(pkg_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_hours(2)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(2)))
    .bind(admin)
    .execute(&pool)
    .await?;

    let mut session_ids = Vec::new();
    for (idx, status) in ["SUBMITTED", "EXPIRED", "GRADED", "IN_PROGRESS"]
        .into_iter()
        .enumerate()
    {
        let sid = Uuid::new_v4();
        let submitted_at = (status != "IN_PROGRESS" && status != "EXPIRED").then_some(now);
        sqlx::query(
            "INSERT INTO exam_sessions (id, schedule_id, student_id, user_id, shuffle_seed, started_at, deadline, finalize_at, status, submitted_at, raw_score, max_score)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)",
        )
        .bind(sid)
        .bind(schedule_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(format!("seed-{idx}"))
        .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_hours(1)))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_mins(10)))
        .bind(status)
        .bind((submitted_at).map(jiff_sqlx::Timestamp::from))
        .bind((status != "IN_PROGRESS").then_some(3.0_f64))
        .bind((status != "IN_PROGRESS").then_some(5.0_f64))
        .execute(&pool)
        .await?;

        sqlx::query(
            "INSERT INTO exam_answers (id, session_id, question_id, answer, client_id, score)
             VALUES ($1, $2, $3, $4, $5, 0.0), ($6, $2, $7, $8, $9, 3.0)",
        )
        .bind(Uuid::new_v4())
        .bind(sid)
        .bind(q_mc)
        .bind(json!({ "key": "A" }))
        .bind(format!("c-mc-{idx}"))
        .bind(Uuid::new_v4())
        .bind(q_sa)
        .bind(json!({ "text": "jakarta" }))
        .bind(format!("c-sa-{idx}"))
        .execute(&pool)
        .await?;

        sqlx::query(
            "INSERT INTO score_publications (id, session_id, status, attempts, permanent_failures, last_error, last_attempt_at, sent_at)
             VALUES ($1, $2, 'SENT', 5, 2, 'err', $3, $3)",
        )
        .bind(Uuid::new_v4())
        .bind(sid)
        .bind(jiff_sqlx::Timestamp::from(now))
        .execute(&pool)
        .await?;
        session_ids.push(sid);
    }

    let (status, bad_reason) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/items/{item_mc_id}/adjust-key"),
        Some("tok-admin"),
        Some(&json!({ "resolution": "BONUS_ALL", "reason": "hm" })),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_reason["code"], "REASON_TOO_SHORT");

    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/items/{item_mc_id}/adjust-key"),
        Some("tok-admin"),
        Some(&json!({
            "resolution": "KEY_OVERRIDE",
            "overrideContent": { "answer": { "value": true } },
            "reason": "Salah bentuk kunci"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, bonus_resp) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/items/{item_mc_id}/adjust-key"),
        Some("tok-admin"),
        Some(&json!({ "resolution": "BONUS_ALL", "reason": "Soal bonus semua peserta" })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        bonus_resp["data"],
        json!({
            "packageId": pkg_id,
            "questionId": q_mc,
            "resolution": "BONUS_ALL",
            "rescoredSessions": 3
        })
    );

    for sid in &session_ids[..3] {
        let row = sqlx::query(
            "SELECT raw_score, max_score, status, graded_at FROM exam_sessions WHERE id = $1",
        )
        .bind(sid)
        .fetch_one(&pool)
        .await?;
        assert_eq!(row.get::<Option<f64>, _>("raw_score"), Some(5.0));
        assert_eq!(row.get::<Option<f64>, _>("max_score"), Some(5.0));
        assert_eq!(row.get::<String, _>("status"), "GRADED");
        assert!(
            row.get::<Option<jiff_sqlx::Timestamp>, _>("graded_at")
                .is_some()
        );

        let pub_row = sqlx::query(
            "SELECT status, attempts, permanent_failures, last_error, sent_at FROM score_publications WHERE session_id = $1",
        )
        .bind(sid)
        .fetch_one(&pool)
        .await?;
        assert_eq!(pub_row.get::<String, _>("status"), "PENDING");
        assert_eq!(pub_row.get::<i32, _>("attempts"), 0);
        assert_eq!(pub_row.get::<i32, _>("permanent_failures"), 0);
        assert!(pub_row.get::<Option<String>, _>("last_error").is_none());
        assert!(
            pub_row
                .get::<Option<jiff_sqlx::Timestamp>, _>("sent_at")
                .is_none()
        );
    }

    let in_prog = sqlx::query("SELECT raw_score, status FROM exam_sessions WHERE id = $1")
        .bind(session_ids[3])
        .fetch_one(&pool)
        .await?;
    assert_eq!(in_prog.get::<Option<f64>, _>("raw_score"), None);
    assert_eq!(in_prog.get::<String, _>("status"), "IN_PROGRESS");

    let (status, override_resp) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/items/{q_sa}/adjust-key"),
        Some("tok-admin"),
        Some(&json!({
            "resolution": "KEY_OVERRIDE",
            "overrideContent": { "answer": { "accepted": ["bandung"] } },
            "reason": "Kunci isian singkat diubah"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(override_resp["data"]["rescoredSessions"], 3);

    let s_submitted =
        sqlx::query("SELECT raw_score, status, graded_at FROM exam_sessions WHERE id = $1")
            .bind(session_ids[0])
            .fetch_one(&pool)
            .await?;
    assert_eq!(s_submitted.get::<Option<f64>, _>("raw_score"), Some(2.0));
    assert_eq!(s_submitted.get::<String, _>("status"), "SUBMITTED");
    assert!(
        s_submitted
            .get::<Option<jiff_sqlx::Timestamp>, _>("graded_at")
            .is_none()
    );

    let (_, print_view) = send_json(
        &app,
        Method::GET,
        &format!("/exam-packages/{pkg_id}/print"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(print_view["data"]["items"][0]["resolution"], "BONUS_ALL");
    assert_eq!(print_view["data"]["items"][1]["resolution"], "KEY_OVERRIDE");
    assert_eq!(
        print_view["data"]["items"][1]["content"]["answer"]["accepted"],
        json!(["bandung"])
    );

    let audits = audit_actions(&server).await?;
    let actions: Vec<&str> = audits.iter().filter_map(|v| v["action"].as_str()).collect();
    assert_eq!(
        actions,
        vec!["exam-packages.adjust-key", "exam-packages.adjust-key"]
    );

    let (status, normal_resp) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/items/{item_mc_id}/adjust-key"),
        Some("tok-admin"),
        Some(&json!({ "resolution": "NORMAL", "reason": "Kembalikan ke kunci semula" })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(normal_resp["data"]["resolution"], "NORMAL");
    assert_eq!(normal_resp["data"]["rescoredSessions"], 3);
    let s_after = sqlx::query("SELECT raw_score FROM exam_sessions WHERE id = $1")
        .bind(session_ids[0])
        .fetch_one(&pool)
        .await?;
    assert_eq!(s_after.get::<Option<f64>, _>("raw_score"), Some(0.0));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn approve_locks_scheduled_package_pagination_ties_and_take_guards(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let author = Uuid::new_v4();
    let reviewer = Uuid::new_v4();
    let emp = Uuid::new_v4();
    let subj_a = Uuid::new_v4();
    let subj_b = Uuid::new_v4();
    let grade = Uuid::new_v4();

    mount_identity(
        &server,
        "tok-author",
        author,
        &[
            "exam-packages.read",
            "exam-packages.create",
            "exam-packages.update",
            "exam-questions.manage-all",
        ],
    )
    .await;
    mount_identity(
        &server,
        "tok-rev",
        reviewer,
        &["exam-packages.read", "exam-questions.approve"],
    )
    .await;
    mount_employee(&server, author, Some(emp)).await;
    mount_audit(&server, 500).await;

    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (_, p1) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-author"),
        Some(&json!({ "title": "Tie 1", "subjectId": subj_a, "gradeId": grade })),
    )
    .await?;
    let (_, p2) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-author"),
        Some(&json!({ "title": "Tie 2", "subjectId": subj_b, "gradeId": grade })),
    )
    .await?;
    let id1 = Uuid::parse_str(p1["data"]["id"].as_str().ok_or("id1")?)?;
    let id2 = Uuid::parse_str(p2["data"]["id"].as_str().ok_or("id2")?)?;
    let fixed_ts = Timestamp::now();
    sqlx::query("UPDATE exam_packages SET updated_at = $1 WHERE id IN ($2, $3)")
        .bind(jiff_sqlx::Timestamp::from(fixed_ts))
        .bind(id1)
        .bind(id2)
        .execute(&pool)
        .await?;

    let mut expected = [id1, id2];
    expected.sort();
    let (_, pg1) = send_json(
        &app,
        Method::GET,
        "/exam-packages?page=1&limit=1",
        Some("tok-author"),
        None,
    )
    .await?;
    let (_, pg2) = send_json(
        &app,
        Method::GET,
        "/exam-packages?page=2&limit=1",
        Some("tok-author"),
        None,
    )
    .await?;
    assert_eq!(pg1["data"][0]["id"], expected[0].to_string());
    assert_eq!(pg2["data"][0]["id"], expected[1].to_string());

    let (_, added) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{id1}/questions"),
        Some("tok-author"),
        Some(&mc_question_body("A", "<p>Q1</p>")),
    )
    .await?;
    let q1 = added["data"]["items"][0]["questionId"]
        .as_str()
        .ok_or("q1")?;

    assert_eq!(
        send_json(
            &app,
            Method::POST,
            &format!("/exam-packages/{id1}/questions/take"),
            Some("tok-author"),
            Some(&json!({ "sourcePackageId": id1, "questionIds": [q1] })),
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            &format!("/exam-packages/{id2}/questions/take"),
            Some("tok-author"),
            Some(&json!({ "sourcePackageId": id1, "questionIds": [q1, q1] })),
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            &format!("/exam-packages/{id2}/questions/take"),
            Some("tok-author"),
            Some(&json!({ "sourcePackageId": id1, "questionIds": [q1] })),
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );

    send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{id1}/submit"),
        Some("tok-author"),
        None,
    )
    .await?;
    sqlx::query(
        "INSERT INTO exam_schedules (id, package_id, classroom_id, semester_id, starts_at, ends_at, duration_minutes, created_by_id)
         VALUES ($1, $2, $3, $4, $5, $6, 60, $7)",
    )
    .bind(Uuid::new_v4())
    .bind(id1)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(fixed_ts))
    .bind(jiff_sqlx::Timestamp::from(fixed_ts + SignedDuration::from_hours(1)))
    .bind(author)
    .execute(&pool)
    .await?;

    let (status, locked) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{id1}/approve"),
        Some("tok-rev"),
        Some(&json!({ "note": "Audit 500 tolerated" })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(locked["data"]["status"], "LOCKED");
    assert!(locked["data"]["lockedAt"].is_string());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn concurrent_two_item_adjust_key_preserves_both_adjustments_in_session_scores(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin = Uuid::new_v4();
    let emp = Uuid::new_v4();
    let subj = Uuid::new_v4();
    let grade = Uuid::new_v4();
    mount_identity(
        &server,
        "tok-admin",
        admin,
        &[
            "exam-packages.read",
            "exam-packages.create",
            "exam-packages.update",
            "exam-packages.adjust-key",
            "exam-questions.manage-all",
        ],
    )
    .await;
    mount_employee(&server, admin, Some(emp)).await;
    mount_audit(&server, 201).await;

    let app = make_app(make_state(pool.clone(), &server.uri())?);
    let (_, pkg) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-admin"),
        Some(&json!({ "title": "Concurrent Adjust", "subjectId": subj, "gradeId": grade })),
    )
    .await?;
    let pkg_id = Uuid::parse_str(pkg["data"]["id"].as_str().ok_or("pkg_id")?)?;
    let (_, a1) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/questions"),
        Some("tok-admin"),
        Some(&mc_question_body("B", "<p>Q1</p>")),
    )
    .await?;
    let q1 = Uuid::parse_str(a1["data"]["items"][0]["questionId"].as_str().ok_or("q1")?)?;
    let (_, a2) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/questions"),
        Some("tok-admin"),
        Some(&json!({
            "type": "MULTIPLE_CHOICE",
            "bodyHtml": "<p>Q2</p>",
            "content": {
                "choices": [
                    { "key": "A", "html": "<p>A</p>" },
                    { "key": "B", "html": "<p>B</p>" }
                ],
                "answer": { "key": "B" }
            },
            "points": 3.0
        })),
    )
    .await?;
    let q2 = Uuid::parse_str(a2["data"]["items"][1]["questionId"].as_str().ok_or("q2")?)?;

    let schedule_id = Uuid::new_v4();
    let now = Timestamp::now();
    sqlx::query(
        "INSERT INTO exam_schedules (id, package_id, classroom_id, semester_id, starts_at, ends_at, duration_minutes, created_by_id)
         VALUES ($1, $2, $3, $4, $5, $6, 60, $7)",
    )
    .bind(schedule_id)
    .bind(pkg_id)
    .bind(Uuid::new_v4())
    .bind(Uuid::new_v4())
    .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_hours(2)))
    .bind(jiff_sqlx::Timestamp::from(now + SignedDuration::from_hours(2)))
    .bind(admin)
    .execute(&pool)
    .await?;

    let mut sids = Vec::new();
    for idx in 0..20 {
        let sid = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO exam_sessions (id, schedule_id, student_id, user_id, shuffle_seed, started_at, deadline, finalize_at, status, submitted_at, raw_score, max_score)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'GRADED', $7, 0.0, 5.0)",
        )
        .bind(sid)
        .bind(schedule_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(format!("seed-{idx}"))
        .bind(jiff_sqlx::Timestamp::from(now - SignedDuration::from_hours(1)))
        .bind(jiff_sqlx::Timestamp::from(now))
        .bind(jiff_sqlx::Timestamp::from(now))
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO exam_answers (id, session_id, question_id, answer, client_id, score)
             VALUES ($1, $2, $3, $4, $5, 0.0), ($6, $2, $7, $4, $8, 0.0)",
        )
        .bind(Uuid::new_v4())
        .bind(sid)
        .bind(q1)
        .bind(json!({ "key": "A" }))
        .bind(format!("c1-{idx}"))
        .bind(Uuid::new_v4())
        .bind(q2)
        .bind(format!("c2-{idx}"))
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO score_publications (id, session_id, status, attempts, sent_at)
             VALUES ($1, $2, 'SENT', 1, $3)",
        )
        .bind(Uuid::new_v4())
        .bind(sid)
        .bind(jiff_sqlx::Timestamp::from(now))
        .execute(&pool)
        .await?;
        sids.push(sid);
    }

    let uri1 = format!("/exam-packages/{pkg_id}/items/{q1}/adjust-key");
    let uri2 = format!("/exam-packages/{pkg_id}/items/{q2}/adjust-key");
    let body1 = json!({
        "resolution": "KEY_OVERRIDE",
        "overrideContent": { "answer": { "key": "A" } },
        "reason": "Kunci Q1 diubah ke A"
    });
    let body2 = json!({
        "resolution": "KEY_OVERRIDE",
        "overrideContent": { "answer": { "key": "A" } },
        "reason": "Kunci Q2 diubah ke A"
    });

    for _ in 0..3 {
        sqlx::query(
            "UPDATE exam_package_items SET resolution = 'NORMAL', override_content = NULL WHERE package_id = $1",
        )
        .bind(pkg_id)
        .execute(&pool)
        .await?;
        sqlx::query("UPDATE exam_answers SET score = 0.0 WHERE session_id = ANY($1)")
            .bind(&sids)
            .execute(&pool)
            .await?;
        sqlx::query("UPDATE exam_sessions SET raw_score = 0.0 WHERE id = ANY($1)")
            .bind(&sids)
            .execute(&pool)
            .await?;

        let (r1, r2) = tokio::join!(
            send_json(&app, Method::POST, &uri1, Some("tok-admin"), Some(&body1)),
            send_json(&app, Method::POST, &uri2, Some("tok-admin"), Some(&body2)),
        );
        assert_eq!(r1?.0, StatusCode::OK);
        assert_eq!(r2?.0, StatusCode::OK);

        let raw_scores: Vec<Option<f64>> =
            sqlx::query_scalar("SELECT raw_score FROM exam_sessions WHERE id = ANY($1)")
                .bind(&sids)
                .fetch_all(&pool)
                .await?;
        assert!(
            raw_scores.iter().all(|&s| s == Some(5.0)),
            "lost update detected in concurrent adjust-key: {raw_scores:?}"
        );
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn adjust_key_rejects_invalid_overrides_and_sanitizes_html_on_print(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let admin = Uuid::new_v4();
    let emp = Uuid::new_v4();
    let subj = Uuid::new_v4();
    let grade = Uuid::new_v4();
    mount_identity(
        &server,
        "tok-admin",
        admin,
        &[
            "exam-packages.read",
            "exam-packages.create",
            "exam-packages.update",
            "exam-packages.adjust-key",
            "exam-questions.manage-all",
        ],
    )
    .await;
    mount_employee(&server, admin, Some(emp)).await;
    mount_audit(&server, 201).await;

    let app = make_app(make_state(pool.clone(), &server.uri())?);
    let (_, pkg) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-admin"),
        Some(&json!({ "title": "Override Safety", "subjectId": subj, "gradeId": grade })),
    )
    .await?;
    let pkg_id = Uuid::parse_str(pkg["data"]["id"].as_str().ok_or("pkg_id")?)?;

    let (_, a_mc) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/questions"),
        Some("tok-admin"),
        Some(&mc_question_body("B", "<p>MC 3 pilihan</p>")),
    )
    .await?;
    let q_mc = Uuid::parse_str(
        a_mc["data"]["items"][0]["questionId"]
            .as_str()
            .ok_or("q_mc")?,
    )?;

    let (_, a_sa) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/questions"),
        Some("tok-admin"),
        Some(&json!({
            "type": "SHORT_ANSWER",
            "bodyHtml": "<p>Isian</p>",
            "content": { "answer": { "accepted": ["jakarta"], "ignoreCase": true, "ignoreHarakat": false } },
            "points": 2.0
        })),
    )
    .await?;
    let q_sa = Uuid::parse_str(
        a_sa["data"]["items"][1]["questionId"]
            .as_str()
            .ok_or("q_sa")?,
    )?;

    let (_, a_es) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/questions"),
        Some("tok-admin"),
        Some(&json!({
            "type": "ESSAY",
            "bodyHtml": "<p>Uraian</p>",
            "content": { "guideHtml": "<p>Awal</p>" },
            "points": 5.0
        })),
    )
    .await?;
    let q_es = Uuid::parse_str(
        a_es["data"]["items"][2]["questionId"]
            .as_str()
            .ok_or("q_es")?,
    )?;

    for (qid, bad_override) in [
        (q_mc, json!({ "answer": { "key": "A" }, "extra": true })),
        (q_mc, json!({ "answer": { "key": "E" } })),
        (q_mc, json!({ "choices": [], "answer": { "key": "A" } })),
        (
            q_sa,
            json!({ "answer": { "accepted": ["jkt"], "ignoreCase": null } }),
        ),
    ] {
        let (status, _) = send_json(
            &app,
            Method::POST,
            &format!("/exam-packages/{pkg_id}/items/{qid}/adjust-key"),
            Some("tok-admin"),
            Some(&json!({
                "resolution": "KEY_OVERRIDE",
                "overrideContent": bad_override,
                "reason": "Override tidak valid"
            })),
        )
        .await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/items/{q_mc}/adjust-key"),
        Some("tok-admin"),
        Some(&json!({
            "resolution": "KEY_OVERRIDE",
            "overrideContent": {
                "choices": [
                    { "key": "A", "html": "<p onclick=\"evil()\">Bersih<script>alert(1)</script></p>" },
                    { "key": "B", "html": "<p>B</p>" }
                ],
                "answer": { "key": "A" }
            },
            "reason": "Sanitasi pilihan"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send_json(
        &app,
        Method::POST,
        &format!("/exam-packages/{pkg_id}/items/{q_es}/adjust-key"),
        Some("tok-admin"),
        Some(&json!({
            "resolution": "KEY_OVERRIDE",
            "overrideContent": {
                "guideHtml": "<p onclick=\"evil()\">Rubrik Aman<script>alert(1)</script></p>"
            },
            "reason": "Sanitasi pedoman uraian"
        })),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);

    let (_, print_view) = send_json(
        &app,
        Method::GET,
        &format!("/exam-packages/{pkg_id}/print"),
        Some("tok-admin"),
        None,
    )
    .await?;
    assert_eq!(
        print_view["data"]["items"][0]["content"]["choices"][0]["html"],
        "<p>Bersih</p>"
    );
    assert_eq!(
        print_view["data"]["items"][2]["content"]["guideHtml"],
        "<p>Rubrik Aman</p>"
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn facades_and_concurrency_invariants(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let admin = Uuid::new_v4();
    let emp = Uuid::new_v4();
    let subj = Uuid::new_v4();
    let grade = Uuid::new_v4();

    mount_identity(
        &server,
        "tok-admin",
        admin,
        &[
            "exam-packages.read",
            "exam-packages.create",
            "exam-packages.update",
            "exam-questions.manage-all",
        ],
    )
    .await;
    mount_employee(&server, admin, Some(emp)).await;
    let app = make_app(make_state(pool.clone(), &server.uri())?);

    let (_, created) = send_json(
        &app,
        Method::POST,
        "/exam-packages",
        Some("tok-admin"),
        Some(&json!({ "title": "Facade Pkg", "subjectId": subj, "gradeId": grade })),
    )
    .await?;
    let pkg_id = Uuid::parse_str(created["data"]["id"].as_str().ok_or("pkg_id")?)?;

    assert_eq!(
        find_package_status(&pool, pkg_id).await?,
        Some(ExamPackageStatus::Draft)
    );
    let added = add_questions_atomic(
        &pool,
        pkg_id,
        PackageEdit {
            expected: ExamPackageStatus::Draft,
            next: ExamPackageStatus::Draft,
        },
        &[
            NewQuestionInput {
                package_id: pkg_id,
                subject_id: subj,
                grade_id: grade,
                author_employee_id: emp,
                question_type: QuestionType::TrueFalse,
                created_by_id: admin,
                body_html: "<p>TF 1</p>".to_owned(),
                content: QuestionContent::TrueFalse(TrueFalseContent {
                    answer: BooleanAnswer { value: true },
                }),
                points: 2.0,
                copied_from_question_id: None,
                copied_from_version: None,
            },
            NewQuestionInput {
                package_id: pkg_id,
                subject_id: subj,
                grade_id: grade,
                author_employee_id: emp,
                question_type: QuestionType::TrueFalse,
                created_by_id: admin,
                body_html: "<p>TF 2</p>".to_owned(),
                content: QuestionContent::TrueFalse(TrueFalseContent {
                    answer: BooleanAnswer { value: false },
                }),
                points: 2.0,
                copied_from_question_id: None,
                copied_from_version: None,
            },
        ],
    )
    .await?
    .ok_or("expected added package")?;
    assert_eq!(added.items.len(), 2);

    let detail = find_package_detail(&pool, pkg_id).await?.ok_or("detail")?;
    assert_eq!(detail.items.len(), 2);
    let batch = find_packages_by_ids(&pool, &[pkg_id]).await?;
    assert_eq!(batch.len(), 1);
    let sources = load_paper_sources_for_package(&pool, pkg_id).await?;
    assert_eq!(sources.len(), 2);
    assert_eq!(sources[0].resolution, ItemResolution::Normal);
    assert_eq!(ChoiceKey::A, ChoiceKey::A);

    let q1 = detail.items[0].question_id;
    let q2 = detail.items[1].question_id;
    let add_uri = format!("/exam-packages/{pkg_id}/questions");
    let reorder_uri = format!("/exam-packages/{pkg_id}/questions/order");
    let add_body = mc_question_body("A", "<p>Concurrent 3</p>");
    let reorder_body = json!({ "questionIds": [q2, q1] });
    let (r_add, r_reorder) = tokio::join!(
        send_json(
            &app,
            Method::POST,
            &add_uri,
            Some("tok-admin"),
            Some(&add_body)
        ),
        send_json(
            &app,
            Method::PUT,
            &reorder_uri,
            Some("tok-admin"),
            Some(&reorder_body),
        ),
    );
    let (s_add, _) = r_add?;
    let (s_reorder, _) = r_reorder?;
    assert_eq!(s_add, StatusCode::CREATED);
    let after = find_package_detail(&pool, pkg_id).await?.ok_or("after")?;
    assert_eq!(after.items.len(), 3);
    assert_eq!(
        after.items.iter().map(|i| i.position).collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    let head: Vec<Uuid> = after.items[..2].iter().map(|i| i.question_id).collect();
    let add_won = s_reorder == StatusCode::CONFLICT || s_reorder == StatusCode::BAD_REQUEST;
    assert!(
        add_won || s_reorder == StatusCode::OK,
        "unexpected reorder status {s_reorder}"
    );
    assert_eq!(head, if add_won { vec![q1, q2] } else { vec![q2, q1] });
    Ok(())
}

#[test]
fn openapi_registers_all_questions_and_exam_packages_operations() {
    let q_doc = QuestionsApi::openapi();
    assert!(q_doc.paths.paths.contains_key("/exam-questions/scope"));

    let p_doc = ExamPackagesApi::openapi();
    for route in [
        "/exam-packages",
        "/exam-packages/{id}",
        "/exam-packages/{id}/print",
        "/exam-packages/{id}/copy",
        "/exam-packages/{id}/questions",
        "/exam-packages/{id}/questions/take",
        "/exam-packages/{id}/questions/order",
        "/exam-packages/{id}/questions/{questionId}",
        "/exam-packages/{id}/submit",
        "/exam-packages/{id}/approve",
        "/exam-packages/{id}/return",
        "/exam-packages/{id}/items/{itemId}/adjust-key",
    ] {
        assert!(p_doc.paths.paths.contains_key(route), "missing {route}");
    }
    let op_count: usize = p_doc
        .paths
        .paths
        .values()
        .map(|item| {
            [
                item.get.is_some(),
                item.post.is_some(),
                item.put.is_some(),
                item.patch.is_some(),
                item.delete.is_some(),
            ]
            .into_iter()
            .filter(|&b| b)
            .count()
        })
        .sum();
    assert_eq!(op_count, 17);
}
