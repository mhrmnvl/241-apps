use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{
    ConfirmationItemJoinRow, ConfirmationJoinRow, ListConfirmationsFilter, PayerMeta,
    SELECT_CONFIRMATION_JOIN_SQL, SELECT_ITEMS_SQL,
};
use crate::modules::transfer_confirmations::domain::{
    TransferConfirmationItemRow, TransferConfirmationRow,
};
use crate::shared::enums::{PayerKind, TransferConfirmationStatus};

const WHERE_CLAUSE: &str = "\
    ($1::uuid IS NULL OR tc.payer_user_id = $1) \
    AND ($2::text IS NULL OR tc.status = $2) \
    AND ($3::uuid IS NULL OR tc.target_cash_account_id = $3) \
    AND ($4::date IS NULL OR tc.transfer_date >= $4) \
    AND ($5::date IS NULL OR tc.transfer_date <= $5) \
    AND ($6::text IS NULL OR tc.confirmation_number ILIKE $6 ESCAPE '\\' \
         OR EXISTS ( \
             SELECT 1 FROM transfer_confirmation_items tci \
             JOIN student_bills sb ON sb.id = tci.bill_id \
             WHERE tci.confirmation_id = tc.id \
               AND (sb.payer_name_snapshot ILIKE $6 ESCAPE '\\' \
                    OR sb.payer_code_snapshot ILIKE $6 ESCAPE '\\') \
         ))";

pub(in crate::modules::transfer_confirmations) async fn find_paginated(
    pool: &PgPool,
    filter: &ListConfirmationsFilter,
) -> Result<(Vec<TransferConfirmationRow>, i64), AppError> {
    let status = filter.status.map(TransferConfirmationStatus::as_str);
    let count_sql = format!("SELECT COUNT(*) FROM transfer_confirmations tc WHERE {WHERE_CLAUSE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(filter.payer_user_id)
        .bind(status)
        .bind(filter.target_cash_account_id)
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(filter.search_pattern.as_deref())
        .fetch_one(pool)
        .await?;
    if total == 0 {
        return Ok((Vec::new(), 0));
    }

    let list_sql = format!(
        "{SELECT_CONFIRMATION_JOIN_SQL} WHERE {WHERE_CLAUSE} \
         ORDER BY tc.created_at DESC, tc.id ASC LIMIT $7 OFFSET $8"
    );
    let mut conn = pool.acquire().await?;
    let rows: Vec<ConfirmationJoinRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(filter.payer_user_id)
        .bind(status)
        .bind(filter.target_cash_account_id)
        .bind((filter.from_date).map(jiff_sqlx::Date::from))
        .bind((filter.to_date).map(jiff_sqlx::Date::from))
        .bind(filter.search_pattern.as_deref())
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(&mut *conn)
        .await?;
    let assembled = attach_items_on_conn(&mut conn, rows).await?;
    Ok((assembled, total))
}

pub(in crate::modules::transfer_confirmations) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<TransferConfirmationRow>, AppError> {
    let mut conn = pool.acquire().await?;
    find_by_id_on_conn(&mut conn, id).await
}

pub(in crate::modules::transfer_confirmations) async fn find_by_id_for_payer(
    pool: &PgPool,
    id: Uuid,
    payer_user_id: Uuid,
) -> Result<Option<TransferConfirmationRow>, AppError> {
    let sql = format!("{SELECT_CONFIRMATION_JOIN_SQL} WHERE tc.id = $1 AND tc.payer_user_id = $2");
    let mut conn = pool.acquire().await?;
    let row: Option<ConfirmationJoinRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(payer_user_id)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut list = attach_items_on_conn(&mut conn, vec![row]).await?;
    Ok(list.pop())
}

pub(in crate::modules::transfer_confirmations) async fn find_by_id_on_conn(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<TransferConfirmationRow>, AppError> {
    let sql = format!("{SELECT_CONFIRMATION_JOIN_SQL} WHERE tc.id = $1");
    let row: Option<ConfirmationJoinRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut list = attach_items_on_conn(conn, vec![row]).await?;
    Ok(list.pop())
}

pub(in crate::modules::transfer_confirmations) async fn find_by_id_for_update_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<TransferConfirmationRow>, AppError> {
    let locked: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM transfer_confirmations WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    if locked.is_none() {
        return Ok(None);
    }
    find_by_id_on_conn(&mut *tx, id).await
}

async fn attach_items_on_conn(
    conn: &mut PgConnection,
    rows: Vec<ConfirmationJoinRow>,
) -> Result<Vec<TransferConfirmationRow>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let raw_items: Vec<ConfirmationItemJoinRow> = sqlx::query_as(SELECT_ITEMS_SQL)
        .bind(&ids)
        .fetch_all(&mut *conn)
        .await?;

    let mut items_map: HashMap<Uuid, Vec<TransferConfirmationItemRow>> = HashMap::new();
    let mut payer_map: HashMap<Uuid, PayerMeta> = HashMap::new();
    for raw in raw_items {
        if let std::collections::hash_map::Entry::Vacant(entry) =
            payer_map.entry(raw.confirmation_id)
        {
            let kind: PayerKind = raw
                .payer_kind
                .parse()
                .map_err(|err| AppError::internal(format!("invalid payer kind: {err}")))?;
            entry.insert(PayerMeta {
                kind: Some(kind),
                name: raw.payer_name_snapshot,
                code: raw.payer_code_snapshot,
            });
        }
        items_map
            .entry(raw.confirmation_id)
            .or_default()
            .push(TransferConfirmationItemRow {
                id: raw.id,
                confirmation_id: raw.confirmation_id,
                bill_id: raw.bill_id,
                bill_number: raw.bill_number,
                bill_item_id: raw.bill_item_id,
                bill_item_description: raw.bill_item_description,
                amount: raw.amount,
                created_at: raw.created_at.to_jiff(),
            });
    }

    rows.into_iter()
        .map(|row| {
            let payer = payer_map.remove(&row.id);
            let items = items_map.remove(&row.id).unwrap_or_default();
            row.into_row(payer, items)
        })
        .collect()
}
