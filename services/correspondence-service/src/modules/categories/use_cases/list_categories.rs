use chrono::Datelike;
use platform_core::error::AppError;
use platform_core::time::today_jakarta;

use crate::modules::categories::domain::{LetterCategoryWithSequence, validate_year};
use crate::modules::categories::repo;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(
    state: &CorrespondenceState,
    year: Option<i32>,
    include_inactive: bool,
) -> Result<Vec<LetterCategoryWithSequence>, AppError> {
    let resolved_year = match year {
        Some(value) => validate_year(value)?,
        None => today_jakarta(state.tz).year(),
    };
    repo::list_with_sequence(&state.pool, resolved_year, include_inactive).await
}
