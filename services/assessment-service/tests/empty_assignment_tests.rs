mod common;
#[path = "empty_assignment_tests/locking.rs"]
mod locking;

use std::sync::Arc;

use assessment_service::app::build_router;
use axum::Router;
use axum::http::{Method, StatusCode};
use common::{
    MockAuditLogClient, MockIdentityPort, TestResult, build_single_server_state, send_json,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const ID: Uuid = Uuid::from_u128(1);
const CLASS: Uuid = Uuid::from_u128(2);
const TERM: Uuid = Uuid::from_u128(3);
const PUPIL: Uuid = Uuid::from_u128(4);
const ACTOR: Uuid = Uuid::from_u128(5);
const LIST: &str = "/empty-teaching-assignments";
const WEIGHT: &str =
    "INSERT INTO assessment_weights(teaching_assignment_id,type,weight) VALUES ($1,'FINAL',100)";
const ITEM: &str =
    "INSERT INTO assessment_items(teaching_assignment_id,name,type) VALUES ($1,'Quiz','DAILY')";
const SUBMISSION: &str = "INSERT INTO score_submissions(teaching_assignment_id) VALUES ($1)";
const PUSH: &str = "INSERT INTO rdm_pushes(teaching_assignment_id,pushed_by_id,status) VALUES ($1,gen_random_uuid(),'SKIPPED')";

struct Fixture {
    app: Router,
    server: MockServer,
    audit: Arc<MockAuditLogClient>,
}

fn row(id: Uuid) -> Value {
    json!({"id":id,"classroomId":CLASS,"semesterId":TERM,"employeeId":ACTOR,
        "subjectId":Uuid::from_u128(7),"teacherName":"Nina","classroomCode":"VII A",
        "subjectName":"Science","version":"123.456","hasOtherAssignment":false})
}

async fn exam(pool: &PgPool) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO exam_scores(exam_session_id,enrollment_id,student_id,subject_id,grade_id,classroom_id,semester_id,exam_title,raw_score,max_score,score,graded_at)
        VALUES (gen_random_uuid(),$1,gen_random_uuid(),$2,gen_random_uuid(),$3,$4,'Exam',70,100,70,now())")
        .bind(PUPIL).bind(Uuid::from_u128(7)).bind(CLASS).bind(TERM).execute(pool).await?;
    Ok(())
}

#[sqlx::test]
async fn only_the_last_assignment_protects_raw_exam_scores(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    exam(&pool).await?;
    assert_eq!(list(&f).await?, json!([]));
    attempt(&f, "staff", StatusCode::CONFLICT).await?;
    f.server.reset().await;
    let mut other = row(ID);
    other["hasOtherAssignment"] = json!(true);
    candidates(&f.server, json!([other])).await;
    assert_eq!(list(&f).await?[0]["id"], json!(ID));
    Mock::given(method("POST")).and(path(format!("/teaching-assignments/{ID}/remove-empty")))
        .and(body_json(json!({"classroomId":CLASS,"semesterId":TERM,"version":"123.456","hasOtherAssignment":true})))
        .respond_with(ResponseTemplate::new(504)).expect(1).mount(&f.server).await;
    attempt(&f, "staff", StatusCode::SERVICE_UNAVAILABLE).await?;
    exam(&pool).await?;
    Ok(())
}

#[sqlx::test]
async fn pending_last_assignment_rejects_an_incoming_exam(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    leave_pending(&f).await?;
    let Err(error) = exam(&pool).await else {
        return Err("exam accepted during removal".into());
    };
    assert_eq!(
        service_kit::error::AppError::from(error)
            .into_refusal()
            .code,
        "ASSIGNMENT_CLOSED"
    );
    Ok(())
}

async fn answer(server: &MockServer, verb: &str, route: &str, data: Value) {
    Mock::given(method(verb))
        .and(path(route))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data":data})))
        .mount(server)
        .await;
}

async fn candidates(server: &MockServer, rows: Value) {
    answer(server, "GET", "/teaching-assignments/unscheduled", rows).await;
    answer(
        server,
        "GET",
        &format!("/student-enrollments/by-classroom/{CLASS}"),
        json!([
            {"id":PUPIL,"classroomId":CLASS,"semesterId":TERM,"studentId":ACTOR}
        ]),
    )
    .await;
    answer(
        server,
        "GET",
        "/semesters/list",
        json!([
            {"id":Uuid::from_u128(6),"academicYearId":CLASS,"typeCode":"EVEN","typeName":"Even"},
            {"id":TERM,"academicYearId":CLASS,"typeCode":"ODD","typeName":"Odd","isActive":true}
        ]),
    )
    .await;
    answer(
        server,
        "POST",
        "/student-enrollments/search",
        json!([
            {"id":PUPIL,"classroomId":CLASS,"semesterId":TERM,"studentId":ACTOR}
        ]),
    )
    .await;
}

async fn setup(pool: &PgPool) -> Result<Fixture, Box<dyn std::error::Error>> {
    let identity = MockIdentityPort::new()
        .with_user(
            "staff",
            ACTOR,
            &["teaching-assignments.delete", "report-cards.publish"],
        )
        .with_user("reader", PUPIL, &["teaching-assignments.read"]);
    let server = MockServer::start().await;
    candidates(&server, json!([row(ID)])).await;
    let mut state = build_single_server_state(pool.clone(), &server.uri(), Arc::new(identity))?;
    let audit = Arc::new(MockAuditLogClient::new());
    state.audit_log = audit.clone();
    Ok(Fixture {
        app: build_router(state),
        server,
        audit,
    })
}

fn removal(response: ResponseTemplate) -> Mock {
    Mock::given(method("POST"))
        .and(path(format!("/teaching-assignments/{ID}/remove-empty")))
        .and(body_json(
            json!({"classroomId":CLASS,"semesterId":TERM,"version":"123.456","hasOtherAssignment":false}),
        ))
        .respond_with(response)
}

async fn attempt(
    f: &Fixture,
    token: &str,
    expected: StatusCode,
) -> Result<Value, Box<dyn std::error::Error>> {
    let url = format!("{LIST}/{ID}?semesterId={TERM}&version=123.456");
    let (status, body) = send_json(&f.app, Method::DELETE, &url, Some(token), None, None).await?;
    assert_eq!(status, expected, "{body}");
    Ok(body)
}

async fn list(f: &Fixture) -> Result<Value, Box<dyn std::error::Error>> {
    let (status, body) = send_json(&f.app, Method::GET, LIST, Some("staff"), None, None).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["semesterId"], json!(TERM));
    assert_eq!(body["data"]["semesters"][0]["id"], json!(TERM));
    Ok(body["data"]["assignments"].clone())
}

#[sqlx::test]
async fn reading_assignments_does_not_grant_cleanup(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    let (status, _) = send_json(&f.app, Method::GET, LIST, Some("reader"), None, None).await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    attempt(&f, "reader", StatusCode::FORBIDDEN).await?;
    assert!(
        f.server
            .received_requests()
            .await
            .unwrap_or_default()
            .is_empty()
    );
    Ok(())
}

async fn refuse_history(pool: &PgPool, sql: &str) -> TestResult {
    let f = setup(pool).await?;
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(ID)
        .execute(pool)
        .await?;
    let refused = attempt(&f, "staff", StatusCode::CONFLICT).await?;
    assert_eq!(refused["code"], "ASSIGNMENT_NOT_EMPTY");
    assert_eq!(list(&f).await?, json!([]));
    assert!(f.audit.entries().await.is_empty());
    Ok(())
}

#[sqlx::test]
async fn weights_prevent_removal(pool: PgPool) -> TestResult {
    refuse_history(&pool, WEIGHT).await
}

#[sqlx::test]
async fn an_unused_item_prevents_removal(pool: PgPool) -> TestResult {
    refuse_history(&pool, ITEM).await
}

#[sqlx::test]
async fn an_archived_item_prevents_removal(pool: PgPool) -> TestResult {
    refuse_history(&pool,"INSERT INTO assessment_items(teaching_assignment_id,name,type,deleted_at) VALUES ($1,'Quiz','DAILY',now())").await
}

#[sqlx::test]
async fn archived_scores_and_adjustments_prevent_removal(pool: PgPool) -> TestResult {
    refuse_history(&pool,"WITH item AS (INSERT INTO assessment_items(teaching_assignment_id,name,type,deleted_at) VALUES ($1,'Exam','FINAL',now()) RETURNING id)
        INSERT INTO student_scores(assessment_item_id,enrollment_id,score,adjusted_score,deleted_at) SELECT id,gen_random_uuid(),0,70,now() FROM item").await
}

#[sqlx::test]
async fn a_submission_prevents_removal(pool: PgPool) -> TestResult {
    refuse_history(&pool, SUBMISSION).await
}

#[sqlx::test]
async fn even_a_skipped_push_prevents_removal(pool: PgPool) -> TestResult {
    refuse_history(&pool, PUSH).await
}

#[sqlx::test]
async fn a_single_published_card_protects_the_class(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    sqlx::query("INSERT INTO report_cards(enrollment_id,is_published) VALUES ($1,true)")
        .bind(PUPIL)
        .execute(&pool)
        .await?;
    let refusal = attempt(&f, "staff", StatusCode::CONFLICT).await?;
    assert_eq!(refusal["code"], "CLASS_LOCKED");
    assert_eq!(list(&f).await?, json!([]));
    Ok(())
}

#[sqlx::test]
async fn academic_refusal_reopens_the_assignment(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    removal(ResponseTemplate::new(200).set_body_json(json!({"data":{"removed":false}})))
        .expect(1)
        .mount(&f.server)
        .await;
    let refused = attempt(&f, "staff", StatusCode::CONFLICT).await?;
    assert_eq!(refused["code"], "ASSIGNMENT_REMOVAL_REFUSED");
    sqlx::query(WEIGHT).bind(ID).execute(&pool).await?;
    assert!(f.audit.entries().await.is_empty());
    Ok(())
}

async fn leave_pending(f: &Fixture) -> TestResult {
    removal(ResponseTemplate::new(504))
        .expect(1)
        .mount(&f.server)
        .await;
    let body = attempt(f, "staff", StatusCode::SERVICE_UNAVAILABLE).await?;
    assert_eq!(body["code"], "ASSIGNMENT_REMOVAL_PENDING");
    Ok(())
}

#[sqlx::test]
async fn retry_after_timeout_finishes_even_if_the_remote_row_is_gone(pool: PgPool) -> TestResult {
    let f = setup(&pool).await?;
    assert_eq!(list(&f).await?[0]["teacherName"], "Nina");
    leave_pending(&f).await?;
    f.server.verify().await;
    f.server.reset().await;
    let fresh = Uuid::from_u128(91);
    candidates(&f.server, json!([row(fresh)])).await;
    let rows = list(&f).await?;
    assert_eq!(rows[0]["id"], json!(ID));
    assert_eq!(rows[0]["pending"], true);
    assert_eq!(rows[1]["id"], json!(fresh));
    removal(ResponseTemplate::new(200).set_body_json(json!({"data":{"removed":true}})))
        .expect(1)
        .mount(&f.server)
        .await;
    attempt(&f, "staff", StatusCode::NO_CONTENT).await?;
    attempt(&f, "staff", StatusCode::NO_CONTENT).await?;
    let rows = list(&f).await?;
    assert_eq!(rows[0]["id"], json!(fresh));
    let entries = f.audit.entries().await;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].action, "teaching-assignments.delete");
    assert_eq!(entries[0].user_id, Some(ACTOR.to_string()));
    assert_eq!(entries[0].resource_id, Some(ID.to_string()));
    sqlx::query(WEIGHT).bind(fresh).execute(&pool).await?;
    let item: Uuid = sqlx::query_scalar("INSERT INTO assessment_items(teaching_assignment_id,name,type) VALUES($1,'Quiz','DAILY') RETURNING id").bind(fresh).fetch_one(&pool).await?;
    sqlx::query(
        "INSERT INTO student_scores(assessment_item_id,enrollment_id,score) VALUES ($1,$2,82)",
    )
    .bind(item)
    .bind(PUPIL)
    .execute(&pool)
    .await?;
    locking::assert_closed(&pool).await
}
