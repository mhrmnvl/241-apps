use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::{
    ExamSchedule, ExamScheduleKind, find_makeups_for_student, find_schedules_by_ids,
    find_schedules_for_classroom,
};
use crate::modules::exam_sessions::domain::my_exam_status::status_rank;
use crate::modules::exam_sessions::domain::{ExamSession, MyExamStatus};
use crate::modules::exam_sessions::dtos::MyExamDto;
use crate::modules::exam_sessions::repo;
use crate::state::ExamState;

use super::my_exam_mapper::{build_my_exam_dto, load_enrichment};
use super::my_exam_planner::{filter_candidates, load_planned};

fn sort_my_exams(rows: &mut [MyExamDto]) {
    rows.sort_by(|a, b| {
        status_rank(a.status)
            .cmp(&status_rank(b.status))
            .then_with(|| {
                if a.status == MyExamStatus::Finished {
                    b.ends_at.cmp(&a.ends_at)
                } else {
                    a.starts_at.cmp(&b.starts_at)
                }
            })
    });
}

async fn compute_my_exams(
    state: &ExamState,
    user_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Vec<MyExamDto>, ExamError> {
    let Some(student_id) = state.student.find_student_id_by_user_id(user_id).await? else {
        return Ok(Vec::new());
    };
    let Some(enrollment) = state
        .student
        .find_active_enrollment(student_id, None)
        .await?
    else {
        return Ok(Vec::new());
    };
    let (mut schedules, makeups) = tokio::try_join!(
        find_schedules_for_classroom(&state.pool, enrollment.classroom_id, enrollment.semester_id),
        find_makeups_for_student(&state.pool, student_id, enrollment.semester_id)
    )?;
    schedules.extend(makeups);
    if schedules.is_empty() {
        return Ok(Vec::new());
    }
    let sched_ids: Vec<Uuid> = schedules.iter().map(|s| s.id).collect();
    let origin_ids: Vec<Uuid> = schedules
        .iter()
        .filter(|s| s.kind == ExamScheduleKind::Makeup)
        .filter_map(|s| s.makeup_of_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let (sessions, originals) = tokio::try_join!(
        repo::sessions::list_by_student_and_schedules(&state.pool, student_id, &sched_ids),
        find_schedules_by_ids(&state.pool, &origin_ids)
    )?;
    let session_of: HashMap<Uuid, ExamSession> =
        sessions.into_iter().map(|s| (s.schedule_id, s)).collect();
    let origin_of: HashMap<Uuid, ExamSchedule> = originals.into_iter().map(|s| (s.id, s)).collect();
    let candidates = filter_candidates(state, schedules, &origin_of, student_id).await?;
    let planned = load_planned(state, candidates, &origin_of, &session_of, now).await?;
    let enrichment = load_enrichment(state, &planned, student_id, enrollment.semester_id).await?;
    let mut rows: Vec<MyExamDto> = planned
        .iter()
        .map(|row| build_my_exam_dto(row, &enrichment, now))
        .collect();
    sort_my_exams(&mut rows);
    Ok(rows)
}

pub async fn list_my_exams(
    state: &ExamState,
    user_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Vec<MyExamDto>, ExamError> {
    if let Some(cached) = state.my_exams_cache.get(&user_id).await
        && let Ok(rows) = serde_json::from_value::<Vec<MyExamDto>>(cached)
    {
        return Ok(rows);
    }
    let rows = compute_my_exams(state, user_id, now).await?;
    if let Ok(val) = serde_json::to_value(&rows) {
        state.my_exams_cache.insert(user_id, val).await;
    }
    Ok(rows)
}
