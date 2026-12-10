use std::collections::HashMap;

use chrono::Utc;
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::domain::{
    ExamScheduleKind, ExamScheduleStatus, ParticipantRow, ParticipantStatus, Sitting,
    SittingOutcome, SittingStatus, assert_window_not_past, sitting_outcome,
};
use crate::modules::exam_schedules::dtos::MakeupParticipantRequest;
use crate::modules::exam_schedules::repo;
use crate::state::ExamState;

use super::makeup_candidates::{assert_eligible, assert_not_on_makeup};
use super::makeup_scope::{assert_can_read_makeup, assert_can_write_makeup};
use super::makeups::map_participants;
use super::{compare_student_labels, student_refs_by_ids};

fn resolve_participant_status(makeup_id: Uuid, sittings: &[(Uuid, Sitting)]) -> ParticipantStatus {
    if let Some((_, own)) = sittings.iter().find(|(sid, _)| *sid == makeup_id) {
        return if own.status == SittingStatus::InProgress {
            ParticipantStatus::InProgress
        } else {
            ParticipantStatus::Done
        };
    }
    let sat_elsewhere = sittings
        .iter()
        .filter(|(sid, _)| *sid != makeup_id)
        .any(|(_, s)| sitting_outcome(*s) != SittingOutcome::None);
    if sat_elsewhere {
        ParticipantStatus::SatRegular
    } else {
        ParticipantStatus::Waiting
    }
}

async fn load_participant_sittings(
    state: &ExamState,
    original_id: Uuid,
    schedule_id: Uuid,
    student_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<(Uuid, Sitting)>>, ExamError> {
    let makeups = repo::read::find_makeups_of(&state.pool, original_id).await?;
    let mut sched_ids = vec![original_id, schedule_id];
    sched_ids.extend(
        makeups
            .into_iter()
            .filter(|m| m.status == ExamScheduleStatus::Scheduled)
            .map(|m| m.id),
    );
    let rows =
        repo::sessions::list_sittings_for_students(&state.pool, &sched_ids, student_ids).await?;
    let mut by_student: HashMap<Uuid, Vec<(Uuid, Sitting)>> = HashMap::new();
    for row in rows {
        by_student
            .entry(row.student_id)
            .or_default()
            .push((row.schedule_id, row.sitting));
    }
    Ok(by_student)
}

pub(crate) async fn get_participants(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
) -> Result<Vec<ParticipantRow>, ExamError> {
    let makeup = repo::read::find_by_id(&state.pool, schedule_id)
        .await?
        .filter(|s| s.kind == ExamScheduleKind::Makeup && s.makeup_of_id.is_some())
        .ok_or_else(|| ExamError::not_found("Jadwal susulan tidak ditemukan"))?;
    let original_id = makeup
        .makeup_of_id
        .ok_or_else(|| ExamError::not_found("Jadwal susulan tidak ditemukan"))?;
    assert_can_read_makeup(state, user, &makeup).await?;
    let participants = repo::participants::list_participants(&state.pool, schedule_id).await?;
    let student_ids: Vec<Uuid> = participants.iter().map(|p| p.student_id).collect();
    let (refs, by_student) = tokio::try_join!(
        student_refs_by_ids(state, &student_ids),
        load_participant_sittings(state, original_id, schedule_id, &student_ids)
    )?;
    let mut rows: Vec<ParticipantRow> = participants
        .into_iter()
        .map(|p| {
            let label = refs.get(&p.student_id);
            let list = by_student.get(&p.student_id).map_or(&[][..], Vec::as_slice);
            ParticipantRow {
                student_id: p.student_id,
                name: label.and_then(|l| l.name.clone()),
                nis: label.and_then(|l| l.nis.clone()),
                reason: p.reason,
                note: p.note,
                status: resolve_participant_status(schedule_id, list),
            }
        })
        .collect();
    rows.sort_by(|a, b| {
        compare_student_labels(
            a.name.as_deref(),
            a.nis.as_deref(),
            a.student_id,
            b.name.as_deref(),
            b.nis.as_deref(),
            b.student_id,
        )
    });
    Ok(rows)
}

pub(crate) async fn add_participants(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
    items: Vec<MakeupParticipantRequest>,
) -> Result<(), ExamError> {
    let makeup = repo::read::find_by_id(&state.pool, schedule_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Jadwal tidak ditemukan"))?;
    let original_id = if makeup.kind == ExamScheduleKind::Makeup {
        makeup.makeup_of_id
    } else {
        None
    }
    .ok_or_else(|| ExamError::bad_request("Hanya jadwal susulan yang punya peserta"))?;
    assert_can_write_makeup(state, user, &makeup).await?;
    if makeup.status != ExamScheduleStatus::Scheduled {
        return Err(ExamError::conflict(
            "SCHEDULE_CANCELLED",
            "Jadwal ujian sudah dibatalkan",
        ));
    }
    let now = Utc::now();
    assert_window_not_past(makeup.ends_at, now)?;
    let original = repo::read::find_by_id(&state.pool, original_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Jadwal tidak ditemukan"))?;
    if original.status != ExamScheduleStatus::Scheduled {
        return Err(ExamError::conflict(
            "SCHEDULE_CANCELLED",
            "Ujian utama sudah dibatalkan",
        ));
    }
    let rows = map_participants(items);
    assert_not_on_makeup(state, schedule_id, &rows).await?;
    assert_eligible(state, &original, &rows, now).await?;
    repo::makeups::add_participants(&state.pool, schedule_id, &rows, user.user_uuid()?).await
}

pub(crate) async fn remove_participant(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
    student_id: Uuid,
) -> Result<(), ExamError> {
    let makeup = repo::read::find_by_id(&state.pool, schedule_id)
        .await?
        .filter(|s| s.kind == ExamScheduleKind::Makeup)
        .ok_or_else(|| ExamError::not_found("Jadwal susulan tidak ditemukan"))?;
    assert_can_write_makeup(state, user, &makeup).await?;
    let participants = repo::participants::list_participants(&state.pool, schedule_id).await?;
    if !participants.iter().any(|p| p.student_id == student_id) {
        return Err(ExamError::not_found("Siswa bukan peserta susulan ini"));
    }
    if repo::sessions::has_session_for_student(&state.pool, schedule_id, student_id).await? {
        return Err(ExamError::conflict(
            "PARTICIPANT_HAS_SESSION",
            "Siswa sudah punya sesi, tidak bisa dihapus",
        ));
    }
    if participants.len() == 1 {
        return Err(ExamError::conflict(
            "LAST_PARTICIPANT",
            "Susulan harus punya minimal satu siswa, batalkan jadwalnya",
        ));
    }
    if !repo::participants::remove_participant(&state.pool, schedule_id, student_id).await? {
        return Err(ExamError::conflict(
            "PARTICIPANT_HAS_SESSION",
            "Siswa sudah punya sesi, tidak bisa dihapus",
        ));
    }
    Ok(())
}
