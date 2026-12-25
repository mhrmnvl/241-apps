use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_activities::{ExamActivity, ExamDeliveryMode, find_activity_by_id};
use crate::modules::exam_offline::domain::{
    OfflineResult, OfflineRosterRow, OfflineStudentState, compare_roster_rows, offline_state_of,
};
use crate::modules::exam_offline::repo::results::list_by_schedules;
use crate::modules::exam_offline::repo::seats::list_seats_by_event;
use crate::modules::exam_rooms::list_absences_by_schedule_students;
use crate::modules::exam_schedules::{ExamSchedule, ExamScheduleStatus, find_schedule_by_id};
use crate::shared::grading_scope::GradingScope;
use crate::state::ExamState;

use super::{
    StudentLabel, best_effort_participant_numbers, seated_student_ids, student_refs_by_ids,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OfflineAccess {
    Read,
    Write,
}

pub(crate) struct OfflineRoster {
    pub(crate) schedule: ExamSchedule,
    pub(crate) activity: ExamActivity,
    pub(crate) rows: Vec<OfflineRosterRow>,
}

pub(crate) async fn authorize_offline_schedule(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
    access: OfflineAccess,
) -> Result<(ExamSchedule, ExamActivity), AppError> {
    let schedule = find_schedule_by_id(&state.pool, schedule_id).await?;
    let mut scope = match access {
        OfflineAccess::Read => {
            GradingScope::for_read(
                Arc::clone(&state.employee),
                Arc::clone(&state.academic),
                user,
            )
            .await?
        }
        OfflineAccess::Write => {
            GradingScope::for_write(
                Arc::clone(&state.employee),
                Arc::clone(&state.academic),
                user,
            )
            .await?
        }
    };
    let Some(schedule) = schedule else {
        return Err(AppError::not_found("EXAM_SCHEDULE_NOT_FOUND"));
    };
    let subject_id = schedule.subject_id.unwrap_or_else(Uuid::nil);
    if !scope
        .allows(subject_id, schedule.classroom_id, schedule.semester_id)
        .await?
    {
        return Err(AppError::not_found("EXAM_SCHEDULE_NOT_FOUND"));
    }
    if schedule.delivery_mode != ExamDeliveryMode::Offline {
        return Err(AppError::conflict("SCHEDULE_NOT_OFFLINE"));
    }
    if access == OfflineAccess::Write && schedule.status == ExamScheduleStatus::Cancelled {
        return Err(AppError::conflict("SCHEDULE_CANCELLED"));
    }
    let activity = match schedule.activity_id {
        Some(act_id) => find_activity_by_id(&state.pool, act_id).await?,
        None => None,
    };
    let Some(activity) = activity else {
        return Err(AppError::not_found("EXAM_ACTIVITY_NOT_FOUND"));
    };
    Ok((schedule, activity))
}

fn build_roster_rows(
    student_ids: Vec<Uuid>,
    refs: &HashMap<Uuid, StudentLabel>,
    numbers: &HashMap<Uuid, String>,
    absent: &HashSet<Uuid>,
    results: &HashMap<Uuid, OfflineResult>,
) -> Vec<OfflineRosterRow> {
    let mut rows: Vec<OfflineRosterRow> = student_ids
        .into_iter()
        .map(|student_id| {
            let result = results.get(&student_id);
            let state = offline_state_of(
                absent.contains(&student_id),
                result.and_then(|r| r.raw_score),
            );
            let is_absent = state == OfflineStudentState::Absent;
            OfflineRosterRow {
                student_id,
                participant_number: numbers.get(&student_id).cloned(),
                name: refs.get(&student_id).and_then(|l| l.name.clone()),
                state,
                raw_score: if is_absent {
                    None
                } else {
                    result.and_then(|r| r.raw_score)
                },
                note: if is_absent {
                    None
                } else {
                    result
                        .filter(|r| !r.note.is_empty())
                        .map(|r| r.note.clone())
                },
                publication: result.and_then(|r| r.publication_status),
            }
        })
        .collect();
    rows.sort_by(compare_roster_rows);
    rows
}

pub(crate) async fn load_offline_roster(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
    access: OfflineAccess,
) -> Result<OfflineRoster, AppError> {
    let (schedule, activity) = authorize_offline_schedule(state, user, schedule_id, access).await?;
    let seats = match schedule.event_id {
        Some(event_id) => list_seats_by_event(&state.pool, event_id).await?,
        None => Vec::new(),
    };
    let student_ids = seated_student_ids(&seats, schedule.classroom_id);
    if student_ids.is_empty() {
        return Ok(OfflineRoster {
            schedule,
            activity,
            rows: Vec::new(),
        });
    }
    let schedule_slice = [schedule.id];
    let (refs, numbers, absences, stored) = tokio::join!(
        student_refs_by_ids(state, &student_ids),
        best_effort_participant_numbers(state, &student_ids, schedule.semester_id),
        list_absences_by_schedule_students(&state.pool, schedule.id, &student_ids),
        list_by_schedules(&state.pool, &schedule_slice),
    );
    let absent: HashSet<Uuid> = absences?.into_iter().map(|a| a.student_id).collect();
    let results: HashMap<Uuid, OfflineResult> =
        stored?.into_iter().map(|r| (r.student_id, r)).collect();
    let rows = build_roster_rows(student_ids, &refs?, &numbers, &absent, &results);
    Ok(OfflineRoster {
        schedule,
        activity,
        rows,
    })
}
