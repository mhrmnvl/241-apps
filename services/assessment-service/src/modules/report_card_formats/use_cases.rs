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
    Ok(live)
}
