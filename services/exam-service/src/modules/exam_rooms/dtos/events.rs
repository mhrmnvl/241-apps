use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::exam_rooms::domain::{ExamEvent, ExamEventStatus, ExamRoom};
use crate::shared::policy::{ExamCategory, ExamType, category_of};

use super::{NullablePatch, deserialize_nullable_patch};

#[derive(Debug, Clone, Default, Deserialize, IntoParams)]
#[serde(rename_all = "camelCase")]
pub struct ExamEventQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    #[param(rename = "semesterId")]
    pub semester_id: Option<Uuid>,
    pub status: Option<ExamEventStatus>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateExamEventRequest {
    pub semester_id: Uuid,
    #[schema(min_length = 1, max_length = 150)]
    pub name: String,
    #[serde(rename = "type")]
    pub exam_type: ExamType,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    #[serde(default)]
    #[schema(minimum = 0)]
    pub late_tolerance_minutes: Option<i32>,
    #[serde(default)]
    #[schema(minimum = 0)]
    pub min_submit_minutes: Option<i32>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateExamEventRequest {
    #[serde(default)]
    #[schema(min_length = 1, max_length = 150)]
    pub name: Option<String>,
    #[serde(default, rename = "type")]
    pub exam_type: Option<ExamType>,
    #[serde(default)]
    pub starts_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub ends_at: Option<DateTime<Utc>>,
    #[serde(default)]
    #[schema(minimum = 0)]
    pub late_tolerance_minutes: Option<i32>,
    #[serde(default)]
    #[schema(minimum = 0)]
    pub min_submit_minutes: Option<i32>,
    #[serde(default)]
    pub status: Option<ExamEventStatus>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamEventDto {
    pub id: Uuid,
    pub semester_id: Uuid,
    pub name: String,
    #[serde(rename = "type")]
    pub exam_type: ExamType,
    pub category: ExamCategory,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub late_tolerance_minutes: i32,
    pub min_submit_minutes: i32,
    pub status: ExamEventStatus,
}

impl From<ExamEvent> for ExamEventDto {
    fn from(event: ExamEvent) -> Self {
        Self {
            id: event.id,
            semester_id: event.semester_id,
            name: event.name,
            exam_type: event.exam_type,
            category: category_of(event.exam_type),
            starts_at: event.starts_at,
            ends_at: event.ends_at,
            late_tolerance_minutes: event.late_tolerance_minutes,
            min_submit_minutes: event.min_submit_minutes,
            status: event.status,
        }
    }
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateExamRoomRequest {
    #[schema(min_length = 1, max_length = 30)]
    pub code: String,
    #[schema(min_length = 1, max_length = 100)]
    pub name: String,
    #[serde(default)]
    #[schema(max_length = 100, nullable = true)]
    pub building: Option<String>,
    #[schema(minimum = 1)]
    pub capacity: i32,
    #[serde(default)]
    pub technician_user_id: Option<Uuid>,
}

#[derive(Debug, Clone, Default, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UpdateExamRoomRequest {
    #[serde(default)]
    #[schema(min_length = 1, max_length = 30)]
    pub code: Option<String>,
    #[serde(default)]
    #[schema(min_length = 1, max_length = 100)]
    pub name: Option<String>,
    #[serde(default, deserialize_with = "deserialize_nullable_patch")]
    #[schema(value_type = Option<String>, nullable = true)]
    pub building: NullablePatch<String>,
    #[serde(default)]
    #[schema(minimum = 1)]
    pub capacity: Option<i32>,
    #[serde(default, deserialize_with = "deserialize_nullable_patch")]
    #[schema(value_type = Option<Uuid>, nullable = true)]
    pub technician_user_id: NullablePatch<Uuid>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ExamRoomDto {
    pub id: Uuid,
    pub event_id: Uuid,
    pub code: String,
    pub name: String,
    pub building: Option<String>,
    pub capacity: i32,
    pub technician_user_id: Option<Uuid>,
    pub token_rotation: i32,
}

impl From<ExamRoom> for ExamRoomDto {
    fn from(room: ExamRoom) -> Self {
        Self {
            id: room.id,
            event_id: room.event_id,
            code: room.code,
            name: room.name,
            building: room.building,
            capacity: room.capacity,
            technician_user_id: room.technician_user_id,
            token_rotation: room.token_rotation,
        }
    }
}
