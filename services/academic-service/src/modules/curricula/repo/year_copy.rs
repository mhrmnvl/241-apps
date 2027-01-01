use service_kit::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use super::subjects_batch_repo::create_or_restore_tx;
use crate::modules::curricula::domain::ValidatedCreateCurriculumSubject;

pub(crate) async fn copy_curricula_tx(
    tx: &mut Transaction<'_, Postgres>,
    source: Uuid,
    target: Uuid,
) -> Result<(i64, i64), AppError> {
    let (mut created,mut skipped):(i64,i64)=sqlx::query_as("WITH originals AS (
        SELECT name,is_active FROM curricula WHERE academic_year_id=$1 AND deleted_at IS NULL FOR SHARE
    ), added AS (
        INSERT INTO curricula (academic_year_id,name,is_active)
        SELECT $2,name,is_active FROM originals ORDER BY name
        ON CONFLICT (academic_year_id,lower(name)) WHERE deleted_at IS NULL DO NOTHING RETURNING id
    ) SELECT count(*),(SELECT count(*) FROM originals)-count(*) FROM added")
        .bind(source).bind(target).fetch_one(&mut **tx).await?;
    let subjects:Vec<(Uuid,Uuid,i32,i32)>=sqlx::query_as("SELECT dst.id,s.id,cs.hours_per_week,cs.passing_score
        FROM curricula src JOIN curricula dst ON lower(dst.name)=lower(src.name)
        JOIN curriculum_subjects cs ON cs.curriculum_id=src.id JOIN subjects s ON s.id=cs.subject_id
        WHERE src.academic_year_id=$1 AND dst.academic_year_id=$2
        AND src.deleted_at IS NULL AND dst.deleted_at IS NULL AND cs.deleted_at IS NULL AND s.deleted_at IS NULL
        ORDER BY dst.id,s.id FOR SHARE OF dst,cs,s")
        .bind(source).bind(target).fetch_all(&mut **tx).await?;
    for (curriculum_id, subject_id, hours_per_week, passing_score) in subjects {
        let item = ValidatedCreateCurriculumSubject {
            curriculum_id,
            subject_id,
            hours_per_week,
            passing_score: Some(passing_score),
        };
        if create_or_restore_tx(tx, item, passing_score)
            .await?
            .is_some()
        {
            created += 1;
        } else {
            skipped += 1;
        }
    }
    Ok((created, skipped))
}
