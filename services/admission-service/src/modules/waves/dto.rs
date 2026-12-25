use jiff::Timestamp;
use platform_core::patch::PatchField;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use super::domain::WaveRow;
use crate::modules::document_types::DocumentTypeSummaryDto;
use crate::shared::http_utils::{deserialize_optional_bool, deserialize_optional_uuid};
use crate::shared::time::date_to_utc_midnight;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListWavesQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub search: Option<String>,
    #[serde(default, deserialize_with = "deserialize_optional_uuid")]
    #[param(value_type = Option<Uuid>)]
    pub academic_year_id: Option<Uuid>,
    #[serde(default, deserialize_with = "deserialize_optional_bool")]
    #[param(value_type = Option<bool>)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateWaveRequest {
    pub name: String,
    pub code: String,
    pub academic_year_id: Uuid,
    #[schema(format = Date)]
    pub start_date: String,
    #[schema(format = Date)]
    pub end_date: String,
    pub quota: i32,
    pub registration_fee: i64,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateWaveRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub academic_year_id: Option<Uuid>,
    #[serde(default)]
    #[schema(format = Date)]
    pub start_date: Option<String>,
    #[serde(default)]
    #[schema(format = Date)]
    pub end_date: Option<String>,
    #[serde(default)]
    pub quota: Option<i32>,
    #[serde(default)]
    pub registration_fee: Option<i64>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub description: PatchField<String>,
    #[serde(default)]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AcademicYearRefDto {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WaveCountDto {
    pub applications: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WaveDto {
    pub academic_year: Option<AcademicYearRefDto>,
    #[serde(rename = "_count", skip_serializing_if = "Option::is_none")]
    pub count: Option<WaveCountDto>,
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub code: String,
    pub name: String,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
    pub quota: i32,
    pub registration_fee: i64,
    pub description: Option<String>,
    pub is_active: bool,
    pub last_registration_seq: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl WaveDto {
    pub(crate) fn from_row(
        row: WaveRow,
        academic_year: Option<AcademicYearRefDto>,
        applications_count: Option<i64>,
    ) -> Self {
        Self {
            academic_year,
            count: applications_count.map(|applications| WaveCountDto { applications }),
            id: row.id,
            academic_year_id: row.academic_year_id,
            code: row.code,
            name: row.name,
            start_date: date_to_utc_midnight(row.start_date),
            end_date: date_to_utc_midnight(row.end_date),
            quota: row.quota,
            registration_fee: row.registration_fee,
            description: row.description,
            is_active: row.is_active,
            last_registration_seq: row.last_registration_seq,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WaveSummaryDto {
    pub academic_year: Option<AcademicYearRefDto>,
    #[serde(rename = "_count")]
    pub count: WaveCountDto,
    pub id: Uuid,
    pub academic_year_id: Uuid,
    pub code: String,
    pub name: String,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
    pub quota: i32,
    pub filled_count: i64,
    pub registration_fee: i64,
    pub description: Option<String>,
    pub is_active: bool,
    pub last_registration_seq: i32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActiveWaveDto {
    pub id: Uuid,
    pub name: String,
    pub code: String,
    pub academic_year: Option<String>,
    pub start_date: Timestamp,
    pub end_date: Timestamp,
    pub quota: i32,
    pub remaining_quota: i64,
    pub registration_fee: i64,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActiveWavesResponseDto {
    pub waves: Vec<ActiveWaveDto>,
    pub document_types: Vec<DocumentTypeSummaryDto>,
}
