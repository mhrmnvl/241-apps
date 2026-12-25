use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::lookups::domain::{EmployeeLookupItem, normalize_lookup_search};
use crate::state::CorrespondenceState;

fn matches_employee(item: &EmployeeLookupItem, needle: &str) -> bool {
    item.name.to_lowercase().contains(needle)
        || item
            .nip
            .as_deref()
            .is_some_and(|nip| nip.to_lowercase().contains(needle))
        || item
            .positions
            .iter()
            .any(|pos| pos.to_lowercase().contains(needle))
}

pub(crate) async fn execute(
    state: &CorrespondenceState,
    search: Option<String>,
    limit: Option<usize>,
) -> Result<(Vec<EmployeeLookupItem>, bool), AppError> {
    let (needle, clamped_limit) = normalize_lookup_search(search, limit)?;
    let employee_outcome = state.employee_lookup.list_employees().await;
    if employee_outcome.data.is_empty() {
        return Ok((Vec::new(), employee_outcome.degraded));
    }
    let user_ids: Vec<Uuid> = employee_outcome
        .data
        .iter()
        .map(|row| row.user_id)
        .collect();
    let profiles_outcome = state.identity_lookup.find_by_user_ids(&user_ids).await;
    let degraded = employee_outcome.degraded || profiles_outcome.degraded;
    let mut items: Vec<EmployeeLookupItem> = employee_outcome
        .data
        .into_iter()
        .map(|row| {
            let name = profiles_outcome
                .data
                .get(&row.user_id)
                .map_or_default(|p| p.name.clone());
            EmployeeLookupItem {
                id: row.id,
                user_id: row.user_id,
                name,
                nip: row.nip,
                positions: row.positions,
            }
        })
        .filter(|item| needle.as_deref().is_none_or(|q| matches_employee(item, q)))
        .collect();
    items.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    items.truncate(clamped_limit);
    Ok((items, degraded))
}
