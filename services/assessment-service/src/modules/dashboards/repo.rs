use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::dtos::InstitutionExamScoresDto;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct LatestScoreRow {
    pub id: Uuid,
    pub score: Option<f64>,
    pub adjusted_score: Option<f64>,
    pub assessment_name: String,
    pub max_score: f64,
    pub teaching_assignment_id: Uuid,
}

#[derive(Debug, Clone, Copy, sqlx::FromRow)]
pub(crate) struct PublishedReportCardRow {
    pub id: Uuid,
    pub enrollment_id: Uuid,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct EmployeeItemCountRow {
    pub id: Uuid,
    pub name: String,
    pub teaching_assignment_id: Uuid,
    pub graded_count: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
struct StatusCountRow {
    status: String,
    total: i64,
}

#[derive(Debug, Clone, Copy, sqlx::FromRow)]
struct ActiveItemFilledRow {
    teaching_assignment_id: Uuid,
    filled_count: i64,
}

#[derive(Debug, Clone, Copy, sqlx::FromRow)]
struct ReportCardCountsRow {
    published: i64,
    unpublished: i64,
}

pub(crate) async fn summarize_attendance(
    pool: &PgPool,
    enrollment_id: Uuid,
) -> Result<Vec<(String, i64)>, AppError> {
    let rows = sqlx::query_as::<_, StatusCountRow>(
        "SELECT status, COUNT(*)::bigint AS total \
         FROM attendances \
         WHERE enrollment_id = $1 AND deleted_at IS NULL \
         GROUP BY status",
    )
    .bind(enrollment_id)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|r| (r.status, r.total)).collect())
}

pub(crate) async fn find_latest_scores(
    pool: &PgPool,
    enrollment_id: Uuid,
    limit: i64,
) -> Result<Vec<LatestScoreRow>, AppError> {
    let rows = sqlx::query_as::<_, LatestScoreRow>(
        "SELECT s.id, s.score, s.adjusted_score, \
                i.name AS assessment_name, i.max_score, i.teaching_assignment_id \
         FROM student_scores s \
         INNER JOIN assessment_items i ON i.id = s.assessment_item_id \
         WHERE s.enrollment_id = $1 \
           AND s.deleted_at IS NULL \
           AND i.deleted_at IS NULL \
           AND (s.score IS NOT NULL OR s.adjusted_score IS NOT NULL) \
         ORDER BY s.updated_at DESC, s.id ASC \
         LIMIT $2",
    )
    .bind(enrollment_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn find_latest_published_report_card(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
) -> Result<Option<PublishedReportCardRow>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(None);
    }
    let row = sqlx::query_as::<_, PublishedReportCardRow>(
        "SELECT id, enrollment_id \
         FROM report_cards \
         WHERE is_published = TRUE \
           AND deleted_at IS NULL \
           AND enrollment_id = ANY($1) \
         ORDER BY updated_at DESC, id ASC \
         LIMIT 1",
    )
    .bind(enrollment_ids)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub(crate) async fn list_employee_item_counts(
    pool: &PgPool,
    assignment_ids: &[Uuid],
) -> Result<Vec<EmployeeItemCountRow>, AppError> {
    if assignment_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, EmployeeItemCountRow>(
        "SELECT i.id, i.name, i.teaching_assignment_id, \
                COUNT(s.id)::bigint AS graded_count \
         FROM assessment_items i \
         LEFT JOIN student_scores s \
             ON s.assessment_item_id = i.id \
             AND s.deleted_at IS NULL \
             AND (s.score IS NOT NULL OR s.adjusted_score IS NOT NULL) \
         WHERE i.deleted_at IS NULL \
           AND i.teaching_assignment_id = ANY($1) \
         GROUP BY i.id, i.name, i.teaching_assignment_id \
         ORDER BY i.name ASC, i.id ASC",
    )
    .bind(assignment_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub(crate) async fn list_active_item_filled_counts(
    pool: &PgPool,
) -> Result<Vec<(Uuid, i64)>, AppError> {
    let rows = sqlx::query_as::<_, ActiveItemFilledRow>(
        "SELECT i.teaching_assignment_id, \
                COUNT(s.id)::bigint AS filled_count \
         FROM assessment_items i \
         LEFT JOIN student_scores s \
             ON s.assessment_item_id = i.id \
             AND s.deleted_at IS NULL \
             AND (s.score IS NOT NULL OR s.adjusted_score IS NOT NULL) \
         WHERE i.deleted_at IS NULL \
         GROUP BY i.id, i.teaching_assignment_id",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| (r.teaching_assignment_id, r.filled_count))
        .collect())
}

pub(crate) async fn count_attendance_distinct_on(
    pool: &PgPool,
    date: Date,
) -> Result<Vec<(String, i64)>, AppError> {
    let rows = sqlx::query_as::<_, StatusCountRow>(
        "SELECT status, COUNT(DISTINCT enrollment_id)::bigint AS total \
         FROM attendances \
         WHERE date = $1 AND deleted_at IS NULL \
         GROUP BY status",
    )
    .bind(jiff_sqlx::Date::from(date))
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|r| (r.status, r.total)).collect())
}

pub(crate) async fn count_report_cards(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
) -> Result<InstitutionExamScoresDto, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(InstitutionExamScoresDto::default());
    }
    let row = sqlx::query_as::<_, ReportCardCountsRow>(
        "SELECT COUNT(*) FILTER (WHERE is_published = TRUE)::bigint AS published, \
                COUNT(*) FILTER (WHERE is_published = FALSE)::bigint AS unpublished \
         FROM report_cards \
         WHERE deleted_at IS NULL \
           AND enrollment_id = ANY($1)",
    )
    .bind(enrollment_ids)
    .fetch_one(pool)
    .await?;
    Ok(InstitutionExamScoresDto {
        published: row.published,
        unpublished: row.unpublished,
    })
}

pub(crate) async fn count_submitted_assignments(
    pool: &PgPool,
    assignment_ids: &[Uuid],
) -> Result<i64, AppError> {
    if assignment_ids.is_empty() {
        return Ok(0);
    }
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT teaching_assignment_id)::bigint \
         FROM score_submissions WHERE teaching_assignment_id = ANY($1)",
    )
    .bind(assignment_ids)
    .fetch_one(pool)
    .await?;
    Ok(count)
}
