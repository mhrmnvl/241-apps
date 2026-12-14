use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::platform::academic_lookup::{AcademicLookupPort, TeachingAssignmentDetail};
use crate::shared::grading::{
    AssessedItem, ReportCardAssessmentItem, ReportCardClassroomRef, ReportCardScoreRow,
    ReportCardSubjectRef, ReportCardTeachingAssignment, SubmissionWeight,
};
use crate::shared::types::AssessmentType;

#[derive(sqlx::FromRow)]
struct LiveScoreRow {
    id: Uuid,
    enrollment_id: Uuid,
    assessment_item_id: Uuid,
    raw_score: Option<f64>,
    adjusted_score: Option<f64>,
    note: Option<String>,
    teaching_assignment_id: Uuid,
    item_name: String,
    item_type: String,
    item_weight: f64,
    item_max_score: f64,
    is_final_override: bool,
    material: Option<String>,
}

#[derive(sqlx::FromRow)]
struct WeightRow {
    teaching_assignment_id: Uuid,
    #[sqlx(rename = "type")]
    assessment_type: String,
    weight: f64,
}

#[derive(sqlx::FromRow)]
struct AssessedItemRow {
    id: Uuid,
    teaching_assignment_id: Uuid,
    name: String,
    #[sqlx(rename = "type")]
    assessment_type: String,
    max_score: f64,
}

async fn load_weights_map(
    pool: &PgPool,
    assignment_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<SubmissionWeight>>, AppError> {
    let rows = sqlx::query_as::<_, WeightRow>(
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

async fn load_assessed_items_map(
    pool: &PgPool,
    assignment_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<AssessedItem>>, AppError> {
    let rows = sqlx::query_as::<_, AssessedItemRow>(
        "SELECT DISTINCT ai.id, ai.teaching_assignment_id, ai.name, ai.type, ai.max_score \
         FROM assessment_items ai \
         INNER JOIN student_scores ss ON ss.assessment_item_id = ai.id \
         WHERE ai.teaching_assignment_id = ANY($1) \
           AND ai.deleted_at IS NULL \
           AND ai.is_final_override = FALSE \
           AND ss.deleted_at IS NULL \
           AND (ss.score IS NOT NULL OR ss.adjusted_score IS NOT NULL) \
         ORDER BY ai.teaching_assignment_id ASC, ai.name ASC, ai.id ASC",
    )
    .bind(assignment_ids)
    .fetch_all(pool)
    .await?;
    let mut map: HashMap<Uuid, Vec<AssessedItem>> = HashMap::new();
    for row in rows {
        map.entry(row.teaching_assignment_id)
            .or_default()
            .push(AssessedItem {
                id: row.id,
                name: row.name,
                assessment_type: AssessmentType::from_db(&row.assessment_type)?,
                max_score: row.max_score,
            });
    }
    Ok(map)
}

fn assemble_live_rows(
    rows: Vec<LiveScoreRow>,
    assignments: &[TeachingAssignmentDetail],
    weights: &HashMap<Uuid, Vec<SubmissionWeight>>,
    assessed: &HashMap<Uuid, Vec<AssessedItem>>,
) -> Result<Vec<ReportCardScoreRow>, AppError> {
    let by_id: HashMap<Uuid, &TeachingAssignmentDetail> =
        assignments.iter().map(|item| (item.id, item)).collect();
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let Some(assignment) = by_id.get(&row.teaching_assignment_id).copied() else {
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
                    assessment_weights: weights.get(&assignment.id).cloned().unwrap_or_default(),
                    assessed_items: assessed.get(&assignment.id).cloned().unwrap_or_default(),
                },
            },
        });
    }
    Ok(out)
}

pub(crate) async fn find_live_scores_batch(
    pool: &PgPool,
    academic: &dyn AcademicLookupPort,
    enrollment_ids: &[Uuid],
) -> Result<Vec<ReportCardScoreRow>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, LiveScoreRow>(
        "SELECT ss.id, ss.enrollment_id, ss.assessment_item_id, ss.score AS raw_score, \
         ss.adjusted_score, ss.note, ai.teaching_assignment_id, ai.name AS item_name, \
         ai.type AS item_type, ai.weight AS item_weight, ai.max_score AS item_max_score, \
         ai.is_final_override, ai.material \
         FROM student_scores ss \
         INNER JOIN assessment_items ai ON ai.id = ss.assessment_item_id \
         WHERE ss.enrollment_id = ANY($1) AND ss.deleted_at IS NULL AND ai.deleted_at IS NULL \
         ORDER BY ai.teaching_assignment_id ASC, ai.name ASC, ss.id ASC",
    )
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let mut seen = HashSet::new();
    let ta_ids: Vec<Uuid> = rows
        .iter()
        .map(|row| row.teaching_assignment_id)
        .filter(|id| seen.insert(*id))
        .collect();
    let (assignments, weights, assessed) = tokio::try_join!(
        academic.list_teaching_assignments(&ta_ids),
        load_weights_map(pool, &ta_ids),
        load_assessed_items_map(pool, &ta_ids),
    )?;
    assemble_live_rows(rows, &assignments, &weights, &assessed)
}
