mod export;
mod multipart;
mod push;
mod settings;
mod upload;

use axum::Router;
use axum::routing::{get, post};
use utoipa::OpenApi;

use super::domain::RdmKind;
use super::dto::{
    RdmCandidateItemDto, RdmCandidatesResponseDto, RdmFillResponseDto, RdmFillSheetSummaryDto,
    RdmFillSummaryDto, RdmFillUploadForm, RdmImportAction, RdmImportPreviewDto,
    RdmImportRefusedRowDto, RdmImportResponseDto, RdmImportRowIssueDto, RdmImportSheetPreviewDto,
    RdmImportUploadForm, RdmItemRefDto, RdmSettingDto, ReplaceRdmSettingRequest,
};
use super::dtos_push::{
    PushRdmAllRequest, PushRdmRequest, RdmAccountResponseDto, RdmLastPushDto,
    RdmPushBatchResponseDto, RdmPushDifferenceDto, RdmPushResponseDto, RdmPushStatus,
    RdmPushStatusRowDto, RdmPushStep, RdmRowStatus, SaveRdmAccountRequest,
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
        push::handle_get_rdm_account,
        push::handle_save_rdm_account,
        push::handle_list_rdm_push_status,
        push::handle_push_rdm_all,
        push::handle_push_rdm,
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
        RdmImportRefusedRowDto,
        RdmImportRowIssueDto,
        RdmImportPreviewDto,
        RdmImportResponseDto,
        RdmFillUploadForm,
        RdmImportUploadForm,
        SaveRdmAccountRequest,
        RdmAccountResponseDto,
        PushRdmAllRequest,
        RdmPushBatchResponseDto,
        PushRdmRequest,
        RdmPushStatus,
        RdmPushStep,
        RdmPushDifferenceDto,
        RdmPushResponseDto,
        RdmLastPushDto,
        RdmRowStatus,
        RdmPushStatusRowDto,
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
    Router::new()
        .route(
            "/assessment-items/rdm/workbook",
            get(export::handle_download_workbook),
        )
        .route(
            "/assessment-items/rdm/account",
            get(push::handle_get_rdm_account).put(push::handle_save_rdm_account),
        )
        .route(
            "/assessment-items/rdm/push-status",
            get(push::handle_list_rdm_push_status),
        )
        .route(
            "/assessment-items/rdm/push-all",
            post(push::handle_push_rdm_all),
        )
        .route(
            "/assessment-items/rdm/push/{teachingAssignmentId}",
            post(push::handle_push_rdm),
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
