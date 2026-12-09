use platform_core::error::AppError;

use crate::modules::incoming::domain::{IncomingLetter, ListIncomingLettersFilter};
use crate::modules::incoming::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    filter: ListIncomingLettersFilter,
) -> Result<(Vec<IncomingLetter>, i64, i64, i64), AppError> {
    let normalized = filter.normalize()?;
    let (items, total) = repo::list_paginated(&state.pool, &normalized).await?;
    Ok((items, total, normalized.page, normalized.limit))
}
