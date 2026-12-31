use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{SaveSubjectGroupRequest, SaveSubjectOrderRequest, SubjectGroupDto};
use super::order::plan_order;
use super::repo;
use crate::modules::subjects::save_subject_places_tx;
use crate::shared::subject_order::{lock_subject_order_tx, next_place_tx};

pub(super) async fn list(pool: &PgPool) -> Result<Vec<SubjectGroupDto>, AppError> {
    repo::list(pool).await
}

pub(super) async fn create(
    pool: &PgPool,
    request: SaveSubjectGroupRequest,
) -> Result<SubjectGroupDto, AppError> {
    let name = request.validate()?;
    let mut tx = pool.begin().await?;
    lock_subject_order_tx(&mut tx).await?;
    if repo::has_duplicate_name_tx(&mut tx, &name, None).await? {
        return Err(AppError::conflict("DUPLICATE_SUBJECT_GROUP_NAME"));
    }
    let place = next_place_tx(&mut tx, None).await?;
    let group = repo::insert_tx(&mut tx, &name, place).await?;
    tx.commit().await?;
    Ok(group)
}

pub(super) async fn rename(
    pool: &PgPool,
    id: Uuid,
    request: SaveSubjectGroupRequest,
) -> Result<SubjectGroupDto, AppError> {
    let name = request.validate()?;
    let mut tx = pool.begin().await?;
    lock_subject_order_tx(&mut tx).await?;
    if repo::has_duplicate_name_tx(&mut tx, &name, Some(id)).await? {
        return Err(AppError::conflict("DUPLICATE_SUBJECT_GROUP_NAME"));
    }
    let group = repo::rename_tx(&mut tx, id, &name).await?;
    tx.commit().await?;
    Ok(group)
}

pub(super) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    lock_subject_order_tx(&mut tx).await?;
    if repo::has_subjects_tx(&mut tx, id).await? {
        return Err(AppError::conflict("SUBJECT_GROUP_IN_USE"));
    }
    repo::soft_delete_tx(&mut tx, id).await?;
    tx.commit().await?;
    Ok(())
}

pub(super) async fn save_order(
    pool: &PgPool,
    request: SaveSubjectOrderRequest,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    lock_subject_order_tx(&mut tx).await?;
    let group_ids = repo::load_group_ids_tx(&mut tx).await?;
    let group_of_subject = repo::load_group_of_subjects_tx(&mut tx).await?;
    let plan = plan_order(&request.blocks, &group_ids, &group_of_subject)?;
    repo::save_group_places_tx(&mut tx, &plan.groups).await?;
    save_subject_places_tx(&mut tx, &plan.subjects).await?;
    tx.commit().await?;
    Ok(())
}
