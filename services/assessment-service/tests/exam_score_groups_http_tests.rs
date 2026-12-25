mod common;

use std::sync::Arc;

use assessment_service::app::build_router;
use axum::Router;
use axum::http::{Method, StatusCode};
use common::{
    MockIdentityPort, PROVISIONING_TOKEN, TestResult, build_single_server_state, send_json,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

struct Exam {
    semester: Uuid,
    event: Option<Uuid>,
    classroom: Uuid,
    subject: Uuid,
}

async fn insert_score(pool: &PgPool, exam: &Exam, title: &str, minute: i32) -> TestResult {
    sqlx::query(
        "INSERT INTO exam_scores (exam_session_id, enrollment_id, student_id, subject_id, \
         grade_id, classroom_id, semester_id, exam_title, event_id, exam_type, raw_score, \
         max_score, score, graded_at) \
         VALUES (gen_random_uuid(), gen_random_uuid(), gen_random_uuid(), $1, $2, $2, $3, $4, \
         $5, 'FINAL', 40, 50, 80, TIMESTAMPTZ '2026-12-01 00:00Z' + make_interval(mins => $6))",
    )
    .bind(exam.subject)
    .bind(exam.classroom)
    .bind(exam.semester)
    .bind(title)
    .bind(exam.event)
    .bind(minute)
    .execute(pool)
    .await?;
    Ok(())
}

async fn answer(server: &MockServer, verb: &str, at: &str, data: Value) {
    Mock::given(header("x-provisioning-token", PROVISIONING_TOKEN))
        .and(method(verb))
        .and(path(at))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
        .mount(server)
        .await;
}

async fn groups(app: &Router, token: &str, semester: Uuid) -> Result<Vec<Value>, String> {
    let uri = format!("/exam-scores/groups?semesterId={semester}");
    let (status, body) = send_json(app, Method::GET, &uri, Some(token), None, None)
        .await
        .map_err(|err| err.to_string())?;
    if status != StatusCode::OK {
        return Err(status.to_string());
    }
    body["data"]
        .as_array()
        .cloned()
        .ok_or_else(|| body.to_string())
}

#[sqlx::test(migrations = "./migrations")]
async fn lists_each_exam_once_and_only_the_exams_a_teacher_teaches(pool: PgPool) -> TestResult {
    let [
        semester,
        other_semester,
        event,
        room_a,
        room_b,
        math,
        arabic,
    ] = std::array::from_fn(|_| Uuid::new_v4());
    let exam = |semester, event, classroom, subject| Exam {
        semester,
        event,
        classroom,
        subject,
    };
    let taught = exam(semester, Some(event), room_a, math);
    insert_score(&pool, &taught, "Judul lama", 1).await?;
    insert_score(&pool, &taught, "Judul baru", 2).await?;
    insert_score(
        &pool,
        &exam(semester, None, room_a, math),
        "Tanpa periode",
        3,
    )
    .await?;
    insert_score(
        &pool,
        &exam(semester, Some(event), room_a, arabic),
        "Arab",
        4,
    )
    .await?;
    insert_score(
        &pool,
        &exam(semester, Some(event), room_b, math),
        "Kelas lain",
        5,
    )
    .await?;
    insert_score(
        &pool,
        &exam(other_semester, Some(event), room_a, math),
        "Dulu",
        6,
    )
    .await?;

    let (teacher, employee) = (Uuid::new_v4(), Uuid::new_v4());
    let server = MockServer::start().await;
    answer(
        &server,
        "POST",
        "/classrooms/by-ids",
        json!([{
            "id": room_a, "code": "7A", "name": "VII A",
            "gradeId": Uuid::new_v4(), "academicYearId": Uuid::new_v4()
        }]),
    )
    .await;
    answer(
        &server,
        "GET",
        &format!("/employees/by-user/{teacher}"),
        json!({ "employeeId": employee }),
    )
    .await;
    Mock::given(path("/teaching-assignments/by-employee"))
        .and(query_param("semesterId", semester.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [{
            "id": Uuid::new_v4(), "employeeId": employee, "classroomId": room_a, "subjectId": math,
            "semesterId": semester, "subjectName": "Matematika", "classroomCode": "7A",
            "classroomGradeId": room_a, "classroomAcademicYearId": Uuid::new_v4()
        }] })))
        .mount(&server)
        .await;
    let identity = MockIdentityPort::new()
        .with_user(
            "admin",
            Uuid::new_v4(),
            &["exam-scores.read", "exam-scores.read-all"],
        )
        .with_user("teacher", teacher, &["exam-scores.read"])
        .with_user("guest", Uuid::new_v4(), &[]);
    let app = build_router(build_single_server_state(
        pool,
        &server.uri(),
        Arc::new(identity),
    )?);

    let all = groups(&app, "admin", semester).await?;
    assert_eq!(all.len(), 4);
    let mine = groups(&app, "teacher", semester).await?;
    assert_eq!(mine.len(), 2);
    let found = mine
        .iter()
        .find(|group| group["eventId"] == json!(event))
        .ok_or("the exam of the event is missing")?;
    assert_eq!(found["examTitle"], "Judul baru");
    assert_eq!(found["classroomName"], "VII A");
    assert_eq!(found["subjectId"], json!(math));
    assert_eq!(
        groups(&app, "guest", semester).await,
        Err("403 Forbidden".to_owned())
    );
    Ok(())
}
