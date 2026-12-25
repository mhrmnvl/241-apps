use std::collections::HashSet;

use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgConnection};
use uuid::Uuid;

use super::fetch_live_circulation_units;
use crate::modules::circulation::domain::{
    CirculationUnitDto, InventoryHistoryDto, InventoryTransactionTypeDto,
};

pub(in crate::modules::circulation) struct HistoryInsert {
    pub unit_id: Uuid,
    pub transaction_type_id: Uuid,
    pub previous_condition_id: Option<Uuid>,
    pub new_condition_id: Option<Uuid>,
    pub previous_status_id: Option<Uuid>,
    pub new_status_id: Option<Uuid>,
    pub note: String,
    pub changed_by_id: Uuid,
}

#[derive(FromRow)]
struct HistoryJoinedRow {
    id: Uuid,
    unit_id: Uuid,
    transaction_type_id: Uuid,
    previous_condition_id: Option<Uuid>,
    new_condition_id: Option<Uuid>,
    previous_status_id: Option<Uuid>,
    new_status_id: Option<Uuid>,
    previous_location_id: Option<Uuid>,
    new_location_id: Option<Uuid>,
    previous_custodian_id: Option<Uuid>,
    new_custodian_id: Option<Uuid>,
    note: Option<String>,
    changed_by_id: Uuid,
    changed_at: jiff_sqlx::Timestamp,
    tt_code: String,
    tt_name: String,
    tt_direction: String,
    tt_description: Option<String>,
    tt_created_at: jiff_sqlx::Timestamp,
}

fn assemble_history(r: HistoryJoinedRow, unit: Option<CirculationUnitDto>) -> InventoryHistoryDto {
    InventoryHistoryDto {
        id: r.id,
        unit_id: r.unit_id,
        transaction_type_id: r.transaction_type_id,
        previous_condition_id: r.previous_condition_id,
        new_condition_id: r.new_condition_id,
        previous_status_id: r.previous_status_id,
        new_status_id: r.new_status_id,
        previous_location_id: r.previous_location_id,
        new_location_id: r.new_location_id,
        previous_custodian_id: r.previous_custodian_id,
        new_custodian_id: r.new_custodian_id,
        note: r.note,
        changed_by_id: r.changed_by_id,
        changed_by_name: None,
        changed_at: r.changed_at.to_jiff(),
        transaction_type: InventoryTransactionTypeDto {
            id: r.transaction_type_id,
            code: r.tt_code,
            name: r.tt_name,
            direction: r.tt_direction,
            description: r.tt_description,
            created_at: r.tt_created_at.to_jiff(),
        },
        unit,
    }
}

pub(in crate::modules::circulation) async fn insert_histories_batch(
    conn: &mut PgConnection,
    entries: &[HistoryInsert],
) -> Result<(), AppError> {
    if entries.is_empty() {
        return Ok(());
    }
    let unit_ids: Vec<Uuid> = entries.iter().map(|e| e.unit_id).collect();
    let tx_ids: Vec<Uuid> = entries.iter().map(|e| e.transaction_type_id).collect();
    let prev_conds: Vec<Option<Uuid>> = entries.iter().map(|e| e.previous_condition_id).collect();
    let new_conds: Vec<Option<Uuid>> = entries.iter().map(|e| e.new_condition_id).collect();
    let prev_statuses: Vec<Option<Uuid>> = entries.iter().map(|e| e.previous_status_id).collect();
    let new_statuses: Vec<Option<Uuid>> = entries.iter().map(|e| e.new_status_id).collect();
    let notes: Vec<String> = entries.iter().map(|e| e.note.clone()).collect();
    let actors: Vec<Uuid> = entries.iter().map(|e| e.changed_by_id).collect();

    sqlx::query(
        "INSERT INTO inventory_histories (
             unit_id, transaction_type_id,
             previous_condition_id, new_condition_id,
             previous_status_id, new_status_id,
             note, changed_by_id
         )
         SELECT * FROM UNNEST(
             $1::uuid[], $2::uuid[],
             $3::uuid[], $4::uuid[],
             $5::uuid[], $6::uuid[],
             $7::text[], $8::uuid[]
         )",
    )
    .bind(&unit_ids)
    .bind(&tx_ids)
    .bind(&prev_conds)
    .bind(&new_conds)
    .bind(&prev_statuses)
    .bind(&new_statuses)
    .bind(&notes)
    .bind(&actors)
    .execute(conn)
    .await?;
    Ok(())
}

async fn fetch_history_rows(
    conn: &mut PgConnection,
    unit_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<Vec<HistoryJoinedRow>, AppError> {
    let rows: Vec<HistoryJoinedRow> = sqlx::query_as(
        "SELECT h.id, h.unit_id, h.transaction_type_id,
                h.previous_condition_id, h.new_condition_id,
                h.previous_status_id, h.new_status_id,
                h.previous_location_id, h.new_location_id,
                h.previous_custodian_id, h.new_custodian_id,
                h.note, h.changed_by_id, h.changed_at,
                tt.code AS tt_code, tt.name AS tt_name,
                tt.direction AS tt_direction, tt.description AS tt_description,
                tt.created_at AS tt_created_at
         FROM inventory_histories h
         JOIN inventory_asset_units u ON u.id = h.unit_id
         JOIN inventory_assets a ON a.id = u.asset_id
         JOIN inventory_transaction_types tt ON tt.id = h.transaction_type_id
         WHERE u.deleted_at IS NULL
           AND a.deleted_at IS NULL
           AND ($1::uuid IS NULL OR h.unit_id = $1)
         ORDER BY h.changed_at DESC, h.id ASC
         LIMIT $2 OFFSET $3",
    )
    .bind(unit_id)
    .bind(page.limit)
    .bind(page.offset)
    .fetch_all(conn)
    .await?;
    Ok(rows)
}

pub(in crate::modules::circulation) async fn list_histories(
    conn: &mut PgConnection,
    unit_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<(Vec<InventoryHistoryDto>, i64), AppError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM inventory_histories h
         JOIN inventory_asset_units u ON u.id = h.unit_id
         JOIN inventory_assets a ON a.id = u.asset_id
         WHERE u.deleted_at IS NULL
           AND a.deleted_at IS NULL
           AND ($1::uuid IS NULL OR h.unit_id = $1)",
    )
    .bind(unit_id)
    .fetch_one(&mut *conn)
    .await?;

    let rows = fetch_history_rows(&mut *conn, unit_id, page).await?;
    let unit_ids: Vec<Uuid> = rows
        .iter()
        .map(|r| r.unit_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let units = fetch_live_circulation_units(conn, &unit_ids).await?;
    let items = rows
        .into_iter()
        .map(|r| {
            let unit = units.get(&r.unit_id).cloned();
            assemble_history(r, unit)
        })
        .collect();
    Ok((items, total))
}
