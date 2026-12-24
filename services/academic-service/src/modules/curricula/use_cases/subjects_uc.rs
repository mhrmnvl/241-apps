use platform_core::error::AppError;
use platform_core::ids::dedup_uuids;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::curricula::domain::{
    BulkCreateCurriculumSubjectsInput, BulkCreateCurriculumSubjectsResultDto,
    CreateCurriculumSubjectInput, CurriculumSubjectDto, PagedCurriculumSubjects,
    UpdateCurriculumSubjectInput, ValidatedCreateCurriculumSubject,
};
use crate::modules::curricula::repo::{subjects_batch_repo, subjects_commands, subjects_queries};

pub(crate) async fn list_paged(
    pool: &PgPool,
    curriculum_id: Option<Uuid>,
    subject_id: Option<Uuid>,
    page: NormalizedPagination,
) -> Result<PagedCurriculumSubjects, AppError> {
    let (items, total) =
        subjects_queries::list_paged(pool, curriculum_id, subject_id, page).await?;
    Ok(PagedCurriculumSubjects { items, total })
}

pub(crate) async fn get_by_id(pool: &PgPool, id: Uuid) -> Result<CurriculumSubjectDto, AppError> {
    subjects_queries::find_by_id(pool, id).await
}

async fn create_all(
    pool: &PgPool,
    items: &[ValidatedCreateCurriculumSubject],
) -> Result<Vec<Option<Uuid>>, AppError> {
    let curriculum_ids = dedup_uuids(items.iter().map(|item| item.curriculum_id));
    let subject_ids = dedup_uuids(items.iter().map(|item| item.subject_id));
    let (live_curricula, live_subjects) = tokio::try_join!(
        subjects_batch_repo::count_live_curricula(pool, &curriculum_ids),
        subjects_batch_repo::count_live_subjects(pool, &subject_ids),
    )?;
    if usize::try_from(live_curricula) != Ok(curriculum_ids.len()) {
        return Err(AppError::not_found("CURRICULUM_NOT_FOUND"));
    }
    if usize::try_from(live_subjects) != Ok(subject_ids.len()) {
        return Err(AppError::not_found("SUBJECT_NOT_FOUND"));
    }
    subjects_batch_repo::create_many(pool, items).await
}

pub(crate) async fn create(
    pool: &PgPool,
    input: CreateCurriculumSubjectInput,
) -> Result<CurriculumSubjectDto, AppError> {
    let created = create_all(pool, &[input.validate()?]).await?;
    let id = created
        .into_iter()
        .flatten()
        .next()
        .ok_or_else(|| AppError::conflict("DUPLICATE_CURRICULUM_SUBJECT"))?;
    subjects_queries::find_by_id(pool, id).await
}

pub(crate) async fn bulk_create(
    pool: &PgPool,
    input: BulkCreateCurriculumSubjectsInput,
) -> Result<BulkCreateCurriculumSubjectsResultDto, AppError> {
    let mut result = BulkCreateCurriculumSubjectsResultDto {
        created: 0,
        skipped: 0,
    };
    for id in create_all(pool, &input.validate()?).await? {
        if id.is_some() {
            result.created += 1;
        } else {
            result.skipped += 1;
        }
    }
    Ok(result)
}

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: UpdateCurriculumSubjectInput,
) -> Result<CurriculumSubjectDto, AppError> {
    let validated = input.validate()?;
    let current = subjects_queries::find_by_id(pool, id).await?;
    if let Some(cur_id) = validated.curriculum_id
        && cur_id != current.curriculum_id
        && !subjects_queries::curriculum_exists(pool, cur_id).await?
    {
        return Err(AppError::not_found("CURRICULUM_NOT_FOUND"));
    }
    if let Some(sub_id) = validated.subject_id
        && sub_id != current.subject_id
        && !subjects_queries::subject_exists(pool, sub_id).await?
    {
        return Err(AppError::not_found("SUBJECT_NOT_FOUND"));
    }
    let effective_cur_id = validated.curriculum_id.unwrap_or(current.curriculum_id);
    let effective_sub_id = validated.subject_id.unwrap_or(current.subject_id);
    if subjects_queries::has_active_duplicate(pool, effective_cur_id, effective_sub_id, Some(id))
        .await?
    {
        return Err(AppError::conflict("DUPLICATE_CURRICULUM_SUBJECT"));
    }
    subjects_commands::update(pool, id, validated).await
}

pub(crate) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    subjects_commands::soft_delete(pool, id).await
}
