mod export;
mod multipart;
mod settings;
mod upload;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use super::domain::RdmKind;
use super::dtos::{
    RdmCandidateItemDto, RdmCandidatesResponseDto, RdmFillResponseDto, RdmFillSheetSummaryDto,
    RdmFillSummaryDto, RdmFillUploadForm, RdmImportAction, RdmImportPreviewDto,
    RdmImportResponseDto, RdmImportRowIssueDto, RdmImportSheetPreviewDto, RdmImportUploadForm,
    RdmItemRefDto, RdmSettingDto, ReplaceRdmSettingRequest,
};
use crate::shared::types::AssessmentType;
use crate::state::AssessmentState;

#[derive(OpenApi)]
#[openapi(
    paths(
        settings::handle_get_setting,
        settings::handle_replace_setting,
        export::handle_candidates,
        export::handle_download_workbook,
        multipart::handle_fill,
        multipart::handle_import_preview,
        multipart::handle_import_confirm,
    ),
    components(schemas(
        AssessmentType,
        RdmKind,
        RdmSettingDto,
        ReplaceRdmSettingRequest,
        RdmCandidateItemDto,
        RdmCandidatesResponseDto,
        RdmFillSheetSummaryDto,
        RdmItemRefDto,
        RdmFillSummaryDto,
        RdmFillResponseDto,
        RdmImportAction,
        RdmImportSheetPreviewDto,
        RdmImportRowIssueDto,
        RdmImportPreviewDto,
        RdmImportResponseDto,
        RdmFillUploadForm,
        RdmImportUploadForm,
    ))
)]
pub(crate) struct RdmApi;

pub(crate) fn router() -> Router<AssessmentState> {
    Router::new()
        .route(
            "/assessment-settings/rdm",
            get(settings::handle_get_setting).put(settings::handle_replace_setting),
        )
        .route(
            "/assessment-items/rdm/candidates",
            get(export::handle_candidates),
        )
}

pub(crate) fn bulk_router() -> Router<AssessmentState> {
    Router::new().route(
        "/assessment-items/rdm/workbook",
        get(export::handle_download_workbook),
    )
}

pub(crate) fn upload_router() -> Router<AssessmentState> {
    Router::new()
        .route("/assessment-items/rdm/fill", post(multipart::handle_fill))
        .route(
            "/assessment-items/rdm/import/preview",
            post(multipart::handle_import_preview),
        )
        .route(
            "/assessment-items/rdm/import",
            post(multipart::handle_import_confirm),
        )
}
