use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::pagination::SortOrder;
use platform_core::response::PaginationMeta;
use utoipa::OpenApi;

use crate::modules::categories::domain::{
    CategorySequenceResponse, CreateCategoryInput, LetterCategory, LetterCategoryWithSequence,
    LetterLayoutType, SetCategorySequenceInput, TemplateEntitySource, UpdateCategoryInput,
};
use crate::modules::categories::http as cat_http;
use crate::modules::dashboard::domain::DashboardSummary;
use crate::modules::dashboard::http as dash_http;
use crate::modules::incoming::UploadIncomingFileForm;
use crate::modules::incoming::domain::{
    CreateDispositionInput, CreateIncomingLetterInput, DispositionDto, DispositionStatus,
    IncomingDispositionStatusFilter, IncomingLetter, IncomingLetterSortBy, IncomingLetterUrgency,
    UpdateDispositionInput, UpdateIncomingLetterInput,
};
use crate::modules::incoming::http::{
    disposition_handlers as inc_disp, file_handlers as inc_files, letter_handlers as inc_letters,
};
use crate::modules::lookups::domain::{
    EmployeeLookupItem, LookupContext, LookupMeta, StudentLookupItem,
};
use crate::modules::lookups::http as lookup_http;
use crate::modules::me_dispositions::domain::{
    MyDisposition, MyDispositionIncomingLetter, UpdateMyDispositionInput,
};
use crate::modules::me_dispositions::http as me_http;
use crate::modules::outgoing::UploadOutgoingArchiveForm;
use crate::modules::outgoing::domain::{
    CreateOutgoingLetterInput, CreateOutgoingLetterMode, LetterheadSnapshot, OutgoingLetter,
    OutgoingLetterMode, OutgoingLetterSortBy, OutgoingLetterStatus, ReserveOutgoingLetterInput,
    SignerSnapshot, SnapshotAssetSlot, UpdateOutgoingLetterInput, VoidOutgoingLetterInput,
};
use crate::modules::outgoing::http::{
    file_handlers as out_files, lifecycle_handlers as out_life, read_handlers as out_read,
    write_handlers as out_write,
};
use crate::modules::settings::UploadSettingAssetForm;
use crate::modules::settings::domain::{
    CorrespondenceSetting, SettingAssetSlot, UpdateSettingInput,
};
use crate::modules::settings::http as set_http;
use crate::modules::signers::UploadSignerSignatureForm;
use crate::modules::signers::domain::{CorrespondenceSigner, CreateSignerInput, UpdateSignerInput};
use crate::modules::signers::http as sig_http;
use crate::modules::templates::domain::{CreateTemplateInput, LetterTemplate, UpdateTemplateInput};
use crate::modules::templates::http::{read_handlers as tpl_read, write_handlers as tpl_write};
use crate::platform::identity_lookup::SchoolProfileRef;
use crate::shared::decree::{DecreeDecision, DecreeSections};

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Correspondence Service API"),
    paths(
        set_http::handle_get_setting,
        set_http::handle_update_setting,
        set_http::handle_upload_setting_asset,
        set_http::handle_download_setting_asset,
        sig_http::handle_list_signers,
        sig_http::handle_create_signer,
        sig_http::handle_update_signer,
        sig_http::handle_delete_signer,
        sig_http::handle_upload_signer_signature,
        sig_http::handle_download_signer_signature,
        cat_http::handle_list_categories,
        cat_http::handle_create_category,
        cat_http::handle_update_category,
        cat_http::handle_delete_category,
        cat_http::handle_set_category_sequence,
        tpl_read::handle_list_templates,
        tpl_read::handle_get_template,
        tpl_write::handle_create_template,
        tpl_write::handle_update_template,
        tpl_write::handle_delete_template,
        tpl_write::handle_duplicate_template,
        out_read::handle_list_outgoing_letters,
        out_read::handle_get_outgoing_letter,
        out_write::handle_create_outgoing_letter,
        out_write::handle_reserve_outgoing_letter,
        out_write::handle_update_outgoing_letter,
        out_write::handle_delete_outgoing_letter,
        out_life::handle_issue_outgoing_letter,
        out_life::handle_void_outgoing_letter,
        out_life::handle_duplicate_outgoing_letter,
        out_files::handle_upload_outgoing_archive,
        out_files::handle_download_outgoing_archive,
        out_files::handle_download_snapshot_asset,
        inc_letters::handle_list_incoming_letters,
        inc_letters::handle_create_incoming_letter,
        inc_letters::handle_get_incoming_letter,
        inc_letters::handle_update_incoming_letter,
        inc_letters::handle_delete_incoming_letter,
        inc_files::handle_upload_incoming_file,
        inc_files::handle_download_incoming_file,
        inc_disp::handle_create_disposition,
        inc_disp::handle_update_disposition,
        inc_disp::handle_delete_disposition,
        me_http::handle_list_my_dispositions,
        me_http::handle_get_my_disposition,
        me_http::handle_update_my_disposition,
        me_http::handle_download_my_disposition_file,
        lookup_http::handle_get_lookup_context,
        lookup_http::handle_search_students,
        lookup_http::handle_search_employees,
        dash_http::handle_get_dashboard,
    ),
    components(schemas(
        ErrorEnvelope,
        PaginationMeta,
        SortOrder,
        HealthResponse,
        HealthInfo,
        HealthStatusDetail,
        SchoolProfileRef,
        DecreeDecision,
        DecreeSections,
        CorrespondenceSetting,
        SettingAssetSlot,
        UpdateSettingInput,
        UploadSettingAssetForm,
        CorrespondenceSigner,
        CreateSignerInput,
        UpdateSignerInput,
        UploadSignerSignatureForm,
        LetterLayoutType,
        TemplateEntitySource,
        LetterCategory,
        LetterCategoryWithSequence,
        CategorySequenceResponse,
        CreateCategoryInput,
        UpdateCategoryInput,
        SetCategorySequenceInput,
        LetterTemplate,
        CreateTemplateInput,
        UpdateTemplateInput,
        OutgoingLetterStatus,
        OutgoingLetterMode,
        CreateOutgoingLetterMode,
        OutgoingLetterSortBy,
        SnapshotAssetSlot,
        LetterheadSnapshot,
        SignerSnapshot,
        OutgoingLetter,
        CreateOutgoingLetterInput,
        ReserveOutgoingLetterInput,
        UpdateOutgoingLetterInput,
        VoidOutgoingLetterInput,
        UploadOutgoingArchiveForm,
        IncomingLetterUrgency,
        DispositionStatus,
        IncomingDispositionStatusFilter,
        IncomingLetterSortBy,
        DispositionDto,
        IncomingLetter,
        CreateIncomingLetterInput,
        UpdateIncomingLetterInput,
        CreateDispositionInput,
        UpdateDispositionInput,
        UploadIncomingFileForm,
        MyDispositionIncomingLetter,
        MyDisposition,
        UpdateMyDispositionInput,
        LookupContext,
        LookupMeta,
        StudentLookupItem,
        EmployeeLookupItem,
        DashboardSummary,
    ))
)]
pub struct CorrespondenceOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = CorrespondenceOpenApi::openapi();
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}
