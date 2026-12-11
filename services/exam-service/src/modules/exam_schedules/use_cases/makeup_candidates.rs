use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::domain::{
    Eligibility, ExamSchedule, ExamScheduleStatus, NewParticipant, Sitting,
    assess_makeup_eligibility, refusal_message,
};
use crate::modules::exam_schedules::repo;
use crate::state::ExamState;

use super::student_refs_by_ids;

pub(crate) const MAX_PARTICIPANTS: usize = 100;
const MAX_NOTE_CHARS: usize = 200;

pub(crate) struct MakeupCandidate {
    pub(crate) student_id: Uuid,
    pub(crate) eligibility: Eligibility,
}

pub(crate) async fn evaluate_candidates(
    state: &ExamState,
    original: &ExamSchedule,
    now: DateTime<Utc>,
) -> Result<Vec<MakeupCandidate>, ExamError> {
    let roster = state
        .student
        .list_active_enrollments_by_classroom(original.classroom_id, original.semester_id)
        .await?;
    let student_ids: Vec<Uuid> = roster.iter().map(|e| e.student_id).collect();
    let makeups = repo::read::find_makeups_of(&state.pool, original.id).await?;
    let scheduled_makeups: Vec<&ExamSchedule> = makeups
        .iter()
        .filter(|m| m.status == ExamScheduleStatus::Scheduled)
        .collect();
    let live_ids: Vec<Uuid> = scheduled_makeups
        .iter()
        .filter(|m| m.ends_at > now)
        .map(|m| m.id)
        .collect();
    let mut sitting_schedule_ids = Vec::with_capacity(scheduled_makeups.len() + 1);
    sitting_schedule_ids.push(original.id);
    sitting_schedule_ids.extend(scheduled_makeups.iter().map(|m| m.id));

    let (on_live, sitting_rows) = tokio::try_join!(
        repo::participants::list_participant_student_ids_for_schedules(&state.pool, &live_ids),
        repo::sessions::list_sittings_for_students(
            &state.pool,
            &sitting_schedule_ids,
            &student_ids
        )
    )?;

    let mut sittings_by_student: HashMap<Uuid, Vec<Sitting>> = HashMap::new();
    for row in sitting_rows {
        sittings_by_student
            .entry(row.student_id)
            .or_default()
            .push(row.sitting);
    }

    Ok(student_ids
        .into_iter()
        .map(|student_id| {
            let list = sittings_by_student
                .get(&student_id)
                .map_or(&[][..], Vec::as_slice);
            MakeupCandidate {
                student_id,
                eligibility: assess_makeup_eligibility(list, on_live.contains(&student_id)),
            }
        })
        .collect())
}

pub(crate) async fn assert_not_on_makeup(
    state: &ExamState,
    makeup_id: Uuid,
    participants: &[NewParticipant],
) -> Result<(), ExamError> {
    let current: HashSet<Uuid> = repo::participants::list_participants(&state.pool, makeup_id)
        .await?
        .into_iter()
        .map(|row| row.student_id)
        .collect();
    let Some(dupe) = participants
        .iter()
        .find(|p| current.contains(&p.student_id))
    else {
        return Ok(());
    };
    let refs = student_refs_by_ids(state, &[dupe.student_id]).await?;
    let who = refs
        .get(&dupe.student_id)
        .and_then(|r| r.name.as_deref().or(r.nis.as_deref()))
        .unwrap_or("Siswa");
    Err(ExamError::bad_request(format!(
        "{who} sudah terdaftar di susulan ini"
    )))
}

fn validate_participant_batch(participants: &[NewParticipant]) -> Result<Vec<Uuid>, ExamError> {
    if participants.is_empty() {
        return Err(ExamError::bad_request("Pilih minimal satu siswa"));
    }
    if participants.len() > MAX_PARTICIPANTS {
        return Err(ExamError::bad_request(format!(
            "Paling banyak {MAX_PARTICIPANTS} siswa sekali susulan"
        )));
    }
    let mut seen = HashSet::with_capacity(participants.len());
    let mut ids = Vec::with_capacity(participants.len());
    for p in participants {
        if !seen.insert(p.student_id) {
            return Err(ExamError::bad_request("Siswa terdaftar dua kali"));
        }
        if p.note
            .as_deref()
            .is_some_and(|n| n.chars().count() > MAX_NOTE_CHARS)
        {
            return Err(ExamError::bad_request("Catatan paling banyak 200 karakter"));
        }
        ids.push(p.student_id);
    }
    Ok(ids)
}

pub(crate) async fn assert_eligible(
    state: &ExamState,
    original: &ExamSchedule,
    participants: &[NewParticipant],
    now: DateTime<Utc>,
) -> Result<(), ExamError> {
    let student_ids = validate_participant_batch(participants)?;
    let (candidates, refs) = tokio::try_join!(
        evaluate_candidates(state, original, now),
        student_refs_by_ids(state, &student_ids)
    )?;
    let by_student: HashMap<Uuid, Eligibility> = candidates
        .into_iter()
        .map(|c| (c.student_id, c.eligibility))
        .collect();
    for student_id in student_ids {
        let Some(&eligibility) = by_student.get(&student_id) else {
            return Err(ExamError::bad_request("Siswa bukan bagian dari kelas ini"));
        };
        if let Some(reason) = eligibility.refusal() {
            let who = refs
                .get(&student_id)
                .and_then(|r| r.name.as_deref().or(r.nis.as_deref()))
                .unwrap_or("Siswa");
            return Err(ExamError::bad_request(format!(
                "{who} {}",
                refusal_message(reason)
            )));
        }
    }
    Ok(())
}
