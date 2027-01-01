use service_kit::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub(crate) async fn copy_grade_curricula_tx(
    tx: &mut Transaction<'_, Postgres>,
    source: Uuid,
    target: Uuid,
) -> Result<(i64, i64), AppError> {
    Ok(sqlx::query_as(
        "WITH originals AS (
        SELECT a.grade_id,dst.id AS curriculum_id FROM grade_academic_years a
        JOIN grades g ON g.id=a.grade_id JOIN curricula src ON src.id=a.curriculum_id
        JOIN curricula dst ON lower(dst.name)=lower(src.name) AND dst.academic_year_id=$2
        WHERE a.academic_year_id=$1 AND src.academic_year_id=$1 AND g.deleted_at IS NULL
            AND src.deleted_at IS NULL AND dst.deleted_at IS NULL FOR SHARE
    ), added AS (
        INSERT INTO grade_academic_years (grade_id,academic_year_id,curriculum_id)
        SELECT grade_id,$2,curriculum_id FROM originals ORDER BY grade_id
        ON CONFLICT (grade_id,academic_year_id) DO NOTHING RETURNING id
    ) SELECT count(*),(SELECT count(*) FROM originals)-count(*) FROM added",
    )
    .bind(source)
    .bind(target)
    .fetch_one(&mut **tx)
    .await?)
}
