use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::platform::academic_lookup::TeachingAssignmentDetail;
use crate::shared::grading::{
    ReportCardAssessmentItem, ReportCardClassroomRef, ReportCardScoreRow, ReportCardSubjectRef,
    ReportCardTeachingAssignment, SubmissionWeight,
};
use crate::shared::types::AssessmentType;

#[derive(sqlx::FromRow)]
pub(super) struct LiveScoreDbRow {
    pub(super) id: Uuid,
    pub(super) enrollment_id: Uuid,
    pub(super) assessment_item_id: Uuid,
    pub(super) raw_score: Option<f64>,
    pub(super) adjusted_score: Option<f64>,
    pub(super) note: Option<String>,
    pub(super) teaching_assignment_id: Uuid,
    pub(super) item_name: String,
    pub(super) item_type: String,
    pub(super) item_weight: f64,
    pub(super) item_max_score: f64,
    pub(super) is_final_override: bool,
    pub(super) material: Option<String>,
}

#[derive(sqlx::FromRow)]
struct WeightDbRow {
    teaching_assignment_id: Uuid,
    #[sqlx(rename = "type")]
    assessment_type: String,
    weight: f64,
}

#[derive(sqlx::FromRow)]
struct AssessedTypeDbRow {
    teaching_assignment_id: Uuid,
    #[sqlx(rename = "type")]
    assessment_type: String,
}

pub(super) async fn load_live_score_rows(
    pool: &PgPool,
    enrollment_id: Uuid,
) -> Result<Vec<LiveScoreDbRow>, AppError> {
    let rows = sqlx::query_as::<_, LiveScoreDbRow>(
        "SELECT ss.id, ss.enrollment_id, ss.assessment_item_id, ss.score AS raw_score, \
         ss.adjusted_score, ss.note, ai.teaching_assignment_id, ai.name AS item_name, \
         ai.type AS item_type, ai.weight AS item_weight, ai.max_score AS item_max_score, \
         ai.is_final_override, ai.material \
         FROM student_scores ss \
         INNER JOIN assessment_items ai ON ai.id = ss.assessment_item_id \
         WHERE ss.enrollment_id = $1 AND ss.deleted_at IS NULL AND ai.deleted_at IS NULL \
         ORDER BY ai.teaching_assignment_id ASC, ai.name ASC, ss.id ASC",
    )
    .bind(enrollment_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(super) async fn load_weights_map(
    pool: &PgPool,
    assignment_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<SubmissionWeight>>, AppError> {
    let rows = sqlx::query_as::<_, WeightDbRow>(
        "SELECT teaching_assignment_id, type, weight \
         FROM assessment_weights \
         WHERE teaching_assignment_id = ANY($1) \
         ORDER BY teaching_assignment_id ASC, type ASC",
    )
    .bind(assignment_ids)
    .fetch_all(pool)
    .await?;
    let mut map: HashMap<Uuid, Vec<SubmissionWeight>> = HashMap::new();
    for row in rows {
        map.entry(row.teaching_assignment_id)
            .or_default()
            .push(SubmissionWeight {
                assessment_type: AssessmentType::from_db(&row.assessment_type)?,
                weight: row.weight,
            });
    }
    Ok(map)
}

pub(super) async fn load_assessed_types_map(
    pool: &PgPool,
    assignment_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<AssessmentType>>, AppError> {
    let rows = sqlx::query_as::<_, AssessedTypeDbRow>(
        "SELECT DISTINCT ai.teaching_assignment_id, ai.type \
         FROM assessment_items ai \
         INNER JOIN student_scores ss ON ss.assessment_item_id = ai.id \
         WHERE ai.teaching_assignment_id = ANY($1) \
           AND ai.deleted_at IS NULL \
           AND ai.is_final_override = FALSE \
           AND ss.deleted_at IS NULL \
           AND (ss.score IS NOT NULL OR ss.adjusted_score IS NOT NULL) \
         ORDER BY ai.teaching_assignment_id ASC, ai.type ASC",
    )
    .bind(assignment_ids)
    .fetch_all(pool)
    .await?;
    let mut map: HashMap<Uuid, Vec<AssessmentType>> = HashMap::new();
    for row in rows {
        map.entry(row.teaching_assignment_id)
            .or_default()
            .push(AssessmentType::from_db(&row.assessment_type)?);
    }
    Ok(map)
}

pub(super) fn build_live_report_card_rows(
    rows: Vec<LiveScoreDbRow>,
    assignments: &[TeachingAssignmentDetail],
    weights_by_assignment: &HashMap<Uuid, Vec<SubmissionWeight>>,
    assessed_by_assignment: &HashMap<Uuid, Vec<AssessmentType>>,
) -> Result<Vec<ReportCardScoreRow>, AppError> {
    let assignment_by_id: HashMap<Uuid, &TeachingAssignmentDetail> =
        assignments.iter().map(|item| (item.id, item)).collect();
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(assignment) = assignment_by_id.get(&row.teaching_assignment_id).copied() else {
            continue;
        };
        out.push(ReportCardScoreRow {
            id: row.id.to_string(),
            enrollment_id: row.enrollment_id,
            assessment_item_id: row.assessment_item_id,
            score: row.adjusted_score.or(row.raw_score),
            original_score: row.raw_score,
            adjusted: row.adjusted_score.is_some(),
            note: row.note,
            assessment_item: ReportCardAssessmentItem {
                id: row.assessment_item_id,
                name: row.item_name,
                assessment_type: AssessmentType::from_db(&row.item_type)?,
                weight: row.item_weight,
                max_score: row.item_max_score,
                is_final_override: row.is_final_override,
                material: row.material,
                teaching_assignment: ReportCardTeachingAssignment {
                    id: assignment.id,
                    passing_score: assignment.passing_score,
                    subject: ReportCardSubjectRef {
                        id: assignment.subject_id,
                        name: assignment.subject_name.clone(),
                        code: assignment.subject_code.clone(),
                    },
                    classroom: ReportCardClassroomRef {
                        grade_id: assignment.classroom_grade_id,
                        academic_year_id: assignment.classroom_academic_year_id,
                    },
                    assessment_weights: weights_by_assignment
                        .get(&assignment.id)
                        .cloned()
                        .unwrap_or_default(),
                    assessed_types: assessed_by_assignment
                        .get(&assignment.id)
                        .cloned()
                        .unwrap_or_default(),
                },
            },
        });
    }
    Ok(out)
}
