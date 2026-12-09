pub(crate) mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::CounselingState;

pub(crate) use domain::{
    CaseCategory, CaseSortBy, CaseSource, CaseStatus, CreateCaseInput, CreateSessionInput,
    SessionMethod, SyncCaseIncidentsInput, UpdateCaseInput, UpdateSessionInput,
};
pub(crate) use use_cases::{CaseDetailDto, CaseDto, CounselingSessionDto, LinkedCaseIncidentDto};

pub(crate) fn router() -> Router<CounselingState> {
    http::router()
}
