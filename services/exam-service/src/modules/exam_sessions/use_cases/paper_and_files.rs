use chrono::{DateTime, Utc};
use platform_core::storage::StoredObject;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_files::{ExamFileRecord, read_exam_file};
use crate::modules::exam_sessions::domain::paper::{
    PaperOptions, build_paper, referenced_file_ids,
};
use crate::modules::exam_sessions::domain::session_times::effective_min_submit;
use crate::modules::exam_sessions::dtos::{PaperQuestionDto, SavedAnswerDto, SessionPaperDto};
use crate::modules::exam_sessions::repo;
use crate::state::ExamState;

use super::load_paper_sources_for_schedule;
use super::session_access::{SessionActor, load_readable};

pub async fn get_paper(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    now: DateTime<Utc>,
) -> Result<SessionPaperDto, ExamError> {
    let session = load_readable(state, actor, session_id, now).await?;
    let (schedule, sources) =
        load_paper_sources_for_schedule(&state.pool, session.schedule_id).await?;
    let options = PaperOptions {
        shuffle_questions: session.policy.is_none_or(|p| p.shuffle_questions),
        shuffle_choices: session.policy.is_none_or(|p| p.shuffle_choices),
    };
    let questions = build_paper(&sources, &session.shuffle_seed, options)
        .into_iter()
        .map(PaperQuestionDto::from)
        .collect();
    Ok(SessionPaperDto {
        questions,
        started_at: session.started_at,
        min_submit_minutes: effective_min_submit(
            session.policy.as_ref(),
            schedule.min_submit_minutes,
        ),
        server_time: now,
    })
}

pub async fn list_saved_answers(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    now: DateTime<Utc>,
) -> Result<Vec<SavedAnswerDto>, ExamError> {
    let session = load_readable(state, actor, session_id, now).await?;
    let answers = repo::answers::list_answers(&state.pool, session.id).await?;
    Ok(answers
        .into_iter()
        .map(|row| SavedAnswerDto {
            question_id: row.question_id,
            answer: row.answer,
        })
        .collect())
}

pub async fn get_session_file(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    file_id: Uuid,
    now: DateTime<Utc>,
) -> Result<(ExamFileRecord, StoredObject), ExamError> {
    let session = load_readable(state, actor, session_id, now).await?;
    let (_, sources) = load_paper_sources_for_schedule(&state.pool, session.schedule_id).await?;
    if !referenced_file_ids(&sources).contains(&file_id) {
        return Err(ExamError::not_found("Gambar tidak ditemukan"));
    }
    read_exam_file(state, file_id).await
}
