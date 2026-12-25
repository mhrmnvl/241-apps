use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{
    AttendancePeriodDto, AttendancePeriodStatus, PeriodClosedDto, build_incomplete_dtos,
    validate_period, validate_year,
};
use super::repo::{
    ClosePeriodParams, CloseTxOutcome, IncompletePage, commands as repo_commands,
    queries as repo_queries,
};
use crate::modules::work_patterns;
use crate::state::PresenceState;

pub(super) async fn list(
    pool: &PgPool,
    year: Option<i32>,
) -> Result<Vec<AttendancePeriodDto>, AppError> {
    if let Some(target_year) = year {
        validate_year(target_year)?;
    }
    repo_queries::list_periods(pool, year).await
}

pub(super) async fn is_closed_checked(
    pool: &PgPool,
    year: i32,
    month: i32,
) -> Result<PeriodClosedDto, AppError> {
    let _ = validate_period(year, month)?;
    let status = repo_queries::find_status(pool, year, month).await?;
    Ok(PeriodClosedDto {
        closed: status == AttendancePeriodStatus::Closed,
    })
}

fn already_closed_error() -> AppError {
    AppError::conflict("PERIOD_ALREADY_CLOSED")
}

async fn reject_incomplete(state: &PresenceState, page: IncompletePage) -> AppError {
    let user_ids: Vec<Uuid> = page.sample.iter().map(|row| row.user_id).collect();
    match state.profile_lookup.find_by_user_ids(&user_ids).await {
        Ok(profiles) => AppError::conflict("INCOMPLETE_RECORDS")
            .with("incomplete", build_incomplete_dtos(&page.sample, &profiles))
            .with("total", page.total),
        Err(err) => err,
    }
}

pub(super) async fn close(
    state: &PresenceState,
    actor_id: Uuid,
    year: i32,
    month: i32,
) -> Result<AttendancePeriodDto, AppError> {
    let (first, last) = validate_period(year, month)?;
    if repo_queries::find_status(&state.pool, year, month).await? == AttendancePeriodStatus::Closed
    {
        return Err(already_closed_error());
    }
    let pre_incomplete = repo_queries::find_incomplete(&state.pool, first, last).await?;
    if !pre_incomplete.sample.is_empty() {
        return Err(reject_incomplete(state, pre_incomplete).await);
    }

    let month_number = month.unsigned_abs();
    let working_days =
        work_patterns::count_working_days_in_month(state, year, month_number).await?;
    let params = ClosePeriodParams {
        year,
        month,
        first,
        last,
        actor_id,
        closed_at: state.clock.now(),
        working_days,
    };
    match repo_commands::close_period_tx(&state.pool, params).await? {
        CloseTxOutcome::Closed(dto) => Ok(dto),
        CloseTxOutcome::AlreadyClosed => Err(already_closed_error()),
        CloseTxOutcome::Incomplete(race_page) => Err(reject_incomplete(state, race_page).await),
    }
}
