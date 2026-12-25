use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use jiff::Timestamp;
use platform_core::error::{AppError, ErrorEnvelope};
use platform_core::provisioning::ProvisioningToken;
use platform_core::response::ApiResponse;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::super::domain::{MonthlyPresenceSummaryDto, PresenceDayStatus};
use super::super::use_cases;
use crate::state::PresenceState;

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ByUsersDailyPresencesInput {
    pub user_ids: Vec<Uuid>,
    #[schema(format = Date)]
    pub date: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GateSuggestionDto {
    pub user_id: Uuid,
    pub status: PresenceDayStatus,
    pub check_in_at: Option<Timestamp>,
    pub late_minutes: i32,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MonthlySummaryInput {
    pub user_ids: Vec<Uuid>,
    pub year: i32,
    pub month: i32,
}

pub(super) fn bulk_router() -> Router<PresenceState> {
    Router::new()
        .route("/daily-presences/by-users", post(handle_by_users))
        .route(
            "/daily-presences/monthly-summary",
            post(handle_monthly_summary),
        )
}

#[utoipa::path(
    post, path = "/daily-presences/by-users", tag = "Internal Daily Presences",
    request_body = ByUsersDailyPresencesInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<GateSuggestionDto>>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_by_users(
    _token: ProvisioningToken,
    State(state): State<PresenceState>,
    Json(input): Json<ByUsersDailyPresencesInput>,
) -> Result<ApiResponse<Vec<GateSuggestionDto>>, AppError> {
    let items = use_cases::internal::by_users(&state.pool, input.user_ids, &input.date).await?;
    Ok(ApiResponse::ok(
        items
            .into_iter()
            .map(|row| GateSuggestionDto {
                user_id: row.user_id,
                status: row.status,
                check_in_at: row.check_in_at,
                late_minutes: row.late_minutes,
            })
            .collect(),
    ))
}

#[utoipa::path(
    post, path = "/daily-presences/monthly-summary", tag = "Internal Daily Presences",
    request_body = MonthlySummaryInput,
    security(("provisioningToken" = [])),
    responses(
        (status = 200, body = ApiResponse<Vec<MonthlyPresenceSummaryDto>>),
        (status = 400, body = ErrorEnvelope), (status = 401, body = ErrorEnvelope)
    )
)]
pub(crate) async fn handle_monthly_summary(
    _token: ProvisioningToken,
    State(state): State<PresenceState>,
    Json(input): Json<MonthlySummaryInput>,
) -> Result<ApiResponse<Vec<MonthlyPresenceSummaryDto>>, AppError> {
    Ok(ApiResponse::ok(
        use_cases::internal::monthly_summary(&state.pool, input.user_ids, input.year, input.month)
            .await?,
    ))
}
