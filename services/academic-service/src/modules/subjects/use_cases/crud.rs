use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::patch::PatchField;
use sqlx::PgPool;
use uuid::Uuid;

use super::attach_active_assignments;
use crate::modules::subjects::domain::{
    CreateSubjectInput, PagedSubjects, SubjectDto, SubjectRecordDto, UpdateSubjectInput,
};
use crate::modules::subjects::repo;
use crate::state::AcademicState;

pub(crate) async fn list_paged(
    state: &AcademicState,
    search: Option<&str>,
    page: NormalizedPagination,
) -> Result<PagedSubjects, AppError> {
    let (mut items, total) = repo::list_paged(&state.pool, search, page).await?;
    attach_active_assignments(state, &mut items).await?;
    Ok(PagedSubjects { items, total })
}

pub(crate) async fn get_by_id(state: &AcademicState, id: Uuid) -> Result<SubjectDto, AppError> {
    let record = repo::find_record_by_id(&state.pool, id).await?;
    let mut list = [SubjectDto::from_record(record)];
    attach_active_assignments(state, &mut list).await?;
    let [enriched] = list;
    Ok(enriched)
}

pub(crate) async fn create(
    pool: &PgPool,
    input: CreateSubjectInput,
) -> Result<SubjectRecordDto, AppError> {
    let validated = input.validate()?;
    if repo::has_duplicate_name(pool, &validated.name, None).await? {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Nama mata pelajaran sudah digunakan",
        ));
    }
    if let Some(ref code) = validated.code
        && repo::has_duplicate_code(pool, code, None).await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Kode mata pelajaran sudah digunakan",
        ));
    }
    repo::insert(pool, &validated).await
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateSubjectInput,
) -> Result<SubjectRecordDto, AppError> {
    let validated = input.validate()?;
    let current = repo::find_record_by_id(pool, id).await?;
    if let Some(ref name) = validated.name
        && name != &current.name
        && repo::has_duplicate_name(pool, name, Some(id)).await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Nama mata pelajaran sudah digunakan",
        ));
    }
    if let PatchField::Set(ref code) = validated.code
        && current.code.as_deref() != Some(code.as_str())
        && repo::has_duplicate_code(pool, code, Some(id)).await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Kode mata pelajaran sudah digunakan",
        ));
    }
    repo::update(pool, id, &validated).await
}

pub(crate) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    repo::soft_delete(pool, id).await
}
