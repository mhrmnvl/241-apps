use uuid::Uuid;

use crate::modules::exam_activities::{ExamOfflineKind, find_activity_by_id};
use crate::modules::exam_offline::domain::{OfflineResult, offline_kind_label};
use crate::modules::exam_rooms::list_absences_by_schedule_student;
use crate::modules::exam_schedules::{ExamSchedule, find_schedule_by_id};
use crate::shared::score_payload::{ExamScorePayload, scale_score};
use crate::state::ExamState;

use super::{StudentLabel, student_refs_by_ids};

pub(super) enum PrepareError {
    Permanent(&'static str),
    Transient(String),
}

struct OfflinePublishContext {
    schedule: ExamSchedule,
    offline_kind: ExamOfflineKind,
    max_score: f64,
    raw_score: f64,
}

async fn best_effort_student_label(state: &ExamState, student_id: Uuid) -> Option<StudentLabel> {
    match student_refs_by_ids(state, &[student_id]).await {
        Ok(mut map) => map.remove(&student_id),
        Err(err) => {
            tracing::warn!(student_id = %student_id, error = %err, "student lookup skipped during offline publish");
            None
        }
    }
}

async fn load_publish_context(
    state: &ExamState,
    result: &OfflineResult,
) -> Result<OfflinePublishContext, PrepareError> {
    let raw_score = result
        .raw_score
        .ok_or(PrepareError::Permanent("Nilai kosong"))?;
    let schedule = find_schedule_by_id(&state.pool, result.schedule_id)
        .await
        .map_err(|err| PrepareError::Transient(err.to_string()))?
        .ok_or(PrepareError::Permanent("Jadwal ujian tidak ditemukan"))?;
    let activity = match schedule.activity_id {
        Some(act_id) => find_activity_by_id(&state.pool, act_id)
            .await
            .map_err(|err| PrepareError::Transient(err.to_string()))?,
        None => None,
    };
    let (Some(activity), Some(offline_kind)) = (
        activity.as_ref(),
        activity.as_ref().and_then(|a| a.offline_kind),
    ) else {
        return Err(PrepareError::Permanent(
            "Kegiatan ujian offline tidak ditemukan",
        ));
    };
    let absences = list_absences_by_schedule_student(&state.pool, schedule.id, result.student_id)
        .await
        .map_err(|err| PrepareError::Transient(err.to_string()))?;
    if !absences.is_empty() {
        return Err(PrepareError::Permanent("Siswa tidak hadir"));
    }
    Ok(OfflinePublishContext {
        schedule,
        offline_kind,
        max_score: activity.max_score,
        raw_score,
    })
}

async fn resolve_academic_refs(
    state: &ExamState,
    classroom_id: Uuid,
    subject_id: Uuid,
) -> Result<(Uuid, String), PrepareError> {
    let classroom_ids = [classroom_id];
    let subject_ids = [subject_id];
    let (classrooms, subjects) = tokio::try_join!(
        state.academic.classrooms_by_ids(&classroom_ids),
        state.academic.subjects_by_ids(&subject_ids),
    )
    .map_err(|err| PrepareError::Transient(err.to_string()))?;
    let grade_id = classrooms
        .into_iter()
        .next()
        .ok_or(PrepareError::Permanent("Kelas tidak ditemukan"))?
        .grade_id;
    let subject_name = subjects
        .into_iter()
        .next()
        .ok_or(PrepareError::Permanent("Mata pelajaran tidak ditemukan"))?
        .name;
    Ok((grade_id, subject_name))
}

pub(super) async fn build_offline_payload(
    state: &ExamState,
    result: &OfflineResult,
) -> Result<ExamScorePayload, PrepareError> {
    let ctx = load_publish_context(state, result).await?;
    let enrollment = state
        .student
        .find_active_enrollment(result.student_id, Some(ctx.schedule.semester_id))
        .await
        .map_err(|err| PrepareError::Transient(err.to_string()))?
        .ok_or(PrepareError::Permanent(
            "Pendaftaran siswa di semester ini tidak ditemukan",
        ))?;
    let subject_id = ctx.schedule.subject_id.unwrap_or_else(Uuid::nil);
    let (grade_id, subject_name) =
        resolve_academic_refs(state, ctx.schedule.classroom_id, subject_id).await?;
    let student = best_effort_student_label(state, result.student_id).await;
    Ok(ExamScorePayload {
        exam_session_id: result.id,
        enrollment_id: enrollment.id,
        student_id: result.student_id,
        student_name: student.as_ref().and_then(|s| s.name.clone()),
        student_nis: student.as_ref().and_then(|s| s.nis.clone()),
        subject_id,
        grade_id,
        classroom_id: ctx.schedule.classroom_id,
        semester_id: ctx.schedule.semester_id,
        exam_title: format!("{subject_name} ({})", offline_kind_label(ctx.offline_kind)),
        event_id: ctx.schedule.event_id,
        event_name: ctx.schedule.event_name,
        exam_type: Some(ctx.schedule.exam_type.as_str().to_owned()),
        raw_score: ctx.raw_score,
        max_score: ctx.max_score,
        score: scale_score(ctx.raw_score, ctx.max_score),
        graded_at: result.entered_at,
    })
}
