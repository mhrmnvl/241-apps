pub(super) mod approve;
pub(super) mod decide;
pub(super) mod queries;
pub(super) mod student_absence;
pub(super) mod submit;
pub(super) mod types;

use std::collections::HashMap;

use chrono::NaiveDate;
use uuid::Uuid;

use super::domain::{LeaveRequestRow, LeaveTypeSummary};
use super::http::dto::{LeaveActorDto, LeaveRequestDto, LeaveRequestTypeSummaryDto};
use crate::platform::profile_lookup::ProfileSummary;

pub(super) fn build_leave_request_dto(
    row: LeaveRequestRow,
    leave_type: LeaveTypeSummary,
    days: Vec<NaiveDate>,
    profiles: &HashMap<Uuid, ProfileSummary>,
) -> LeaveRequestDto {
    let requester = LeaveActorDto::from_profile(row.requester_id, profiles.get(&row.requester_id));
    let approver = row
        .approver_id
        .map(|aid| LeaveActorDto::from_profile(aid, profiles.get(&aid)));
    LeaveRequestDto {
        id: row.id,
        requester_id: row.requester_id,
        leave_type_id: row.leave_type_id,
        start_date: row.start_date,
        end_date: row.end_date,
        reason: row.reason,
        document_file_id: row.document_file_id,
        status: row.status,
        approver_id: row.approver_id,
        decided_at: row.decided_at,
        decision_reason: row.decision_reason,
        working_day_count: row.working_day_count,
        created_at: row.created_at,
        updated_at: row.updated_at,
        requester,
        approver,
        leave_type: LeaveRequestTypeSummaryDto::from(leave_type),
        days,
    }
}
