pub mod dto;
pub(crate) mod handlers;
pub(crate) mod internal;

use axum::Router;

use crate::state::PresenceState;

pub(super) fn router() -> Router<PresenceState> {
    handlers::router()
}

pub(super) fn bulk_router() -> Router<PresenceState> {
    Router::new()
        .merge(handlers::bulk_router())
        .merge(internal::bulk_router())
}

#[cfg(test)]
mod tests {
    use utoipa::{IntoParams, OpenApi, PartialSchema};

    use super::dto::{
        ListDailyRecordsQuery, MyDailyRecordsQuery, RecapQuery, UpdateDailyPresenceInput,
    };
    use super::handlers;
    use super::internal;

    #[derive(OpenApi)]
    #[openapi(paths(
        handlers::handle_list_daily_records,
        handlers::handle_get_my_daily_records,
        handlers::handle_get_recap,
        handlers::handle_export_recap,
        handlers::handle_get_daily_record,
        handlers::handle_create_daily_record,
        handlers::handle_update_daily_record,
        internal::handle_by_users,
        internal::handle_monthly_summary
    ))]
    struct DailyRecordsApiDoc;

    #[test]
    fn openapi_paths_and_params_compile_cleanly() {
        let doc = DailyRecordsApiDoc::openapi();
        assert_eq!(doc.paths.paths.len(), 7);
        assert!(doc.components.is_some());
        let list_params =
            ListDailyRecordsQuery::into_params(|| Some(utoipa::openapi::path::ParameterIn::Query));
        assert!(
            list_params
                .iter()
                .any(|p| p.name == "date" && matches!(p.required, utoipa::openapi::Required::True))
        );
        assert!(!MyDailyRecordsQuery::into_params(|| None).is_empty());
        assert_eq!(RecapQuery::into_params(|| None).len(), 4);
        let _ = UpdateDailyPresenceInput::schema();
    }
}
