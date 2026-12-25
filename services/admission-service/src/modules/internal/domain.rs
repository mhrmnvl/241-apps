use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::enums::{AdmissionPaymentStatus, AdmissionStatus};

pub(super) const DEFAULT_INTERNAL_PAYMENTS_LIMIT: i64 = 200;
pub(super) const MAX_INTERNAL_LIMIT: i64 = 1000;
pub(super) const MAX_BY_USERS_IDS: usize = 500;

#[derive(Debug, Default, IntoParams)]
#[into_params(parameter_in = Query)]
#[expect(dead_code, reason = "query schema for OpenAPI generation")]
pub(crate) struct InternalApplicationsQuery {
    pub search: Option<String>,
    pub status: Option<AdmissionStatus>,
    #[param(rename = "waveId")]
    pub wave_id: Option<Uuid>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Default, IntoParams)]
#[into_params(parameter_in = Query)]
#[expect(dead_code, reason = "query schema for OpenAPI generation")]
pub(crate) struct InternalPaymentsQuery {
    pub statuses: Option<Vec<AdmissionPaymentStatus>>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InternalByUsersRequest {
    pub user_ids: Vec<Uuid>,
}

#[derive(Debug, Clone)]
pub(crate) struct InternalApplicationsFilter {
    pub search: Option<String>,
    pub status: Option<AdmissionStatus>,
    pub wave_id: Option<Uuid>,
    pub page: PaginationParams,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InternalPaymentsFilter {
    pub statuses: Vec<AdmissionPaymentStatus>,
    pub limit: i64,
}

pub(crate) fn validate_by_users_request(req: &InternalByUsersRequest) -> Result<(), AppError> {
    if req.user_ids.len() > MAX_BY_USERS_IDS {
        return Err(AppError::bad_request("TOO_MANY_USER_IDS").with("max", MAX_BY_USERS_IDS));
    }
    Ok(())
}
