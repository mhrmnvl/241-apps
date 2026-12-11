mod domain;
mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::AdmissionState;

pub use domain::dto::{EnrollApplicantRequest, EnrolledApplicationDto};
pub use domain::dto_summary::InternalApplicationDto;
pub(crate) use http::ApplicationsApi;
pub use repo::queries_detail::{find_internal_applications, find_internal_applications_by_users};
pub use use_cases::accept::accept_application;
pub use use_cases::enroll::enroll_applicant;
pub use use_cases::reject::reject_application;

pub(crate) fn router() -> Router<AdmissionState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<AdmissionState> {
    http::upload_router()
}
