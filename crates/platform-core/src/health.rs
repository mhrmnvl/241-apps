use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use sqlx::PgPool;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthStatusDetail {
    pub status: &'static str,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthInfo {
    pub database: HealthStatusDetail,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: &'static str,
    pub info: HealthInfo,
}

pub fn health_router(pool: PgPool) -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .with_state(pool)
}

async fn health_handler(State(pool): State<PgPool>) -> Response {
    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(&pool)
        .await
    {
        Ok(_) => (
            StatusCode::OK,
            Json(HealthResponse {
                status: "ok",
                info: HealthInfo {
                    database: HealthStatusDetail { status: "up" },
                },
            }),
        )
            .into_response(),
        Err(err) => {
            tracing::error!(error = %err, "database health check failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(HealthResponse {
                    status: "error",
                    info: HealthInfo {
                        database: HealthStatusDetail { status: "down" },
                    },
                }),
            )
                .into_response()
        }
    }
}
