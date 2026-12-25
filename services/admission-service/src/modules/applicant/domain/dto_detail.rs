use jiff::Timestamp;
use platform_core::actor_names;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use super::dto::DocumentTypeWithDueDateDto;
use super::dto_parts::{
    AdmissionDocumentDto, AdmissionPaymentDto, ApplicationAchievementDto, ApplicationParentDto,
    ApplicationScholarshipDto, ApplicationUserSummaryDto, ApplicationWaveDto, NamedRefDto,
};
use crate::shared::enums::{AdmissionStatus, AdmissionType};
use platform_core::gender::UserGender;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationDetailDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub wave_id: Uuid,
    pub registration_number: String,
    pub status: AdmissionStatus,
    pub admission_type: Option<AdmissionType>,
    pub target_grade_id: Option<Uuid>,
    pub target_grade_level: Option<i32>,
    pub nis: Option<String>,
    pub full_name: String,
    pub nickname: Option<String>,
    pub gender: Option<UserGender>,
    pub birth_place: Option<String>,
    pub birth_date: Option<Timestamp>,
    pub nik: Option<String>,
    pub nisn: Option<String>,
    pub religion_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub religion: Option<NamedRefDto>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub child_order: Option<i32>,
    pub sibling_count: Option<i32>,
    pub street: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
    pub village: Option<String>,
    pub district: Option<String>,
    pub city: Option<String>,
    pub province: Option<String>,
    pub postal_code: Option<String>,
    pub province_code: Option<String>,
    pub regency_code: Option<String>,
    pub district_code: Option<String>,
    pub village_code: Option<String>,
    pub hobby: Option<String>,
    pub aspiration: Option<String>,
    pub financing_source_id: Option<Uuid>,
    pub disability_type_id: Option<Uuid>,
    pub special_need_id: Option<Uuid>,
    pub student_residence_id: Option<Uuid>,
    pub travel_distance_id: Option<Uuid>,
    pub travel_time_id: Option<Uuid>,
    pub transportation_id: Option<Uuid>,
    pub previous_school_name: Option<String>,
    pub previous_school_npsn: Option<String>,
    pub previous_school_address: Option<String>,
    pub graduation_year: Option<i32>,
    pub submitted_at: Option<Timestamp>,
    pub revision_note: Option<String>,
    pub verified_by_id: Option<Uuid>,
    pub verified_by_name: Option<String>,
    pub verified_at: Option<Timestamp>,
    pub decided_by_id: Option<Uuid>,
    pub decided_by_name: Option<String>,
    pub decided_at: Option<Timestamp>,
    pub decision_note: Option<String>,
    pub enrolled_student_id: Option<Uuid>,
    pub enrolled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<ApplicationUserSummaryDto>,
    pub wave: Option<ApplicationWaveDto>,
    pub parents: Vec<ApplicationParentDto>,
    pub achievements: Vec<ApplicationAchievementDto>,
    pub scholarships: Vec<ApplicationScholarshipDto>,
    pub documents: Vec<AdmissionDocumentDto>,
    pub payment: Option<AdmissionPaymentDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MyApplicationDto {
    #[serde(flatten)]
    pub application: ApplicationDetailDto,
    pub document_types: Vec<DocumentTypeWithDueDateDto>,
    pub wave_is_full: bool,
}
actor_names!(ApplicationDetailDto { verified_by_id => verified_by_name, decided_by_id => decided_by_name; documents, payment });
