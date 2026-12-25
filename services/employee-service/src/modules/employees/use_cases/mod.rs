pub(super) mod bulk_import;
pub(super) mod create;
pub(super) mod delete;
pub(super) mod export;
pub(super) mod get;
mod import_duplicates;
pub(super) mod import_template;
pub(super) mod internal;
pub(super) mod list;
pub(super) mod officials;
pub(super) mod profile;
pub(super) mod public_summary;
pub(super) mod resolve_bulk_import;
pub(super) mod summary;
pub(super) mod toggle_active;
pub(super) mod update;

use platform_core::error::AppError;

use super::domain::{EmployeeDto, EmployeeRecord, attach_profile};
use crate::state::EmployeeState;

pub(super) async fn enrich_one(
    state: &EmployeeState,
    record: EmployeeRecord,
) -> Result<EmployeeDto, AppError> {
    let mut profiles = state
        .profile_lookup
        .find_by_user_ids(&[record.user_id])
        .await?;
    let profile = profiles.remove(&record.user_id);
    Ok(attach_profile(record, profile))
}
