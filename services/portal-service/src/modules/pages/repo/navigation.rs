use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{NavDestination, NavItemRecord};

#[derive(FromRow)]
struct NavDbRow {
    id: Uuid,
    label: String,
    page_id: Option<Uuid>,
    route_key: Option<String>,
    external_url: Option<String>,
    display_order: i32,
    is_active: bool,
}

impl NavDbRow {
    fn into_record(self) -> NavItemRecord {
        NavItemRecord {
            id: self.id,
            label: self.label,
            page_id: self.page_id,
            route_key: self.route_key,
            external_url: self.external_url,
            display_order: self.display_order,
            is_active: self.is_active,
        }
    }
}

pub(crate) async fn list_nav_items(pool: &PgPool) -> Result<Vec<NavItemRecord>, AppError> {
    let rows: Vec<NavDbRow> = sqlx::query_as(
        "SELECT id, label, page_id, route_key, external_url, display_order, is_active
         FROM portal_nav_items
         ORDER BY display_order ASC, id ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(NavDbRow::into_record).collect())
}

pub(crate) async fn lock_nav_item_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<NavItemRecord>, AppError> {
    let row: Option<NavDbRow> = sqlx::query_as(
        "SELECT id, label, page_id, route_key, external_url, display_order, is_active
         FROM portal_nav_items
         WHERE id = $1
         FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row.map(NavDbRow::into_record))
}

pub(crate) async fn active_page_exists_tx(
    tx: &mut Transaction<'_, Postgres>,
    page_id: Uuid,
) -> Result<bool, AppError> {
    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM portal_pages WHERE id = $1 AND deleted_at IS NULL)",
    )
    .bind(page_id)
    .fetch_one(&mut **tx)
    .await?;
    Ok(exists)
}

pub(crate) async fn next_display_order_tx(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<i32, AppError> {
    let next: i32 =
        sqlx::query_scalar("SELECT COALESCE(MAX(display_order), -1) + 1 FROM portal_nav_items")
            .fetch_one(&mut **tx)
            .await?;
    Ok(next)
}

pub(crate) async fn insert_nav_item_tx(
    tx: &mut Transaction<'_, Postgres>,
    label: &str,
    destination: &NavDestination,
    display_order: i32,
    is_active: bool,
) -> Result<NavItemRecord, AppError> {
    let (page_id, route_key, external_url) = destination.as_columns();
    let row: NavDbRow = sqlx::query_as(
        "INSERT INTO portal_nav_items
         (label, page_id, route_key, external_url, display_order, is_active)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, label, page_id, route_key, external_url, display_order, is_active",
    )
    .bind(label)
    .bind(page_id)
    .bind(route_key)
    .bind(external_url)
    .bind(display_order)
    .bind(is_active)
    .fetch_one(&mut **tx)
    .await?;
    Ok(row.into_record())
}

pub(crate) struct UpdateNavItemParams<'a> {
    pub id: Uuid,
    pub label: &'a str,
    pub page_id: Option<Uuid>,
    pub route_key: Option<&'a str>,
    pub external_url: Option<&'a str>,
    pub display_order: i32,
    pub is_active: bool,
    pub now: Timestamp,
}

pub(crate) async fn update_nav_item_tx(
    tx: &mut Transaction<'_, Postgres>,
    params: UpdateNavItemParams<'_>,
) -> Result<Option<NavItemRecord>, AppError> {
    let row: Option<NavDbRow> = sqlx::query_as(
        "UPDATE portal_nav_items
         SET label = $2,
             page_id = $3,
             route_key = $4,
             external_url = $5,
             display_order = $6,
             is_active = $7,
             updated_at = $8
         WHERE id = $1
         RETURNING id, label, page_id, route_key, external_url, display_order, is_active",
    )
    .bind(params.id)
    .bind(params.label)
    .bind(params.page_id)
    .bind(params.route_key)
    .bind(params.external_url)
    .bind(params.display_order)
    .bind(params.is_active)
    .bind(jiff_sqlx::Timestamp::from(params.now))
    .fetch_optional(&mut **tx)
    .await?;
    Ok(row.map(NavDbRow::into_record))
}

pub(crate) async fn find_existing_nav_ids_tx(
    tx: &mut Transaction<'_, Postgres>,
) -> Result<Vec<Uuid>, AppError> {
    let ids: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM portal_nav_items ORDER BY id ASC FOR UPDATE")
            .fetch_all(&mut **tx)
            .await?;
    Ok(ids)
}

pub(crate) async fn reorder_nav_items_tx(
    tx: &mut Transaction<'_, Postgres>,
    item_ids: &[Uuid],
    orders: &[i32],
    now: Timestamp,
) -> Result<(), AppError> {
    if item_ids.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "UPDATE portal_nav_items AS n
         SET display_order = u.ord,
             updated_at = $3
         FROM UNNEST($1::uuid[], $2::int4[]) AS u(item_id, ord)
         WHERE n.id = u.item_id",
    )
    .bind(item_ids)
    .bind(orders)
    .bind(jiff_sqlx::Timestamp::from(now))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn delete_nav_item_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<bool, AppError> {
    let res = sqlx::query("DELETE FROM portal_nav_items WHERE id = $1")
        .bind(id)
        .execute(&mut **tx)
        .await?;
    Ok(res.rows_affected() > 0)
}
