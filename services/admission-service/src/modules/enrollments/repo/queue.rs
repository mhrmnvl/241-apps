use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::EnrollmentYearLock;
use crate::modules::enrollments::domain::dto::{
    EnrollmentCountsDto, EnrollmentRowDto, EnrollmentTab,
};
use crate::modules::enrollments::domain::nis_policy::compare_by_name;
use crate::shared::enums::{AdmissionStatus, AdmissionType};
use crate::shared::response::search_like_pattern;

#[derive(Debug, FromRow)]
struct OrderingRow {
    id: Uuid,
    full_name: String,
    registration_number: String,
}

#[derive(Debug, FromRow)]
struct QueueDetailDbRow {
    application_id: Uuid,
    registration_number: String,
    applicant_name: String,
    wave_name: String,
    academic_year_id: Uuid,
    status: String,
    admission_type: Option<String>,
    target_grade_level: Option<i32>,
    nis: Option<String>,
    nisn: Option<String>,
    enrolled_student_id: Option<Uuid>,
}

const fn tab_status(tab: EnrollmentTab) -> &'static str {
    match tab {
        EnrollmentTab::Ready => "ACCEPTED",
        EnrollmentTab::Held => "ENROLLING",
        EnrollmentTab::Done => "ENROLLED",
    }
}

async fn count_tabs(
    pool: &PgPool,
    wave_id: Option<Uuid>,
    pattern: Option<&str>,
) -> Result<EnrollmentCountsDto, AppError> {
    let (ready, held, done): (i64, i64, i64) = sqlx::query_as(
        "SELECT \
            COUNT(*) FILTER (WHERE a.status = 'ACCEPTED')::bigint, \
            COUNT(*) FILTER (WHERE a.status = 'ENROLLING')::bigint, \
            COUNT(*) FILTER (WHERE a.status = 'ENROLLED')::bigint \
         FROM admission_applications a \
         WHERE a.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR a.wave_id = $1) \
           AND ($2::text IS NULL OR a.full_name ILIKE $2 ESCAPE '\\' OR a.registration_number ILIKE $2 ESCAPE '\\')",
    )
    .bind(wave_id)
    .bind(pattern)
    .fetch_one(pool)
    .await?;
    Ok(EnrollmentCountsDto { ready, held, done })
}

async fn find_enrollment_years(pool: &PgPool) -> Result<Vec<EnrollmentYearLock>, AppError> {
    let rows: Vec<(Uuid, Option<jiff_sqlx::Timestamp>)> = sqlx::query_as(
        "SELECT DISTINCT w.academic_year_id, l.locked_at \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         LEFT JOIN admission_nis_locks l ON l.academic_year_id = w.academic_year_id \
         WHERE a.deleted_at IS NULL AND a.status IN ('ACCEPTED', 'ENROLLING', 'ENROLLED') \
         ORDER BY w.academic_year_id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(academic_year_id, locked_at)| EnrollmentYearLock {
            academic_year_id,
            locked_at: locked_at.map(jiff_sqlx::Timestamp::to_jiff),
        })
        .collect())
}

fn map_queue_row(r: QueueDetailDbRow) -> Result<EnrollmentRowDto, AppError> {
    let status = r
        .status
        .parse::<AdmissionStatus>()
        .map_err(|e| AppError::internal(e.to_string()))?;
    let admission_type = r
        .admission_type
        .map(|s| {
            s.parse::<AdmissionType>()
                .map_err(|e| AppError::internal(e.to_string()))
        })
        .transpose()?;
    Ok(EnrollmentRowDto {
        application_id: r.application_id,
        registration_number: r.registration_number,
        applicant_name: r.applicant_name,
        wave_name: r.wave_name,
        academic_year_id: r.academic_year_id,
        status,
        admission_type,
        target_grade_level: r.target_grade_level,
        nis: r.nis,
        nisn: r.nisn,
        enrolled_student_id: r.enrolled_student_id,
    })
}

async fn load_ordered_page(
    pool: &PgPool,
    page_ids: &[Uuid],
) -> Result<Vec<EnrollmentRowDto>, AppError> {
    if page_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<QueueDetailDbRow> = sqlx::query_as(
        "SELECT a.id AS application_id, a.registration_number, a.full_name AS applicant_name, \
                w.name AS wave_name, w.academic_year_id, a.status, a.admission_type, \
                a.target_grade_level, a.nis, a.nisn, a.enrolled_student_id \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         WHERE a.id = ANY($1)",
    )
    .bind(page_ids)
    .fetch_all(pool)
    .await?;
    let mut by_id = HashMap::with_capacity(rows.len());
    for row in rows {
        let dto = map_queue_row(row)?;
        by_id.insert(dto.application_id, dto);
    }
    Ok(page_ids.iter().filter_map(|id| by_id.remove(id)).collect())
}

async fn load_ordered_ids(
    pool: &PgPool,
    tab: EnrollmentTab,
    wave_id: Option<Uuid>,
    pattern: Option<&str>,
) -> Result<Vec<Uuid>, AppError> {
    let mut ordering: Vec<OrderingRow> = sqlx::query_as(
        "SELECT a.id, a.full_name, a.registration_number \
         FROM admission_applications a \
         WHERE a.deleted_at IS NULL \
           AND a.status = $1 \
           AND ($2::uuid IS NULL OR a.wave_id = $2) \
           AND ($3::text IS NULL OR a.full_name ILIKE $3 ESCAPE '\\' OR a.registration_number ILIKE $3 ESCAPE '\\')",
    )
    .bind(tab_status(tab))
    .bind(wave_id)
    .bind(pattern)
    .fetch_all(pool)
    .await?;
    ordering.sort_by(|a, b| {
        compare_by_name(
            &a.full_name,
            &a.registration_number,
            &b.full_name,
            &b.registration_number,
        )
        .then_with(|| a.id.cmp(&b.id))
    });
    Ok(ordering.into_iter().map(|r| r.id).collect())
}

pub(in crate::modules::enrollments) async fn find_queue(
    pool: &PgPool,
    tab: EnrollmentTab,
    search: Option<&str>,
    wave_id: Option<Uuid>,
    page: i64,
    limit: i64,
) -> Result<
    (
        Vec<EnrollmentRowDto>,
        i64,
        EnrollmentCountsDto,
        Vec<EnrollmentYearLock>,
    ),
    AppError,
> {
    let pattern = search_like_pattern(search);
    let counts = count_tabs(pool, wave_id, pattern.as_deref()).await?;
    let years = find_enrollment_years(pool).await?;
    let ordered_ids = load_ordered_ids(pool, tab, wave_id, pattern.as_deref()).await?;
    let total = i64::try_from(ordered_ids.len()).unwrap_or(i64::MAX);
    let start = usize::try_from((page - 1).saturating_mul(limit)).unwrap_or(0);
    let take = usize::try_from(limit).unwrap_or(0);
    let page_ids: Vec<Uuid> = ordered_ids.into_iter().skip(start).take(take).collect();
    let records = load_ordered_page(pool, &page_ids).await?;
    Ok((records, total, counts, years))
}
