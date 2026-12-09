use std::collections::HashSet;

use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::curricula::domain::{
    BulkCreateCurriculumSubjectsInput, BulkCreateCurriculumSubjectsResultDto,
    CreateCurriculumSubjectInput, CurriculumSubjectDto, PagedCurriculumSubjects,
    UpdateCurriculumSubjectInput,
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

pub(crate) async fn create(
    pool: &PgPool,
    input: CreateCurriculumSubjectInput,
) -> Result<CurriculumSubjectDto, AppError> {
    let validated = input.validate()?;
    let (cur_ok, sub_ok) = tokio::try_join!(
        subjects_queries::curriculum_exists(pool, validated.curriculum_id),
        subjects_queries::subject_exists(pool, validated.subject_id),
    )?;
    if !cur_ok {
        return Err(AppError::not_found("Kurikulum tidak ditemukan"));
    }
    if !sub_ok {
        return Err(AppError::not_found("Mata pelajaran tidak ditemukan"));
    }
    if subjects_queries::has_active_duplicate(
        pool,
        validated.curriculum_id,
        validated.subject_id,
        None,
    )
    .await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Mata pelajaran sudah terdaftar pada kurikulum ini",
        ));
    }
    if let Some(soft_id) =
        subjects_queries::find_soft_deleted_id(pool, validated.curriculum_id, validated.subject_id)
            .await?
    {
        return subjects_commands::restore(
            pool,
            soft_id,
            validated.hours_per_week,
            validated.passing_score,
        )
        .await;
    }
    subjects_commands::insert(pool, validated).await
}

pub(crate) async fn bulk_create(
    pool: &PgPool,
    input: BulkCreateCurriculumSubjectsInput,
) -> Result<BulkCreateCurriculumSubjectsResultDto, AppError> {
    let validated = input.validate()?;
    let curriculum_ids: Vec<Uuid> = validated
        .iter()
        .map(|item| item.curriculum_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let subject_ids: Vec<Uuid> = validated
        .iter()
        .map(|item| item.subject_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let (live_curricula, live_subjects) = tokio::try_join!(
        subjects_batch_repo::count_live_curricula(pool, &curriculum_ids),
        subjects_batch_repo::count_live_subjects(pool, &subject_ids),
    )?;
    if live_curricula != i64::try_from(curriculum_ids.len()).unwrap_or(i64::MAX) {
        return Err(AppError::not_found("Kurikulum tidak ditemukan"));
    }
    if live_subjects != i64::try_from(subject_ids.len()).unwrap_or(i64::MAX) {
        return Err(AppError::not_found("Mata pelajaran tidak ditemukan"));
    }
    subjects_batch_repo::bulk_create_tx(pool, &validated).await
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
        return Err(AppError::not_found("Kurikulum tidak ditemukan"));
    }
    if let Some(sub_id) = validated.subject_id
        && sub_id != current.subject_id
        && !subjects_queries::subject_exists(pool, sub_id).await?
    {
        return Err(AppError::not_found("Mata pelajaran tidak ditemukan"));
    }
    let effective_cur_id = validated.curriculum_id.unwrap_or(current.curriculum_id);
    let effective_sub_id = validated.subject_id.unwrap_or(current.subject_id);
    if subjects_queries::has_active_duplicate(pool, effective_cur_id, effective_sub_id, Some(id))
        .await?
    {
        return Err(AppError::conflict(
            "DUPLICATE_RECORD",
            "Mata pelajaran sudah terdaftar pada kurikulum ini",
        ));
    }
    subjects_commands::update(pool, id, validated).await
}

pub(crate) async fn delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    subjects_commands::soft_delete(pool, id).await
}
