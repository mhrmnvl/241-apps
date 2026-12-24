use std::collections::HashSet;

use uuid::Uuid;

use crate::error::AppError;

pub const MAX_BATCH_IDS: usize = 500;

pub fn dedup_uuids(ids: impl IntoIterator<Item = Uuid>) -> Vec<Uuid> {
    let mut seen = HashSet::new();
    ids.into_iter().filter(|id| seen.insert(*id)).collect()
}

pub fn check_batch(count: usize) -> Result<(), AppError> {
    if count > MAX_BATCH_IDS {
        return Err(AppError::bad_request("TOO_MANY_IDS").with("max", MAX_BATCH_IDS));
    }
    Ok(())
}

pub fn unique_batch(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    check_batch(ids.len())?;
    Ok(dedup_uuids(ids.iter().copied()))
}
