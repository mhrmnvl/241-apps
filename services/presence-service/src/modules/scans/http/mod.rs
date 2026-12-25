pub(crate) mod dto;
pub(crate) mod handlers;

use axum::Router;

use crate::state::PresenceState;

pub(super) fn router() -> Router<PresenceState> {
    handlers::router()
}

pub(super) fn bulk_router() -> Router<PresenceState> {
    handlers::bulk_router()
}

#[cfg(test)]
mod tests {
    use utoipa::{IntoParams, OpenApi, PartialSchema};

    use super::dto::{
        BatchScanResultDto, RecordBatchScansInput, RecordScanInput, ScanListItemDto, ScanQuery,
        ScanResultDto,
    };
    use super::handlers;

    #[derive(OpenApi)]
    #[openapi(paths(
        handlers::handle_pair_device,
        handlers::handle_unpair_device,
        handlers::handle_get_clock,
        handlers::handle_record_scan,
        handlers::handle_record_batch,
        handlers::handle_list_scans
    ))]
    struct ScansApiDoc;

    #[test]
    fn openapi_paths_and_params_compile_cleanly() {
        let doc = ScansApiDoc::openapi();
        assert_eq!(doc.paths.paths.len(), 5);
        assert!(doc.components.is_some());
        assert_eq!(ScanQuery::into_params(|| None).len(), 7);
        let _ = RecordScanInput::schema();
        let _ = RecordBatchScansInput::schema();
        let _ = ScanResultDto::schema();
        let _ = BatchScanResultDto::schema();
        let _ = ScanListItemDto::schema();
    }
}
