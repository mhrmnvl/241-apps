pub(in crate::modules::employees) mod commands;
pub(in crate::modules::employees) mod import_queries;
pub(in crate::modules::employees) mod internal_queries;
pub(in crate::modules::employees) mod officials;
pub(in crate::modules::employees) mod queries;

use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, Postgres};
use uuid::Uuid;

use super::domain::EmployeeRecord;
use crate::modules::employee_positions::domain::EmployeePositionDto;
use crate::modules::employment_types::domain::EmploymentTypeDto;
use crate::modules::position_categories::domain::PositionCategoryDto;
use crate::modules::positions::domain::{OfficialCode, PositionDto};

pub(super) const BASE_SELECT: &str = "
    SELECT e.id, e.user_id, e.nip, e.nuptk, e.employment_type_id,
           et.code AS et_code, et.name AS et_name
    FROM employees e
    JOIN employment_types et ON et.id = e.employment_type_id AND et.deleted_at IS NULL
";

#[derive(FromRow)]
pub(super) struct EmployeeBaseRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub nip: Option<String>,
    pub nuptk: Option<String>,
    pub employment_type_id: Uuid,
    pub et_code: String,
    pub et_name: String,
}

#[derive(FromRow)]
pub(super) struct PositionJoinRow {
    pub id: Uuid,
    pub employee_id: Uuid,
    pub position_id: Uuid,
    pub hire_date: jiff_sqlx::Date,
    pub is_primary: bool,
    pub pos_name: String,
    pub pos_code: Option<OfficialCode>,
    pub pos_is_active: bool,
    pub cat_id: Uuid,
    pub cat_code: String,
    pub cat_name: String,
}

impl From<PositionJoinRow> for EmployeePositionDto {
    fn from(row: PositionJoinRow) -> Self {
        Self {
            id: row.id,
            position_id: row.position_id,
            hire_date: row.hire_date.to_jiff(),
            is_primary: row.is_primary,
            position: PositionDto {
                id: row.position_id,
                name: row.pos_name,
                code: row.pos_code,
                is_active: row.pos_is_active,
                category: PositionCategoryDto {
                    id: row.cat_id,
                    code: row.cat_code,
                    name: row.cat_name,
                },
            },
        }
    }
}

pub(super) async fn fetch_active_positions<'e, E>(
    executor: E,
    employee_ids: &[Uuid],
    primary_only: bool,
) -> Result<HashMap<Uuid, Vec<EmployeePositionDto>>, AppError>
where
    E: sqlx::Executor<'e, Database = Postgres>,
{
    if employee_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<PositionJoinRow> = sqlx::query_as(
        "SELECT ep.id, ep.employee_id, ep.position_id, ep.hire_date, ep.is_primary,
                p.name AS pos_name, p.code::text AS pos_code, p.is_active AS pos_is_active,
                c.id AS cat_id, c.code AS cat_code, c.name AS cat_name
         FROM employee_positions ep
         JOIN positions p ON p.id = ep.position_id AND p.deleted_at IS NULL AND p.is_active = true
         JOIN position_categories c ON c.id = p.category_id AND c.deleted_at IS NULL
         WHERE ep.employee_id = ANY($1)
           AND ep.deleted_at IS NULL
           AND ($2 = false OR ep.is_primary = true)
         ORDER BY ep.is_primary DESC, ep.hire_date DESC, ep.id ASC",
    )
    .bind(employee_ids)
    .bind(primary_only)
    .fetch_all(executor)
    .await?;
    let mut map: HashMap<Uuid, Vec<EmployeePositionDto>> = HashMap::new();
    for row in rows {
        let emp_id = row.employee_id;
        map.entry(emp_id)
            .or_default()
            .push(EmployeePositionDto::from(row));
    }
    Ok(map)
}

pub(super) fn into_record(
    base: EmployeeBaseRow,
    positions: Vec<EmployeePositionDto>,
) -> EmployeeRecord {
    EmployeeRecord {
        id: base.id,
        user_id: base.user_id,
        nip: base.nip,
        nuptk: base.nuptk,
        employment_type_id: base.employment_type_id,
        employment_type: EmploymentTypeDto {
            id: base.employment_type_id,
            code: base.et_code,
            name: base.et_name,
        },
        positions,
    }
}
