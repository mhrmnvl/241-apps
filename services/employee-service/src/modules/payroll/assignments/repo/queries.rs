use jiff::civil::Date;
use jiff_sqlx::ToSqlx;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use super::super::SalaryAssignmentComponentDto;
use crate::modules::payroll::domain::{AttendanceDriver, EffectiveAssignment, SalaryComponentType};

pub(in super::super) struct AssignmentRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    pub component_id: Uuid,
    pub amount: Option<i64>,
    pub rate: Option<i64>,
    pub effective_from: Date,
    pub effective_to: Option<Date>,
    pub created_by_id: Uuid,
    pub component: SalaryAssignmentComponentDto,
}

#[derive(FromRow)]
pub(super) struct AssignmentRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub component_id: Uuid,
    pub amount: Option<i64>,
    pub rate: Option<i64>,
    pub effective_from: jiff_sqlx::Date,
    pub effective_to: Option<jiff_sqlx::Date>,
    pub created_by_id: Uuid,
    pub component_code: String,
    pub component_name: String,
    pub component_type: String,
    pub component_driver: Option<String>,
}

#[derive(FromRow)]
struct EffectiveRow {
    user_id: Uuid,
    component_id: Uuid,
    component_code: String,
    component_name: String,
    component_type: String,
    component_driver: Option<String>,
    amount: Option<i64>,
    rate: Option<i64>,
    effective_from: jiff_sqlx::Date,
}

pub(super) fn parse_component_meta(
    comp_type: &str,
    driver: Option<&str>,
) -> Result<(SalaryComponentType, Option<AttendanceDriver>), AppError> {
    Ok((
        SalaryComponentType::parse_db(comp_type)?,
        driver.map(AttendanceDriver::parse_db).transpose()?,
    ))
}

impl TryFrom<AssignmentRow> for AssignmentRecord {
    type Error = AppError;

    fn try_from(row: AssignmentRow) -> Result<Self, Self::Error> {
        let (comp_type, driver) =
            parse_component_meta(&row.component_type, row.component_driver.as_deref())?;
        Ok(Self {
            id: row.id,
            user_id: row.user_id,
            component_id: row.component_id,
            amount: row.amount,
            rate: row.rate,
            effective_from: row.effective_from.to_jiff(),
            effective_to: row.effective_to.map(jiff_sqlx::Date::to_jiff),
            created_by_id: row.created_by_id,
            component: SalaryAssignmentComponentDto {
                id: row.component_id,
                code: row.component_code,
                name: row.component_name,
                comp_type,
                driver,
            },
        })
    }
}

impl TryFrom<EffectiveRow> for EffectiveAssignment {
    type Error = AppError;

    fn try_from(row: EffectiveRow) -> Result<Self, Self::Error> {
        let (component_type, driver) =
            parse_component_meta(&row.component_type, row.component_driver.as_deref())?;
        Ok(Self {
            user_id: row.user_id,
            component_id: row.component_id,
            component_code: row.component_code,
            component_name: row.component_name,
            component_type,
            driver,
            amount: row.amount,
            rate: row.rate,
            effective_from: row.effective_from.to_jiff(),
        })
    }
}

pub(in super::super) async fn list(
    pool: &PgPool,
    user_id: Option<Uuid>,
) -> Result<Vec<AssignmentRecord>, AppError> {
    let rows: Vec<AssignmentRow> = sqlx::query_as(
        "SELECT sa.id, sa.user_id, sa.component_id, sa.amount, sa.rate, \
                sa.effective_from, sa.effective_to, sa.created_by_id, \
                c.code AS component_code, c.name AS component_name, \
                c.type AS component_type, c.driver AS component_driver \
         FROM salary_assignments sa \
         JOIN salary_components c ON c.id = sa.component_id \
         WHERE sa.deleted_at IS NULL AND ($1::uuid IS NULL OR sa.user_id = $1) \
         ORDER BY sa.user_id ASC, sa.effective_from DESC, sa.id ASC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(AssignmentRecord::try_from).collect()
}

pub(in super::super) async fn find_effective_on(
    pool: &PgPool,
    user_ids: &[Uuid],
    on_date: Date,
) -> Result<Vec<EffectiveAssignment>, AppError> {
    if user_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<EffectiveRow> = sqlx::query_as(
        "SELECT DISTINCT ON (sa.user_id, sa.component_id) \
                sa.user_id, sa.component_id, \
                c.code AS component_code, c.name AS component_name, \
                c.type AS component_type, c.driver AS component_driver, \
                sa.amount, sa.rate, sa.effective_from \
         FROM salary_assignments sa \
         JOIN salary_components c ON c.id = sa.component_id \
         WHERE sa.user_id = ANY($1) \
           AND sa.deleted_at IS NULL \
           AND c.deleted_at IS NULL \
           AND sa.effective_from <= $2 \
           AND (sa.effective_to IS NULL OR sa.effective_to >= $2) \
         ORDER BY sa.user_id, sa.component_id, sa.effective_from DESC, sa.created_at DESC, sa.id DESC",
    )
    .bind(user_ids)
    .bind(on_date.to_sqlx())
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(EffectiveAssignment::try_from)
        .collect()
}
