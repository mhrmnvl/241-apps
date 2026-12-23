use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::auth_scope::ensure_can_manage_assignment;
use super::decorate::decorate_items;
use crate::modules::assessment::domain::{
    ITEM_NAME_CONFLICT_MSG, ValidatedCreateItem, ValidatedUpdateItem, parse_optional_date,
    parse_patch_date, validate_item_max_score, validate_item_name, validate_item_weight,
    validate_kktp, validate_material, validate_patch_kktp, validate_patch_material,
};
use crate::modules::assessment::models_items::AssessmentItemDto;
use crate::modules::assessment::repo::{items, items_commands};
use crate::shared::classroom_lock::ensure_assignment_unlocked;
use crate::shared::types::AssessmentType;
use crate::state::AssessmentState;

pub(crate) struct CreateItemCmd {
    pub teaching_assignment_id: Uuid,
    pub name: String,
    pub assessment_type: AssessmentType,
    pub weight: Option<f64>,
    pub max_score: Option<f64>,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub assessment_date: Option<String>,
}

pub(crate) struct UpdateItemCmd {
    pub name: Option<String>,
    pub assessment_type: Option<AssessmentType>,
    pub weight: Option<f64>,
    pub max_score: Option<f64>,
    pub material: PatchField<String>,
    pub kktp: PatchField<i32>,
    pub assessment_date: PatchField<String>,
}

pub(crate) async fn list_items(
    state: &AssessmentState,
    teaching_assignment_id: Option<Uuid>,
    teaching_assignment_ids: &[Uuid],
    assessment_type: Option<AssessmentType>,
    page: NormalizedPagination,
) -> Result<(Vec<AssessmentItemDto>, i64), AppError> {
    let (rows, total) = items::find_items_page(
        &state.pool,
        teaching_assignment_id,
        teaching_assignment_ids,
        assessment_type,
        page,
    )
    .await?;
    let decorated = decorate_items(state, rows).await?;
    Ok((decorated, total))
}

pub(crate) async fn get_item(
    state: &AssessmentState,
    id: Uuid,
) -> Result<AssessmentItemDto, AppError> {
    let row = items::find_item_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Komponen penilaian tidak ditemukan"))?;
    decorate_items(state, vec![row])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::internal("missing decorated assessment item"))
}

pub(crate) async fn create_item(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    cmd: CreateItemCmd,
) -> Result<AssessmentItemDto, AppError> {
    ensure_can_manage_assignment(
        state,
        user,
        cmd.teaching_assignment_id,
        "Anda hanya bisa menambah komponen penilaian di kelas yang Anda ajar",
    )
    .await?;
    if !state
        .academic
        .teaching_assignment_exists(cmd.teaching_assignment_id)
        .await?
    {
        return Err(AppError::bad_request("Penugasan mengajar tidak ditemukan"));
    }
    ensure_assignment_unlocked(state, cmd.teaching_assignment_id).await?;
    let validated = ValidatedCreateItem {
        teaching_assignment_id: cmd.teaching_assignment_id,
        name: validate_item_name(&cmd.name)?,
        assessment_type: cmd.assessment_type,
        weight: validate_item_weight(cmd.weight.unwrap_or(1.0))?,
        max_score: validate_item_max_score(cmd.max_score.unwrap_or(100.0))?,
        material: validate_material(cmd.material)?,
        kktp: validate_kktp(cmd.kktp)?,
        assessment_date: parse_optional_date(cmd.assessment_date)?,
    };
    if items::find_name_clash(
        &state.pool,
        validated.teaching_assignment_id,
        &validated.name,
        None,
    )
    .await?
    {
        return Err(AppError::bad_request(ITEM_NAME_CONFLICT_MSG));
    }
    let row = items_commands::create_item(&state.pool, &validated).await?;
    decorate_items(state, vec![row])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::internal("missing created assessment item"))
}

pub(crate) async fn update_item(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
    cmd: UpdateItemCmd,
) -> Result<AssessmentItemDto, AppError> {
    let existing = items::find_item_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Komponen penilaian tidak ditemukan"))?;
    ensure_can_manage_assignment(
        state,
        user,
        existing.teaching_assignment_id,
        "Anda hanya bisa mengubah komponen penilaian di kelas yang Anda ajar",
    )
    .await?;
    ensure_assignment_unlocked(state, existing.teaching_assignment_id).await?;
    let name = cmd.name.as_deref().map(validate_item_name).transpose()?;
    if let Some(ref candidate) = name
        && items::find_name_clash(
            &state.pool,
            existing.teaching_assignment_id,
            candidate,
            Some(id),
        )
        .await?
    {
        return Err(AppError::bad_request(ITEM_NAME_CONFLICT_MSG));
    }
    let validated = ValidatedUpdateItem {
        name,
        assessment_type: cmd.assessment_type,
        weight: cmd.weight.map(validate_item_weight).transpose()?,
        max_score: cmd.max_score.map(validate_item_max_score).transpose()?,
        material: validate_patch_material(cmd.material)?,
        kktp: validate_patch_kktp(cmd.kktp)?,
        assessment_date: parse_patch_date(cmd.assessment_date)?,
    };
    let updated = items_commands::update_item(&state.pool, id, &validated)
        .await?
        .ok_or_else(|| AppError::not_found("Komponen penilaian tidak ditemukan"))?;
    decorate_items(state, vec![updated])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::internal("missing updated assessment item"))
}

pub(crate) async fn delete_item(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<(), AppError> {
    let existing = items::find_item_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Komponen penilaian tidak ditemukan"))?;
    ensure_can_manage_assignment(
        state,
        user,
        existing.teaching_assignment_id,
        "Anda hanya bisa menghapus komponen penilaian di kelas yang Anda ajar",
    )
    .await?;
    ensure_assignment_unlocked(state, existing.teaching_assignment_id).await?;
    if !items_commands::soft_delete_item(&state.pool, id).await? {
        return Err(AppError::not_found("Komponen penilaian tidak ditemukan"));
    }
    Ok(())
}
