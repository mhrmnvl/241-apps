pub mod auth_handlers;
pub mod native_handlers;
pub mod oauth_handlers;
pub mod password_handlers;

use axum::Router;
use axum::routing::{get, post};

use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route("/auth/login", post(auth_handlers::login))
        .route("/auth/refresh", post(auth_handlers::refresh))
        .route("/auth/logout", post(auth_handlers::logout))
        .route("/auth/me", get(auth_handlers::get_me))
        .route("/auth/introspect", post(auth_handlers::introspect))
        .route(
            "/auth/change-password",
            post(password_handlers::change_password),
        )
        .route(
            "/auth/forgot-password",
            post(password_handlers::forgot_password),
        )
        .route(
            "/auth/reset-password",
            post(password_handlers::reset_password),
        )
        .route("/auth/google", get(oauth_handlers::google_start))
        .route(
            "/auth/google/callback",
            get(oauth_handlers::google_callback),
        )
        .route("/auth/native/login", post(native_handlers::native_login))
        .route(
            "/auth/native/refresh",
            post(native_handlers::native_refresh),
        )
        .route("/auth/native/logout", post(native_handlers::native_logout))
}
