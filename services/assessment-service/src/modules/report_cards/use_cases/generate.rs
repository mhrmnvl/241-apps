use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::decorate::decorate_one;
use crate::modules::report_cards::domain::{
    BULK_GENERATE_ENROLLMENT_LIMIT, compute_draft_rank_updates,
};
use crate::modules::report_cards::dtos::{BulkGenerateReportCardDto, ReportCardDto};
use crate::modules::report_cards::repo::commands::{self, UpsertReportCardInput};
use crate::modules::report_cards::repo::queries;
use crate::platform::enrollment_lookup::EnrollmentSearchQuery;
use crate::shared::grading::{
    calculate_subject_grades, calculate_total_average, group_scores_by_subject,
};
use crate::shared::grading_query::{
    find_submitted_scores_for_report_card, resolve_passing_scores_for_rows,
};
use crate::shared::signers::resolve_default_passing_score;
use crate::state::AssessmentState;

const PUBLISHED_CONFLICT_MSG: &str =
    "Report card is already published and cannot be regenerated. Unpublish it first.";

pub(crate) async fn calculate_and_apply_classroom_ranks(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
    target_enrollment_id: Option<Uuid>,
) -> Result<Option<i32>, AppError> {
    let query = EnrollmentSearchQuery {
        classroom_id: Some(classroom_id),
        semester_id: Some(semester_id),
        ..Default::default()
    };
    let enrollments = state.enrollments.search(&query).await?;
    if enrollments.is_empty() {
        return Ok(None);
    }
    let enr_ids: Vec<Uuid> = enrollments.into_iter().map(|e| e.id).collect();
    let candidates = queries::find_rank_candidates(&state.pool, &enr_ids).await?;
    let plan = compute_draft_rank_updates(&candidates, target_enrollment_id);
    commands::apply_draft_ranks_tx(&state.pool, &plan.updates).await?;
    Ok(plan.target_rank)
}

async fn grade_enrollment_subjects(
    state: &AssessmentState,
    enrollment_id: Uuid,
) -> Result<(Vec<crate::shared::grading::SubjectGradeRow>, Option<f64>), AppError> {
    let (scores, default_passing) = tokio::try_join!(
        find_submitted_scores_for_report_card(&state.pool, state.academic.as_ref(), enrollment_id),
        resolve_default_passing_score(state.academic.as_ref()),
    )?;
    let passing_map = resolve_passing_scores_for_rows(state.academic.as_ref(), &scores).await?;
    let grouped = group_scores_by_subject(&scores, |assignment, subject_id| {
        assignment
            .passing_score
            .or_else(|| {
                passing_map
                    .get(&(
                        assignment.classroom.grade_id,
                        assignment.classroom.academic_year_id,
                        subject_id,
                    ))
                    .copied()
            })
            .unwrap_or(default_passing)
    });
    let subject_rows = calculate_subject_grades(&grouped);
    let total_average = calculate_total_average(&subject_rows);
    Ok((subject_rows, total_average))
}

pub(crate) async fn generate_report_card(
    state: &AssessmentState,
    enrollment_id: Uuid,
    employee_note: &PatchField<String>,
    skip_ranking: bool,
) -> Result<ReportCardDto, AppError> {
    let enrollment = state
        .enrollments
        .find_summary(enrollment_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found(format!("Enrollment with ID {enrollment_id} not found"))
        })?;
    let existing = queries::find_by_enrollment_id(&state.pool, enrollment_id).await?;
    if existing.is_some_and(|card| card.is_published) {
        return Err(AppError::conflict(
            "REPORT_CARD_PUBLISHED",
            PUBLISHED_CONFLICT_MSG,
        ));
    }
    let (subject_rows, total_average) = grade_enrollment_subjects(state, enrollment_id).await?;
    let mut card = commands::upsert_with_subjects_tx(
        &state.pool,
        UpsertReportCardInput {
            enrollment_id,
            total_average,
            employee_note,
            subjects: &subject_rows,
        },
    )
    .await?;
    if !skip_ranking && total_average.is_some() {
        let rank = calculate_and_apply_classroom_ranks(
            state,
            enrollment.classroom_id,
            enrollment.semester_id,
            Some(enrollment_id),
        )
        .await?;
        if rank.is_some() {
            card.rank = rank;
        }
    }
    decorate_one(state, card).await
}

pub(crate) async fn bulk_generate_report_cards(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<BulkGenerateReportCardDto, AppError> {
    let enrollments = state
        .enrollments
        .list_by_classroom(
            classroom_id,
            Some(semester_id),
            Some(BULK_GENERATE_ENROLLMENT_LIMIT),
        )
        .await?;
    let mut generated = 0_usize;
    let mut skipped_enrollment_ids = Vec::new();
    for enrollment in &enrollments {
        let existing = queries::find_by_enrollment_id(&state.pool, enrollment.id).await?;
        if existing.is_some_and(|card| card.is_published) {
            skipped_enrollment_ids.push(enrollment.id);
            continue;
        }
        generate_report_card(state, enrollment.id, &PatchField::Unchanged, true).await?;
        generated += 1;
    }
    calculate_and_apply_classroom_ranks(state, classroom_id, semester_id, None).await?;
    Ok(BulkGenerateReportCardDto {
        total: enrollments.len(),
        generated,
        skipped: skipped_enrollment_ids.len(),
        skipped_enrollment_ids,
    })
}
