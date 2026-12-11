use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::gate_passes::domain::{
    GatePassDirection, GatePassReasonCategory, GatePassStatus, UpdateGatePassInput,
    format_gate_pass_number, resolve_gate_pass_patch,
};
use crate::modules::gate_passes::repo::queries::find_by_id;
use crate::modules::gate_passes::repo::{GatePassRecord, NewGatePass};

#[derive(FromRow)]
struct CurrentGatePassState {
    direction: String,
    status: String,
    actual_return_time: Option<String>,
}

async fn allocate_gate_pass_number_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    year: i32,
) -> Result<String, AppError> {
    let seq: i32 = sqlx::query_scalar(
        "INSERT INTO counseling_sequence_counters (scope, year, last_number)
         VALUES ('GATE_PASS', $1, 1)
         ON CONFLICT (scope, year) DO UPDATE
         SET last_number = counseling_sequence_counters.last_number + 1
         RETURNING last_number",
    )
    .bind(year)
    .fetch_one(&mut **tx)
    .await?;
    Ok(format_gate_pass_number(year, seq))
}

pub(in crate::modules::gate_passes) async fn insert_gate_pass(
    pool: &PgPool,
    row: &NewGatePass<'_>,
) -> Result<GatePassRecord, AppError> {
    let mut tx = pool.begin().await?;
    let pass_number =
        allocate_gate_pass_number_in_tx(&mut tx, i32::from(row.pass_date.year())).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO student_gate_passes
            (pass_number, student_id, student_user_id, student_nis_snapshot, student_name_snapshot,
             classroom_id, classroom_name_snapshot, semester_id, pass_date, direction,
             reason_category, reason, departure_time, expected_return_time,
             pickup_person_name, pickup_person_relation, status, approved_by_user_id, notes)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19)
         RETURNING id",
    )
    .bind(&pass_number)
    .bind(row.student_id)
    .bind(row.student_user_id)
    .bind(row.student_nis_snapshot)
    .bind(row.student_name_snapshot)
    .bind(row.classroom_id)
    .bind(row.classroom_name_snapshot)
    .bind(row.semester_id)
    .bind(jiff_sqlx::Date::from(row.pass_date))
    .bind(row.direction.as_db())
    .bind(row.reason_category.as_db())
    .bind(row.reason)
    .bind(row.departure_time)
    .bind(row.expected_return_time)
    .bind(row.pickup_person_name)
    .bind(row.pickup_person_relation)
    .bind(row.status.as_db())
    .bind(row.approved_by_user_id)
    .bind(row.notes)
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;
    find_by_id(pool, id).await
}

async fn apply_gate_pass_update(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    input: &UpdateGatePassInput,
    next_dir: GatePassDirection,
    next_status: GatePassStatus,
) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE student_gate_passes
         SET pass_date = COALESCE($2, pass_date),
             direction = $3,
             reason_category = COALESCE($4, reason_category),
             reason = COALESCE($5, reason),
             departure_time = COALESCE($6, departure_time),
             expected_return_time = CASE WHEN $7 THEN $8 ELSE expected_return_time END,
             actual_return_time = CASE WHEN $9 THEN $10 ELSE actual_return_time END,
             pickup_person_name = CASE WHEN $11 THEN $12 ELSE pickup_person_name END,
             pickup_person_relation = CASE WHEN $13 THEN $14 ELSE pickup_person_relation END,
             status = $15,
             notes = CASE WHEN $16 THEN $17 ELSE notes END,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind((input.pass_date).map(jiff_sqlx::Date::from))
    .bind(next_dir.as_db())
    .bind(input.reason_category.map(GatePassReasonCategory::as_db))
    .bind(&input.reason)
    .bind(&input.departure_time)
    .bind(input.expected_return_time.is_changed())
    .bind(input.expected_return_time.value())
    .bind(input.actual_return_time.is_changed())
    .bind(input.actual_return_time.value())
    .bind(input.pickup_person_name.is_changed())
    .bind(input.pickup_person_name.value())
    .bind(input.pickup_person_relation.is_changed())
    .bind(input.pickup_person_relation.value())
    .bind(next_status.as_db())
    .bind(input.notes.is_changed())
    .bind(input.notes.value())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(in crate::modules::gate_passes) async fn update_gate_pass(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateGatePassInput,
) -> Result<GatePassRecord, AppError> {
    let mut tx = pool.begin().await?;
    let current: Option<CurrentGatePassState> = sqlx::query_as(
        "SELECT direction, status, actual_return_time
         FROM student_gate_passes
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let current =
        current.ok_or_else(|| AppError::not_found("Catatan izin keluar tidak ditemukan"))?;
    let (next_dir, next_status) = resolve_gate_pass_patch(
        GatePassDirection::from_db(&current.direction)?,
        GatePassStatus::from_db(&current.status)?,
        current.actual_return_time.as_deref(),
        input,
    )?;
    apply_gate_pass_update(&mut tx, id, input, next_dir, next_status).await?;
    tx.commit().await?;
    find_by_id(pool, id).await
}

pub(in crate::modules::gate_passes) async fn soft_delete_gate_pass(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE student_gate_passes
         SET deleted_at = now(), updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("Catatan izin keluar tidak ditemukan"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;

    use super::*;
    use crate::modules::gate_passes::domain::{
        GatePassDirection, GatePassReasonCategory, GatePassStatus,
    };

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn insert_for_year(
        pool: &PgPool,
        student_id: Uuid,
        year: i32,
        idx: usize,
    ) -> Result<GatePassRecord, AppError> {
        let date = Date::new(i16::try_from(year).unwrap_or(2026), 8, 12)
            .unwrap_or_else(|_| jiff::civil::date(2026, 8, 12));
        let reason = format!("Keperluan #{idx}");
        let row = NewGatePass {
            student_id,
            student_user_id: Uuid::new_v4(),
            student_nis_snapshot: Some("2026001"),
            student_name_snapshot: "Ahmad Fauzi",
            classroom_id: None,
            classroom_name_snapshot: None,
            semester_id: None,
            pass_date: date,
            direction: GatePassDirection::ExitReturn,
            reason_category: GatePassReasonCategory::Other,
            reason: &reason,
            departure_time: "09:00",
            expected_return_time: Some("11:00"),
            pickup_person_name: None,
            pickup_person_relation: None,
            status: GatePassStatus::Out,
            approved_by_user_id: Uuid::new_v4(),
            notes: None,
        };
        insert_gate_pass(pool, &row).await
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_gate_pass_creation_assigns_unique_sequential_numbers(
        pool: PgPool,
    ) -> TestResult {
        let student_id = Uuid::new_v4();
        let (r0, r1, r2, r3, r4) = tokio::join!(
            insert_for_year(&pool, student_id, 2026, 0),
            insert_for_year(&pool, student_id, 2026, 1),
            insert_for_year(&pool, student_id, 2026, 2),
            insert_for_year(&pool, student_id, 2026, 3),
            insert_for_year(&pool, student_id, 2026, 4),
        );
        let mut numbers: Vec<String> = vec![r0?, r1?, r2?, r3?, r4?]
            .into_iter()
            .map(|gp| gp.pass_number)
            .collect();
        numbers.sort();
        assert_eq!(
            numbers,
            vec![
                "IZ-2026-0001",
                "IZ-2026-0002",
                "IZ-2026-0003",
                "IZ-2026-0004",
                "IZ-2026-0005",
            ]
        );
        let created_2027 = insert_for_year(&pool, student_id, 2027, 0).await?;
        assert_eq!(created_2027.pass_number, "IZ-2027-0001");
        Ok(())
    }
}
