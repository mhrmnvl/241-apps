use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::sql::contains_pattern;
use sqlx::PgPool;
use uuid::Uuid;

use super::queries_rows::{DocTypeSummaryDbRow, InternalAppDbRow};
use crate::modules::applications::domain::dto_summary::InternalApplicationDto;
use crate::modules::document_types::DocumentTypeSummaryDto;
use crate::shared::enums::AdmissionStatus;

pub(in crate::modules::applications) async fn count_duplicate_nik(
    pool: &PgPool,
    nik: &str,
    exclude_id: Uuid,
) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM admission_applications \
         WHERE nik = $1 AND id <> $2 AND deleted_at IS NULL",
    )
    .bind(nik)
    .bind(exclude_id)
    .fetch_one(pool)
    .await?;
    Ok(count)
}

pub(in crate::modules::applications) async fn list_document_types_for_application(
    pool: &PgPool,
    application_id: Uuid,
) -> Result<Vec<DocumentTypeSummaryDto>, AppError> {
    let rows: Vec<DocTypeSummaryDbRow> = sqlx::query_as(
        "SELECT dt.id, dt.code, dt.name, dt.is_required, dt.requirement, dt.late_due_months, dt.sort_order, dt.is_active \
         FROM admission_document_types dt \
         WHERE dt.is_active = true \
            OR EXISTS (SELECT 1 FROM admission_documents d WHERE d.document_type_id = dt.id AND d.application_id = $1) \
         ORDER BY dt.sort_order ASC, dt.id ASC",
    )
    .bind(application_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(DocumentTypeSummaryDto::try_from)
        .collect()
}

const INTERNAL_APPLICATIONS: &str = "FROM admission_applications a \
     JOIN admission_waves w ON w.id = a.wave_id \
     WHERE a.deleted_at IS NULL \
       AND ($1::text IS NULL OR a.status = $1) \
       AND ($2::uuid IS NULL OR a.wave_id = $2) \
       AND ($3::text IS NULL OR a.full_name ILIKE $3 ESCAPE '\\' OR a.registration_number ILIKE $3 ESCAPE '\\' OR a.email ILIKE $3 ESCAPE '\\')";

pub async fn find_internal_applications(
    pool: &PgPool,
    search: Option<&str>,
    status: Option<AdmissionStatus>,
    wave_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<(Vec<InternalApplicationDto>, i64), AppError> {
    let pattern = contains_pattern(search);
    let status_str = status.map(AdmissionStatus::as_str);
    let count = format!("SELECT count(*) {INTERNAL_APPLICATIONS}");
    let total = sqlx::query_scalar(sqlx::AssertSqlSafe(count))
        .bind(status_str)
        .bind(wave_id)
        .bind(pattern.as_deref())
        .fetch_one(pool)
        .await?;
    let select = format!(
        "SELECT a.id, a.user_id, a.registration_number, a.full_name, a.status, a.wave_id, \
                w.name AS wave_name, a.target_grade_id {INTERNAL_APPLICATIONS} \
         ORDER BY a.created_at DESC, a.id ASC LIMIT $4 OFFSET $5"
    );
    let rows: Vec<InternalAppDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(select))
        .bind(status_str)
        .bind(wave_id)
        .bind(pattern.as_deref())
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .into_iter()
        .map(InternalApplicationDto::try_from)
        .collect::<Result<_, _>>()?;
    Ok((items, total))
}

pub async fn find_internal_applications_by_users(
    pool: &PgPool,
    user_ids: &[Uuid],
) -> Result<Vec<InternalApplicationDto>, AppError> {
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<InternalAppDbRow> = sqlx::query_as(
        "SELECT a.id, a.user_id, a.registration_number, a.full_name, a.status, a.wave_id, \
                w.name AS wave_name, a.target_grade_id \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         WHERE a.user_id = ANY($1) AND a.deleted_at IS NULL \
         ORDER BY a.created_at DESC, a.id ASC",
    )
    .bind(user_ids)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(InternalApplicationDto::try_from)
        .collect()
}
