use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::domain::{AcademicSettingDto, AcademicSettingSummaryDto, UpdateAcademicSettingInput};

#[derive(FromRow)]
struct AcademicSettingRow {
    id: Uuid,
    weekly_holidays: Vec<i32>,
    default_passing_score: i32,
    school_name: Option<String>,
    school_address: Option<String>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl From<AcademicSettingRow> for AcademicSettingDto {
    fn from(row: AcademicSettingRow) -> Self {
        Self {
            id: row.id,
            weekly_holidays: row.weekly_holidays,
            default_passing_score: row.default_passing_score,
            school_name: row.school_name,
            school_address: row.school_address,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

impl From<AcademicSettingRow> for AcademicSettingSummaryDto {
    fn from(row: AcademicSettingRow) -> Self {
        Self {
            default_passing_score: row.default_passing_score,
            weekly_holidays: row.weekly_holidays,
            school_name: row.school_name,
            school_address: row.school_address,
        }
    }
}

const COLUMNS: &str = "id, weekly_holidays, default_passing_score, school_name, school_address, created_at, updated_at";

pub(super) async fn find_singleton(pool: &PgPool) -> Result<Option<AcademicSettingDto>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM academic_settings WHERE singleton = true LIMIT 1");
    let row: Option<AcademicSettingRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_optional(pool)
        .await?;
    Ok(row.map(AcademicSettingDto::from))
}

pub(super) async fn find_summary(
    pool: &PgPool,
) -> Result<Option<AcademicSettingSummaryDto>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM academic_settings WHERE singleton = true LIMIT 1");
    let row: Option<AcademicSettingRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_optional(pool)
        .await?;
    Ok(row.map(AcademicSettingSummaryDto::from))
}

pub(super) async fn update_singleton(
    pool: &PgPool,
    input: &UpdateAcademicSettingInput,
) -> Result<AcademicSettingDto, AppError> {
    let sql = format!(
        "UPDATE academic_settings
         SET weekly_holidays = COALESCE($1, weekly_holidays),
             default_passing_score = COALESCE($2, default_passing_score),
             school_name = CASE WHEN $3 THEN $4 ELSE school_name END,
             school_address = CASE WHEN $5 THEN $6 ELSE school_address END,
             updated_at = now()
         WHERE singleton = true
         RETURNING {COLUMNS}"
    );
    let row: Option<AcademicSettingRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&input.weekly_holidays)
        .bind(input.default_passing_score)
        .bind(input.school_name.is_changed())
        .bind(input.school_name.value())
        .bind(input.school_address.is_changed())
        .bind(input.school_address.value())
        .fetch_optional(pool)
        .await?;
    let row = row.ok_or_else(|| AppError::not_found("Pengaturan akademik tidak ditemukan"))?;
    Ok(AcademicSettingDto::from(row))
}
