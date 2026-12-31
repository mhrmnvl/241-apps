use jiff::Timestamp;
use serde::Deserialize;
use service_kit::error::AppError;
use utoipa::IntoParams;

use super::models::SchoolProfileRecord;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SchoolProfileRevision {
    pub draft_updated_at: Option<Timestamp>,
    pub published_at: Option<Timestamp>,
}

pub(crate) fn assert_revision(
    current: Option<&SchoolProfileRecord>,
    seen: SchoolProfileRevision,
) -> Result<(), AppError> {
    let stored = current.map_or_default(|record| SchoolProfileRevision {
        draft_updated_at: record.draft_updated_at,
        published_at: record.published_at,
    });
    if stored == seen {
        Ok(())
    } else {
        Err(AppError::conflict("PROFILE_CHANGED"))
    }
}
