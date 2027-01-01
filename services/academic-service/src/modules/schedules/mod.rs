mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AcademicState;

pub(crate) use domain::schedule_dto::ScheduleConflictInfo;
pub(crate) use http::SchedulesApi;
pub(crate) use repo::conflicts::{
    find_replacement_conflict_tx, find_slot_conflict_tx, lock_schedule_teacher_changes_tx,
};
pub(crate) use repo::place_repo::place_schedule_tx;
pub(crate) use use_cases::resolve_teacher_conflict_error;

pub(crate) fn router() -> Router<AcademicState> {
    http::router()
}

pub(crate) fn batch_router() -> Router<AcademicState> {
    http::batch_router()
}
