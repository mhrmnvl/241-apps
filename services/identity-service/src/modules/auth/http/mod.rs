pub mod auth_handlers;
pub mod native_handlers;
pub mod oauth_handlers;
pub mod password_handlers;

use axum::Router;
use axum::routing::{get, post};

use crate::state::IdentityState;

pub fn router() -> Router<IdentityState> {
    Router::new()
        .route("/auth/login", post(auth_handlers::handle_login))
        .route("/auth/refresh", post(auth_handlers::handle_refresh))
        .route("/auth/logout", post(auth_handlers::handle_logout))
        .route("/auth/me", get(auth_handlers::handle_get_me))
        .route("/auth/introspect", post(auth_handlers::handle_introspect))
        .route(
            "/auth/change-password",
            post(password_handlers::handle_change_password),
        )
        .route(
            "/auth/forgot-password",
            post(password_handlers::handle_forgot_password),
        )
        .route(
            "/auth/reset-password",
            post(password_handlers::handle_reset_password),
        )
        .route("/auth/google", get(oauth_handlers::handle_google_start))
        .route(
            "/auth/google/callback",
            get(oauth_handlers::handle_google_callback),
        )
        .route(
            "/auth/native/login",
            post(native_handlers::handle_native_login),
        )
        .route(
            "/auth/native/refresh",
            post(native_handlers::handle_native_refresh),
        )
        .route(
            "/auth/native/logout",
            post(native_handlers::handle_native_logout),
        )
}
