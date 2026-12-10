use std::collections::HashSet;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::dtos::{RdmCandidateItemDto, RdmCandidatesResponseDto};
use super::super::repo::{self, RdmItemRow};
use super::helpers::assert_teaches;
use crate::shared::types::AssessmentType;
use crate::state::AssessmentState;

fn to_candidate_dto(item: &RdmItemRow) -> Result<RdmCandidateItemDto, AppError> {
    Ok(RdmCandidateItemDto {
        id: item.id,
        name: item.name.clone(),
        assessment_type: item.assessment_type()?,
        max_score: item.max_score,
        material: item.material.clone(),
        kktp: item.kktp,
    })
}

pub(crate) async fn execute(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    teaching_assignment_id: Uuid,
) -> Result<RdmCandidatesResponseDto, AppError> {
    assert_teaches(state, user, teaching_assignment_id).await?;
    let setting = repo::get_setting(&state.pool).await?;
    let mut items = repo::find_items_by_assignment(&state.pool, teaching_assignment_id).await?;
    items.sort_by(|a, b| a.name.cmp(&b.name));

    let sumatif_set: HashSet<AssessmentType> = setting.sumatif_types.iter().copied().collect();
    let mut sumatif = Vec::new();
    let mut sas = Vec::new();
    for item in &items {
        let kind = item.assessment_type()?;
        if sumatif_set.contains(&kind) {
            sumatif.push(to_candidate_dto(item)?);
        } else if kind == setting.sas_type {
            sas.push(to_candidate_dto(item)?);
        }
    }
    Ok(RdmCandidatesResponseDto { sumatif, sas })
}
