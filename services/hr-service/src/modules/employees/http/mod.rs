pub(crate) mod crud;
pub(crate) mod dto;
pub(crate) mod internal;
pub(crate) mod me;

use axum::Router;
use axum::routing::{get, patch, post};

use crate::state::HrState;

pub(super) fn router() -> Router<HrState> {
    Router::new()
        .route(
            "/employees",
            get(crud::handle_list_employees).post(crud::handle_create_employee),
        )
        .route("/employees/me", get(me::handle_get_my_employee))
        .route("/employees/summary", get(me::handle_get_employee_summary))
        .route(
            "/employees/public-summary",
            get(internal::handle_public_summary),
        )
        .route("/employees/roster", get(internal::handle_roster))
        .route("/employees/directory", get(internal::handle_directory))
        .route("/employees/by-ids", post(internal::handle_by_ids))
        .route(
            "/employees/by-user/{user_id}/numbers",
            get(internal::handle_numbers_by_user),
        )
        .route(
            "/employees/by-user/{user_id}",
            get(internal::handle_by_user),
        )
        .route(
            "/employees/{id}",
            get(crud::handle_get_employee)
                .patch(crud::handle_update_employee)
                .delete(crud::handle_delete_employee),
        )
        .route(
            "/employees/{id}/profile",
            patch(me::handle_update_employee_profile),
        )
        .route(
            "/employees/{id}/toggle-active",
            patch(me::handle_toggle_employee_active),
        )
        .route("/employees/{id}/exists", get(internal::handle_exists))
}
