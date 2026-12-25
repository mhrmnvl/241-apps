use platform_core::error::AppError;
use platform_core::patch::PatchField;
use sqlx::{PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

use super::items::{AssessmentItemRow, ITEM_COLS, claim_item_name_tx, find_item_by_id};
use crate::modules::assessment::domain::{ValidatedCreateItem, ValidatedUpdateItem};

pub(crate) async fn create_item(
    pool: &PgPool,
    input: &ValidatedCreateItem,
) -> Result<AssessmentItemRow, AppError> {
    let sql = format!(
        "INSERT INTO assessment_items \
         (teaching_assignment_id, name, type, weight, max_score, material, kktp, assessment_date) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         RETURNING {ITEM_COLS}"
    );
    let mut tx = pool.begin().await?;
    claim_item_name_tx(&mut tx, input.teaching_assignment_id, &input.name, None).await?;
    let row = sqlx::query_as::<_, AssessmentItemRow>(sqlx::AssertSqlSafe(sql))
        .bind(input.teaching_assignment_id)
        .bind(&input.name)
        .bind(input.assessment_type.as_str())
        .bind(input.weight)
        .bind(input.max_score)
        .bind(&input.material)
        .bind(input.kktp)
        .bind(input.assessment_date.map(jiff_sqlx::Date::from))
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(row)
}

pub(crate) async fn update_item(
    pool: &PgPool,
    teaching_assignment_id: Uuid,
    id: Uuid,
    patch: &ValidatedUpdateItem,
) -> Result<Option<AssessmentItemRow>, AppError> {
    let mut qb = QueryBuilder::<Postgres>::new("UPDATE assessment_items SET ");
    let mut changed = false;
    {
        let mut sep = qb.separated(", ");
        if let Some(ref name) = patch.name {
            sep.push("name = ").push_bind_unseparated(name);
            changed = true;
        }
        if let Some(kind) = patch.assessment_type {
            sep.push("type = ").push_bind_unseparated(kind.as_str());
            changed = true;
        }
        if let Some(weight) = patch.weight {
            sep.push("weight = ").push_bind_unseparated(weight);
            changed = true;
        }
        if let Some(max_score) = patch.max_score {
            sep.push("max_score = ").push_bind_unseparated(max_score);
            changed = true;
        }
        changed |= push_patch_fields(&mut sep, patch);
    }
    if !changed {
        return find_item_by_id(pool, id).await;
    }
    qb.push(" WHERE id = ")
        .push_bind(id)
        .push(" AND deleted_at IS NULL RETURNING ")
        .push(ITEM_COLS);
    let mut tx = pool.begin().await?;
    if let Some(ref name) = patch.name {
        claim_item_name_tx(&mut tx, teaching_assignment_id, name, Some(id)).await?;
    }
    let row = qb
        .build_query_as::<AssessmentItemRow>()
        .fetch_optional(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(row)
}

fn push_patch_fields(
    sep: &mut sqlx::query_builder::Separated<'_, Postgres, &'static str>,
    patch: &ValidatedUpdateItem,
) -> bool {
    let mut changed = false;
    match &patch.material {
        PatchField::Unchanged => {}
        PatchField::Clear => {
            sep.push("material = NULL");
            changed = true;
        }
        PatchField::Set(val) => {
            sep.push("material = ").push_bind_unseparated(val);
            changed = true;
        }
    }
    match patch.kktp {
        PatchField::Unchanged => {}
        PatchField::Clear => {
            sep.push("kktp = NULL");
            changed = true;
        }
        PatchField::Set(val) => {
            sep.push("kktp = ").push_bind_unseparated(val);
            changed = true;
        }
    }
    match patch.assessment_date {
        PatchField::Unchanged => {}
        PatchField::Clear => {
            sep.push("assessment_date = NULL");
            changed = true;
        }
        PatchField::Set(val) => {
            sep.push("assessment_date = ")
                .push_bind_unseparated(jiff_sqlx::Date::from(val));
            changed = true;
        }
    }
    changed
}

pub(crate) async fn soft_delete_item(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let result = sqlx::query(
        "UPDATE assessment_items SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}
