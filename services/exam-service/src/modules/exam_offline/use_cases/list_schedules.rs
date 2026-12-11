use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::{
    ExamActivity, ExamDeliveryMode, ExamOfflineKind, find_activities_by_ids,
};
use crate::modules::exam_offline::domain::{
    OfflinePublicationStatus, OfflineResult, OfflineScheduleRow, OfflineStudentState,
    offline_state_of,
};
use crate::modules::exam_offline::repo::results::list_by_schedules;
use crate::modules::exam_offline::repo::seats::{SeatedStudent, list_seats_by_events};
use crate::modules::exam_rooms::list_absences_by_schedule_students;
use crate::modules::exam_schedules::{ExamSchedule, list_offline_by_semester};
use crate::shared::grading_scope::GradingScope;
use crate::state::ExamState;

use super::seated_student_ids;

struct ScheduleCounts {
    registered: usize,
    scored: usize,
    absent: usize,
    missing: usize,
    published: usize,
}

async fn attach_offline_activities(
    state: &ExamState,
    schedules: Vec<ExamSchedule>,
) -> Result<Vec<(ExamSchedule, ExamActivity)>, ExamError> {
    let act_ids: Vec<Uuid> = schedules
        .iter()
        .filter_map(|s| s.activity_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let activities = find_activities_by_ids(&state.pool, &act_ids).await?;
    let by_id: HashMap<Uuid, ExamActivity> = activities.into_iter().map(|a| (a.id, a)).collect();
    let mut out = Vec::new();
    for schedule in schedules {
        if let Some(act_id) = schedule.activity_id
            && let Some(activity) = by_id.get(&act_id)
            && activity.delivery_mode == ExamDeliveryMode::Offline
        {
            out.push((schedule, activity.clone()));
        }
    }
    Ok(out)
}

async fn load_scoped_offline_schedules(
    state: &ExamState,
    user: &AuthenticatedUser,
) -> Result<Vec<(ExamSchedule, ExamActivity)>, ExamError> {
    let Some(semester) = state.academic.active_semester().await? else {
        return Ok(Vec::new());
    };
    let mut scope =
        GradingScope::for_read(Arc::clone(&state.hr), Arc::clone(&state.academic), user).await?;
    let candidates = list_offline_by_semester(&state.pool, semester.id).await?;
    let mut allowed = Vec::new();
    for schedule in candidates {
        let subject_id = schedule.subject_id.unwrap_or_else(Uuid::nil);
        if scope
            .allows(subject_id, schedule.classroom_id, schedule.semester_id)
            .await?
        {
            allowed.push(schedule);
        }
    }
    attach_offline_activities(state, allowed).await
}

async fn count_schedule(
    state: &ExamState,
    schedule_id: Uuid,
    student_ids: &[Uuid],
    results: &[OfflineResult],
) -> Result<ScheduleCounts, ExamError> {
    let absences = if student_ids.is_empty() {
        Vec::new()
    } else {
        list_absences_by_schedule_students(&state.pool, schedule_id, student_ids).await?
    };
    let absent_set: HashSet<Uuid> = absences.into_iter().map(|a| a.student_id).collect();
    let by_student: HashMap<Uuid, &OfflineResult> = results
        .iter()
        .filter(|r| r.schedule_id == schedule_id)
        .map(|r| (r.student_id, r))
        .collect();
    let mut counts = ScheduleCounts {
        registered: student_ids.len(),
        scored: 0,
        absent: 0,
        missing: 0,
        published: 0,
    };
    for &sid in student_ids {
        let res = by_student.get(&sid).copied();
        match offline_state_of(absent_set.contains(&sid), res.and_then(|r| r.raw_score)) {
            OfflineStudentState::Absent => counts.absent += 1,
            OfflineStudentState::Missing => counts.missing += 1,
            OfflineStudentState::Scored => {
                counts.scored += 1;
                if res.and_then(|r| r.publication_status) == Some(OfflinePublicationStatus::Sent) {
                    counts.published += 1;
                }
            }
        }
    }
    Ok(counts)
}

async fn build_schedule_rows(
    state: &ExamState,
    with_activity: Vec<(ExamSchedule, ExamActivity)>,
    subject_name: &HashMap<Uuid, String>,
    classroom_name: &HashMap<Uuid, Option<String>>,
    results: &[OfflineResult],
    seats_by_event: &HashMap<Uuid, Vec<SeatedStudent>>,
) -> Result<Vec<OfflineScheduleRow>, ExamError> {
    let mut out = Vec::with_capacity(with_activity.len());
    for (schedule, activity) in with_activity {
        let seats = schedule
            .event_id
            .and_then(|eid| seats_by_event.get(&eid))
            .map_or(&[][..], Vec::as_slice);
        let student_ids = seated_student_ids(seats, schedule.classroom_id);
        let counts = count_schedule(state, schedule.id, &student_ids, results).await?;
        let subject_id = schedule.subject_id.unwrap_or_else(Uuid::nil);
        out.push(OfflineScheduleRow {
            schedule_id: schedule.id,
            activity_id: activity.id,
            subject_name: subject_name.get(&subject_id).cloned(),
            classroom_name: classroom_name
                .get(&schedule.classroom_id)
                .cloned()
                .flatten(),
            offline_kind: activity.offline_kind.unwrap_or(ExamOfflineKind::Written),
            max_score: activity.max_score,
            starts_at: schedule.starts_at,
            ends_at: schedule.ends_at,
            registered: counts.registered,
            scored: counts.scored,
            absent: counts.absent,
            missing: counts.missing,
            published: counts.published,
        });
    }
    Ok(out)
}

pub(crate) async fn list_offline_schedules(
    state: &ExamState,
    user: &AuthenticatedUser,
) -> Result<Vec<OfflineScheduleRow>, ExamError> {
    let with_activity = load_scoped_offline_schedules(state, user).await?;
    if with_activity.is_empty() {
        return Ok(Vec::new());
    }
    let subject_ids: Vec<Uuid> = with_activity
        .iter()
        .filter_map(|(s, _)| s.subject_id)
        .collect();
    let classroom_ids: Vec<Uuid> = with_activity.iter().map(|(s, _)| s.classroom_id).collect();
    let schedule_ids: Vec<Uuid> = with_activity.iter().map(|(s, _)| s.id).collect();
    let event_ids: Vec<Uuid> = with_activity
        .iter()
        .filter_map(|(s, _)| s.event_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let (subjects, classrooms, results, seats_by_event) = tokio::try_join!(
        async {
            state
                .academic
                .subjects_by_ids(&subject_ids)
                .await
                .map_err(ExamError::from)
        },
        async {
            state
                .academic
                .classrooms_by_ids(&classroom_ids)
                .await
                .map_err(ExamError::from)
        },
        list_by_schedules(&state.pool, &schedule_ids),
        list_seats_by_events(&state.pool, &event_ids),
    )?;
    let subject_name: HashMap<Uuid, String> =
        subjects.into_iter().map(|s| (s.id, s.name)).collect();
    let classroom_name: HashMap<Uuid, Option<String>> =
        classrooms.into_iter().map(|c| (c.id, c.name)).collect();
    build_schedule_rows(
        state,
        with_activity,
        &subject_name,
        &classroom_name,
        &results,
        &seats_by_event,
    )
    .await
}
