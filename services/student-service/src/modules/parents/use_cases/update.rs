use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::parents::domain::{ParentDto, StoredContact, UpdateParentInput};
use crate::modules::parents::repo;
use crate::modules::parents::use_cases::{
    decorate_one, duplicate_nik_error, not_found_error, require_active_occupation,
};
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    id: Uuid,
    input: UpdateParentInput,
) -> Result<ParentDto, AppError> {
    let existing = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(not_found_error)?;
    let validated = input.validate(StoredContact {
        nik: &existing.nik,
        email: existing.email.as_deref(),
        phone: existing.phone.as_deref(),
    })?;
    if let Some(ref nik) = validated.nik
        && nik != &existing.nik
        && repo::exists_by_nik(&state.pool, nik, Some(id)).await?
    {
        return Err(duplicate_nik_error(nik));
    }
    let validated_occupation = if let Some(occupation_id) = validated.occupation_id {
        Some(require_active_occupation(state, occupation_id).await?)
    } else {
        None
    };
    let row = repo::update(&state.pool, id, &validated)
        .await?
        .ok_or_else(not_found_error)?;
    decorate_one(state, row, validated_occupation, None).await
}
