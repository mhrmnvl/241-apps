use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use super::domain::{
    CreateSimpleListRequest, PagedSimpleList, SimpleListItemDto, SimpleListSummaryDto,
    UpdateSimpleListRequest, validate_ids_batch,
};
use super::kind::SimpleListKind;
use super::repo::{self, SimpleListRow};
use crate::state::AcademicState;

fn not_found(kind: SimpleListKind) -> AppError {
    AppError::not_found(format!("{} tidak ditemukan", kind.label()))
}

fn duplicate_name(kind: SimpleListKind, name: &str) -> AppError {
    AppError::conflict(
        "DUPLICATE_NAME",
        format!("{} \"{name}\" sudah terdaftar", kind.label()),
    )
}

pub(super) async fn list_paged(
    pool: &PgPool,
    kind: SimpleListKind,
    search: Option<&str>,
    is_active: Option<bool>,
    page: NormalizedPagination,
) -> Result<PagedSimpleList, AppError> {
    let (rows, total) = repo::list_paged(pool, kind, search, is_active, page).await?;
    Ok(PagedSimpleList {
        items: rows.into_iter().map(SimpleListRow::into_item).collect(),
        total,
    })
}

pub(super) async fn get_by_id(
    pool: &PgPool,
    kind: SimpleListKind,
    id: Uuid,
) -> Result<SimpleListItemDto, AppError> {
    repo::find_by_id(pool, kind, id)
        .await?
        .map(SimpleListRow::into_item)
        .ok_or_else(|| not_found(kind))
}

pub(super) async fn create(
    pool: &PgPool,
    kind: SimpleListKind,
    input: CreateSimpleListRequest,
) -> Result<SimpleListItemDto, AppError> {
    let validated = input.validate(kind.label())?;
    if repo::exists_by_name_ci(pool, kind, &validated.name, None).await? {
        return Err(duplicate_name(kind, &validated.name));
    }
    let row = repo::create(pool, kind, &validated).await?;
    Ok(row.into_item())
}

pub(super) async fn update(
    pool: &PgPool,
    kind: SimpleListKind,
    id: Uuid,
    input: UpdateSimpleListRequest,
) -> Result<SimpleListItemDto, AppError> {
    let validated = input.validate(kind.label())?;
    let _ = get_by_id(pool, kind, id).await?;
    if let Some(name) = validated.name.as_deref()
        && repo::exists_by_name_ci(pool, kind, name, Some(id)).await?
    {
        return Err(duplicate_name(kind, name));
    }
    repo::update(pool, kind, id, &validated)
        .await?
        .map(SimpleListRow::into_item)
        .ok_or_else(|| not_found(kind))
}

pub(super) async fn remove(
    state: &AcademicState,
    kind: SimpleListKind,
    id: Uuid,
) -> Result<(), AppError> {
    let _ = get_by_id(&state.pool, kind, id).await?;
    if kind.checks_occupation_usage() {
        let in_use = state.student_lookup.count_parents_by_occupation(id).await?;
        if in_use > 0 {
            return Err(AppError::conflict(
                "IN_USE",
                format!(
                    "{} masih digunakan oleh {in_use} data dan tidak dapat dihapus",
                    kind.label()
                ),
            ));
        }
    }
    if !repo::soft_delete(&state.pool, kind, id).await? {
        return Err(not_found(kind));
    }
    Ok(())
}

pub(super) async fn list_active(
    pool: &PgPool,
    kind: SimpleListKind,
) -> Result<Vec<SimpleListSummaryDto>, AppError> {
    let rows = repo::find_active(pool, kind).await?;
    Ok(rows.into_iter().map(SimpleListRow::into_summary).collect())
}

pub(super) async fn summary(
    pool: &PgPool,
    kind: SimpleListKind,
    id: Uuid,
) -> Result<Option<SimpleListSummaryDto>, AppError> {
    Ok(repo::find_any_by_id(pool, kind, id)
        .await?
        .map(SimpleListRow::into_summary))
}

pub(super) async fn by_ids(
    pool: &PgPool,
    kind: SimpleListKind,
    ids: &[Uuid],
) -> Result<Vec<SimpleListSummaryDto>, AppError> {
    let unique = validate_ids_batch(ids)?;
    if unique.is_empty() {
        return Ok(Vec::new());
    }
    let rows = repo::find_many_by_ids(pool, kind, &unique).await?;
    Ok(rows.into_iter().map(SimpleListRow::into_summary).collect())
}
