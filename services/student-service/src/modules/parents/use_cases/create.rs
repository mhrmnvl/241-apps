use platform_core::error::AppError;

use crate::modules::parents::domain::{CreateParentInput, ParentDto};
use crate::modules::parents::repo;
use crate::modules::parents::use_cases::{
    decorate_one, duplicate_nik_error, require_active_occupation,
};
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    input: CreateParentInput,
) -> Result<ParentDto, AppError> {
    let validated = input.validate()?;
    if repo::exists_by_nik(&state.pool, &validated.nik, None).await? {
        return Err(duplicate_nik_error(&validated.nik));
    }
    let occupation = require_active_occupation(state, validated.occupation_id).await?;
    let row = repo::create(&state.pool, &validated).await?;
    decorate_one(state, row, Some(occupation), None).await
}
