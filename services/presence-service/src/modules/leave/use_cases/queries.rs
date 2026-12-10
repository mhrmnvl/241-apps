use std::collections::HashMap;

use chrono::Datelike;
use platform_core::error::AppError;
use platform_core::time::jakarta_date;
use uuid::Uuid;

use super::super::domain::{ListLeaveRequestsFilter, validate_optional_year};
use super::super::http::dto::{LeaveBalanceDto, LeaveRequestDto};
use super::super::repo::balances::find_balances_for_user;
use super::super::repo::requests::{list_days_for_requests, list_requests};
use super::build_leave_request_dto;
use crate::state::PresenceState;

pub(crate) async fn list_requests_enriched(
    state: &PresenceState,
    filter: ListLeaveRequestsFilter,
) -> Result<Vec<LeaveRequestDto>, AppError> {
    let _ = validate_optional_year(filter.year)?;
    let rows = list_requests(&state.pool, &filter).await?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let request_ids: Vec<Uuid> = rows.iter().map(|r| r.request.id).collect();
    let mut days_map = list_days_for_requests(&state.pool, &request_ids).await?;

    let mut user_ids = Vec::with_capacity(rows.len() * 2);
    for item in &rows {
        user_ids.push(item.request.requester_id);
        if let Some(aid) = item.request.approver_id {
            user_ids.push(aid);
        }
    }
    let profiles = if user_ids.is_empty() {
        HashMap::new()
    } else {
        state.profile_lookup.resolve_profiles(&user_ids).await?
    };

    Ok(rows
        .into_iter()
        .map(|item| {
            let days = days_map.remove(&item.request.id).unwrap_or_default();
            build_leave_request_dto(item.request, item.leave_type, days, &profiles)
        })
        .collect())
}

pub(crate) async fn list_balances(
    state: &PresenceState,
    user_id: Uuid,
    year: Option<i32>,
) -> Result<Vec<LeaveBalanceDto>, AppError> {
    let target_year = match validate_optional_year(year)? {
        Some(y) => y,
        None => jakarta_date(state.clock.now(), state.tz).year(),
    };
    let rows = find_balances_for_user(&state.pool, user_id, target_year).await?;
    Ok(rows.into_iter().map(LeaveBalanceDto::from).collect())
}
