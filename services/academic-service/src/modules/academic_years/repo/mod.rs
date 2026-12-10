pub(super) mod commands;
pub(super) mod lifecycle;
pub(super) mod queries;

use platform_core::error::AppError;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{AcademicYearDto, AcademicYearSummaryDto};

const ACTIVE_PERIOD_LOCK_KEY: &str = "academic_active_period";

pub(super) async fn acquire_active_period_lock(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(ACTIVE_PERIOD_LOCK_KEY)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

#[derive(FromRow)]
pub(super) struct AcademicYearRow {
    pub id: Uuid,
    pub name: String,
    pub start_year: i32,
    pub is_active: bool,
}

impl From<AcademicYearRow> for AcademicYearDto {
    fn from(row: AcademicYearRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            start_year: row.start_year,
            is_active: row.is_active,
        }
    }
}

#[derive(FromRow)]
pub(super) struct AcademicYearSummaryRow {
    pub id: Uuid,
    pub name: String,
}

impl From<AcademicYearSummaryRow> for AcademicYearSummaryDto {
    fn from(row: AcademicYearSummaryRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
        }
    }
}
