mod assignments;

use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::domain::{LocalRolloverOutput, RolloverCountsDto, SemesterRolloverRef};

#[derive(FromRow)]
struct SemesterRow {
    academic_year_id: Uuid,
    type_id: Uuid,
}

#[derive(FromRow)]
struct SourceSupervisorRow {
    classroom_id: Uuid,
    employee_id: Uuid,
}

pub(crate) async fn find_live_semester(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<SemesterRolloverRef>, AppError> {
    let row: Option<SemesterRow> = sqlx::query_as(
        "SELECT s.academic_year_id, s.type_id
         FROM semesters s
         INNER JOIN academic_years ay ON ay.id = s.academic_year_id
         WHERE s.id = $1 AND s.deleted_at IS NULL AND ay.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|r| SemesterRolloverRef {
        academic_year_id: r.academic_year_id,
        type_id: r.type_id,
    }))
}

async fn fetch_classroom_map_tx(
    tx: &mut Transaction<'_, Postgres>,
    academic_year_id: Uuid,
) -> Result<(HashMap<Uuid, Uuid>, RolloverCountsDto), AppError> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM classrooms
         WHERE academic_year_id = $1 AND deleted_at IS NULL
         ORDER BY id ASC",
    )
    .bind(academic_year_id)
    .fetch_all(&mut **tx)
    .await?;
    let skipped = i64::try_from(ids.len()).unwrap_or(i64::MAX);
    Ok((
        ids.into_iter().map(|id| (id, id)).collect(),
        RolloverCountsDto {
            created: 0,
            skipped,
        },
    ))
}

async fn copy_supervisors_tx(
    tx: &mut Transaction<'_, Postgres>,
    source_semester_id: Uuid,
    target_semester_id: Uuid,
    classroom_map: &HashMap<Uuid, Uuid>,
) -> Result<RolloverCountsDto, AppError> {
    let rows: Vec<SourceSupervisorRow> = sqlx::query_as(
        "SELECT cs.classroom_id, cs.employee_id
         FROM classroom_supervisors cs
         INNER JOIN classrooms c ON c.id = cs.classroom_id
         WHERE cs.semester_id = $1 AND cs.deleted_at IS NULL AND c.deleted_at IS NULL
         ORDER BY cs.id ASC",
    )
    .bind(source_semester_id)
    .fetch_all(&mut **tx)
    .await?;
    let mut counts = RolloverCountsDto::default();
    for row in rows {
        let Some(&new_classroom_id) = classroom_map.get(&row.classroom_id) else {
            continue;
        };
        let res = sqlx::query(
            "INSERT INTO classroom_supervisors (classroom_id, employee_id, semester_id)
             VALUES ($1, $2, $3)
             ON CONFLICT (classroom_id, semester_id) WHERE deleted_at IS NULL DO NOTHING",
        )
        .bind(new_classroom_id)
        .bind(row.employee_id)
        .bind(target_semester_id)
        .execute(&mut **tx)
        .await?;
        counts.record(res.rows_affected() > 0);
    }
    Ok(counts)
}

pub(crate) async fn execute_local_rollover_tx(
    pool: &PgPool,
    academic_year_id: Uuid,
    source_semester_id: Uuid,
    target_semester_id: Uuid,
) -> Result<LocalRolloverOutput, AppError> {
    let mut tx = pool.begin().await?;
    let lock_key = format!("semester-rollover:{target_semester_id}");
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&lock_key)
        .execute(&mut *tx)
        .await?;
    let (classroom_id_map, classrooms) = fetch_classroom_map_tx(&mut tx, academic_year_id).await?;
    let supervisors = copy_supervisors_tx(
        &mut tx,
        source_semester_id,
        target_semester_id,
        &classroom_id_map,
    )
    .await?;
    let (teaching_assignments, schedules) = assignments::copy_assignments_and_schedules_tx(
        &mut tx,
        source_semester_id,
        target_semester_id,
        &classroom_id_map,
    )
    .await?;
    tx.commit().await?;
    Ok(LocalRolloverOutput {
        classroom_id_map,
        classrooms,
        supervisors,
        teaching_assignments,
        schedules,
    })
}
