use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::schedules::domain::time_slots::{
    CreateTimeSlotInput, CreateTimeSlotTypeInput, TimeSlotDto, TimeSlotTypeDto,
    UpdateTimeSlotInput, UpdateTimeSlotTypeInput, validate_time_range,
};
use crate::modules::schedules::repo::{time_slot_repo, time_slot_type_repo};

pub(crate) async fn list_types(pool: &PgPool) -> Result<Vec<TimeSlotTypeDto>, AppError> {
    time_slot_type_repo::list_all(pool).await
}

pub(crate) async fn create_type(
    pool: &PgPool,
    input: CreateTimeSlotTypeInput,
) -> Result<TimeSlotTypeDto, AppError> {
    let validated = input.validate()?;
    if time_slot_type_repo::code_exists(pool, &validated.code, None).await? {
        return Err(AppError::conflict("DUPLICATE_TIME_SLOT_TYPE_CODE"));
    }
    time_slot_type_repo::create(pool, &validated).await
}

pub(crate) async fn update_type(
    pool: &PgPool,
    id: Uuid,
    input: UpdateTimeSlotTypeInput,
) -> Result<TimeSlotTypeDto, AppError> {
    let validated = input.validate()?;
    if !time_slot_type_repo::exists(pool, id).await? {
        return Err(AppError::not_found("TIME_SLOT_TYPE_NOT_FOUND"));
    }
    if let Some(ref code) = validated.code
        && time_slot_type_repo::code_exists(pool, code, Some(id)).await?
    {
        return Err(AppError::conflict("DUPLICATE_TIME_SLOT_TYPE_CODE"));
    }
    time_slot_type_repo::update(pool, id, &validated)
        .await?
        .ok_or_else(|| AppError::not_found("TIME_SLOT_TYPE_NOT_FOUND"))
}

pub(crate) async fn delete_type(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    if !time_slot_type_repo::exists(pool, id).await? {
        return Err(AppError::not_found("TIME_SLOT_TYPE_NOT_FOUND"));
    }
    if time_slot_type_repo::has_active_time_slots(pool, id).await? {
        return Err(AppError::conflict("TIME_SLOT_TYPE_IN_USE"));
    }
    if !time_slot_type_repo::soft_delete(pool, id).await? {
        return Err(AppError::not_found("TIME_SLOT_TYPE_NOT_FOUND"));
    }
    Ok(())
}

pub(crate) async fn list_slots(pool: &PgPool) -> Result<Vec<TimeSlotDto>, AppError> {
    time_slot_repo::list_all(pool).await
}

pub(crate) async fn get_slot(pool: &PgPool, id: Uuid) -> Result<TimeSlotDto, AppError> {
    time_slot_repo::find_row_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("TIME_SLOT_NOT_FOUND"))?
        .into_dto()
}

pub(crate) async fn create_slot(
    pool: &PgPool,
    input: CreateTimeSlotInput,
) -> Result<TimeSlotDto, AppError> {
    let validated = input.validate()?;
    if !time_slot_type_repo::exists(pool, validated.type_id).await? {
        return Err(AppError::not_found("TIME_SLOT_TYPE_NOT_FOUND"));
    }
    if time_slot_repo::order_exists(pool, validated.type_id, validated.order, None).await? {
        return Err(AppError::conflict("DUPLICATE_TIME_SLOT_ORDER"));
    }
    time_slot_repo::create(pool, &validated).await
}

pub(crate) async fn update_slot(
    pool: &PgPool,
    id: Uuid,
    input: UpdateTimeSlotInput,
) -> Result<TimeSlotDto, AppError> {
    let validated = input.validate()?;
    let current = time_slot_repo::find_row_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("TIME_SLOT_NOT_FOUND"))?;
    let effective_start = validated.start_time.unwrap_or(current.start_time.to_jiff());
    let effective_end = validated.end_time.unwrap_or(current.end_time.to_jiff());
    validate_time_range(effective_start, effective_end)?;
    if let Some(type_id) = validated.type_id
        && !time_slot_type_repo::exists(pool, type_id).await?
    {
        return Err(AppError::not_found("TIME_SLOT_TYPE_NOT_FOUND"));
    }
    let effective_type = validated.type_id.unwrap_or(current.type_id);
    let effective_order = validated.order.unwrap_or(current.slot_order);
    if time_slot_repo::order_exists(pool, effective_type, effective_order, Some(id)).await? {
        return Err(AppError::conflict("DUPLICATE_TIME_SLOT_ORDER"));
    }
    time_slot_repo::update(pool, id, &validated).await
}

pub(crate) async fn delete_slot(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    if !time_slot_repo::exists(pool, id).await? {
        return Err(AppError::not_found("TIME_SLOT_NOT_FOUND"));
    }
    if time_slot_repo::has_active_schedules(pool, id).await? {
        return Err(AppError::conflict("TIME_SLOT_IN_USE"));
    }
    if !time_slot_repo::soft_delete(pool, id).await? {
        return Err(AppError::not_found("TIME_SLOT_NOT_FOUND"));
    }
    Ok(())
}
