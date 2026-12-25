use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain_reports::{RecapCountInput, TrendCountInput};
use crate::shared::attendance_days::attendance_days;
use crate::shared::types::AttendanceStatus;

#[derive(sqlx::FromRow)]
struct RecapDbRow {
    enrollment_id: Uuid,
    status: String,
    cnt: i64,
}

#[derive(sqlx::FromRow)]
struct TrendDbRow {
    year: i32,
    month: i32,
    status: String,
    cnt: i64,
}

pub(crate) async fn find_recap_counts(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
    date_range: Option<(Date, Date)>,
) -> Result<Vec<RecapCountInput>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = match date_range {
        Some((start, end)) => {
            sqlx::query_as::<_, RecapDbRow>(concat!(
                "SELECT enrollment_id, status, COUNT(*) AS cnt FROM ",
                attendance_days!(),
                "WHERE enrollment_id = ANY($1) AND date >= $2 AND date <= $3 \
                 GROUP BY enrollment_id, status \
                 ORDER BY enrollment_id ASC"
            ))
            .bind(enrollment_ids)
            .bind(jiff_sqlx::Date::from(start))
            .bind(jiff_sqlx::Date::from(end))
            .fetch_all(pool)
            .await?
        }
        None => {
            sqlx::query_as::<_, RecapDbRow>(concat!(
                "SELECT enrollment_id, status, COUNT(*) AS cnt FROM ",
                attendance_days!(),
                "WHERE enrollment_id = ANY($1) \
                 GROUP BY enrollment_id, status \
                 ORDER BY enrollment_id ASC"
            ))
            .bind(enrollment_ids)
            .fetch_all(pool)
            .await?
        }
    };
    rows.into_iter()
        .map(|row| {
            Ok(RecapCountInput {
                enrollment_id: row.enrollment_id,
                status: AttendanceStatus::from_db(&row.status)?,
                count: row.cnt,
            })
        })
        .collect()
}

pub(crate) async fn find_trend_counts(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
) -> Result<Vec<TrendCountInput>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, TrendDbRow>(concat!(
        "SELECT EXTRACT(YEAR FROM date)::int AS year, \
                EXTRACT(MONTH FROM date)::int AS month, \
                status, \
                COUNT(*) AS cnt \
         FROM ",
        attendance_days!(),
        "WHERE enrollment_id = ANY($1) \
         GROUP BY 1, 2, 3 \
         ORDER BY 1 ASC, 2 ASC"
    ))
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| {
            Ok(TrendCountInput {
                year: row.year,
                month: row.month,
                status: AttendanceStatus::from_db(&row.status)?,
                count: row.cnt,
            })
        })
        .collect()
}
