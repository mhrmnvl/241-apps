use std::collections::HashSet;

use service_kit::error::AppError;
use service_kit::ids::check_batch;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::schedules::domain::time_slots::{SaveTimeSlotsRequest, TimeSlotDto};
use crate::modules::schedules::repo::{time_slot_repo, time_slot_save_repo};

pub(crate) async fn execute(
    pool: &PgPool,
    input: SaveTimeSlotsRequest,
) -> Result<Vec<TimeSlotDto>, AppError> {
    check_batch(input.slots.len())?;
    let mut ids = Vec::with_capacity(input.slots.len());
    let mut slots = Vec::with_capacity(input.slots.len());
    for row in input.slots {
        ids.push(row.id);
        slots.push(row.slot.validate()?);
    }
    let mut places = HashSet::with_capacity(slots.len());
    if !slots
        .iter()
        .all(|slot| places.insert((slot.type_id, slot.order)))
    {
        return Err(AppError::conflict("DUPLICATE_TIME_SLOT_ORDER"));
    }

    let existing: Vec<Uuid> = ids.iter().copied().flatten().collect();
    let type_ids: Vec<Uuid> = slots.iter().map(|slot| slot.type_id).collect();
    let mut tx = pool.begin().await?;
    let parked = time_slot_save_repo::park_orders(&mut tx, &existing).await?;
    if usize::try_from(parked).ok() != Some(existing.len()) {
        return Err(AppError::not_found("TIME_SLOT_NOT_FOUND"));
    }
    if !time_slot_save_repo::all_types_exist(&mut tx, &type_ids).await? {
        return Err(AppError::not_found("TIME_SLOT_TYPE_NOT_FOUND"));
    }
    if time_slot_save_repo::any_order_taken(&mut tx, &slots).await? {
        return Err(AppError::conflict("DUPLICATE_TIME_SLOT_ORDER"));
    }
    for (id, slot) in ids.into_iter().zip(&slots) {
        time_slot_save_repo::write(&mut tx, id, slot).await?;
    }
    tx.commit().await?;
    time_slot_repo::list_all(pool).await
}
