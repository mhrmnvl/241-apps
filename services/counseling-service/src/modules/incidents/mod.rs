pub(crate) mod domain;
pub(crate) mod dto;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::CounselingState;

pub(crate) use domain::{
    CreateIncidentInput, IncidentKind, IncidentSortBy, IncidentStatus, UpdateIncidentInput,
};
pub(crate) use http::dto::UploadEvidenceForm;
pub(crate) use use_cases::{IncidentDetailDto, IncidentDto, IncidentEvidenceDto};

pub(crate) fn router() -> Router<CounselingState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<CounselingState> {
    http::upload_router()
}
