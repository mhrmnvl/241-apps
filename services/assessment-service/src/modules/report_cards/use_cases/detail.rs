use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::decorate::decorate_one;
use crate::modules::report_cards::dtos::{ReportCardAttendanceDto, ReportCardDetailDto};
use crate::modules::report_cards::repo::models::ReportCardRow;
use crate::modules::report_cards::repo::{queries as repo, snapshot};
use crate::shared::grading_query::get_attendance_status_counts;
use crate::state::AssessmentState;

fn not_found(id: Uuid) -> AppError {
    AppError::not_found(format!("ReportCard with ID {id} not found"))
}

async fn assemble_detail(
    state: &AssessmentState,
    row: ReportCardRow,
) -> Result<ReportCardDetailDto, AppError> {
    let card_id = row.id;
    let enrollment_id = row.enrollment_id;
    let (card, counts, frozen) = tokio::try_join!(
        decorate_one(state, row),
        get_attendance_status_counts(&state.pool, enrollment_id),
        snapshot::find_snapshot_by_id(&state.pool, card_id),
    )?;
    let fallback_attendance = ReportCardAttendanceDto {
        sick: counts.sick,
        excused: counts.excused,
        absent: counts.absent,
    };
    Ok(ReportCardDetailDto::from_card(
        card,
        fallback_attendance,
        frozen,
    ))
}

pub(crate) async fn get_detail(
    state: &AssessmentState,
    id: Uuid,
) -> Result<ReportCardDetailDto, AppError> {
    let row = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    assemble_detail(state, row).await
}

pub(crate) async fn get_my_detail(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<ReportCardDetailDto, AppError> {
    let user_uuid = user.user_uuid()?;
    let Some(student_id) = state.students.find_student_id_by_user_id(user_uuid).await? else {
        return Err(not_found(id));
    };
    let row = repo::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| not_found(id))?;
    if !row.is_published {
        return Err(not_found(id));
    }
    let enrollment = state.enrollments.find_summary(row.enrollment_id).await?;
    if enrollment.is_none_or(|enr| enr.student_id != student_id) {
        return Err(not_found(id));
    }
    assemble_detail(state, row).await
}
