mod admin;
mod lifecycle;
mod public;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use crate::state::PortalState;

#[derive(OpenApi)]
#[openapi(paths(
    admin::handle_list_employee_messages,
    admin::handle_list_message_employees,
    admin::handle_get_employee_message,
    admin::handle_create_employee_message,
    admin::handle_update_employee_message,
    lifecycle::handle_publish_employee_message,
    lifecycle::handle_unpublish_employee_message,
    lifecycle::handle_archive_employee_message,
    lifecycle::handle_delete_employee_message,
    lifecycle::handle_restore_employee_message,
    public::handle_list_public_employee_messages,
))]
pub(crate) struct EmployeeMessagesApi;

pub(crate) fn router() -> Router<PortalState> {
    Router::new()
        .route(
            "/portal/employee-messages",
            get(admin::handle_list_employee_messages).post(admin::handle_create_employee_message),
        )
        .route(
            "/portal/employee-messages/employees",
            get(admin::handle_list_message_employees),
        )
        .route(
            "/portal/employee-messages/{id}",
            get(admin::handle_get_employee_message)
                .patch(admin::handle_update_employee_message)
                .delete(lifecycle::handle_delete_employee_message),
        )
        .route(
            "/portal/employee-messages/{id}/publish",
            post(lifecycle::handle_publish_employee_message),
        )
        .route(
            "/portal/employee-messages/{id}/unpublish",
            post(lifecycle::handle_unpublish_employee_message),
        )
        .route(
            "/portal/employee-messages/{id}/archive",
            post(lifecycle::handle_archive_employee_message),
        )
        .route(
            "/portal/employee-messages/{id}/restore",
            post(lifecycle::handle_restore_employee_message),
        )
        .route(
            "/portal/public/employee-messages",
            get(public::handle_list_public_employee_messages),
        )
}
