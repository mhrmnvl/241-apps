use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::super::domain::{
    CreateNavItemInput, NavItemDto, ReorderNavItemsInput, UpdateNavItemInput, to_nav_item_dto,
    validate_reorder_ids,
};
use super::super::repo::navigation as nav_repo;
use super::super::repo::navigation::UpdateNavItemParams;
use crate::state::PortalState;

async fn assert_page_target_tx(
    tx: &mut Transaction<'_, Postgres>,
    page_id: Option<Uuid>,
) -> Result<(), AppError> {
    if let Some(pid) = page_id
        && !nav_repo::active_page_exists_tx(tx, pid).await?
    {
        return Err(AppError::bad_request_code(
            "INVALID_PAGE",
            "Halaman tujuan navigasi tidak ditemukan atau sudah dihapus",
        ));
    }
    Ok(())
}

pub(crate) async fn list_nav_items(state: &PortalState) -> Result<Vec<NavItemDto>, AppError> {
    let rows = nav_repo::list_nav_items(&state.pool).await?;
    Ok(rows.into_iter().map(to_nav_item_dto).collect())
}

pub(crate) async fn create_nav_item(
    state: &PortalState,
    input: CreateNavItemInput,
) -> Result<NavItemDto, AppError> {
    let cmd = input.validate()?;
    let mut tx = state.pool.begin().await?;
    assert_page_target_tx(&mut tx, cmd.destination.page_id()).await?;
    let display_order = match cmd.display_order {
        Some(order) => order,
        None => nav_repo::next_display_order_tx(&mut tx).await?,
    };
    let created = nav_repo::insert_nav_item_tx(
        &mut tx,
        &cmd.label,
        &cmd.destination,
        display_order,
        cmd.is_active,
    )
    .await?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(to_nav_item_dto(created))
}

pub(crate) async fn update_nav_item(
    state: &PortalState,
    id: Uuid,
    input: UpdateNavItemInput,
) -> Result<NavItemDto, AppError> {
    let cmd = input.validate()?;
    let mut tx = state.pool.begin().await?;
    let existing = nav_repo::lock_nav_item_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("Item navigasi tidak ditemukan"))?;
    let (page_id, route_key, external_url) = match &cmd.destination {
        Some(dest) => dest.as_columns(),
        None => (
            existing.page_id,
            existing.route_key.as_deref(),
            existing.external_url.as_deref(),
        ),
    };
    assert_page_target_tx(&mut tx, page_id).await?;
    let label = cmd.label.unwrap_or(existing.label);
    let display_order = cmd.display_order.unwrap_or(existing.display_order);
    let is_active = cmd.is_active.unwrap_or(existing.is_active);
    let updated = nav_repo::update_nav_item_tx(
        &mut tx,
        UpdateNavItemParams {
            id,
            label: &label,
            page_id,
            route_key,
            external_url,
            display_order,
            is_active,
            now: Timestamp::now(),
        },
    )
    .await?
    .ok_or_else(|| AppError::not_found("Item navigasi tidak ditemukan"))?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(to_nav_item_dto(updated))
}

pub(crate) async fn reorder_nav_items(
    state: &PortalState,
    input: ReorderNavItemsInput,
) -> Result<(), AppError> {
    let mut tx = state.pool.begin().await?;
    let existing_ids = nav_repo::find_existing_nav_ids_tx(&mut tx).await?;
    let orders = validate_reorder_ids(&input.item_ids, &existing_ids)?;
    nav_repo::reorder_nav_items_tx(&mut tx, &input.item_ids, &orders, Timestamp::now()).await?;
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(())
}

pub(crate) async fn delete_nav_item(state: &PortalState, id: Uuid) -> Result<(), AppError> {
    let mut tx = state.pool.begin().await?;
    if !nav_repo::delete_nav_item_tx(&mut tx, id).await? {
        return Err(AppError::not_found("Item navigasi tidak ditemukan"));
    }
    tx.commit().await?;
    state.public_cache.invalidate().await;
    Ok(())
}
