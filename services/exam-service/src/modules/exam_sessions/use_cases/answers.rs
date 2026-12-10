use std::collections::HashMap;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_sessions::domain::ExamSessionStatus;
use crate::modules::exam_sessions::domain::answer_shape::assert_answer_shape;
use crate::modules::exam_sessions::domain::session_times::{TIME_UP_MESSAGE, is_working_time_over};
use crate::modules::exam_sessions::dtos::{
    ConfirmedAnswerDto, SaveAnswerItemRequest, SaveAnswerRequest, SaveAnswersBatchRequest,
    SaveAnswersBatchResponseDto, SavedAnswerAckDto, SkippedAnswerItemDto,
};
use crate::modules::exam_sessions::repo;
use crate::modules::exam_sessions::repo::answers::{SaveAnswerItem, SessionTelemetryUpdate};
use crate::modules::questions::PaperSource;
use crate::state::ExamState;

use super::load_paper_sources_for_schedule;
use super::session_access::{SessionActor, load_writable};

const MAX_BATCH_ANSWERS: usize = 250;
const MAX_CLIENT_ID_LEN: usize = 64;

fn validate_client_id(client_id: &str) -> Result<(), ExamError> {
    let len = client_id.chars().count();
    if len == 0 || len > MAX_CLIENT_ID_LEN {
        return Err(ExamError::bad_request("clientId tidak valid"));
    }
    Ok(())
}

fn validate_batch_request(req: &SaveAnswersBatchRequest) -> Result<(), ExamError> {
    if req.answers.len() > MAX_BATCH_ANSWERS {
        return Err(ExamError::bad_request("Maksimal 250 jawaban per batch"));
    }
    if let Some(level) = req.battery_level
        && !(0..=100).contains(&level)
    {
        return Err(ExamError::bad_request("batteryLevel harus 0 sampai 100"));
    }
    if let Some(pending) = req.pending_local_count
        && pending < 0
    {
        return Err(ExamError::bad_request(
            "pendingLocalCount tidak boleh negatif",
        ));
    }
    for item in &req.answers {
        validate_client_id(&item.client_id)?;
    }
    Ok(())
}

fn dedup_latest(items: &[SaveAnswerItemRequest]) -> Vec<&SaveAnswerItemRequest> {
    let mut order: Vec<Uuid> = Vec::with_capacity(items.len());
    let mut map: HashMap<Uuid, &SaveAnswerItemRequest> = HashMap::with_capacity(items.len());
    for item in items {
        if !map.contains_key(&item.question_id) {
            order.push(item.question_id);
        }
        map.insert(item.question_id, item);
    }
    order
        .into_iter()
        .filter_map(|id| map.get(&id).copied())
        .collect()
}

fn ack_from(record: crate::modules::exam_sessions::domain::ExamAnswerRecord) -> SavedAnswerAckDto {
    SavedAnswerAckDto {
        question_id: record.question_id,
        client_id: record.client_id,
        received_after_deadline: record.received_after_deadline,
        updated_at: record.updated_at,
    }
}

pub async fn save_answer(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    req: SaveAnswerRequest,
    now: DateTime<Utc>,
) -> Result<SavedAnswerAckDto, ExamError> {
    validate_client_id(&req.client_id)?;
    let session = load_writable(state, actor, session_id, now).await?;
    if session.status != ExamSessionStatus::InProgress || now >= session.finalize_at {
        return Err(ExamError::conflict(
            "WINDOW_CLOSED",
            "Waktu pengiriman jawaban sudah habis",
        ));
    }
    if is_working_time_over(session.client, session.deadline, now) {
        return Err(ExamError::conflict("TIME_UP", TIME_UP_MESSAGE));
    }
    if let Some(replay) =
        repo::answers::find_answer_by_client_id(&state.pool, session.id, &req.client_id).await?
    {
        if replay.question_id != req.question_id {
            return Err(ExamError::conflict(
                "CONFLICT",
                "Client id sudah dipakai untuk soal lain",
            ));
        }
        return Ok(ack_from(replay));
    }
    let (_, sources) = load_paper_sources_for_schedule(&state.pool, session.schedule_id).await?;
    let source = sources
        .iter()
        .find(|s| s.question_id == req.question_id)
        .ok_or_else(|| ExamError::bad_request("Soal bukan bagian dari ujian ini"))?;
    let payload = assert_answer_shape(source.question_type, &source.content, &req.answer)?;
    let item = SaveAnswerItem {
        question_id: req.question_id,
        client_id: req.client_id,
        answer: payload,
        received_after_deadline: now >= session.deadline,
    };
    let saved = repo::answers::upsert_answer(&state.pool, session.id, &item)
        .await?
        .ok_or_else(|| {
            ExamError::conflict("WINDOW_CLOSED", "Waktu pengiriman jawaban sudah habis")
        })?;
    Ok(ack_from(saved))
}

fn validate_batch_items(
    latest: &[&SaveAnswerItemRequest],
    sources: &[PaperSource],
    received_after_deadline: bool,
) -> Result<Vec<SaveAnswerItem>, ExamError> {
    let by_id: HashMap<Uuid, &PaperSource> = sources.iter().map(|s| (s.question_id, s)).collect();
    let mut validated = Vec::with_capacity(latest.len());
    for item in latest {
        let src = by_id
            .get(&item.question_id)
            .ok_or_else(|| ExamError::bad_request("Soal bukan bagian dari ujian ini"))?;
        let payload = assert_answer_shape(src.question_type, &src.content, &item.answer)?;
        validated.push(SaveAnswerItem {
            question_id: item.question_id,
            client_id: item.client_id.clone(),
            answer: payload,
            received_after_deadline,
        });
    }
    Ok(validated)
}

pub async fn save_answers_batch(
    state: &ExamState,
    actor: &SessionActor,
    session_id: Uuid,
    req: SaveAnswersBatchRequest,
    now: DateTime<Utc>,
    carried_by_submit: bool,
) -> Result<SaveAnswersBatchResponseDto, ExamError> {
    validate_batch_request(&req)?;
    let session = load_writable(state, actor, session_id, now).await?;
    if session.status != ExamSessionStatus::InProgress || now >= session.finalize_at {
        return Err(ExamError::conflict(
            "WINDOW_CLOSED",
            "Waktu pengiriman jawaban sudah habis",
        ));
    }
    if !carried_by_submit && is_working_time_over(session.client, session.deadline, now) {
        return Err(ExamError::conflict("TIME_UP", TIME_UP_MESSAGE));
    }
    let latest = dedup_latest(&req.answers);
    let (_, sources) = load_paper_sources_for_schedule(&state.pool, session.schedule_id).await?;
    let received_after_deadline = now >= session.deadline;
    let items = validate_batch_items(&latest, &sources, received_after_deadline)?;
    let telemetry = SessionTelemetryUpdate {
        now,
        unsynced_count: req.pending_local_count,
        battery_level: req.battery_level,
        is_charging: req.is_charging,
        dnd_granted: req.dnd_granted,
        lock_task_active: req.lock_task_active,
        battery_unrestricted: req.battery_unrestricted,
    };
    let result =
        repo::answers::save_answers_batch(&state.pool, session.id, &items, &telemetry).await?;
    Ok(SaveAnswersBatchResponseDto {
        confirmed: result
            .saved
            .into_iter()
            .map(|row| ConfirmedAnswerDto {
                question_id: row.question_id,
                client_id: row.client_id,
                updated_at: row.updated_at,
                received_after_deadline,
            })
            .collect(),
        skipped: result
            .skipped
            .into_iter()
            .map(|row| SkippedAnswerItemDto {
                question_id: row.question_id,
                client_id: row.client_id,
            })
            .collect(),
        confirmed_count: result.total_confirmed_count,
        server_time: now,
    })
}
