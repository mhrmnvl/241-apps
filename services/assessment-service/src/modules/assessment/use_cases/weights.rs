use std::collections::HashMap;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::auth_scope::ensure_can_manage_assignment;
use crate::modules::assessment::domain::{WeightEntry, validate_weights};
use crate::modules::assessment::models_items::AssessmentWeightDto;
use crate::modules::assessment::repo::weights;
use crate::shared::classroom_lock::ensure_assignment_unlocked;
use crate::shared::types::AssessmentType;
use crate::state::AssessmentState;

const ALL_ASSESSMENT_TYPES: [AssessmentType; 5] = [
    AssessmentType::Daily,
    AssessmentType::Midterm,
    AssessmentType::Final,
    AssessmentType::Assignment,
    AssessmentType::Practical,
];

pub(crate) async fn get_weights(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
) -> Result<Vec<AssessmentWeightDto>, AppError> {
    if !state
        .academic
        .teaching_assignment_exists(teaching_assignment_id)
        .await?
    {
        return Err(AppError::not_found(format!(
            "Teaching assignment with ID {teaching_assignment_id} not found"
        )));
    }
    let stored = weights::find_weights_by_assignment(&state.pool, teaching_assignment_id).await?;
    let by_type: HashMap<AssessmentType, f64> = stored
        .into_iter()
        .map(|entry| (entry.assessment_type, entry.weight))
        .collect();
    Ok(ALL_ASSESSMENT_TYPES
        .iter()
        .map(|&assessment_type| AssessmentWeightDto {
            assessment_type,
            weight: by_type.get(&assessment_type).copied().unwrap_or(0.0),
        })
        .collect())
}

pub(crate) async fn replace_weights(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    teaching_assignment_id: Uuid,
    entries: &[WeightEntry],
) -> Result<Vec<AssessmentWeightDto>, AppError> {
    ensure_can_manage_assignment(
        state,
        user,
        teaching_assignment_id,
        "You can only change the weights of the classes you teach",
    )
    .await?;
    if !state
        .academic
        .teaching_assignment_exists(teaching_assignment_id)
        .await?
    {
        return Err(AppError::not_found(format!(
            "Teaching assignment with ID {teaching_assignment_id} not found"
        )));
    }
    ensure_assignment_unlocked(state, teaching_assignment_id).await?;
    let validated = validate_weights(entries)?;
    let saved =
        weights::replace_weights_tx(&state.pool, teaching_assignment_id, &validated).await?;
    Ok(saved
        .into_iter()
        .map(|entry| AssessmentWeightDto {
            assessment_type: entry.assessment_type,
            weight: entry.weight,
        })
        .collect())
}
