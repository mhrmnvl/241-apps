use std::collections::{HashMap, HashSet};

use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_grading::domain::{
    GradingSessionDetail, to_grading_session_detail, without_superseded_sessions,
};
use crate::modules::exam_grading::repo::sessions::{
    find_session_by_id, list_answers, list_answers_by_session_ids, list_by_schedule_statuses,
};
use crate::modules::exam_schedules::{ExamScheduleKind, find_makeups_of, find_schedule_by_id};
use crate::modules::exam_sessions::{ExamAnswerRecord, ExamSession, ExamSessionStatus};
use crate::modules::questions::PaperSource;
use crate::state::ExamState;

use super::{
    authorize_read_schedule, best_effort_participant_numbers, load_paper_sources_for_schedule,
    read_scope, session_in_progress_error, student_refs_by_ids,
};

const FINISHED_STATUSES: &[&str] = &["SUBMITTED", "EXPIRED", "GRADED"];

pub(crate) async fn get_grading_session(
    state: &ExamState,
    user: &AuthenticatedUser,
    session_id: Uuid,
) -> Result<GradingSessionDetail, ExamError> {
    let session = find_session_by_id(&state.pool, session_id).await?;
    let schedule = match &session {
        Some(s) => find_schedule_by_id(&state.pool, s.schedule_id).await?,
        None => None,
    };
    let mut scope = read_scope(state, user).await?;
    let (Some(session), Some(schedule)) = (session, schedule) else {
        return Err(ExamError::not_found("Sesi ujian tidak ditemukan"));
    };
    let subject_id = schedule.subject_id.unwrap_or_else(Uuid::nil);
    if !scope
        .allows(subject_id, schedule.classroom_id, schedule.semester_id)
        .await?
    {
        return Err(ExamError::not_found("Sesi ujian tidak ditemukan"));
    }
    if session.status == ExamSessionStatus::InProgress {
        return Err(session_in_progress_error());
    }
    let student_ids = [session.student_id];
    let (sources, answers, refs, numbers) = tokio::join!(
        load_paper_sources_for_schedule(state, session.schedule_id),
        list_answers(&state.pool, session.id),
        student_refs_by_ids(state, &student_ids),
        best_effort_participant_numbers(state, &student_ids, schedule.semester_id),
    );
    let label = refs?.remove(&session.student_id);
    Ok(to_grading_session_detail(
        &session,
        &sources?,
        &answers?,
        label.as_ref().and_then(|l| l.name.clone()),
        label.as_ref().and_then(|l| l.nis.clone()),
        numbers.get(&session.student_id).cloned(),
    ))
}

async fn load_sources_map(
    state: &ExamState,
    schedule_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<PaperSource>>, ExamError> {
    let mut out = HashMap::with_capacity(schedule_ids.len());
    for &id in schedule_ids {
        out.insert(id, load_paper_sources_for_schedule(state, id).await?);
    }
    Ok(out)
}

async fn hydrate_details(
    state: &ExamState,
    semester_id: Uuid,
    active_schedules: &[Uuid],
    sessions: &[ExamSession],
) -> Result<Vec<GradingSessionDetail>, ExamError> {
    let session_ids: Vec<Uuid> = sessions.iter().map(|s| s.id).collect();
    let student_ids: Vec<Uuid> = sessions
        .iter()
        .map(|s| s.student_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let (sources_of, answers, refs, numbers) = tokio::join!(
        load_sources_map(state, active_schedules),
        list_answers_by_session_ids(&state.pool, &session_ids),
        student_refs_by_ids(state, &student_ids),
        best_effort_participant_numbers(state, &student_ids, semester_id),
    );
    let (sources_of, answers, refs) = (sources_of?, answers?, refs?);
    let mut answers_by_session: HashMap<Uuid, Vec<ExamAnswerRecord>> = HashMap::new();
    for ans in answers {
        answers_by_session
            .entry(ans.session_id)
            .or_default()
            .push(ans);
    }
    Ok(sessions
        .iter()
        .map(|session| {
            let label = refs.get(&session.student_id);
            to_grading_session_detail(
                session,
                sources_of
                    .get(&session.schedule_id)
                    .map_or(&[][..], Vec::as_slice),
                answers_by_session
                    .get(&session.id)
                    .map_or(&[][..], Vec::as_slice),
                label.and_then(|l| l.name.clone()),
                label.and_then(|l| l.nis.clone()),
                numbers.get(&session.student_id).cloned(),
            )
        })
        .collect())
}

pub(crate) async fn list_schedule_grading_details(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
) -> Result<Vec<GradingSessionDetail>, ExamError> {
    let schedule = authorize_read_schedule(state, user, schedule_id).await?;
    let makeups = if schedule.kind == ExamScheduleKind::Regular {
        find_makeups_of(&state.pool, schedule_id).await?
    } else {
        Vec::new()
    };
    let mut schedule_ids = Vec::with_capacity(1 + makeups.len());
    schedule_ids.push(schedule_id);
    schedule_ids.extend(makeups.iter().map(|m| m.id));
    let mut raw_sessions = Vec::new();
    for &id in &schedule_ids {
        raw_sessions.extend(list_by_schedule_statuses(&state.pool, id, FINISHED_STATUSES).await?);
    }
    let sessions = without_superseded_sessions(raw_sessions, schedule_id);
    if sessions.is_empty() {
        return Ok(Vec::new());
    }
    let active_schedules: Vec<Uuid> = schedule_ids
        .into_iter()
        .filter(|id| sessions.iter().any(|s| s.schedule_id == *id))
        .collect();
    hydrate_details(state, schedule.semester_id, &active_schedules, &sessions).await
}
