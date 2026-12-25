use utoipa::OpenApi;

use crate::modules::attachments::{AttachmentSummaryDto, OwnerModule};
use crate::modules::cases::{
    CaseCategory, CaseDetailDto, CaseDto, CaseSortBy, CaseSource, CaseStatus, CounselingSessionDto,
    CreateCaseInput, CreateSessionInput, LinkedCaseIncidentDto, SessionMethod,
    SyncCaseIncidentsInput, UpdateCaseInput, UpdateSessionInput,
};
use crate::modules::ethics::EthicsSeverity;
use crate::modules::ethics::domain::{
    CreateEthicsRuleInput, EthicsRule, EthicsSortBy, UpdateEthicsRuleInput,
};
use crate::modules::incidents::{
    CreateIncidentInput, IncidentDetailDto, IncidentDto, IncidentEvidenceDto, IncidentKind,
    IncidentSortBy, IncidentStatus, UpdateIncidentInput, UploadEvidenceForm,
};
use crate::modules::letters::{
    CreateLetterInput, CreateSignerInput, LetterAssetKind, LetterAttachmentDto, LetterCounterDto,
    LetterDetailDto, LetterDetailsDto, LetterSettingsDto, LetterSignerDto, LetterSignerSnapshotDto,
    LetterSortBy, LetterStatus, LetterSubjectDto, LetterSubjectInput, LetterSubjectKind,
    LetterSummaryDto, LetterType, LetterheadDto, LinkEvidenceInput, LinkedLetterActivityDto,
    LinkedLetterCaseDto, LinkedLetterIncidentDto, SignerPosition, SignerRoleSlot,
    UpdateLetterAttachmentInput, UpdateLetterCounterInput, UpdateLetterInput,
    UpdateLetterSettingsInput, UpdateSignerInput, UploadBinaryFileForm, UploadLetterAttachmentForm,
    VoidLetterInput,
};
use crate::platform::academic_lookup::{ClassroomRef, SemesterRef};
use crate::platform::employee_lookup::EmployeeDirectoryRef;
use crate::platform::profile_lookup::SchoolProfileRef;
use crate::platform::student_lookup::{
    StudentBasicRef, StudentDirectoryRef, StudentPersonalDataPartyRef, StudentPersonalDataRef,
    StudentSearchRef,
};
use platform_core::error::ErrorEnvelope;
use platform_core::health::{HealthInfo, HealthResponse, HealthStatusDetail};
use platform_core::pagination::SortOrder;
use platform_core::response::PaginationMeta;

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Counseling Service API"),
    paths(
        crate::modules::attachments::http::handle_get_attachment_content,
        crate::modules::ethics::http::handle_list_ethics_rules,
        crate::modules::ethics::http::handle_get_ethics_rule,
        crate::modules::ethics::http::handle_create_ethics_rule,
        crate::modules::ethics::http::handle_update_ethics_rule,
        crate::modules::ethics::http::handle_delete_ethics_rule,
        crate::modules::incidents::http::handlers::handle_list_incidents,
        crate::modules::incidents::http::handlers::handle_get_incident,
        crate::modules::incidents::http::handlers::handle_create_incident,
        crate::modules::incidents::http::handlers::handle_update_incident,
        crate::modules::incidents::http::handlers::handle_delete_incident,
        crate::modules::incidents::http::handlers::handle_upload_incident_evidence,
        crate::modules::incidents::http::handlers::handle_delete_incident_evidence,
        crate::modules::cases::http::case_handlers::handle_list_cases,
        crate::modules::cases::http::case_handlers::handle_get_case,
        crate::modules::cases::http::case_handlers::handle_create_case,
        crate::modules::cases::http::case_handlers::handle_update_case,
        crate::modules::cases::http::case_handlers::handle_delete_case,
        crate::modules::cases::http::case_handlers::handle_sync_case_incidents,
        crate::modules::cases::http::session_handlers::handle_list_case_sessions,
        crate::modules::cases::http::session_handlers::handle_create_case_session,
        crate::modules::cases::http::session_handlers::handle_update_case_session,
        crate::modules::cases::http::session_handlers::handle_delete_case_session,
        crate::modules::letters::http::settings_http::handle_get_letter_settings,
        crate::modules::letters::http::settings_http::handle_update_letter_settings,
        crate::modules::letters::http::settings_http::handle_upload_letter_asset,
        crate::modules::letters::http::settings_http::handle_get_letter_counters,
        crate::modules::letters::http::settings_http::handle_update_letter_counter,
        crate::modules::letters::http::signers_http::handle_list_signers,
        crate::modules::letters::http::signers_http::handle_create_signer,
        crate::modules::letters::http::signers_http::handle_update_signer,
        crate::modules::letters::http::signers_http::handle_delete_signer,
        crate::modules::letters::http::signers_http::handle_upload_signer_signature,
        crate::modules::letters::http::letters_http::handle_list_letters,
        crate::modules::letters::http::letters_http::handle_get_letter,
        crate::modules::letters::http::letters_http::handle_create_letter,
        crate::modules::letters::http::letters_http::handle_update_letter,
        crate::modules::letters::http::letters_http::handle_delete_letter,
        crate::modules::letters::http::lifecycle_http::handle_issue_letter,
        crate::modules::letters::http::lifecycle_http::handle_void_letter,
        crate::modules::letters::http::lifecycle_http::handle_upload_signed_archive,
        crate::modules::letters::http::attachments_http::handle_link_letter_evidence,
        crate::modules::letters::http::attachments_http::handle_upload_letter_attachment,
        crate::modules::letters::http::attachments_http::handle_update_letter_attachment,
        crate::modules::letters::http::attachments_http::handle_delete_letter_attachment,
    ),
    components(schemas(
        ErrorEnvelope,
        PaginationMeta,
        SortOrder,
        HealthResponse,
        HealthInfo,
        HealthStatusDetail,
        StudentSearchRef,
        StudentDirectoryRef,
        StudentBasicRef,
        StudentPersonalDataPartyRef,
        StudentPersonalDataRef,
        SemesterRef,
        ClassroomRef,
        EmployeeDirectoryRef,
        SchoolProfileRef,
        OwnerModule,
        AttachmentSummaryDto,
        EthicsSeverity,
        EthicsSortBy,
        EthicsRule,
        CreateEthicsRuleInput,
        UpdateEthicsRuleInput,
        IncidentKind,
        IncidentStatus,
        IncidentSortBy,
        IncidentDto,
        IncidentDetailDto,
        IncidentEvidenceDto,
        CreateIncidentInput,
        UpdateIncidentInput,
        UploadEvidenceForm,
        CaseCategory,
        CaseSource,
        CaseStatus,
        SessionMethod,
        CaseSortBy,
        CaseDto,
        LinkedCaseIncidentDto,
        CaseDetailDto,
        CounselingSessionDto,
        CreateCaseInput,
        UpdateCaseInput,
        SyncCaseIncidentsInput,
        CreateSessionInput,
        UpdateSessionInput,
        LetterType,
        LetterStatus,
        LetterSubjectKind,
        SignerRoleSlot,
        LetterAssetKind,
        LetterSortBy,
        SignerPosition,
        LetterDetailsDto,
        LetterheadDto,
        LetterSignerSnapshotDto,
        LetterSettingsDto,
        LetterSignerDto,
        LetterCounterDto,
        LetterSubjectDto,
        LetterAttachmentDto,
        LinkedLetterIncidentDto,
        LinkedLetterCaseDto,
        LinkedLetterActivityDto,
        LetterSummaryDto,
        LetterDetailDto,
        UpdateLetterSettingsInput,
        UpdateLetterCounterInput,
        CreateSignerInput,
        UpdateSignerInput,
        LetterSubjectInput,
        CreateLetterInput,
        UpdateLetterInput,
        VoidLetterInput,
        LinkEvidenceInput,
        UpdateLetterAttachmentInput,
        UploadBinaryFileForm,
        UploadLetterAttachmentForm,
    ))
)]
pub struct CounselingOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = CounselingOpenApi::openapi();
    doc.merge(crate::modules::gate_passes::http::GatePassesApi::openapi());
    doc.merge(crate::modules::activities::http::ActivitiesApi::openapi());
    doc.merge(crate::modules::dashboard::http::DashboardApi::openapi());
    doc.merge(crate::modules::references::http::ReferencesApi::openapi());
    env!("CARGO_PKG_VERSION").clone_into(&mut doc.info.version);
    doc
}
