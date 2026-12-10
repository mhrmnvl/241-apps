use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    LeaveRequestStatus, LeaveTypeRow, LeaveTypeSummary, expand_working_days, validate_date_range,
    validate_leave_reason,
};
use super::super::http::dto::{CreateLeaveRequestInput, LeaveRequestDto};
use super::super::repo::mutations::{InsertLeaveRequestParams, insert_request_with_days_in_tx};
use super::super::repo::types::find_leave_type;
use super::build_leave_request_dto;
use crate::modules::work_patterns;
use crate::shared::date::parse_flexible_date;
use crate::shared::error::PresenceHttpError;
use crate::state::PresenceState;

async fn validate_and_expand_submit(
    state: &PresenceState,
    requester_id: Uuid,
    input: &CreateLeaveRequestInput,
) -> Result<(NaiveDate, NaiveDate, String, LeaveTypeRow, Vec<NaiveDate>), PresenceHttpError> {
    let start_date = parse_flexible_date(&input.start_date)?;
    let end_date = parse_flexible_date(&input.end_date)?;
    let reason = validate_leave_reason(&input.reason)?;
    validate_date_range(start_date, end_date)?;

    let leave_type = find_leave_type(&state.pool, input.leave_type_id, true)
        .await?
        .ok_or_else(|| AppError::not_found("Jenis cuti/izin tidak ditemukan atau tidak aktif"))?;
    if leave_type.requires_document && input.document_file_id.is_none() {
        return Err(PresenceHttpError::unprocessable(
            "DOCUMENT_REQUIRED",
            "Jenis cuti/izin ini memerlukan lampiran dokumen pendukung",
        ));
    }

    let ctx =
        work_patterns::load_expansion_context(&state.pool, requester_id, start_date, end_date)
            .await?;
    let days = expand_working_days(&ctx, start_date, end_date);
    if days.is_empty() {
        return Err(PresenceHttpError::unprocessable(
            "NO_WORKING_DAYS",
            "Tidak ada hari kerja efektif pada rentang tanggal yang dipilih",
        ));
    }
    Ok((start_date, end_date, reason, leave_type, days))
}

pub(crate) async fn execute(
    state: &PresenceState,
    requester_id: Uuid,
    input: CreateLeaveRequestInput,
) -> Result<LeaveRequestDto, PresenceHttpError> {
    let (start_date, end_date, reason, leave_type, days) =
        validate_and_expand_submit(state, requester_id, &input).await?;
    let working_day_count = i32::try_from(days.len()).unwrap_or(i32::MAX);
    let profiles = state
        .profile_lookup
        .resolve_profiles(&[requester_id])
        .await?;

    let mut tx = state.pool.begin().await?;
    let created = insert_request_with_days_in_tx(
        &mut tx,
        InsertLeaveRequestParams {
            requester_id,
            leave_type_id: leave_type.id,
            start_date,
            end_date,
            reason,
            document_file_id: input.document_file_id,
            status: LeaveRequestStatus::Pending,
            approver_id: None,
            decided_at: None,
            working_day_count,
        },
        &days,
    )
    .await?;
    tx.commit().await?;

    Ok(build_leave_request_dto(
        created,
        LeaveTypeSummary::from(&leave_type),
        days,
        &profiles,
    ))
}
