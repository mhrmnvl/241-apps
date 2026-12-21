use std::collections::HashMap;

use assessment_service::shared::grading::{
    AssessedItem, ReportCardAssessmentItem, ReportCardClassroomRef, ReportCardScoreRow,
    ReportCardSubjectRef, ReportCardTeachingAssignment, ScoredAssessment, SubjectGradeInput,
    SubmissionWeight,
};
use assessment_service::shared::types::AssessmentType;
use uuid::Uuid;

pub(crate) fn approx(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
}

pub(crate) fn assessed(
    assessment_type: AssessmentType,
    score: f64,
    max_score: f64,
    weight: f64,
) -> ScoredAssessment {
    ScoredAssessment {
        item_id: Uuid::new_v4(),
        name: format!("{assessment_type:?}"),
        assessment_type,
        item_weight: weight,
        max_score,
        score,
        material: None,
    }
}

pub(crate) fn subject_input(subject_id: Uuid) -> SubjectGradeInput {
    SubjectGradeInput {
        subject_id,
        subject_code: Some("MTK".to_owned()),
        subject_name: "Matematika".to_owned(),
        passing_score: 75,
        type_weights: HashMap::from([
            (AssessmentType::Daily, 40.0),
            (AssessmentType::Midterm, 30.0),
            (AssessmentType::Final, 30.0),
        ]),
        assessed_items: Vec::new(),
        assessments: Vec::new(),
        manual_score: None,
    }
}

pub(crate) fn sample_score_row(
    enrollment_id: Uuid,
    assignment: ReportCardTeachingAssignment,
    score: Option<f64>,
    is_final_override: bool,
) -> ReportCardScoreRow {
    ReportCardScoreRow {
        id: Uuid::new_v4().to_string(),
        enrollment_id,
        assessment_item_id: Uuid::new_v4(),
        score,
        original_score: score,
        adjusted: false,
        note: None,
        assessment_item: ReportCardAssessmentItem {
            id: Uuid::new_v4(),
            name: "Item".to_owned(),
            assessment_type: AssessmentType::Daily,
            weight: 1.0,
            max_score: 100.0,
            is_final_override,
            material: None,
            teaching_assignment: assignment,
        },
    }
}

pub(crate) fn sample_assignment(ta_id: Uuid, sub_id: Uuid) -> ReportCardTeachingAssignment {
    ReportCardTeachingAssignment {
        id: ta_id,
        passing_score: None,
        subject: ReportCardSubjectRef {
            id: sub_id,
            name: "Fikih".to_owned(),
            code: Some("FKH".to_owned()),
        },
        classroom: ReportCardClassroomRef {
            grade_id: Uuid::new_v4(),
            academic_year_id: Uuid::new_v4(),
        },
        assessment_weights: vec![SubmissionWeight {
            assessment_type: AssessmentType::Daily,
            weight: 100.0,
        }],
        assessed_items: vec![AssessedItem {
            id: Uuid::new_v4(),
            name: "UH 1".to_owned(),
            assessment_type: AssessmentType::Daily,
            max_score: 100.0,
        }],
    }
}
