use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::decorate::decorate_one;
use crate::modules::report_cards::dtos::ReportCardDto;
use crate::modules::report_cards::dtos_enrollment::UpdateReportCardRequest;
use crate::modules::report_cards::repo::{commands, commands_publish, queries};
use crate::state::AssessmentState;

const PUBLISHED_UPDATE_CONFLICT_MSG: &str =
    "Report card is already published and cannot be updated. Unpublish it first.";

fn not_found(id: Uuid) -> AppError {
    AppError::not_found(format!("ReportCard with ID {id} not found"))
}

pub(crate) async fn update_report_card(
    state: &AssessmentState,
    id: Uuid,
    req: UpdateReportCardRequest,
) -> Result<ReportCardDto, AppError> {
    let existing = queries::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    if existing.is_published {
        return Err(AppError::conflict(
            "REPORT_CARD_PUBLISHED",
            PUBLISHED_UPDATE_CONFLICT_MSG,
        ));
    }
    let updated = match req.employee_note {
        PatchField::Unchanged => existing,
        PatchField::Clear => commands::update_employee_note(&state.pool, id, None)
            .await?
            .ok_or_else(|| not_found(id))?,
        PatchField::Set(note) => commands::update_employee_note(&state.pool, id, Some(&note))
            .await?
            .ok_or_else(|| not_found(id))?,
    };
    decorate_one(state, updated).await
}

pub(crate) async fn delete_report_card(state: &AssessmentState, id: Uuid) -> Result<(), AppError> {
    if !commands_publish::soft_delete(&state.pool, id).await? {
        return Err(not_found(id));
    }
    Ok(())
}
