pub(crate) mod balances;
pub(crate) mod dto;
pub(crate) mod requests;
pub(crate) mod types;

use axum::Router;

use crate::state::PresenceState;

pub(super) fn router() -> Router<PresenceState> {
    Router::new()
        .merge(types::router())
        .merge(requests::router())
        .merge(balances::router())
}

#[cfg(test)]
mod tests {
    use utoipa::{IntoParams, OpenApi, PartialSchema};

    use super::balances::{self, LeaveBalanceQuery};
    use super::dto::UpdateLeaveTypeInput;
    use super::requests::{self, ListLeaveRequestsQuery, MyLeaveRequestsQuery};
    use super::types::{self, ListLeaveTypesQuery};

    #[derive(OpenApi)]
    #[openapi(paths(
        types::handle_list_leave_types,
        types::handle_create_leave_type,
        types::handle_update_leave_type,
        types::handle_delete_leave_type,
        requests::handle_list_leave_requests,
        requests::handle_get_my_leave_requests,
        requests::handle_submit_leave_request,
        requests::handle_approve_leave_request,
        requests::handle_reject_leave_request,
        requests::handle_withdraw_leave_request,
        balances::handle_record_student_absence,
        balances::handle_get_my_leave_balances,
        balances::handle_get_user_leave_balances
    ))]
    struct LeaveApiDoc;

    #[test]
    fn leave_openapi_paths_and_params_compile_cleanly() {
        let doc = LeaveApiDoc::openapi();
        assert_eq!(doc.paths.paths.len(), 10);
        assert!(doc.components.is_some());
        assert!(!ListLeaveTypesQuery::into_params(|| None).is_empty());
        assert_eq!(ListLeaveRequestsQuery::into_params(|| None).len(), 3);
        assert_eq!(MyLeaveRequestsQuery::into_params(|| None).len(), 2);
        assert_eq!(LeaveBalanceQuery::into_params(|| None).len(), 1);
        let _ = UpdateLeaveTypeInput::schema();
    }
}
