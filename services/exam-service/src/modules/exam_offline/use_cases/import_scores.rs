use std::collections::HashMap;
use std::sync::Arc;

use jiff::Timestamp;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::storage::upload_guard::file_too_large;
use uuid::Uuid;

use crate::modules::exam_offline::domain::{
    OFFLINE_IMPORT_MAX_BYTES, OfflineImportRejection, OfflineImportResult, OfflineImportSkip,
    OfflineRosterRow,
};
use crate::modules::exam_offline::repo::results::{OfflineScoreWrite, save_offline_result_atomic};
use crate::modules::exam_offline::sheet_parser::{
    ScoreSheetRow, is_xlsx_upload, parse_score_sheet,
};
use crate::shared::multipart::UploadedFilePart;
use crate::state::ExamState;

use super::check_score_row::{RowCheck, check_row, number_key};
use super::roster::{OfflineAccess, OfflineRoster, load_offline_roster};

async fn parse_upload(
    state: &ExamState,
    file: UploadedFilePart,
) -> Result<Vec<ScoreSheetRow>, AppError> {
    let expects_xlsx = is_xlsx_upload(&file.file_name)?;
    let permit = if expects_xlsx {
        Some(
            Arc::clone(&state.excel_parse_semaphore)
                .acquire_owned()
                .await
                .map_err(|err| AppError::internal(format!("excel semaphore closed: {err}")))?,
        )
    } else {
        None
    };
    tokio::task::spawn_blocking(move || {
        let _guard = permit;
        parse_score_sheet(&file.bytes, &file.file_name)
    })
    .await
    .map_err(|err| AppError::internal(format!("sheet parser task failed: {err}")))?
}

fn count_participant_numbers(lines: &[ScoreSheetRow]) -> HashMap<String, usize> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for line in lines {
        let key = number_key(&line.participant_number);
        if !key.is_empty() {
            *seen.entry(key).or_insert(0) += 1;
        }
    }
    seen
}

async fn apply_lines(
    state: &ExamState,
    roster: &OfflineRoster,
    lines: &[ScoreSheetRow],
    actor_id: Uuid,
    entered_at: Timestamp,
) -> Result<OfflineImportResult, AppError> {
    let by_number: HashMap<String, &OfflineRosterRow> = roster
        .rows
        .iter()
        .filter_map(|r| r.participant_number.as_deref().map(|n| (number_key(n), r)))
        .collect();
    let seen = count_participant_numbers(lines);
    let (mut rejected, mut skipped, mut saved) = (Vec::new(), Vec::new(), 0_usize);
    for line in lines {
        let pnum = (!line.participant_number.is_empty()).then(|| line.participant_number.clone());
        match check_row(line, &by_number, &seen, roster.activity.max_score) {
            RowCheck::Reject(refusal) => rejected.push(OfflineImportRejection {
                row: line.row,
                participant_number: pnum,
                refusal,
            }),
            RowCheck::Skip(reason) => skipped.push(OfflineImportSkip {
                row: line.row,
                participant_number: pnum,
                reason,
            }),
            RowCheck::Accept {
                student,
                raw_score,
                note,
            } => {
                save_offline_result_atomic(
                    &state.pool,
                    &OfflineScoreWrite {
                        schedule_id: roster.schedule.id,
                        student_id: student.student_id,
                        raw_score: Some(raw_score),
                        note,
                        entered_by_id: actor_id,
                        entered_at,
                    },
                )
                .await?;
                saved += 1;
            }
        }
    }
    Ok(OfflineImportResult {
        saved,
        rejected,
        skipped,
    })
}

pub(crate) async fn import_offline_scores(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
    file: UploadedFilePart,
    now: Timestamp,
) -> Result<OfflineImportResult, AppError> {
    let actor_id = user.user_uuid()?;
    let roster = load_offline_roster(state, user, schedule_id, OfflineAccess::Write).await?;
    if file.bytes.len() > OFFLINE_IMPORT_MAX_BYTES {
        return Err(file_too_large(OFFLINE_IMPORT_MAX_BYTES));
    }
    let lines = parse_upload(state, file).await?;
    if !roster.rows.is_empty() && roster.rows.iter().all(|r| r.participant_number.is_none()) {
        return Err(AppError::service_unavailable(
            "PARTICIPANT_NUMBERS_UNAVAILABLE",
        ));
    }
    apply_lines(
        state,
        &roster,
        &lines,
        actor_id,
        crate::shared::trunc_micros(now),
    )
    .await
}
