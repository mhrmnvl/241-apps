use std::collections::HashSet;

use uuid::Uuid;

pub mod hr_lookup;
pub mod profile_lookup;
pub mod student_lookup;

pub(crate) fn dedup_uuids(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(ids.len());
    let mut unique = Vec::with_capacity(ids.len());
    for &id in ids {
        if seen.insert(id) {
            unique.push(id);
        }
    }
    unique
}
