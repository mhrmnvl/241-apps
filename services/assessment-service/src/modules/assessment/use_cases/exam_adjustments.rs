use std::collections::HashMap;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::auth_scope::{has_permission, may_edit_assignment};
use crate::modules::assessment::domain_exam::{
    ValidatedAdjustmentScope, validate_adjustment_scores,
};
use crate::modules::assessment::models_scores::{
    ExamScoreAdjustmentRowDto, ExamScoreAdjustmentsDto,
};
use crate::modules::assessment::repo::{adjustments, items, scores};
use crate::modules::assessment::score_writer::ScoreRow;
use crate::modules::exam_scores::find_stored_exam_period;
use crate::shared::classroom_lock::{CLASS_ROSTER_LIMIT, ClassScope};
use crate::shared::exam_sync::{ExamItemCandidate, ExamPeriod, find_exam_item};
use crate::shared::types::AssessmentType;
use crate::state::AssessmentState;

async fn resolve_teaching_assignment(
    state: &AssessmentState,
    scope: &ValidatedAdjustmentScope,
) -> Result<Uuid, AppError> {
    state
        .academic
        .find_teaching_assignment_id(scope.classroom_id, scope.subject_id, scope.semester_id)
        .await?
        .ok_or_else(|| AppError::not_found("Belum ada pengampu mapel ini di kelas tersebut"))
}

async fn stored_period_of(
    state: &AssessmentState,
    scope: &ValidatedAdjustmentScope,
) -> Result<ExamPeriod, AppError> {
    let stored = find_stored_exam_period(
        &state.pool,
        scope.classroom_id,
        scope.subject_id,
        scope.semester_id,
        &scope.exam_title,
    )
    .await?;
    Ok(match stored {
        Some(row) => ExamPeriod {
            event_id: row.event_id,
            event_name: row.event_name,
            exam_title: scope.exam_title.clone(),
            exam_type: row.exam_type.or_else(|| scope.exam_type.clone()),
        },
        None => ExamPeriod {
            event_id: None,
            event_name: scope.event_name.clone(),
            exam_title: scope.exam_title.clone(),
            exam_type: scope.exam_type.clone(),
        },
    })
}

async fn find_matching_item(
    state: &AssessmentState,
    teaching_assignment_id: Uuid,
    period: &ExamPeriod,
) -> Result<Option<Uuid>, AppError> {
    let list = items::find_items_by_assignment(&state.pool, teaching_assignment_id).await?;
    let mut candidates = Vec::with_capacity(list.len());
    for item in list {
        candidates.push(ExamItemCandidate {
            id: item.id,
            name: item.name,
            assessment_type: AssessmentType::from_db(&item.assessment_type)?,
            is_final_override: item.is_final_override,
            exam_event_id: item.exam_event_id,
        });
    }
    Ok(find_exam_item(&candidates, period).map(|item| item.id))
}

pub(crate) async fn list_adjustments(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    scope: ValidatedAdjustmentScope,
) -> Result<ExamScoreAdjustmentsDto, AppError> {
    let ta_id = resolve_teaching_assignment(state, &scope).await?;
    let can_edit = may_edit_assignment(state, user, ta_id).await?;
    if !can_edit && !has_permission(user, "exam-scores.read-all") {
        return Err(AppError::forbidden(
            "Hanya guru pengampu mapel ini di kelas ini yang dapat melihat nilai ubah",
        ));
    }
    let roster = state
        .enrollments
        .list_by_classroom(scope.classroom_id, Some(scope.semester_id), None)
        .await?;
    let period = stored_period_of(state, &scope).await?;
    let item_id = find_matching_item(state, ta_id, &period).await?;
    let saved_map: HashMap<Uuid, (Option<f64>, Option<f64>)> = match item_id {
        Some(id) => {
            let enr_ids: Vec<Uuid> = roster.iter().map(|r| r.id).collect();
            scores::find_scores_for_item_enrollments(&state.pool, id, &enr_ids)
                .await?
                .into_iter()
                .map(|r| (r.enrollment_id, (r.score, r.adjusted_score)))
                .collect()
        }
        None => HashMap::new(),
    };
    let rows = roster
        .into_iter()
        .map(|enr| {
            let (original_score, adjusted_score) =
                saved_map.get(&enr.id).copied().unwrap_or((None, None));
            ExamScoreAdjustmentRowDto {
                enrollment_id: enr.id,
                student_id: enr.student_id,
                original_score,
                adjusted_score,
            }
        })
        .collect();
    Ok(ExamScoreAdjustmentsDto { can_edit, rows })
}

pub(crate) async fn save_adjustments(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    scope: ValidatedAdjustmentScope,
    entries: &[(Uuid, Option<f64>)],
) -> Result<(), AppError> {
    validate_adjustment_scores(entries)?;
    let user_uuid = user.user_uuid()?;
    let ta_id = resolve_teaching_assignment(state, &scope).await?;
    if !may_edit_assignment(state, user, ta_id).await? {
        return Err(AppError::forbidden(
            "Hanya guru pengampu mapel ini di kelas ini yang dapat mengubah nilai",
        ));
    }
    let roster = state
        .enrollments
        .list_by_classroom(
            scope.classroom_id,
            Some(scope.semester_id),
            Some(CLASS_ROSTER_LIMIT),
        )
        .await?;
    let class = ClassScope {
        classroom_id: scope.classroom_id,
        semester_id: scope.semester_id,
        roster: roster.iter().map(|enrollment| enrollment.id).collect(),
    };
    let enr_by_student: HashMap<Uuid, Uuid> =
        roster.into_iter().map(|r| (r.student_id, r.id)).collect();
    let rows: Vec<ScoreRow> = entries
        .iter()
        .map(|&(student_id, adjusted)| {
            let enr_id = enr_by_student
                .get(&student_id)
                .copied()
                .ok_or_else(|| AppError::bad_request("Siswa bukan bagian dari kelas ini"))?;
            Ok(ScoreRow {
                enrollment_id: enr_id,
                score: PatchField::Unchanged,
                adjusted_score: adjusted.map_or(PatchField::Clear, PatchField::Set),
                note: PatchField::Unchanged,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    if rows.is_empty() {
        return Ok(());
    }
    let period = stored_period_of(state, &scope).await?;
    adjustments::save_exam_adjustments_tx(&state.pool, &class, ta_id, &period, user_uuid, &rows)
        .await
}
