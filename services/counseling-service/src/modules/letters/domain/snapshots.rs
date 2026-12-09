use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::modules::letters::domain::types::SignerRoleSlot;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum SignerPosition {
    Primary,
    Secondary,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetterheadDto {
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
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LetterSignerSnapshotDto {
    pub position: SignerPosition,
    pub id: Uuid,
    pub name: String,
    pub title: String,
    pub nip: Option<String>,
    pub role_slot: SignerRoleSlot,
    pub signature_attachment_id: Option<Uuid>,
}
