use std::time::Duration;

use crate::common::{TestResult, make_service_client as make_client};
use assessment_service::clients::academic_lookup::HttpAcademicLookup;
use assessment_service::clients::enrollment_lookup::HttpEnrollmentLookup;
use assessment_service::shared::exam_sync::{
    ExamItemCandidate, ExamPeriod, ExamSyncInput, find_exam_item, report_card_item_name_of,
    report_card_item_type_of, sync_exam_score_to_assessment,
};
use assessment_service::shared::types::AssessmentType;
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[test]
fn exam_helpers_normalize_names_and_types() {
    assert_eq!(
        report_card_item_name_of(None, "ASAS Fikih (Susulan)"),
        "ASAS Fikih"
    );
    assert_eq!(
        report_card_item_name_of(Some("ASAS"), "Fikih (Susulan)"),
        "ASAS"
    );
    for (exam_type, item_type) in [
        (Some("DAILY"), AssessmentType::Daily),
        (Some("ASSIGNMENT"), AssessmentType::Assignment),
        (Some("MIDTERM"), AssessmentType::Midterm),
        (Some("FINAL"), AssessmentType::Final),
        (None, AssessmentType::Final),
    ] {
        assert_eq!(report_card_item_type_of(exam_type), item_type);
    }
}

fn exam_candidate(
    id: Uuid,
    name: &str,
    is_final_override: bool,
    exam_event_id: Option<Uuid>,
) -> ExamItemCandidate {
    ExamItemCandidate {
        id,
        name: name.to_owned(),
        assessment_type: AssessmentType::Final,
        is_final_override,
        exam_event_id,
    }
}

#[test]
fn find_exam_item_prefers_event_id_ignores_override_and_blocks_foreign_event() {
    let (ev1, ev2) = (Uuid::new_v4(), Uuid::new_v4());
    let (linked_id, unlinked_id, foreign_id) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let items = vec![
        exam_candidate(Uuid::new_v4(), "ASAS Baru", true, Some(ev1)),
        exam_candidate(linked_id, "Renamed Item", false, Some(ev1)),
        exam_candidate(unlinked_id, "  ASAS Lama ", false, None),
        exam_candidate(foreign_id, "ASAS Foreign", false, Some(ev2)),
    ];
    let renamed = ExamPeriod {
        event_id: Some(ev1),
        event_name: Some("ASAS Baru".to_owned()),
        exam_title: "ASAS".to_owned(),
        exam_type: Some("FINAL".to_owned()),
    };
    assert_eq!(
        find_exam_item(&items, &renamed).map(|i| i.id),
        Some(linked_id)
    );
    let fallback = ExamPeriod {
        event_id: None,
        event_name: Some("asas lama".to_owned()),
        exam_title: "ASAS".to_owned(),
        exam_type: Some("FINAL".to_owned()),
    };
    assert_eq!(
        find_exam_item(&items, &fallback).map(|i| i.id),
        Some(unlinked_id)
    );
    let foreign = ExamPeriod {
        event_id: Some(Uuid::new_v4()),
        event_name: Some("ASAS Foreign".to_owned()),
        exam_title: "ASAS".to_owned(),
        exam_type: Some("FINAL".to_owned()),
    };
    assert!(find_exam_item(&items, &foreign).is_none());
}

#[test]
fn report_card_item_name_trims_and_ignores_blank_event_name() {
    assert_eq!(
        report_card_item_name_of(Some(""), "ASAS Fikih (Susulan)"),
        "ASAS Fikih"
    );
    assert_eq!(
        report_card_item_name_of(Some("   "), "ASAS Fikih (Susulan)"),
        "ASAS Fikih"
    );
    assert_eq!(
        report_card_item_name_of(Some("  ASAS  "), "Fikih (Susulan)"),
        "ASAS"
    );
}

async fn mount_roster(
    server: &MockServer,
    classroom_id: Uuid,
    enrollment_id: Uuid,
) -> Result<HttpEnrollmentLookup, Box<dyn std::error::Error>> {
    Mock::given(method("GET"))
        .and(path(format!(
            "/student-enrollments/by-classroom/{classroom_id}"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [{
            "id": enrollment_id,
            "studentId": Uuid::new_v4(),
            "classroomId": classroom_id,
            "semesterId": Uuid::new_v4(),
        }] })))
        .mount(server)
        .await;
    Ok(HttpEnrollmentLookup::new(
        make_client(Duration::from_secs(3))?,
        server.uri(),
    ))
}

#[sqlx::test(migrations = "./migrations")]
async fn exam_sync_creates_item_preserves_adjusted_score_and_handles_missing_ta(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let cls_id = Uuid::new_v4();
    let missing_cls = Uuid::new_v4();
    let ta_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/find"))
        .and(query_param("classroomId", cls_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "id": ta_id } })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/find"))
        .and(query_param("classroomId", missing_cls.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": null })))
        .mount(&server)
        .await;
    let acad = HttpAcademicLookup::new(make_client(Duration::from_secs(3))?, server.uri());
    let enrollment_id = Uuid::new_v4();
    let enrollments = mount_roster(&server, cls_id, enrollment_id).await?;

    let input = ExamSyncInput {
        enrollment_id,
        classroom_id: cls_id,
        subject_id: Uuid::new_v4(),
        semester_id: Uuid::new_v4(),
        exam_title: "ASTS Fikih (Susulan)".to_owned(),
        event_id: None,
        event_name: None,
        exam_type: Some("MIDTERM".to_owned()),
        score: 76.0,
    };
    assert!(sync_exam_score_to_assessment(&pool, &acad, &enrollments, &input).await?);

    let item_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM assessment_items WHERE teaching_assignment_id = $1 AND name = 'ASTS Fikih' AND type = 'MIDTERM'",
    )
    .bind(ta_id).fetch_one(&pool).await?;
    sqlx::query("UPDATE student_scores SET adjusted_score = 84.0 WHERE enrollment_id = $1 AND assessment_item_id = $2")
        .bind(input.enrollment_id).bind(item_id).execute(&pool).await?;

    let second = ExamSyncInput {
        score: 80.0,
        ..input.clone()
    };
    assert!(sync_exam_score_to_assessment(&pool, &acad, &enrollments, &second).await?);
    let (raw_score, adjusted_score): (Option<f64>, Option<f64>) = sqlx::query_as(
        "SELECT score, adjusted_score FROM student_scores WHERE enrollment_id = $1 AND assessment_item_id = $2",
    )
    .bind(input.enrollment_id).bind(item_id).fetch_one(&pool).await?;
    assert_eq!(raw_score, Some(80.0));
    assert_eq!(adjusted_score, Some(84.0));

    let missing_input = ExamSyncInput {
        classroom_id: missing_cls,
        ..input
    };
    assert!(!sync_exam_score_to_assessment(&pool, &acad, &enrollments, &missing_input).await?);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn exam_sync_links_existing_unlinked_item_to_event_without_duplicating(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let cls_id = Uuid::new_v4();
    let ta_id = Uuid::new_v4();
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/find"))
        .and(query_param("classroomId", cls_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": { "id": ta_id } })))
        .mount(&server)
        .await;
    let acad = HttpAcademicLookup::new(make_client(Duration::from_secs(3))?, server.uri());
    let enrollment_id = Uuid::new_v4();
    let enrollments = mount_roster(&server, cls_id, enrollment_id).await?;

    let unlinked = ExamSyncInput {
        enrollment_id,
        classroom_id: cls_id,
        subject_id: Uuid::new_v4(),
        semester_id: Uuid::new_v4(),
        exam_title: "ASAS Fikih".to_owned(),
        event_id: None,
        event_name: None,
        exam_type: Some("FINAL".to_owned()),
        score: 68.0,
    };
    assert!(sync_exam_score_to_assessment(&pool, &acad, &enrollments, &unlinked).await?);
    let before: Vec<(Uuid, Option<Uuid>)> = sqlx::query_as(
        "SELECT id, exam_event_id FROM assessment_items WHERE teaching_assignment_id = $1",
    )
    .bind(ta_id)
    .fetch_all(&pool)
    .await?;
    assert_eq!(before.len(), 1);
    let item_id = before[0].0;
    assert_eq!(before[0].1, None);

    let event_id = Uuid::new_v4();
    let with_event = ExamSyncInput {
        event_id: Some(event_id),
        score: 74.0,
        ..unlinked.clone()
    };
    assert!(sync_exam_score_to_assessment(&pool, &acad, &enrollments, &with_event).await?);

    let after: Vec<(Uuid, Option<Uuid>)> = sqlx::query_as(
        "SELECT id, exam_event_id FROM assessment_items WHERE teaching_assignment_id = $1",
    )
    .bind(ta_id)
    .fetch_all(&pool)
    .await?;
    assert_eq!(after, vec![(item_id, Some(event_id))]);

    let stored: Option<f64> = sqlx::query_scalar(
        "SELECT score FROM student_scores WHERE enrollment_id = $1 AND assessment_item_id = $2",
    )
    .bind(unlinked.enrollment_id)
    .bind(item_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(stored, Some(74.0));
    Ok(())
}
