use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use super::super::domain::{RosterStudent, StudentMatchRow, match_students};
use super::super::dtos_push::{RdmPushDifferenceDto, RdmPushStatus, RdmPushStep};
use super::super::gateway::{RdmReportRow, RdmSession};
use super::push_rdm_helpers::{ManualOverride, PushFailure, PushStop};
use crate::platform::academic_lookup::TeachingAssignmentDetail;
use crate::shared::grading::{calculate_subject_score, group_scores_by_subject, round_half_up};
use crate::shared::submission_rows::{ScoreSubmissionRecord, to_report_card_rows};

fn eval_student_row(
    rdm_row: &RdmReportRow,
    enr_id: Uuid,
    name: &str,
    snapshot: &ScoreSubmissionRecord,
    detail: &TeachingAssignmentDetail,
) -> (
    Option<RdmPushDifferenceDto>,
    Option<(String, ManualOverride)>,
) {
    let grouped =
        group_scores_by_subject(&to_report_card_rows(snapshot, enr_id, detail), |_, _| {
            detail.passing_score.unwrap_or(0)
        });
    let subject = grouped.first();
    let app = subject
        .and_then(|s| {
            let mut no_manual = s.clone();
            no_manual.manual_score = None;
            calculate_subject_score(&no_manual)
        })
        .map(round_half_up);
    let rdm = rdm_row.score.trim().parse::<f64>().map_or(0, round_half_up);
    let diff = (app.unwrap_or(0) != rdm).then(|| RdmPushDifferenceDto {
        student_name: name.to_owned(),
        app,
        rdm,
    });
    let manual = subject
        .filter(|s| s.manual_score.is_some())
        .and_then(calculate_subject_score)
        .map(|final_score| {
            (
                rdm_row.student_id.clone(),
                ManualOverride {
                    score: round_half_up(final_score),
                    name: name.to_owned(),
                },
            )
        });
    (diff, manual)
}

pub(super) fn compare_report_scores(
    rows: &[RdmReportRow],
    snapshot: &ScoreSubmissionRecord,
    detail: &TeachingAssignmentDetail,
    roster: &[RosterStudent],
) -> Result<(Vec<RdmPushDifferenceDto>, HashMap<String, ManualOverride>), PushStop> {
    let sent_ids: HashSet<Uuid> = snapshot.rows.iter().map(|r| r.enrollment_id).collect();
    let students: Vec<RosterStudent> = roster
        .iter()
        .filter(|s| sent_ids.contains(&s.enrollment_id))
        .cloned()
        .collect();
    let match_rows: Vec<StudentMatchRow> = rows
        .iter()
        .enumerate()
        .map(|(idx, row)| StudentMatchRow {
            row: u32::try_from(idx).unwrap_or(u32::MAX),
            nis: row.nis.clone(),
            nisn: row.nisn.clone(),
        })
        .collect();
    let matched = match_students(&match_rows, &students);
    if !matched.missing.is_empty() {
        let names: Vec<&str> = matched.missing.iter().map(|s| s.name.as_str()).collect();
        return Err(PushStop {
            status: RdmPushStatus::Failed,
            step: RdmPushStep::Compare,
            message: format!("Siswa tidak ada di rapor RDM: {}", names.join(", ")),
            differences: Vec::new(),
        });
    }
    let name_of: HashMap<Uuid, &str> = students
        .iter()
        .map(|s| (s.enrollment_id, s.name.as_str()))
        .collect();
    let mut differences = Vec::new();
    let mut manual = HashMap::new();
    for (idx_u32, enr_id) in matched.matched {
        let idx = usize::try_from(idx_u32).unwrap_or(0);
        let Some(rdm_row) = rows.get(idx) else {
            continue;
        };
        let name = name_of.get(&enr_id).copied().unwrap_or("");
        let (diff, man) = eval_student_row(rdm_row, enr_id, name, snapshot, detail);
        if let Some(d) = diff {
            differences.push(d);
        }
        if let Some((sid, ov)) = man {
            manual.insert(sid, ov);
        }
    }
    Ok((differences, manual))
}

async fn verify_manual_readback(
    session: &dyn RdmSession,
    rdm_class_id: &str,
    manual: &HashMap<String, ManualOverride>,
) -> Result<(), PushFailure> {
    if manual.is_empty() {
        return Ok(());
    }
    let kept: HashMap<String, String> = session
        .rows(rdm_class_id)
        .await?
        .rows
        .into_iter()
        .map(|row| (row.student_id, row.score))
        .collect();
    let mut lost: Vec<&str> = manual
        .iter()
        .filter(|(id, ov)| kept.get(*id).map(String::as_str) != Some(ov.score.to_string().as_str()))
        .map(|(_, ov)| ov.name.as_str())
        .collect();
    if !lost.is_empty() {
        lost.sort_unstable();
        return Err(PushStop {
            status: RdmPushStatus::Failed,
            step: RdmPushStep::Send,
            message: format!(
                "RDM tidak menyimpan nilai akhir manual untuk: {}",
                lost.join(", ")
            ),
            differences: Vec::new(),
        }
        .into());
    }
    Ok(())
}

pub(super) async fn send_and_verify(
    session: &dyn RdmSession,
    rdm_class_id: &str,
    after_rows: &[RdmReportRow],
    snapshot: &ScoreSubmissionRecord,
    detail: &TeachingAssignmentDetail,
    roster: &[RosterStudent],
) -> Result<(), PushFailure> {
    let (differences, manual) = compare_report_scores(after_rows, snapshot, detail, roster)?;
    if !differences.is_empty() {
        return Err(PushStop {
            status: RdmPushStatus::Failed,
            step: RdmPushStep::Compare,
            message: format!(
                "Nilai rapor di RDM berbeda dengan aplikasi untuk {} siswa",
                differences.len()
            ),
            differences,
        }
        .into());
    }
    let payload: Vec<RdmReportRow> = after_rows
        .iter()
        .map(|row| match manual.get(&row.student_id) {
            Some(ov) => {
                let mut copy = row.clone();
                copy.score = ov.score.to_string();
                copy
            }
            None => row.clone(),
        })
        .collect();
    session.send(rdm_class_id, &payload).await?;
    verify_manual_readback(session, rdm_class_id, &manual).await
}
