use chrono::{DateTime, SubsecRound, Utc};
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_grading::domain::{
    GradingItem, by_position, to_grading_item, validate_grade_input,
};
use crate::modules::exam_grading::dtos::GradeAnswerRequest;
use crate::modules::exam_grading::repo::grade_tx::{GradeAnswerWrite, apply_grade};
use crate::modules::exam_grading::repo::sessions::{find_session_by_id, list_answers};
use crate::modules::exam_schedules::find_schedule_by_id;
use crate::modules::exam_sessions::{ExamSession, ExamSessionStatus};
use crate::state::ExamState;

use super::{load_paper_sources_for_schedule, session_in_progress_error, write_scope};

async fn authorize_finished_session(
    state: &ExamState,
    user: &AuthenticatedUser,
    session_id: Uuid,
) -> Result<ExamSession, ExamError> {
    let session = find_session_by_id(&state.pool, session_id).await?;
    let schedule = match &session {
        Some(s) => find_schedule_by_id(&state.pool, s.schedule_id).await?,
        None => None,
    };
    let mut scope = write_scope(state, user).await?;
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
    Ok(session)
}

pub(crate) async fn grade_answer(
    state: &ExamState,
    user: &AuthenticatedUser,
    session_id: Uuid,
    question_id: Uuid,
    req: GradeAnswerRequest,
    now: DateTime<Utc>,
) -> Result<GradingItem, ExamError> {
    let actor_id = user.user_uuid()?;
    let session = authorize_finished_session(state, user, session_id).await?;
    let sources = by_position(&load_paper_sources_for_schedule(state, session.schedule_id).await?);
    let Some((idx, source)) = sources
        .iter()
        .enumerate()
        .find(|(_, src)| src.question_id == question_id)
    else {
        return Err(ExamError::bad_request("Soal bukan bagian dari ujian ini"));
    };
    let existing = list_answers(&state.pool, session.id)
        .await?
        .into_iter()
        .find(|row| row.question_id == question_id);
    let note = validate_grade_input(source, existing.as_ref(), req.score, req.note.as_deref())?;
    let applied = apply_grade(
        &state.pool,
        &GradeAnswerWrite {
            session_id: session.id,
            question_id,
            score: req.score,
            note,
            graded_by_id: actor_id,
            at: now.trunc_subsecs(6),
        },
        &sources,
    )
    .await?;
    let Some((answer, _)) = applied else {
        return Err(ExamError::not_found("Sesi ujian tidak ditemukan"));
    };
    Ok(to_grading_item(source, idx + 1, Some(&answer)))
}
