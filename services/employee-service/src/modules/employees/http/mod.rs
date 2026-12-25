pub(crate) mod crud;
pub(crate) mod dto;
pub(crate) mod import_export;
pub(crate) mod internal;
pub(crate) mod me;
pub(crate) mod officials;
pub(crate) mod options;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{get, patch, post};
use platform_core::middleware::{DEFAULT_BODY_LIMIT_BYTES, body_limit_layer};

use crate::state::EmployeeState;

const BULK_IMPORT_BODY_LIMIT_BYTES: usize = 6 * 1024 * 1024;
const BULK_RESOLVE_BODY_LIMIT_BYTES: usize = 2 * 1024 * 1024;

pub(super) fn router() -> Router<EmployeeState> {
    Router::new()
        .route(
            "/employees",
            get(crud::handle_list_employees).post(crud::handle_create_employee),
        )
        .route("/employees/options", get(options::handle_employee_options))
        .route("/employees/officials", get(officials::handle_officials))
        .route("/employees/me", get(me::handle_get_my_employee))
        .route("/employees/summary", get(me::handle_get_employee_summary))
        .route(
            "/employees/public-summary",
            get(internal::handle_public_summary),
        )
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

pub(super) fn import_export_router() -> Router<EmployeeState> {
    Router::new().route(
        "/employees/import-template",
        get(import_export::handle_import_template),
    )
}

pub(super) fn bulk_router() -> Router<EmployeeState> {
    let export_route = Router::new()
        .route(
            "/employees/export",
            get(import_export::handle_export_employees),
        )
        .layer(body_limit_layer(DEFAULT_BODY_LIMIT_BYTES));
    let import_route = Router::new()
        .route(
            "/employees/bulk-import",
            post(import_export::handle_bulk_import),
        )
        .layer(DefaultBodyLimit::max(BULK_IMPORT_BODY_LIMIT_BYTES))
        .layer(body_limit_layer(BULK_IMPORT_BODY_LIMIT_BYTES));
    let resolve_route = Router::new()
        .route(
            "/employees/bulk-import/resolve",
            post(import_export::handle_resolve_bulk_import),
        )
        .layer(DefaultBodyLimit::max(BULK_RESOLVE_BODY_LIMIT_BYTES))
        .layer(body_limit_layer(BULK_RESOLVE_BODY_LIMIT_BYTES));
    Router::new()
        .merge(export_route)
        .merge(import_route)
        .merge(resolve_route)
}
