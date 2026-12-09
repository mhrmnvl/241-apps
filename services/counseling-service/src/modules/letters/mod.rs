pub(crate) mod domain;
pub(crate) mod http;
mod repo;
mod use_cases;

use axum::Router;

use crate::state::CounselingState;

pub(crate) use domain::{
    CreateLetterInput, CreateSignerInput, LetterAssetKind, LetterDetailsDto,
    LetterSignerSnapshotDto, LetterSortBy, LetterStatus, LetterSubjectInput, LetterSubjectKind,
    LetterType, LetterheadDto, LinkEvidenceInput, SignerPosition, SignerRoleSlot,
    UpdateLetterAttachmentInput, UpdateLetterCounterInput, UpdateLetterInput,
    UpdateLetterSettingsInput, UpdateSignerInput, VoidLetterInput,
};
pub(crate) use http::dto::{UploadBinaryFileForm, UploadLetterAttachmentForm};
pub(crate) use use_cases::{
    LetterAttachmentDto, LetterCounterDto, LetterDetailDto, LetterSettingsDto, LetterSignerDto,
    LetterSubjectDto, LetterSummaryDto, LinkedLetterActivityDto, LinkedLetterCaseDto,
    LinkedLetterIncidentDto,
};

pub(crate) fn router() -> Router<CounselingState> {
    http::router()
}

pub(crate) fn upload_router() -> Router<CounselingState> {
    http::upload_router()
}

pub(crate) fn image_upload_router() -> Router<CounselingState> {
    http::image_upload_router()
}
