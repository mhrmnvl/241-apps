use chrono::{DateTime, Utc};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::attachments::AttachmentSummaryDto;
use crate::modules::letters::domain::{LetterType, SignerRoleSlot};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetterSettingsDto {
    pub id: Uuid,
    pub institution_code: String,
    pub academic_year_code: String,
    pub number_pattern: String,
    pub default_city: String,
    pub arabic_institution_name: String,
    pub institution_title: String,
    pub address_lines: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub accreditation_bar: Option<String>,
    pub closing_motto_arabic: String,
    pub logo_attachment_id: Option<Uuid>,
    pub stamp_attachment_id: Option<Uuid>,
    pub logo_attachment: Option<AttachmentSummaryDto>,
    pub stamp_attachment: Option<AttachmentSummaryDto>,
    pub updated_by_user_id: Option<Uuid>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetterSignerDto {
    pub id: Uuid,
    pub employee_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub name: String,
    pub title: String,
    pub nip: Option<String>,
    pub role_slot: SignerRoleSlot,
    pub signature_attachment_id: Option<Uuid>,
    pub signature_attachment: Option<AttachmentSummaryDto>,
    pub is_default: bool,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetterCounterDto {
    pub letter_type: LetterType,
    pub code: String,
    pub scope: String,
    pub year: i32,
    pub last_number: i32,
    pub max_issued_sequence: i32,
}
