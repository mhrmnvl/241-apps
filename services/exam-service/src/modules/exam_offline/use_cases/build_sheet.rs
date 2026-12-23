use platform_core::error::AppError;
use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::modules::exam_offline::domain::score_sheet_filename;
use crate::modules::exam_offline::sheet_builder::{ScoreSheetBuildInput, build_score_sheet_xlsx};
use crate::state::ExamState;

use super::roster::{OfflineAccess, load_offline_roster};

pub(crate) struct BuiltScoreSheet {
    pub(crate) filename: String,
    pub(crate) bytes: Vec<u8>,
}

pub(crate) async fn build_score_sheet(
    state: &ExamState,
    user: &AuthenticatedUser,
    schedule_id: Uuid,
) -> Result<BuiltScoreSheet, AppError> {
    let roster = load_offline_roster(state, user, schedule_id, OfflineAccess::Read).await?;
    let subject_ids: Vec<Uuid> = roster.schedule.subject_id.into_iter().collect();
    let classroom_ids = [roster.schedule.classroom_id];
    let (subjects, classrooms) = tokio::try_join!(
        async {
            state
                .academic
                .subjects_by_ids(&subject_ids)
                .await
                .map_err(AppError::from)
        },
        async {
            state
                .academic
                .classrooms_by_ids(&classroom_ids)
                .await
                .map_err(AppError::from)
        },
    )?;
    let subject_name = subjects
        .into_iter()
        .next()
        .map_or_else(|| "Ujian".to_owned(), |s| s.name);
    let classroom_name = classrooms
        .into_iter()
        .next()
        .and_then(|c| c.name)
        .unwrap_or_else(|| "Kelas".to_owned());
    let filename = score_sheet_filename(&subject_name, &classroom_name);
    let offline_kind = roster.activity.offline_kind;
    let max_score = roster.activity.max_score;
    let rows = roster.rows;

    let bytes = tokio::task::spawn_blocking(move || {
        build_score_sheet_xlsx(&ScoreSheetBuildInput {
            subject_name: &subject_name,
            classroom_name: &classroom_name,
            offline_kind,
            max_score,
            rows: &rows,
        })
    })
    .await
    .map_err(|err| AppError::internal(format!("score sheet builder task failed: {err}")))??;

    Ok(BuiltScoreSheet { filename, bytes })
}
