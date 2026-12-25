use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::shared::enums::{AdmissionPaymentStatus, AdmissionStatus};
use platform_core::gender::UserGender;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApplicationSummaryWaveDto {
    pub id: Uuid,
    pub name: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApplicationSummaryPaymentDto {
    pub status: AdmissionPaymentStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApplicationSummaryCountDto {
    pub documents: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ApplicationSummaryDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub wave_id: Uuid,
    pub registration_number: String,
    pub status: AdmissionStatus,
    pub full_name: String,
    pub nickname: Option<String>,
    pub gender: Option<UserGender>,
    pub birth_place: Option<String>,
    pub birth_date: Option<Timestamp>,
    pub nik: Option<String>,
    pub nisn: Option<String>,
    pub religion_id: Option<Uuid>,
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
    pub previous_school_name: Option<String>,
    pub previous_school_npsn: Option<String>,
    pub previous_school_address: Option<String>,
    pub graduation_year: Option<i32>,
    pub submitted_at: Option<Timestamp>,
    pub revision_note: Option<String>,
    pub verified_by_id: Option<Uuid>,
    pub verified_at: Option<Timestamp>,
    pub decided_by_id: Option<Uuid>,
    pub decided_at: Option<Timestamp>,
    pub decision_note: Option<String>,
    pub enrolled_student_id: Option<Uuid>,
    pub enrolled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub wave: ApplicationSummaryWaveDto,
    pub payment: Option<ApplicationSummaryPaymentDto>,
    #[serde(rename = "_count")]
    pub count: ApplicationSummaryCountDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct InternalApplicationDto {
    pub id: Uuid,
    pub user_id: Uuid,
    pub registration_number: String,
    pub full_name: String,
    pub status: AdmissionStatus,
    pub wave_id: Uuid,
    pub wave_name: Option<String>,
    pub target_grade_id: Option<Uuid>,
}
