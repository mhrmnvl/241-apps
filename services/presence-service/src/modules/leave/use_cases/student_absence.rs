use chrono::NaiveDate;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{
    LeaveRequestRow, LeaveRequestStatus, LeaveTypeRow, LeaveTypeSummary, distinct_year_months,
    expand_working_days, validate_date_range, validate_leave_reason,
};
use super::super::http::dto::{CreateStudentAbsenceInput, LeaveRequestDto};
use super::super::repo::decisions::any_period_closed_in_tx;
use super::super::repo::mutations::{InsertLeaveRequestParams, insert_request_with_days_in_tx};
use super::super::repo::types::find_leave_type;
use super::build_leave_request_dto;
use crate::modules::credentials::PresenceSubjectType;
use crate::modules::daily_records::PresenceDayStatus;
use crate::modules::{attendance_periods, daily_records, work_patterns};
use crate::shared::date::parse_flexible_date;
use crate::shared::error::PresenceHttpError;
use crate::state::PresenceState;

async fn persist_student_absence_tx(
    state: &PresenceState,
    actor_id: Uuid,
    student_user_id: Uuid,
    leave_type: &LeaveTypeRow,
    params: InsertLeaveRequestParams,
    days: &[NaiveDate],
) -> Result<LeaveRequestRow, PresenceHttpError> {
    let months = distinct_year_months(days);
    let mut tx = state.pool.begin().await?;
    if any_period_closed_in_tx(&mut tx, &months).await? {
        return Err(AppError::conflict(
            "PERIOD_CLOSED",
            "Periode presensi pada tanggal ketidakhadiran sudah ditutup",
        )
        .into());
    }
    let created = insert_request_with_days_in_tx(&mut tx, params, days).await?;
    let target_status = PresenceDayStatus::from(leave_type.treatment);
    for &day in days {
        daily_records::upsert_leave_day_in_tx(
            &mut tx,
            student_user_id,
            PresenceSubjectType::Student,
            day,
            target_status,
            created.id,
        )
        .await?;
    }
    tx.commit().await?;
    let _ = actor_id;
    Ok(created)
}

async fn load_validated_context(
    state: &PresenceState,
    input: &CreateStudentAbsenceInput,
) -> Result<(NaiveDate, NaiveDate, String, LeaveTypeRow, Vec<NaiveDate>), PresenceHttpError> {
    let start_date = parse_flexible_date(&input.start_date)?;
    let end_date = input
        .end_date
        .as_deref()
        .map(parse_flexible_date)
        .transpose()?
        .unwrap_or(start_date);
    let reason = validate_leave_reason(&input.reason)?;
    validate_date_range(start_date, end_date)?;

    let leave_type = find_leave_type(&state.pool, input.leave_type_id, true)
        .await?
        .ok_or_else(|| AppError::not_found("Jenis cuti/izin tidak ditemukan atau tidak aktif"))?;
    if leave_type.applies_to != PresenceSubjectType::Student {
        return Err(PresenceHttpError::unprocessable(
            "INVALID_LEAVE_TYPE_SUBJECT",
            "Jenis izin ini tidak berlaku untuk siswa",
        ));
    }

    let ctx = work_patterns::load_expansion_context(
        &state.pool,
        input.student_user_id,
        start_date,
        end_date,
    )
    .await?;
    let days = expand_working_days(&ctx, start_date, end_date);
    if days.is_empty() {
        return Err(PresenceHttpError::unprocessable(
            "NO_WORKING_DAYS",
            "Tidak ada hari belajar efektif pada rentang tanggal yang dipilih",
        ));
    }
    let months = distinct_year_months(&days);
    if attendance_periods::any_period_closed(&state.pool, &months).await? {
        return Err(AppError::conflict(
            "PERIOD_CLOSED",
            "Periode presensi pada tanggal ketidakhadiran sudah ditutup",
        )
        .into());
    }
    Ok((start_date, end_date, reason, leave_type, days))
}

pub(crate) async fn execute(
    state: &PresenceState,
    actor_id: Uuid,
    input: CreateStudentAbsenceInput,
) -> Result<LeaveRequestDto, PresenceHttpError> {
    let (start_date, end_date, reason, leave_type, days) =
        load_validated_context(state, &input).await?;
    let profiles = state
        .profile_lookup
        .resolve_profiles(&[input.student_user_id, actor_id])
        .await?;
    let working_day_count = i32::try_from(days.len()).unwrap_or(i32::MAX);
    let params = InsertLeaveRequestParams {
        requester_id: input.student_user_id,
        leave_type_id: leave_type.id,
        start_date,
        end_date,
        reason,
        document_file_id: input.document_file_id,
        status: LeaveRequestStatus::Approved,
        approver_id: Some(actor_id),
        decided_at: Some(state.clock.now()),
        working_day_count,
    };
    let created = persist_student_absence_tx(
        state,
        actor_id,
        input.student_user_id,
        &leave_type,
        params,
        &days,
    )
    .await?;
    Ok(build_leave_request_dto(
        created,
        LeaveTypeSummary::from(&leave_type),
        days,
        &profiles,
    ))
}
