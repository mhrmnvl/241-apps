use std::collections::HashSet;

use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use uuid::Uuid;

use super::domain::{SaveReportCardFormatSettingsRequest, validate_settings_request};
use super::repo;
use crate::shared::report_card_builder::{
    apply_published_snapshots, build_live_report_card, load_report_card_format_settings,
};
use crate::shared::report_card_types::{
    ReportCardFormatSettingsDto, ReportCardPrintDataDto, ReportCardPrintPart,
};
use crate::shared::signers::resolve_homeroom_semester;
use crate::shared::subject_places::{load_subject_places, sorted_places};
use crate::state::AssessmentState;

const PERM_HOMEROOM_READ_ALL: &str = "homeroom-records.read-all";
async fn ensure_homeroom_read_access(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<(), AppError> {
    if assert_permissions(user, &[PERM_HOMEROOM_READ_ALL]).is_ok() {
        return Ok(());
    }
    let user_uuid = user.user_uuid()?;
    let Some(employee_id) = state
        .employee
        .find_employee_id_by_user_id(user_uuid)
        .await?
    else {
        return Err(AppError::forbidden("HOMEROOM_TEACHER_ONLY"));
    };
    let supervises = state
        .academic
        .supervises_classroom(employee_id, classroom_id, semester_id)
        .await?;
    if !supervises {
        return Err(AppError::forbidden("HOMEROOM_TEACHER_ONLY"));
    }
    Ok(())
}

pub(super) async fn get_settings(
    state: &AssessmentState,
) -> Result<ReportCardFormatSettingsDto, AppError> {
    load_report_card_format_settings(&state.pool).await
}

pub(super) async fn save_settings(
    state: &AssessmentState,
    req: SaveReportCardFormatSettingsRequest,
) -> Result<ReportCardFormatSettingsDto, AppError> {
    let settings = validate_settings_request(req)?;
    repo::save_settings(&state.pool, &settings).await?;
    Ok(settings)
}

async fn add_places_of_frozen_subjects(
    state: &AssessmentState,
    data: &mut ReportCardPrintDataDto,
) -> Result<(), AppError> {
    let known: HashSet<Uuid> = data
        .subject_placements
        .iter()
        .map(|place| place.subject_id)
        .collect();
    let printed = data.students.iter().flat_map(|student| {
        let scored = student
            .subjects
            .iter()
            .map(|entry| entry.subject.subject_id);
        scored.chain(student.unscored_subjects.iter().map(|s| s.subject_id))
    });
    let missing: HashSet<Uuid> = printed.filter(|id| !known.contains(id)).collect();
    let added = load_subject_places(state.academic.as_ref(), missing).await?;
    let all = data.subject_placements.drain(..).chain(added.into_values());
    data.subject_placements = sorted_places(all.collect::<Vec<_>>());
    Ok(())
}

pub(super) async fn get_print_data(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    enrollment_id: Option<Uuid>,
    semester_id: Option<Uuid>,
    part: ReportCardPrintPart,
) -> Result<ReportCardPrintDataDto, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    ensure_homeroom_read_access(state, user, classroom_id, semester.id).await?;
    let mut live =
        build_live_report_card(state, classroom_id, Some(semester.id), enrollment_id, part).await?;
    live.students = apply_published_snapshots(&state.pool, live.students).await?;
    add_places_of_frozen_subjects(state, &mut live).await?;
    Ok(live)
}
