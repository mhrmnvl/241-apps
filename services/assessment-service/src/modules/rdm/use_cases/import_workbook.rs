use std::collections::HashSet;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::super::domain::RDM_MAX_UNCOMPRESSED_BYTES;
use super::super::domain_naming::build_class_subject_warning;
use super::super::dtos::{RdmImportPreviewDto, RdmImportRefusedRowDto, RdmImportResponseDto};
use super::super::repo::{self, RdmImportPlan, RdmImportResult, RdmImportUpdatePlan};
use super::super::workbook_reader::read_rdm_workbook;
use super::helpers::{assert_teaches, load_active_roster, resolve_assignment_meta};
use super::import_match::{collect_active_sheets, match_existing_items, validate_active_sheets};
use super::import_plan::build_sheet_plans;
use crate::modules::assessment::score_writer::{ScoreSource, find_refused_rows};
use crate::shared::classroom_lock::ClassScope;
use crate::state::AssessmentState;

struct PreparedImport {
    preview: RdmImportPreviewDto,
    plan: Option<RdmImportPlan>,
}

fn empty_prepared_import() -> PreparedImport {
    PreparedImport {
        preview: RdmImportPreviewDto {
            class_subject_warning: None,
            sheets: Vec::new(),
            unmatched_rows: Vec::new(),
            invalid_values: Vec::new(),
            refused_rows: Vec::new(),
        },
        plan: None,
    }
}

async fn prepare_plan(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    teaching_assignment_id: Uuid,
    file_bytes: &[u8],
) -> Result<PreparedImport, AppError> {
    assert_teaches(state, user, teaching_assignment_id).await?;
    let workbook = read_rdm_workbook(file_bytes, RDM_MAX_UNCOMPRESSED_BYTES)?;
    let active_sheets = collect_active_sheets(workbook.sheets);
    if active_sheets.is_empty() {
        return Ok(empty_prepared_import());
    }
    validate_active_sheets(&active_sheets)?;

    let setting = repo::get_setting(&state.pool).await?;
    let all_items = repo::find_items_by_assignment(&state.pool, teaching_assignment_id).await?;
    let (create_type, matched_by_sheet) =
        match_existing_items(workbook.kind, &setting, &all_items, &active_sheets)?;
    let meta = resolve_assignment_meta(state, teaching_assignment_id).await?;
    let roster = load_active_roster(state, meta.classroom_id, meta.semester_id).await?;

    let matched_ids: HashSet<Uuid> = matched_by_sheet.values().flatten().map(|i| i.id).collect();
    let matched_ids: Vec<Uuid> = matched_ids.into_iter().collect();
    let class = ClassScope {
        classroom_id: meta.classroom_id,
        semester_id: meta.semester_id,
        roster: roster.iter().map(|s| s.enrollment_id).collect(),
    };
    let score_map = repo::find_scores_for_items(&state.pool, &matched_ids, &class.roster).await?;
    let outputs = build_sheet_plans(
        &active_sheets,
        &matched_by_sheet,
        create_type,
        &roster,
        &score_map,
    );
    Ok(PreparedImport {
        preview: RdmImportPreviewDto {
            class_subject_warning: build_class_subject_warning(
                workbook.e2.as_deref(),
                &meta.classroom_code,
                meta.classroom_name.as_deref(),
                &meta.subject_name,
            ),
            sheets: outputs.sheet_previews,
            unmatched_rows: outputs.unmatched_rows,
            invalid_values: outputs.invalid_values,
            refused_rows: Vec::new(),
        },
        plan: Some(RdmImportPlan {
            teaching_assignment_id,
            class,
            creates: outputs.creates,
            updates: outputs.updates,
        }),
    })
}

async fn find_refused_sheet_rows(
    state: &AssessmentState,
    updates: &[RdmImportUpdatePlan],
) -> Result<Vec<RdmImportRefusedRowDto>, AppError> {
    let mut refused = Vec::new();
    for update in updates {
        let source = ScoreSource::RdmImport;
        let found = find_refused_rows(&state.pool, update.item_id, source, &update.scores).await?;
        refused.extend(found.into_iter().filter_map(|(position, refusal)| {
            let row = update.score_rows.get(position).copied()?;
            Some(RdmImportRefusedRowDto {
                sheet_name: update.sheet_name.clone(),
                row,
                refusal,
            })
        }));
    }
    Ok(refused)
}

pub(crate) async fn preview(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    teaching_assignment_id: Uuid,
    file_bytes: &[u8],
) -> Result<RdmImportPreviewDto, AppError> {
    let prepared = prepare_plan(state, user, teaching_assignment_id, file_bytes).await?;
    let updates = prepared.plan.map_or_default(|plan| plan.updates);
    Ok(RdmImportPreviewDto {
        refused_rows: find_refused_sheet_rows(state, &updates).await?,
        ..prepared.preview
    })
}

pub(crate) async fn confirm(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    teaching_assignment_id: Uuid,
    file_bytes: &[u8],
) -> Result<RdmImportResponseDto, AppError> {
    let prepared = prepare_plan(state, user, teaching_assignment_id, file_bytes).await?;
    let result = match &prepared.plan {
        Some(plan) => repo::apply_import_plan(&state.pool, plan).await?,
        None => RdmImportResult::default(),
    };
    Ok(RdmImportResponseDto {
        items_created: result.items_created,
        items_updated: result.items_updated,
        scores_written: result.scores_written,
    })
}
