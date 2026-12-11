use std::collections::HashMap;

use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::{assert_can_schedule, find_package_detail};
use crate::modules::exam_schedules::domain::{
    AbsenteeRow, ExamSchedule, ExamScheduleKind, ExamScheduleStatus, MakeupReason, NewParticipant,
    ScheduleWindow, assert_window_not_past, validate_schedule_window,
};
use crate::modules::exam_schedules::dtos::{CreateMakeupRequest, MakeupParticipantRequest};
use crate::modules::exam_schedules::repo;
use crate::modules::exam_schedules::repo::makeups::NewMakeupSchedule;
use crate::state::ExamState;

use super::makeup_candidates::{assert_eligible, evaluate_candidates};
use super::makeup_scope::{assert_can_read_makeup, assert_can_write_makeup};
use super::{compare_student_labels, student_refs_by_ids};

pub(crate) fn map_participants(items: Vec<MakeupParticipantRequest>) -> Vec<NewParticipant> {
    items
        .into_iter()
        .map(|p| NewParticipant {
            student_id: p.student_id,
            reason: p.reason,
            note: p.note,
        })
        .collect()
}

pub(crate) async fn list_absentees(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
) -> Result<Vec<AbsenteeRow>, ExamError> {
    let original = repo::read::find_by_id(&state.pool, schedule_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Jadwal tidak ditemukan"))?;
    if original.kind != ExamScheduleKind::Regular {
        return Err(ExamError::bad_request("Susulan hanya untuk jadwal utama"));
    }
    assert_can_read_makeup(state, user, &original).await?;
    let candidates = evaluate_candidates(state, &original, Timestamp::now()).await?;
    let student_ids: Vec<Uuid> = candidates.iter().map(|c| c.student_id).collect();
    let (refs, absences) = tokio::try_join!(
        student_refs_by_ids(state, &student_ids),
        repo::sessions::list_absences_by_schedule_students(&state.pool, original.id, &student_ids)
    )?;
    let mut reported: HashMap<Uuid, (MakeupReason, Option<String>)> = HashMap::new();
    for absence in absences {
        reported.insert(absence.student_id, (absence.reason, absence.note));
    }
    let mut rows: Vec<AbsenteeRow> = candidates
        .into_iter()
        .map(|c| {
            let label = refs.get(&c.student_id);
            let rep = reported.get(&c.student_id);
            AbsenteeRow {
                student_id: c.student_id,
                name: label.and_then(|l| l.name.clone()),
                nis: label.and_then(|l| l.nis.clone()),
                eligibility: c.eligibility,
                reported_reason: rep.map(|r| r.0),
                reported_note: rep.and_then(|r| r.1.clone()),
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

async fn assert_makeup_package(
    state: &ExamState,
    original: &ExamSchedule,
    package_id: Uuid,
) -> Result<(), ExamError> {
    let target = find_package_detail(&state.pool, package_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    assert_can_schedule(target.package.status)?;
    let source_id = original
        .package_id
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    if source_id == package_id {
        return Ok(());
    }
    let source = find_package_detail(&state.pool, source_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    if source.package.subject_id != target.package.subject_id
        || source.package.grade_id != target.package.grade_id
    {
        return Err(ExamError::bad_request(
            "Paket susulan harus untuk mapel dan tingkat yang sama",
        ));
    }
    Ok(())
}

async fn load_schedulable_original(
    state: &ExamState,
    original_id: Uuid,
) -> Result<ExamSchedule, ExamError> {
    let original = repo::read::find_by_id(&state.pool, original_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Jadwal tidak ditemukan"))?;
    if original.kind != ExamScheduleKind::Regular {
        return Err(ExamError::bad_request("Susulan hanya untuk jadwal utama"));
    }
    if original.status != ExamScheduleStatus::Scheduled {
        return Err(ExamError::conflict(
            "SCHEDULE_CANCELLED",
            "Jadwal ujian sudah dibatalkan",
        ));
    }
    Ok(original)
}

pub(crate) async fn create_makeup(
    state: &ExamState,
    user: &AuthenticatedUser,
    original_id: Uuid,
    req: CreateMakeupRequest,
) -> Result<ExamSchedule, ExamError> {
    let original = load_schedulable_original(state, original_id).await?;
    assert_can_write_makeup(state, user, &original).await?;
    let now = Timestamp::now();
    validate_schedule_window(ScheduleWindow {
        starts_at: req.starts_at,
        ends_at: req.ends_at,
        duration_minutes: req.duration_minutes,
    })?;
    assert_window_not_past(req.ends_at, now)?;
    if req.starts_at < original.ends_at {
        return Err(ExamError::bad_request(
            "Susulan harus dimulai setelah ujian utama berakhir",
        ));
    }
    let package_id = req
        .package_id
        .or(original.package_id)
        .ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))?;
    assert_makeup_package(state, &original, package_id).await?;
    let participants = map_participants(req.participants);
    assert_eligible(state, &original, &participants, now).await?;
    let created = repo::makeups::create_makeup(
        &state.pool,
        &NewMakeupSchedule {
            package_id,
            classroom_id: original.classroom_id,
            semester_id: original.semester_id,
            event_id: original.event_id,
            starts_at: req.starts_at,
            ends_at: req.ends_at,
            duration_minutes: req.duration_minutes,
            exam_type: original.exam_type,
            created_by_id: user.user_uuid()?,
            makeup_of_id: original.id,
            participants: &participants,
        },
    )
    .await?;
    created.ok_or_else(|| ExamError::not_found("Paket tidak ditemukan"))
}
