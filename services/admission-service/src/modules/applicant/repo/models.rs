use jiff::civil::Date;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::modules::applicant::domain::dto_request::{
    UpdateApplicationAchievementRequest, UpdateApplicationScholarshipRequest,
    UpdateMyApplicationRequest,
};
use crate::modules::applicant::domain::region::ResolvedRegion;
use crate::shared::enums::{
    AdmissionPaymentStatus, AdmissionStatus, AdmissionType, ParentRelation,
};

#[derive(Debug, Clone)]
pub(crate) struct CreateDraftInput {
    pub wave_id: Uuid,
    pub wave_code: String,
    pub registration_fee: i64,
    pub user_id: Uuid,
    pub full_name: String,
    pub username: String,
    pub phone: Option<String>,
    pub admission_type: Option<AdmissionType>,
    pub target_grade_id: Option<Uuid>,
    pub target_grade_level: Option<i32>,
}

#[derive(Debug, Clone)]
pub(crate) struct CreatedApplication {
    pub id: Uuid,
    pub registration_number: String,
}

#[derive(Debug, Clone)]
pub(crate) struct ApplicationRef {
    pub id: Uuid,
    pub status: AdmissionStatus,
}

#[derive(Debug, Clone)]
pub(crate) struct ApplicationPaymentRef {
    pub application_id: Uuid,
    pub wave_id: Uuid,
    pub status: AdmissionStatus,
    pub payment_id: Uuid,
    pub payment_status: AdmissionPaymentStatus,
}

#[derive(Debug, Clone)]
pub(crate) struct ParentDbInput {
    pub relation: ParentRelation,
    pub name: String,
    pub nik: Option<String>,
    pub birth_place: Option<String>,
    pub birth_date: Option<Date>,
    pub phone: Option<String>,
    pub occupation_id: Option<Uuid>,
    pub education_id: Option<Uuid>,
    pub income_range_id: Option<Uuid>,
    pub life_status_id: Option<Uuid>,
    pub domicile_id: Option<Uuid>,
    pub residence_id: Option<Uuid>,
    pub same_address_as_student: bool,
    pub street: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
    pub postal_code: Option<String>,
    pub region: ResolvedRegion,
    pub is_primary: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct UpdateApplicationDbInput {
    pub application_id: Uuid,
    pub scalar: UpdateMyApplicationRequest,
    pub birth_date: PatchField<Date>,
    pub student_region: Option<ResolvedRegion>,
    pub parents: Option<Vec<ParentDbInput>>,
    pub sync_shared_address: bool,
    pub achievements: Option<Vec<UpdateApplicationAchievementRequest>>,
    pub scholarships: Option<Vec<UpdateApplicationScholarshipRequest>>,
}

#[derive(Debug, Clone)]
pub(crate) struct SaveDocumentDbInput {
    pub application_id: Uuid,
    pub document_type_id: Uuid,
    pub uploaded_by_id: Uuid,
    pub filename: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
}

#[derive(Debug, Clone)]
pub(crate) struct SavePaymentProofDbInput {
    pub application_id: Uuid,
    pub payment_id: Uuid,
    pub uploaded_by_id: Uuid,
    pub bank_name: String,
    pub bank_account_id: Uuid,
    pub sender_account_name: String,
    pub transfer_date: Date,
    pub filename: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
}
