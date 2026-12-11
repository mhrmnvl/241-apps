use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use super::fetch_live_circulation_units;
use crate::modules::circulation::domain::{InventoryLoanDto, InventoryLoanItemDto};
use crate::modules::reference_data::domain::{InventoryStatusDto, InventoryStatusKey};

pub(in crate::modules::circulation) struct LoanFilter {
    pub keyword_pattern: Option<String>,
    pub status_id: Option<Uuid>,
    pub requester_id: Option<Uuid>,
}

#[derive(FromRow)]
struct LoanJoinedRow {
    id: Uuid,
    loan_number: String,
    requester_id: Uuid,
    expected_return_date: jiff_sqlx::Date,
    actual_return_date: Option<jiff_sqlx::Date>,
    purpose: String,
    status_id: Uuid,
    workflow_instance_id: Option<Uuid>,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
    status_code: String,
    status_name: String,
    status_allow_transactions: bool,
    status_system_key: Option<String>,
    status_created_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct LoanItemRow {
    id: Uuid,
    loan_id: Uuid,
    unit_id: Uuid,
    returned_condition_id: Option<Uuid>,
    notes: Option<String>,
}

const LOAN_SELECT_FROM: &str = "
    SELECT l.id, l.loan_number, l.requester_id, l.expected_return_date,
           l.actual_return_date, l.purpose, l.status_id, l.workflow_instance_id,
           l.created_at, l.updated_at,
           s.code AS status_code, s.name AS status_name,
           s.allow_transactions AS status_allow_transactions,
           s.system_key AS status_system_key, s.created_at AS status_created_at
    FROM inventory_loans l
    JOIN inventory_statuses s ON s.id = l.status_id";

const LOAN_LIST_WHERE: &str = "
    WHERE ($1::text IS NULL
           OR l.loan_number ILIKE $1 ESCAPE '\\'
           OR l.purpose ILIKE $1 ESCAPE '\\')
      AND ($2::uuid IS NULL OR l.status_id = $2)
      AND ($3::uuid IS NULL OR l.requester_id = $3)";

fn assemble_loan(
    row: LoanJoinedRow,
    items: Vec<InventoryLoanItemDto>,
) -> Result<InventoryLoanDto, AppError> {
    let system_key = row
        .status_system_key
        .as_deref()
        .map(InventoryStatusKey::from_db)
        .transpose()?;
    Ok(InventoryLoanDto {
        id: row.id,
        loan_number: row.loan_number,
        requester_id: row.requester_id,
        expected_return_date: row.expected_return_date.to_jiff(),
        actual_return_date: row.actual_return_date.map(jiff_sqlx::Date::to_jiff),
        purpose: row.purpose,
        status_id: row.status_id,
        workflow_instance_id: row.workflow_instance_id,
        status: Some(InventoryStatusDto {
            id: row.status_id,
            code: row.status_code,
            name: row.status_name,
            allow_transactions: row.status_allow_transactions,
            system_key,
            created_at: row.status_created_at.to_jiff(),
        }),
        items,
        created_at: row.created_at.to_jiff(),
        updated_at: row.updated_at.to_jiff(),
    })
}

async fn fetch_items_grouped(
    conn: &mut PgConnection,
    loan_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<InventoryLoanItemDto>>, AppError> {
    if loan_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let item_rows: Vec<LoanItemRow> = sqlx::query_as(
        "SELECT id, loan_id, unit_id, returned_condition_id, notes
         FROM inventory_loan_items
         WHERE loan_id = ANY($1)
         ORDER BY id ASC",
    )
    .bind(loan_ids)
    .fetch_all(&mut *conn)
    .await?;

    let unit_ids: Vec<Uuid> = item_rows
        .iter()
        .map(|item| item.unit_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let units = fetch_live_circulation_units(conn, &unit_ids).await?;

    let mut grouped: HashMap<Uuid, Vec<InventoryLoanItemDto>> = HashMap::new();
    for item in item_rows {
        let dto = InventoryLoanItemDto {
            id: item.id,
            loan_id: item.loan_id,
            unit_id: item.unit_id,
            returned_condition_id: item.returned_condition_id,
            notes: item.notes,
            unit: units.get(&item.unit_id).cloned(),
        };
        grouped.entry(dto.loan_id).or_default().push(dto);
    }
    Ok(grouped)
}

async fn hydrate_loans(
    conn: &mut PgConnection,
    rows: Vec<LoanJoinedRow>,
) -> Result<Vec<InventoryLoanDto>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let loan_ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let mut items_map = fetch_items_grouped(conn, &loan_ids).await?;
    rows.into_iter()
        .map(|row| {
            let items = items_map.remove(&row.id).unwrap_or_default();
            assemble_loan(row, items)
        })
        .collect()
}

pub(in crate::modules::circulation) async fn list_loans(
    conn: &mut PgConnection,
    filter: &LoanFilter,
    page: NormalizedPagination,
) -> Result<(Vec<InventoryLoanDto>, i64), AppError> {
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT COUNT(*) FROM inventory_loans l {LOAN_LIST_WHERE}"
    )))
    .bind(filter.keyword_pattern.as_deref())
    .bind(filter.status_id)
    .bind(filter.requester_id)
    .fetch_one(&mut *conn)
    .await?;

    let rows: Vec<LoanJoinedRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LOAN_SELECT_FROM}
         {LOAN_LIST_WHERE}
         ORDER BY l.created_at DESC, l.id ASC
         LIMIT $4 OFFSET $5"
    )))
    .bind(filter.keyword_pattern.as_deref())
    .bind(filter.status_id)
    .bind(filter.requester_id)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(&mut *conn)
    .await?;

    let items = hydrate_loans(conn, rows).await?;
    Ok((items, total))
}

pub(in crate::modules::circulation) async fn get_loan(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<InventoryLoanDto>, AppError> {
    let row: Option<LoanJoinedRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "{LOAN_SELECT_FROM} WHERE l.id = $1"
    )))
    .bind(id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut hydrated = hydrate_loans(conn, vec![row]).await?;
    Ok(hydrated.pop())
}
