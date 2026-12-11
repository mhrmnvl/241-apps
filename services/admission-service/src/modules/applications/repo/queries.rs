use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::queries_rows::AppSummaryDbRow;
use crate::modules::applications::domain::dto::WaveStatsDto;
use crate::modules::applications::domain::dto_summary::ApplicationSummaryDto;
use crate::modules::waves::count_filled_by_wave;
use crate::shared::enums::AdmissionStatus;
use crate::shared::http_utils::escape_like;

#[derive(Debug, FromRow)]
struct StatsWaveDbRow {
    id: Uuid,
    name: String,
    code: String,
    quota: i32,
    accepted: i64,
}

const SUMMARY_SELECT: &str = "\
    SELECT a.id, a.user_id, a.wave_id, a.registration_number, a.status, a.full_name, \
           a.nickname, a.gender, a.birth_place, a.birth_date, a.nik, a.nisn, a.religion_id, \
           a.phone, a.email, a.child_order, a.sibling_count, a.street, a.rt, a.rw, \
           a.village, a.district, a.city, a.province, a.postal_code, \
           a.previous_school_name, a.previous_school_npsn, a.previous_school_address, \
           a.graduation_year, a.submitted_at, a.revision_note, a.verified_by_id, a.verified_at, \
           a.decided_by_id, a.decided_at, a.decision_note, a.enrolled_student_id, \
           a.enrolled_at, a.created_at, a.updated_at, \
           w.name AS wave_name, w.code AS wave_code, p.status AS payment_status, \
           (SELECT COUNT(*)::bigint FROM admission_documents d WHERE d.application_id = a.id) AS doc_count \
    FROM admission_applications a \
    JOIN admission_waves w ON w.id = a.wave_id \
    LEFT JOIN admission_payments p ON p.application_id = a.id";

pub(super) fn search_pattern(search: Option<&str>) -> Option<String> {
    search
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", escape_like(s)))
}

pub(in crate::modules::applications) async fn get_status_counts(
    pool: &PgPool,
    wave_id: Option<Uuid>,
    academic_year_id: Option<Uuid>,
) -> Result<Vec<(String, i64)>, AppError> {
    let rows = sqlx::query_as(
        "SELECT a.status, COUNT(*)::bigint \
         FROM admission_applications a \
         JOIN admission_waves w ON w.id = a.wave_id \
         WHERE a.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR a.wave_id = $1) \
           AND ($2::uuid IS NULL OR w.academic_year_id = $2) \
         GROUP BY a.status",
    )
    .bind(wave_id)
    .bind(academic_year_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

#[expect(
    clippy::cast_precision_loss,
    reason = "quota fill rate ratio is finite application count over wave quota"
)]
fn to_wave_stats(row: StatsWaveDbRow, filled: i64) -> WaveStatsDto {
    let quota_fill_rate = if row.quota > 0 {
        filled as f64 / f64::from(row.quota)
    } else {
        0.0
    };
    WaveStatsDto {
        id: row.id,
        name: row.name,
        code: row.code,
        quota: row.quota,
        accepted: row.accepted,
        filled,
        quota_fill_rate,
    }
}

pub(in crate::modules::applications) async fn get_stats_waves(
    pool: &PgPool,
    wave_id: Option<Uuid>,
    academic_year_id: Option<Uuid>,
) -> Result<Vec<WaveStatsDto>, AppError> {
    let waves: Vec<StatsWaveDbRow> = sqlx::query_as(
        "SELECT w.id, w.name, w.code, w.quota, \
            (SELECT COUNT(*)::bigint FROM admission_applications a \
             WHERE a.wave_id = w.id AND a.deleted_at IS NULL \
               AND a.status IN ('ACCEPTED', 'ENROLLED')) AS accepted \
         FROM admission_waves w \
         WHERE w.deleted_at IS NULL \
           AND ($1::uuid IS NULL OR w.id = $1) \
           AND ($2::uuid IS NULL OR w.academic_year_id = $2) \
         ORDER BY w.start_date DESC, w.id ASC",
    )
    .bind(wave_id)
    .bind(academic_year_id)
    .fetch_all(pool)
    .await?;
    let ids: Vec<Uuid> = waves.iter().map(|w| w.id).collect();
    let filled_map = count_filled_by_wave(pool, &ids).await?;
    Ok(waves
        .into_iter()
        .map(|w| {
            let filled = filled_map.get(&w.id).copied().unwrap_or(0);
            to_wave_stats(w, filled)
        })
        .collect())
}

pub(in crate::modules::applications) async fn list_applications(
    pool: &PgPool,
    search: Option<&str>,
    status: Option<AdmissionStatus>,
    wave_id: Option<Uuid>,
    limit: i64,
    offset: i64,
) -> Result<(Vec<ApplicationSummaryDto>, i64), AppError> {
    let pattern = search_pattern(search);
    let status_str = status.map(AdmissionStatus::as_str);
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM admission_applications a \
         WHERE a.deleted_at IS NULL \
           AND ($1::text IS NULL OR a.status = $1) \
           AND ($2::uuid IS NULL OR a.wave_id = $2) \
           AND ($3::text IS NULL OR a.full_name ILIKE $3 ESCAPE '\\' OR a.registration_number ILIKE $3 ESCAPE '\\' OR a.email ILIKE $3 ESCAPE '\\')",
    )
    .bind(status_str)
    .bind(wave_id)
    .bind(pattern.as_deref())
    .fetch_one(pool)
    .await?;

    let sql = format!(
        "{SUMMARY_SELECT} \
         WHERE a.deleted_at IS NULL \
           AND ($1::text IS NULL OR a.status = $1) \
           AND ($2::uuid IS NULL OR a.wave_id = $2) \
           AND ($3::text IS NULL OR a.full_name ILIKE $3 ESCAPE '\\' OR a.registration_number ILIKE $3 ESCAPE '\\' OR a.email ILIKE $3 ESCAPE '\\') \
         ORDER BY a.created_at DESC, a.id ASC \
         LIMIT $4 OFFSET $5"
    );
    let rows: Vec<AppSummaryDbRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(status_str)
        .bind(wave_id)
        .bind(pattern.as_deref())
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .into_iter()
        .map(ApplicationSummaryDto::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}
