pub(super) mod commands;
pub(super) mod queries;

use jiff::Timestamp;
use jiff::civil::Date;
use platform_core::error::AppError;
use platform_core::pagination::SortOrder;
use sqlx::FromRow;
use uuid::Uuid;

use crate::modules::gate_passes::domain::{
    GatePassDirection, GatePassReasonCategory, GatePassSortBy, GatePassStatus,
};

#[derive(Debug, Clone, Default)]
pub(in crate::modules::gate_passes) struct ListGatePassesFilter {
    pub student_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub semester_id: Option<Uuid>,
    pub pass_date: Option<Date>,
    pub date_from: Option<Date>,
    pub date_to: Option<Date>,
    pub direction: Option<GatePassDirection>,
    pub status: Option<GatePassStatus>,
    pub search: Option<String>,
    pub sort_by: GatePassSortBy,
    pub sort_order: SortOrder,
}

#[derive(Debug, Clone, FromRow)]
pub(in crate::modules::gate_passes) struct GatePassRecordRow {
    pub id: Uuid,
    pub pass_number: String,
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis_snapshot: Option<String>,
    pub student_name_snapshot: String,
    pub classroom_id: Option<Uuid>,
    pub classroom_name_snapshot: Option<String>,
    pub semester_id: Option<Uuid>,
    pub pass_date: jiff_sqlx::Date,
    pub direction: String,
    pub reason_category: String,
    pub reason: String,
    pub departure_time: String,
    pub expected_return_time: Option<String>,
    pub actual_return_time: Option<String>,
    pub pickup_person_name: Option<String>,
    pub pickup_person_relation: Option<String>,
    pub status: String,
    pub approved_by_user_id: Uuid,
    pub notes: Option<String>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
}

#[derive(Debug, Clone)]
pub(in crate::modules::gate_passes) struct GatePassRecord {
    pub id: Uuid,
    pub pass_number: String,
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis_snapshot: Option<String>,
    pub student_name_snapshot: String,
    pub classroom_id: Option<Uuid>,
    pub classroom_name_snapshot: Option<String>,
    pub semester_id: Option<Uuid>,
    pub pass_date: Date,
    pub direction: GatePassDirection,
    pub reason_category: GatePassReasonCategory,
    pub reason: String,
    pub departure_time: String,
    pub expected_return_time: Option<String>,
    pub actual_return_time: Option<String>,
    pub pickup_person_name: Option<String>,
    pub pickup_person_relation: Option<String>,
    pub status: GatePassStatus,
    pub approved_by_user_id: Uuid,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TryFrom<GatePassRecordRow> for GatePassRecord {
    type Error = AppError;

    fn try_from(row: GatePassRecordRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            pass_number: row.pass_number,
            student_id: row.student_id,
            student_user_id: row.student_user_id,
            student_nis_snapshot: row.student_nis_snapshot,
            student_name_snapshot: row.student_name_snapshot,
            classroom_id: row.classroom_id,
            classroom_name_snapshot: row.classroom_name_snapshot,
            semester_id: row.semester_id,
            pass_date: row.pass_date.to_jiff(),
            direction: GatePassDirection::from_db(&row.direction)?,
            reason_category: GatePassReasonCategory::from_db(&row.reason_category)?,
            reason: row.reason,
            departure_time: row.departure_time,
            expected_return_time: row.expected_return_time,
            actual_return_time: row.actual_return_time,
            pickup_person_name: row.pickup_person_name,
            pickup_person_relation: row.pickup_person_relation,
            status: GatePassStatus::from_db(&row.status)?,
            approved_by_user_id: row.approved_by_user_id,
            notes: row.notes,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

pub(in crate::modules::gate_passes) struct NewGatePass<'a> {
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis_snapshot: Option<&'a str>,
    pub student_name_snapshot: &'a str,
    pub classroom_id: Option<Uuid>,
    pub classroom_name_snapshot: Option<&'a str>,
    pub semester_id: Option<Uuid>,
    pub pass_date: Date,
    pub direction: GatePassDirection,
    pub reason_category: GatePassReasonCategory,
    pub reason: &'a str,
    pub departure_time: &'a str,
    pub expected_return_time: Option<&'a str>,
    pub pickup_person_name: Option<&'a str>,
    pub pickup_person_relation: Option<&'a str>,
    pub status: GatePassStatus,
    pub approved_by_user_id: Uuid,
    pub notes: Option<&'a str>,
}
