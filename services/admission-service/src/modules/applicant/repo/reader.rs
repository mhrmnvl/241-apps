use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::reader_queries::{
    load_achievements, load_documents, load_parents, load_payment_by_app, load_scholarships,
    load_wave,
};
use super::row_app::{APP_SELECT_COLS, AppDbRow, build_detail_base};
use crate::clients::reference_lookup::ReferenceLookupPort;
use crate::modules::applicant::domain::dto_detail::ApplicationDetailDto;
use crate::modules::applicant::domain::dto_parts::NamedRefDto;
use crate::modules::waves::dto::AcademicYearRefDto;

async fn attach_refs(
    detail: &mut ApplicationDetailDto,
    lookup: &dyn ReferenceLookupPort,
) -> Result<(), AppError> {
    let ay_ids: Vec<Uuid> = detail.wave.iter().map(|w| w.academic_year_id).collect();
    let occ_ids: Vec<Uuid> = detail
        .parents
        .iter()
        .filter_map(|p| p.occupation_id)
        .collect();
    let edu_ids: Vec<Uuid> = detail
        .parents
        .iter()
        .filter_map(|p| p.education_id)
        .collect();
    let (years, occs, edus) = tokio::try_join!(
        lookup.list_academic_years(&ay_ids),
        lookup.list_occupations(&occ_ids),
        lookup.list_educations(&edu_ids)
    )?;
    if let Some(wave) = detail.wave.as_mut() {
        wave.academic_year = years
            .into_iter()
            .find(|y| y.id == wave.academic_year_id)
            .map(|y| AcademicYearRefDto {
                id: y.id,
                name: y.name,
            });
    }
    let occ_map: HashMap<Uuid, String> = occs.into_iter().map(|r| (r.id, r.name)).collect();
    let edu_map: HashMap<Uuid, String> = edus.into_iter().map(|r| (r.id, r.name)).collect();
    for parent in &mut detail.parents {
        parent.occupation = parent.occupation_id.and_then(|id| {
            occ_map.get(&id).map(|name| NamedRefDto {
                id,
                name: name.clone(),
            })
        });
        parent.education = parent.education_id.and_then(|id| {
            edu_map.get(&id).map(|name| NamedRefDto {
                id,
                name: name.clone(),
            })
        });
    }
    Ok(())
}

async fn hydrate_detail(
    mut conn: sqlx::pool::PoolConnection<sqlx::Postgres>,
    lookup: &dyn ReferenceLookupPort,
    row: AppDbRow,
) -> Result<ApplicationDetailDto, AppError> {
    let app_id = row.id;
    let wave_id = row.wave_id;
    let mut detail = build_detail_base(row)?;
    detail.wave = load_wave(&mut *conn, wave_id).await?;
    detail.parents = load_parents(&mut *conn, app_id).await?;
    detail.achievements = load_achievements(&mut *conn, app_id).await?;
    detail.scholarships = load_scholarships(&mut *conn, app_id).await?;
    detail.documents = load_documents(&mut *conn, app_id).await?;
    detail.payment = load_payment_by_app(&mut *conn, app_id).await?;
    drop(conn);
    attach_refs(&mut detail, lookup).await?;
    Ok(detail)
}

pub(crate) async fn find_application_detail_by_user(
    pool: &PgPool,
    lookup: &dyn ReferenceLookupPort,
    user_id: Uuid,
) -> Result<Option<ApplicationDetailDto>, AppError> {
    let mut conn = pool.acquire().await?;
    let sql = format!(
        "SELECT {APP_SELECT_COLS} FROM admission_applications WHERE user_id = $1 AND deleted_at IS NULL"
    );
    let Some(row) = sqlx::query_as::<_, AppDbRow>(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .fetch_optional(&mut *conn)
        .await?
    else {
        return Ok(None);
    };
    let detail = hydrate_detail(conn, lookup, row).await?;
    Ok(Some(detail))
}

pub(crate) async fn find_application_detail_by_id(
    pool: &PgPool,
    lookup: &dyn ReferenceLookupPort,
    application_id: Uuid,
) -> Result<Option<ApplicationDetailDto>, AppError> {
    let mut conn = pool.acquire().await?;
    let sql = format!(
        "SELECT {APP_SELECT_COLS} FROM admission_applications WHERE id = $1 AND deleted_at IS NULL"
    );
    let Some(row) = sqlx::query_as::<_, AppDbRow>(sqlx::AssertSqlSafe(sql))
        .bind(application_id)
        .fetch_optional(&mut *conn)
        .await?
    else {
        return Ok(None);
    };
    let detail = hydrate_detail(conn, lookup, row).await?;
    Ok(Some(detail))
}
