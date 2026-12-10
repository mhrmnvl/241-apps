use platform_core::patch::PatchField;
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::types::AttendanceStatus;

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub enrollment_id: Option<Uuid>,
    pub schedule_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub status: Option<AttendanceStatus>,
    pub date: Option<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CreateAttendanceRequest {
    pub enrollment_id: Uuid,
    pub schedule_id: Option<Uuid>,
    pub date: String,
    pub status: AttendanceStatus,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateAttendanceRequest {
    pub status: Option<AttendanceStatus>,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub note: PatchField<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkAttendanceRecordRequest {
    pub enrollment_id: Uuid,
    pub status: AttendanceStatus,
    #[serde(default)]
    #[schema(value_type = Option<String>)]
    pub note: PatchField<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BulkUpsertAttendanceRequest {
    pub date: String,
    pub schedule_id: Option<Uuid>,
    pub records: Vec<BulkAttendanceRecordRequest>,
}

#[derive(Debug, Clone, Copy, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceRecapQuery {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub month: Option<i32>,
    pub year: Option<i32>,
}

#[derive(Debug, Clone, Copy, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceTrendQuery {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceSuggestionQuery {
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub date: String,
}
