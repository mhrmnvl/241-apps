use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use sqlx::types::Json;
use utoipa::ToSchema;
use uuid::Uuid;

use super::grading_query_live::{
    build_live_report_card_rows, load_assessed_items_map, load_live_score_rows, load_weights_map,
    rehydrate_submission_item_names,
};
use crate::platform::academic_lookup::{AcademicLookupPort, PassingScoreQuery};
use crate::shared::grading::ReportCardScoreRow;
use crate::shared::submission_rows::{
    ScoreSubmissionRecord, SubmissionWeight, SubmittedScoreRow, to_report_card_rows,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AttendanceStatusCounts {
    pub sick: i64,
    pub excused: i64,
    pub absent: i64,
}

#[derive(sqlx::FromRow)]
struct SubmissionDbRow {
    id: Uuid,
    teaching_assignment_id: Uuid,
    submitted_by_id: Option<Uuid>,
    submitted_at: jiff_sqlx::Timestamp,
    weights: Json<Vec<SubmissionWeight>>,
    rows: Json<Vec<SubmittedScoreRow>>,
}

#[derive(sqlx::FromRow)]
struct AttendanceCountsDbRow {
    sick: i64,
    excused: i64,
    absent: i64,
}

pub async fn find_latest_submissions(
    pool: &PgPool,
    assignment_ids: &[Uuid],
) -> Result<HashMap<Uuid, ScoreSubmissionRecord>, AppError> {
    if assignment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, SubmissionDbRow>(
        "SELECT DISTINCT ON (teaching_assignment_id) \
         id, teaching_assignment_id, submitted_by_id, submitted_at, weights, rows \
         FROM score_submissions \
         WHERE teaching_assignment_id = ANY($1) \
         ORDER BY teaching_assignment_id, submitted_at DESC, id DESC",
    )
    .bind(assignment_ids)
    .fetch_all(pool)
    .await?;
    let mut out = HashMap::with_capacity(rows.len());
    for row in rows {
        out.insert(
            row.teaching_assignment_id,
            ScoreSubmissionRecord {
                id: row.id,
                teaching_assignment_id: row.teaching_assignment_id,
                submitted_by_id: row.submitted_by_id,
                submitted_at: row.submitted_at.to_jiff(),
                weights: row.weights.0,
                rows: row.rows.0,
            },
        );
    }
    rehydrate_submission_item_names(pool, &mut out).await?;
    Ok(out)
}

pub async fn find_assignment_ids_for_enrollment(
    pool: &PgPool,
    enrollment_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    let needle = serde_json::json!([{ "enrollmentId": enrollment_id }]);
    let ids = sqlx::query_scalar::<_, Uuid>(
        "SELECT DISTINCT teaching_assignment_id \
         FROM score_submissions \
         WHERE rows @> $1::jsonb \
         ORDER BY teaching_assignment_id ASC",
    )
    .bind(Json(needle))
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

pub async fn find_submitted_scores_for_report_card(
    pool: &PgPool,
    academic: &dyn AcademicLookupPort,
    enrollment_id: Uuid,
) -> Result<Vec<ReportCardScoreRow>, AppError> {
    let ids = find_assignment_ids_for_enrollment(pool, enrollment_id).await?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let (latest, assignments) = tokio::try_join!(
        find_latest_submissions(pool, &ids),
        academic.list_teaching_assignments(&ids),
    )?;
    let mut out = Vec::new();
    for assignment in assignments {
        if let Some(submission) = latest.get(&assignment.id) {
            out.extend(to_report_card_rows(submission, enrollment_id, &assignment));
        }
    }
    Ok(out)
}

pub async fn find_live_scores_for_report_card(
    pool: &PgPool,
    academic: &dyn AcademicLookupPort,
    enrollment_id: Uuid,
) -> Result<Vec<ReportCardScoreRow>, AppError> {
    let rows = load_live_score_rows(pool, enrollment_id).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let mut seen = HashSet::new();
    let assignment_ids: Vec<Uuid> = rows
        .iter()
        .map(|row| row.teaching_assignment_id)
        .filter(|id| seen.insert(*id))
        .collect();
    let (assignments, weights, assessed) = tokio::try_join!(
        academic.list_teaching_assignments(&assignment_ids),
        load_weights_map(pool, &assignment_ids),
        load_assessed_items_map(pool, &assignment_ids),
    )?;
    build_live_report_card_rows(rows, &assignments, &weights, &assessed)
}

pub async fn get_attendance_status_counts(
    pool: &PgPool,
    enrollment_id: Uuid,
) -> Result<AttendanceStatusCounts, AppError> {
    let row = sqlx::query_as::<_, AttendanceCountsDbRow>(
        "SELECT \
         COUNT(*) FILTER (WHERE status = 'SICK') AS sick, \
         COUNT(*) FILTER (WHERE status = 'EXCUSED') AS excused, \
         COUNT(*) FILTER (WHERE status = 'ABSENT') AS absent \
         FROM attendances \
         WHERE enrollment_id = $1 AND deleted_at IS NULL",
    )
    .bind(enrollment_id)
    .fetch_one(pool)
    .await?;
    Ok(AttendanceStatusCounts {
        sick: row.sick,
        excused: row.excused,
        absent: row.absent,
    })
}

pub async fn resolve_passing_scores_for_rows(
    academic: &dyn AcademicLookupPort,
    rows: &[ReportCardScoreRow],
) -> Result<HashMap<(Uuid, Uuid, Uuid), i32>, AppError> {
    let mut seen = HashSet::new();
    let mut queries = Vec::new();
    for row in rows {
        let assignment = &row.assessment_item.teaching_assignment;
        if assignment.passing_score.is_some() {
            continue;
        }
        let key = (
            assignment.classroom.grade_id,
            assignment.classroom.academic_year_id,
            assignment.subject.id,
        );
        if seen.insert(key) {
            queries.push(PassingScoreQuery {
                grade_id: key.0,
                academic_year_id: key.1,
                subject_id: key.2,
            });
        }
    }
    if queries.is_empty() {
        return Ok(HashMap::new());
    }
    let resolved = academic.find_passing_scores(&queries).await?;
    Ok(resolved
        .into_iter()
        .map(|entry| {
            (
                (entry.grade_id, entry.academic_year_id, entry.subject_id),
                entry.passing_score,
            )
        })
        .collect())
}
