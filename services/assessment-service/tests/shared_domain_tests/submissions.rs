use std::time::Duration;

use crate::common::{PROVISIONING_TOKEN as TOKEN, TestResult, make_service_client as make_client};
use assessment_service::clients::academic_lookup::{HttpAcademicLookup, TeachingAssignmentDetail};
use assessment_service::shared::attendance_days::absence_days;
use assessment_service::shared::grading::SubmissionWeight;
use assessment_service::shared::grading_query::{
    find_assignment_ids_for_enrollment, find_latest_submissions, find_live_scores_for_report_card,
    find_submitted_scores_for_report_card, resolve_passing_scores_for_rows,
};
use assessment_service::shared::report_card_builder::find_submitted_scores_batch;
use assessment_service::shared::report_card_types::PrintedAbsenceDto;
use assessment_service::shared::submission_rows::{
    ScoreSubmissionRecord, SubmittedItemSnapshot, SubmittedScoreRow, to_report_card_rows,
    to_submitted_rows,
};
use assessment_service::shared::types::AssessmentType;
use jiff::Timestamp;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[sqlx::test(migrations = "./migrations")]
async fn submission_queries_gin_distinct_on_live_and_attendance_counts(pool: PgPool) -> TestResult {
    let ta1 = Uuid::new_v4();
    let ta2 = Uuid::new_v4();
    let ta3 = Uuid::new_v4();
    let enr1 = Uuid::new_v4();
    let enr2 = Uuid::new_v4();
    assert!(find_latest_submissions(&pool, &[]).await?.is_empty());

    let older_rows = json!([{
        "enrollmentId": enr1, "assessmentItemId": Uuid::new_v4(), "score": 70.0,
        "originalScore": 70.0, "adjusted": false, "note": null,
        "item": { "name": "UH 1", "type": "DAILY", "weight": 1.0, "maxScore": 100.0, "isFinalOverride": false, "material": null }
    }]);
    let newer_rows = json!([
        {
            "enrollmentId": enr1, "assessmentItemId": Uuid::new_v4(), "score": 85.0,
            "originalScore": 85.0, "adjusted": false, "note": null,
            "item": { "name": "UH 1", "type": "DAILY", "weight": 1.0, "maxScore": 100.0, "isFinalOverride": false, "material": null }
        },
        {
            "enrollmentId": enr2, "assessmentItemId": Uuid::new_v4(), "score": 90.0,
            "originalScore": 90.0, "adjusted": false, "note": null,
            "item": { "name": "ASAS", "type": "FINAL", "weight": 1.0, "maxScore": 100.0, "isFinalOverride": false, "material": null }
        }
    ]);
    let weights = json!([{ "type": "DAILY", "weight": 60.0 }, { "type": "FINAL", "weight": 40.0 }]);
    sqlx::query("INSERT INTO score_submissions (teaching_assignment_id, submitted_at, weights, rows) VALUES ($1, now() - INTERVAL '1 hour', $2, $3)")
        .bind(ta1).bind(&weights).bind(&older_rows).execute(&pool).await?;
    let newest_id: Uuid = sqlx::query_scalar("INSERT INTO score_submissions (teaching_assignment_id, submitted_at, weights, rows) VALUES ($1, now(), $2, $3) RETURNING id")
        .bind(ta1).bind(&weights).bind(&newer_rows).fetch_one(&pool).await?;
    sqlx::query("INSERT INTO score_submissions (teaching_assignment_id, submitted_at, weights, rows) VALUES ($1, now(), $2, $3)")
        .bind(ta2).bind(&weights).bind(json!([])).execute(&pool).await?;

    assert_eq!(
        find_assignment_ids_for_enrollment(&pool, enr1).await?,
        vec![ta1]
    );
    let latest = find_latest_submissions(&pool, &[ta1, ta2, ta3]).await?;
    assert_eq!(latest.len(), 2);
    assert_eq!(latest.get(&ta1).ok_or("ta1")?.id, newest_id);
    verify_submitted_and_live(&pool, ta1, enr1, enr2).await?;
    verify_attendance_counts(&pool, enr1).await
}

async fn mount_assignment_and_passing_score_mocks(server: &MockServer, ta1: Uuid, sub_id: Uuid) {
    Mock::given(method("POST"))
        .and(path("/teaching-assignments/by-ids"))
        .and(header("x-provisioning-token", TOKEN))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "id": ta1, "employeeId": Uuid::new_v4(), "classroomId": Uuid::new_v4(),
                "subjectId": sub_id, "semesterId": Uuid::new_v4(), "subjectCode": "MTK",
                "subjectName": "Matematika", "classroomCode": "7A", "classroomName": "7A",
                "classroomGradeId": Uuid::new_v4(), "classroomAcademicYearId": Uuid::new_v4(),
                "passingScore": null, "employeeUserId": null
            }]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/curriculum-subjects/passing-scores"))
        .respond_with(move |req: &wiremock::Request| {
            let body: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let q = &body["queries"][0];
            ResponseTemplate::new(200).set_body_json(json!({
                "data": [{
                    "gradeId": q["gradeId"],
                    "academicYearId": q["academicYearId"],
                    "subjectId": q["subjectId"],
                    "passingScore": 78
                }]
            }))
        })
        .mount(server)
        .await;
}

async fn verify_submitted_and_live(pool: &PgPool, ta1: Uuid, enr1: Uuid, enr2: Uuid) -> TestResult {
    let server = MockServer::start().await;
    mount_assignment_and_passing_score_mocks(&server, ta1, Uuid::new_v4()).await;
    let acad = HttpAcademicLookup::new(make_client(Duration::from_secs(3))?, server.uri());
    verify_submitted_path(pool, &acad, enr1).await?;
    verify_submitted_batch(pool, &acad, enr1, enr2).await?;
    verify_live_path(pool, &acad, ta1, enr1, enr2).await
}

async fn verify_submitted_path(pool: &PgPool, acad: &HttpAcademicLookup, enr1: Uuid) -> TestResult {
    let submitted = find_submitted_scores_for_report_card(pool, acad, enr1).await?;
    assert_eq!(submitted.len(), 1);
    assert_eq!(submitted[0].score, Some(85.0));
    let ta_ref = &submitted[0].assessment_item.teaching_assignment;
    let assessed_types: Vec<AssessmentType> = ta_ref
        .assessed_items
        .iter()
        .map(|item| item.assessment_type)
        .collect();
    assert_eq!(
        assessed_types,
        vec![AssessmentType::Daily, AssessmentType::Final]
    );
    assert_eq!(to_submitted_rows(&submitted).len(), 1);
    let passing_scores = resolve_passing_scores_for_rows(acad, &submitted).await?;
    assert_eq!(
        passing_scores.values().copied().collect::<Vec<_>>(),
        vec![78]
    );
    Ok(())
}

async fn verify_submitted_batch(
    pool: &PgPool,
    acad: &HttpAcademicLookup,
    enr1: Uuid,
    enr2: Uuid,
) -> TestResult {
    let stranger = Uuid::new_v4();
    let batch = find_submitted_scores_batch(pool, acad, &[enr1, enr2, stranger]).await?;
    let scores = |id: Uuid| -> Vec<Option<f64>> {
        batch
            .get(&id)
            .map_or_else(Vec::new, |rows| rows.iter().map(|row| row.score).collect())
    };
    assert_eq!(scores(enr1), vec![Some(85.0)]);
    assert_eq!(scores(enr2), vec![Some(90.0)]);
    assert_eq!(scores(stranger), Vec::new());
    let nobody = find_submitted_scores_batch(pool, acad, &[stranger]).await?;
    assert!(nobody.values().all(Vec::is_empty));
    Ok(())
}

async fn verify_live_path(
    pool: &PgPool,
    acad: &HttpAcademicLookup,
    ta1: Uuid,
    enr1: Uuid,
    enr2: Uuid,
) -> TestResult {
    sqlx::query("INSERT INTO assessment_weights (teaching_assignment_id, type, weight) VALUES ($1, 'DAILY', 60), ($1, 'FINAL', 40)")
        .bind(ta1).execute(pool).await?;
    let live_uh: Uuid = sqlx::query_scalar("INSERT INTO assessment_items (teaching_assignment_id, name, type) VALUES ($1, 'UH Live', 'DAILY') RETURNING id")
        .bind(ta1).fetch_one(pool).await?;
    let live_sas: Uuid = sqlx::query_scalar("INSERT INTO assessment_items (teaching_assignment_id, name, type) VALUES ($1, 'SAS Live', 'FINAL') RETURNING id")
        .bind(ta1).fetch_one(pool).await?;
    sqlx::query("INSERT INTO student_scores (enrollment_id, assessment_item_id, score, adjusted_score) VALUES ($1, $2, 65.0, 78.0), ($3, $4, 88.0, NULL)")
        .bind(enr1).bind(live_uh).bind(enr2).bind(live_sas).execute(pool).await?;
    let live = find_live_scores_for_report_card(pool, acad, enr1).await?;
    assert_eq!(live.len(), 1);
    assert_eq!(live[0].score, Some(78.0));
    assert!(live[0].adjusted);
    let live_types: Vec<AssessmentType> = live[0]
        .assessment_item
        .teaching_assignment
        .assessed_items
        .iter()
        .map(|item| item.assessment_type)
        .collect();
    assert_eq!(
        live_types,
        vec![AssessmentType::Final, AssessmentType::Daily]
    );
    Ok(())
}

async fn verify_attendance_counts(pool: &PgPool, enr1: Uuid) -> TestResult {
    sqlx::query("INSERT INTO attendances (enrollment_id, date, status, deleted_at) VALUES ($1, '2026-10-01', 'SICK', NULL), ($1, '2026-10-02', 'EXCUSED', NULL), ($1, '2026-10-03', 'ABSENT', NULL), ($1, '2026-10-04', 'PRESENT', NULL), ($1, '2026-10-05', 'SICK', now())")
        .bind(enr1).execute(pool).await?;
    assert_eq!(
        absence_days(pool, &[enr1]).await?.get(&enr1).copied(),
        Some(PrintedAbsenceDto {
            sick_days: 1,
            excused_days: 1,
            absent_days: 1
        })
    );
    Ok(())
}

fn make_submitted_row(
    enrollment_id: Uuid,
    item_type: AssessmentType,
    name: &str,
    score: f64,
) -> SubmittedScoreRow {
    SubmittedScoreRow {
        enrollment_id,
        assessment_item_id: Uuid::new_v4(),
        score: Some(score),
        original_score: Some(score),
        adjusted: false,
        note: None,
        item: SubmittedItemSnapshot {
            name: name.to_owned(),
            assessment_type: item_type,
            weight: 1.0,
            max_score: 100.0,
            is_final_override: false,
            material: None,
        },
    }
}

#[test]
fn submission_rows_round_trip_and_exam_helpers() {
    let ta_id = Uuid::new_v4();
    let enr1 = Uuid::new_v4();
    let sub_rec = ScoreSubmissionRecord {
        id: Uuid::new_v4(),
        teaching_assignment_id: ta_id,
        submitted_by_id: None,
        submitted_at: Timestamp::now(),
        weights: vec![SubmissionWeight {
            assessment_type: AssessmentType::Daily,
            weight: 100.0,
        }],
        rows: vec![
            make_submitted_row(enr1, AssessmentType::Daily, "UH 1", 80.0),
            make_submitted_row(Uuid::new_v4(), AssessmentType::Final, "SAS", 90.0),
        ],
    };
    let detail = TeachingAssignmentDetail {
        id: ta_id,
        employee_id: Uuid::new_v4(),
        classroom_id: Uuid::new_v4(),
        subject_id: Uuid::new_v4(),
        semester_id: Uuid::new_v4(),
        subject_code: Some("MTK".to_owned()),
        subject_name: "Matematika".to_owned(),
        classroom_code: "7A".to_owned(),
        classroom_name: None,
        classroom_grade_id: Uuid::new_v4(),
        classroom_academic_year_id: Uuid::new_v4(),
        passing_score: Some(75),
        employee_user_id: None,
    };
    let rows = to_report_card_rows(&sub_rec, enr1, &detail);
    assert_eq!(rows.len(), 1);
    let row_types: Vec<AssessmentType> = rows[0]
        .assessment_item
        .teaching_assignment
        .assessed_items
        .iter()
        .map(|item| item.assessment_type)
        .collect();
    assert_eq!(
        row_types,
        vec![AssessmentType::Daily, AssessmentType::Final]
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn find_latest_submissions_rehydrates_renamed_and_soft_deleted_item_names(
    pool: PgPool,
) -> TestResult {
    let ta_id = Uuid::new_v4();
    let enr_id = Uuid::new_v4();
    let item_active: Uuid = sqlx::query_scalar(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type) \
         VALUES ($1, 'UH Lama', 'DAILY') RETURNING id",
    )
    .bind(ta_id)
    .fetch_one(&pool)
    .await?;
    let item_deleted: Uuid = sqlx::query_scalar(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type) \
         VALUES ($1, 'Tugas Lama', 'ASSIGNMENT') RETURNING id",
    )
    .bind(ta_id)
    .fetch_one(&pool)
    .await?;
    let rows = json!([
        {
            "enrollmentId": enr_id, "assessmentItemId": item_active, "score": 80.0,
            "originalScore": 80.0, "adjusted": false, "note": null,
            "item": { "name": "UH Lama", "type": "DAILY", "weight": 1.0, "maxScore": 100.0, "isFinalOverride": false, "material": null }
        },
        {
            "enrollmentId": enr_id, "assessmentItemId": item_deleted, "score": 90.0,
            "originalScore": 90.0, "adjusted": false, "note": null,
            "item": { "name": "Tugas Lama", "type": "ASSIGNMENT", "weight": 1.0, "maxScore": 100.0, "isFinalOverride": false, "material": null }
        }
    ]);
    sqlx::query(
        "INSERT INTO score_submissions (teaching_assignment_id, weights, rows) VALUES ($1, $2, $3)",
    )
    .bind(ta_id)
    .bind(json!([]))
    .bind(&rows)
    .execute(&pool)
    .await?;

    sqlx::query("UPDATE assessment_items SET name = 'UH Baru' WHERE id = $1")
        .bind(item_active)
        .execute(&pool)
        .await?;
    sqlx::query(
        "UPDATE assessment_items SET name = 'Tugas Baru', deleted_at = now() WHERE id = $1",
    )
    .bind(item_deleted)
    .execute(&pool)
    .await?;

    let latest = find_latest_submissions(&pool, &[ta_id]).await?;
    let sub = latest.get(&ta_id).ok_or("missing submission")?;
    assert_eq!(sub.rows[0].item.name, "UH Baru");
    assert_eq!(sub.rows[1].item.name, "Tugas Baru");
    Ok(())
}
