pub(crate) mod bulk_create;
pub(crate) mod bulk_transfer;
pub(crate) mod create;
pub(crate) mod delete;
pub(crate) mod drop_student;
pub(crate) mod enrich;
pub(crate) mod ensure;
pub(crate) mod get;
pub(crate) mod internal;
pub(crate) mod list;
pub(crate) mod rollover;
pub(crate) mod transfer;
pub(crate) mod update;

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::repo;
use crate::state::StudentState;

pub(crate) struct CapacityRetry {
    pub semester_id: Uuid,
    pub need_capacity: bool,
}

pub(crate) async fn fetch_classroom_capacity(
    state: &StudentState,
    classroom_id: Uuid,
) -> Result<i32, AppError> {
    Ok(state
        .academic_lookup
        .find_classroom_detail(classroom_id)
        .await?
        .map_or(0, |detail| detail.capacity))
}

pub(crate) fn capacity_retry_needed(
    capacity: Option<i32>,
    lock_semester: Option<Uuid>,
    actual_semester: Uuid,
) -> Option<CapacityRetry> {
    match capacity {
        None => Some(CapacityRetry {
            semester_id: actual_semester,
            need_capacity: true,
        }),
        Some(cap) if cap > 0 && lock_semester != Some(actual_semester) => Some(CapacityRetry {
            semester_id: actual_semester,
            need_capacity: false,
        }),
        Some(_) => None,
    }
}

pub(crate) async fn check_capacity_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    classroom_id: Uuid,
    semester_id: Uuid,
    capacity: i32,
    incoming: i64,
) -> Result<(), AppError> {
    if incoming <= 0 || capacity <= 0 {
        return Ok(());
    }
    let active_count = repo::tx_queries::count_active_in_tx(tx, classroom_id, semester_id).await?;
    let cap = i64::from(capacity);
    if active_count + incoming > cap {
        let room = (cap - active_count).max(0);
        return Err(AppError::bad_request(format!(
            "Classroom capacity limit of {capacity} reached: {active_count} already enrolled, room for {room} more, {incoming} requested"
        )));
    }
    Ok(())
}
