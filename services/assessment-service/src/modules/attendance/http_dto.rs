use serde::Deserialize;
use service_kit::error::AppError;
use service_kit::ids::dedup_uuids;
use service_kit::patch::PatchField;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::shared::types::AttendanceStatus;

const MAX_RECAP_CLASSROOMS: usize = 50;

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
    #[schema(format = Date)]
    pub date: String,
    pub schedule_id: Option<Uuid>,
    pub records: Vec<BulkAttendanceRecordRequest>,
}

#[derive(Debug, Clone, Copy, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceClassroomsQuery {
    pub semester_id: Option<Uuid>,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceRecapQuery {
    pub classroom_ids: String,
    pub semester_id: Uuid,
    pub month: Option<i32>,
    pub year: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttendanceTrendQuery {
    pub classroom_ids: String,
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

pub(crate) fn parse_classroom_ids(raw: &str) -> Result<Vec<Uuid>, AppError> {
    let ids = raw
        .split(',')
        .map(|part| Uuid::parse_str(part.trim()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| AppError::bad_request("INVALID_FILTER").with("filter", "classroomIds"))?;
    if ids.len() > MAX_RECAP_CLASSROOMS {
        return Err(AppError::bad_request("TOO_MANY_IDS").with("max", MAX_RECAP_CLASSROOMS));
    }
    Ok(dedup_uuids(ids))
}
