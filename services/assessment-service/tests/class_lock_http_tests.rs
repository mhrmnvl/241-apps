mod common;
#[path = "assessment_http_tests/helpers.rs"]
#[allow(dead_code, reason = "shared helpers for assessment tests")]
mod scores;

use assessment_service::platform::academic_lookup::TeachingAssignmentDetail;
use axum::http::{Method, StatusCode};
use common::{MockIdentityPort, PROVISIONING_TOKEN, TestResult, send_json};
use scores::{
    ExamScoreSeed, PlatformWorld, TestCtx, full_identity, insert_exam_score, make_assignment,
    make_enrollment, post, setup_app,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct ExamClass {
    ctx: TestCtx,
    ta_id: Uuid,
    subject: Uuid,
    classroom: Uuid,
    semester: Uuid,
    grade: Uuid,
    pupil: Uuid,
    student: Uuid,
    classmate: Uuid,
}

async fn seed_received_score(
    pool: &PgPool,
    assignment: &TeachingAssignmentDetail,
    enrollment_id: Uuid,
    student_id: Uuid,
) -> TestResult {
    let seed = ExamScoreSeed {
        enrollment_id,
        student_id,
        student_name: "Budi",
        exam_title: "ASAS Matematika",
        exam_type: Some("FINAL"),
        score: 64.0,
    };
    insert_exam_score(pool, assignment, seed).await
}

async fn setup_exam_class(pool: PgPool) -> Result<ExamClass, Box<dyn std::error::Error>> {
    let (teacher_user, employee, ta_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (classroom, subject, semester) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (pupil, classmate, student) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let ta = make_assignment(ta_id, employee, teacher_user, classroom, subject, semester);
    let mut world = PlatformWorld::default();
    world.assignments.insert(ta_id, ta.clone());
    world.employee_by_user.insert(teacher_user, employee);
    for (id, owner, name) in [
        (pupil, student, "Budi"),
        (classmate, Uuid::new_v4(), "Citra"),
    ] {
        world.enrollments.insert(
            id,
            make_enrollment(
                id,
                owner,
                Uuid::new_v4(),
                classroom,
                semester,
                name,
                "ACTIVE",
            ),
        );
    }
    let identity = full_identity(
        MockIdentityPort::new(),
        "teacher",
        teacher_user,
        &["assessment-items.create", "student-scores.create"],
    );
    let ctx = setup_app(pool, world, identity).await?;
    seed_received_score(&ctx.pool, &ta, pupil, student).await?;
    Ok(ExamClass {
        ctx,
        ta_id,
        subject,
        classroom,
        semester,
        grade: ta.classroom_grade_id,
        pupil,
        student,
        classmate,
    })
}

async fn publish_card(pool: &PgPool, enrollment_id: Uuid) -> TestResult {
    sqlx::query("INSERT INTO report_cards (enrollment_id, is_published) VALUES ($1, TRUE)")
        .bind(enrollment_id)
        .execute(pool)
        .await?;
    Ok(())
}

async fn count(pool: &PgPool, table: &str) -> Result<i64, Box<dyn std::error::Error>> {
    let sql = match table {
        "items" => "SELECT COUNT(*) FROM assessment_items",
        "scores" => "SELECT COUNT(*) FROM student_scores",
        _ => "SELECT COUNT(*) FROM exam_scores",
    };
    Ok(sqlx::query_scalar(sql).fetch_one(pool).await?)
}

async fn deliver_exam_score(
    class: &ExamClass,
    score: f64,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let body = json!({
        "examSessionId": class.ta_id,
        "enrollmentId": class.pupil,
        "studentId": class.student,
        "subjectId": class.subject,
        "gradeId": class.grade,
        "classroomId": class.classroom,
        "semesterId": class.semester,
        "examTitle": "ASAS Fikih",
        "examType": "FINAL",
        "rawScore": score,
        "maxScore": 100.0,
        "score": score,
        "gradedAt": "2026-11-03T02:00:00Z",
    });
    send_json(
        &class.ctx.app,
        Method::POST,
        "/exam-scores",
        None,
        Some(PROVISIONING_TOKEN),
        Some(body),
    )
    .await
}

#[sqlx::test(migrations = "./migrations")]
async fn exam_import_into_a_locked_class_is_rejected(pool: PgPool) -> TestResult {
    let class = setup_exam_class(pool.clone()).await?;
    publish_card(&pool, class.classmate).await?;
    let (status, body) = post(
        &class.ctx,
        "/exam-item-imports/apply",
        "teacher",
        json!({ "teachingAssignmentId": class.ta_id, "examTitle": "ASAS Matematika" }),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "CLASSROOM_LOCKED");
    assert_eq!(count(&pool, "items").await?, 0);
    assert_eq!(count(&pool, "scores").await?, 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn exam_delivery_to_a_locked_class_is_stored_but_not_acknowledged(
    pool: PgPool,
) -> TestResult {
    let class = setup_exam_class(pool.clone()).await?;
    publish_card(&pool, class.classmate).await?;
    let (status, body) = deliver_exam_score(&class, 78.0).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "CLASSROOM_LOCKED");
    assert_eq!(count(&pool, "exam").await?, 2);
    assert_eq!(count(&pool, "items").await?, 0);
    assert_eq!(count(&pool, "scores").await?, 0);

    sqlx::query("UPDATE report_cards SET is_published = FALSE")
        .execute(&pool)
        .await?;
    assert_eq!(deliver_exam_score(&class, 78.0).await?.0, StatusCode::OK);
    assert_eq!(count(&pool, "exam").await?, 2);
    let stored: Option<f64> =
        sqlx::query_scalar("SELECT score FROM student_scores WHERE enrollment_id = $1")
            .bind(class.pupil)
            .fetch_one(&pool)
            .await?;
    assert_eq!(stored, Some(78.0));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn exam_delivery_never_restores_a_deleted_score(pool: PgPool) -> TestResult {
    let class = setup_exam_class(pool.clone()).await?;
    assert_eq!(deliver_exam_score(&class, 70.0).await?.0, StatusCode::OK);
    sqlx::query("UPDATE student_scores SET deleted_at = NOW()")
        .execute(&pool)
        .await?;
    let (status, body) = deliver_exam_score(&class, 78.0).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "SCORE_DELETED");
    let row: (Option<f64>, bool) =
        sqlx::query_as("SELECT score, deleted_at IS NOT NULL FROM student_scores")
            .fetch_one(&pool)
            .await?;
    assert_eq!(row, (Some(70.0), true));
    Ok(())
}
