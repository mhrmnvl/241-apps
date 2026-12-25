pub(super) mod commands;
pub(super) mod queries;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::reference_data::SemesterTypeCode;

use super::domain::{
    SemesterAcademicYearRefDto, SemesterContextDto, SemesterDto, SemesterSummaryDto,
    SemesterTypeRefDto,
};

const ACTIVE_PERIOD_LOCK_KEY: &str = "academic_active_period";

pub(super) const SEMESTER_DETAIL_SELECT: &str = "SELECT s.id,
            s.academic_year_id,
            ay.name AS academic_year_name,
            s.type_id,
            st.code AS type_code,
            st.name AS type_name,
            st.sequence AS type_sequence,
            s.is_active,
            s.start_date,
            s.end_date
     FROM semesters s
     JOIN academic_years ay ON ay.id = s.academic_year_id
     JOIN semester_types st ON st.id = s.type_id";

pub(super) async fn acquire_active_period_lock(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<(), AppError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(ACTIVE_PERIOD_LOCK_KEY)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(super) async fn fetch_detail_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<SemesterDto, AppError> {
    let sql = format!("{SEMESTER_DETAIL_SELECT} WHERE s.id = $1 AND s.deleted_at IS NULL");
    let row: Option<SemesterDetailRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?;
    let row = row.ok_or_else(|| AppError::not_found("SEMESTER_NOT_FOUND"))?;
    Ok(SemesterDto::from(row))
}

#[derive(FromRow)]
pub(super) struct SemesterDetailRow {
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub academic_year_name: String,
    pub type_id: Uuid,
    pub type_code: SemesterTypeCode,
    pub type_name: String,
    pub type_sequence: i32,
    pub is_active: bool,
    pub start_date: Option<jiff_sqlx::Date>,
    pub end_date: Option<jiff_sqlx::Date>,
}

impl From<SemesterDetailRow> for SemesterDto {
    fn from(row: SemesterDetailRow) -> Self {
        Self {
            id: row.id,
            academic_year_id: row.academic_year_id,
            type_id: row.type_id,
            semester_type: SemesterTypeRefDto {
                id: row.type_id,
                code: row.type_code,
                name: row.type_name,
                sequence: row.type_sequence,
            },
            is_active: row.is_active,
            academic_year: SemesterAcademicYearRefDto {
                id: row.academic_year_id,
                name: row.academic_year_name,
            },
            start_date: row.start_date.map(jiff_sqlx::Date::to_jiff),
            end_date: row.end_date.map(jiff_sqlx::Date::to_jiff),
            count: None,
        }
    }
}

impl From<SemesterDetailRow> for SemesterContextDto {
    fn from(row: SemesterDetailRow) -> Self {
        Self {
            id: row.id,
            academic_year_id: row.academic_year_id,
            academic_year_name: row.academic_year_name,
            type_id: row.type_id,
            type_code: row.type_code,
            type_name: row.type_name,
            is_active: row.is_active,
            start_date: row.start_date.map(jiff_sqlx::Date::to_jiff),
            end_date: row.end_date.map(jiff_sqlx::Date::to_jiff),
            sequence: row.type_sequence,
        }
    }
}

impl From<SemesterDetailRow> for SemesterSummaryDto {
    fn from(row: SemesterDetailRow) -> Self {
        Self {
            id: row.id,
            type_code: row.type_code,
            type_name: row.type_name,
            academic_year_name: row.academic_year_name,
        }
    }
}

#[derive(FromRow)]
pub(super) struct SemesterCountRow {
    pub semester_id: Uuid,
    pub count: i64,
}

pub(crate) async fn find_first_local_dependent(
    pool: &PgPool,
    semester_id: Uuid,
) -> Result<Option<&'static str>, AppError> {
    let checks = [
        (
            "TEACHING_ASSIGNMENTS",
            "SELECT EXISTS (SELECT 1 FROM teaching_assignments WHERE semester_id = $1 AND deleted_at IS NULL)",
        ),
        (
            "HOMEROOM_TEACHERS",
            "SELECT EXISTS (SELECT 1 FROM classroom_supervisors WHERE semester_id = $1 AND deleted_at IS NULL)",
        ),
        (
            "CLASSROOM_STRUCTURES",
            "SELECT EXISTS (SELECT 1 FROM classroom_structures WHERE semester_id = $1 AND deleted_at IS NULL)",
        ),
        (
            "CALENDAR_ENTRIES",
            "SELECT EXISTS (SELECT 1 FROM academic_calendars WHERE semester_id = $1 AND deleted_at IS NULL)",
        ),
    ];
    for (label, sql) in checks {
        let exists: bool = sqlx::query_scalar(sql)
            .bind(semester_id)
            .fetch_one(pool)
            .await?;
        if exists {
            return Ok(Some(label));
        }
    }
    Ok(None)
}
