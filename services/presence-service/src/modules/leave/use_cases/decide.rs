use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::{LeaveRequestStatus, validate_decision_reason};
use super::super::http::dto::{LeaveRequestDto, RejectLeaveRequestInput};
use super::super::repo::decisions::{lock_request_for_update_in_tx, update_decision_in_tx};
use super::super::repo::requests::{find_days_for_request, find_request_with_type};
use super::build_leave_request_dto;
use crate::state::PresenceState;

pub(crate) async fn reject(
    state: &PresenceState,
    approver_id: Uuid,
    id: Uuid,
    input: RejectLeaveRequestInput,
) -> Result<LeaveRequestDto, AppError> {
    let reason = validate_decision_reason(&input.reason)?;
    let preloaded = find_request_with_type(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("LEAVE_REQUEST_NOT_FOUND"))?;
    let profiles = state
        .profile_lookup
        .resolve_profiles(&[preloaded.request.requester_id, approver_id])
        .await?;

    let mut tx = state.pool.begin().await?;
    let locked = lock_request_for_update_in_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("LEAVE_REQUEST_NOT_FOUND"))?;
    if locked.status != LeaveRequestStatus::Pending {
        return Err(AppError::conflict("REQUEST_ALREADY_DECIDED"));
    }
    if locked.requester_id == approver_id {
        return Err(AppError::forbidden("OWN_LEAVE_REJECTION"));
    }
    let updated = update_decision_in_tx(
        &mut tx,
        locked.id,
        LeaveRequestStatus::Rejected,
        Some(approver_id),
        Some(state.clock.now()),
        Some(&reason),
    )
    .await?;
    let days = find_days_for_request(&mut *tx, locked.id).await?;
    tx.commit().await?;

    Ok(build_leave_request_dto(
        updated,
        preloaded.leave_type,
        days,
        &profiles,
    ))
}

pub(crate) async fn withdraw(
    state: &PresenceState,
    actor_id: Uuid,
    id: Uuid,
) -> Result<LeaveRequestDto, AppError> {
    let preloaded = find_request_with_type(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("LEAVE_REQUEST_NOT_FOUND"))?;
    let mut lookup_ids = vec![preloaded.request.requester_id];
    if let Some(aid) = preloaded.request.approver_id {
        lookup_ids.push(aid);
    }
    let profiles = state.profile_lookup.resolve_profiles(&lookup_ids).await?;

    let mut tx = state.pool.begin().await?;
    let locked = lock_request_for_update_in_tx(&mut tx, id)
        .await?
        .ok_or_else(|| AppError::not_found("LEAVE_REQUEST_NOT_FOUND"))?;
    if locked.requester_id != actor_id {
        return Err(AppError::forbidden("NOT_OWN_LEAVE_REQUEST"));
    }
    if locked.status != LeaveRequestStatus::Pending {
        return Err(AppError::conflict("REQUEST_ALREADY_DECIDED"));
    }
    let updated = update_decision_in_tx(
        &mut tx,
        locked.id,
        LeaveRequestStatus::Withdrawn,
        None,
        None,
        None,
    )
    .await?;
    let days = find_days_for_request(&mut *tx, locked.id).await?;
    tx.commit().await?;

    Ok(build_leave_request_dto(
        updated,
        preloaded.leave_type,
        days,
        &profiles,
    ))
}
