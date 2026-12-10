pub(crate) mod schedule_dtos;
pub(crate) mod schedule_inputs;
pub(crate) mod time_slot_types;
pub(crate) mod time_slots;

use std::collections::HashSet;

use platform_core::error::AppError;
use uuid::Uuid;

pub(crate) const MAX_BY_IDS: usize = 500;

pub(crate) fn validate_ids_batch(ids: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if ids.len() > MAX_BY_IDS {
        return Err(AppError::bad_request(format!(
            "Maksimal {MAX_BY_IDS} ID jadwal per permintaan"
        )));
    }
    let mut seen = HashSet::with_capacity(ids.len());
    let mut unique = Vec::with_capacity(ids.len());
    for &id in ids {
        if seen.insert(id) {
            unique.push(id);
        }
    }
    Ok(unique)
}

#[cfg(test)]
mod tests {
    use http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn validates_ids_batch_dedup_and_limit() -> TestResult {
        let a = Uuid::new_v4();
        let b = Uuid::new_v4();
        assert_eq!(validate_ids_batch(&[a, b, a])?, vec![a, b]);
        let over: Vec<Uuid> = (0..501).map(|_| Uuid::new_v4()).collect();
        assert_eq!(
            validate_ids_batch(&over).err().map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        Ok(())
    }
}
