use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::cases::domain::{
    CaseCategory, CaseSource, CaseStatus, UpdateCaseInput, format_case_number,
    resolve_closed_on_patch,
};
use crate::modules::cases::repo::incidents::validate_and_sync_incidents_in_tx;
use crate::modules::cases::repo::queries::find_by_id;
use crate::modules::cases::repo::{CaseRecord, NewCase};

#[derive(FromRow)]
struct CurrentCaseState {
    status: String,
    closed_on: Option<jiff_sqlx::Date>,
}

async fn allocate_case_number_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    year: i32,
) -> Result<String, AppError> {
    let seq: i32 = sqlx::query_scalar(
        "INSERT INTO counseling_sequence_counters (scope, year, last_number)
         VALUES ('CASE', $1, 1)
         ON CONFLICT (scope, year) DO UPDATE
         SET last_number = counseling_sequence_counters.last_number + 1
         RETURNING last_number",
    )
    .bind(year)
    .fetch_one(&mut **tx)
    .await?;
    Ok(format_case_number(year, seq))
}

pub(in crate::modules::cases) async fn insert_case(
    pool: &PgPool,
    row: &NewCase<'_>,
    incident_ids: &[Uuid],
) -> Result<CaseRecord, AppError> {
    let mut tx = pool.begin().await?;
    let case_number = allocate_case_number_in_tx(&mut tx, i32::from(row.opened_on.year())).await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO counseling_cases
            (case_number, student_id, student_user_id, student_nis_snapshot, student_name_snapshot,
             classroom_id, classroom_name_snapshot, semester_id, category, source, title, summary,
             status, assigned_counselor_user_id, opened_on, closed_on, created_by_user_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17)
         RETURNING id",
    )
    .bind(&case_number)
    .bind(row.student_id)
    .bind(row.student_user_id)
    .bind(row.student_nis_snapshot)
    .bind(row.student_name_snapshot)
    .bind(row.classroom_id)
    .bind(row.classroom_name_snapshot)
    .bind(row.semester_id)
    .bind(row.category.as_db())
    .bind(row.source.as_db())
    .bind(row.title)
    .bind(row.summary)
    .bind(row.status.as_db())
    .bind(row.assigned_counselor_user_id)
    .bind(jiff_sqlx::Date::from(row.opened_on))
    .bind((row.closed_on).map(jiff_sqlx::Date::from))
    .bind(row.created_by_user_id)
    .fetch_one(&mut *tx)
    .await?;
    validate_and_sync_incidents_in_tx(&mut tx, id, row.student_id, incident_ids).await?;
    tx.commit().await?;
    find_by_id(pool, id).await
}

pub(in crate::modules::cases) async fn update_case(
    pool: &PgPool,
    id: Uuid,
    actor_uuid: Uuid,
    input: &UpdateCaseInput,
    today: Date,
) -> Result<CaseRecord, AppError> {
    let mut tx = pool.begin().await?;
    let current: Option<CurrentCaseState> = sqlx::query_as(
        "SELECT status, closed_on FROM counseling_cases WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let current = current.ok_or_else(|| AppError::not_found("Kasus konseling tidak ditemukan"))?;
    let current_status = CaseStatus::from_db(&current.status)?;
    let closed_patch = resolve_closed_on_patch(
        current_status,
        current.closed_on.map(jiff_sqlx::Date::to_jiff),
        input.status,
        input.closed_on.clone(),
        today,
    );

    sqlx::query(
        "UPDATE counseling_cases
         SET category = COALESCE($2, category),
             source = COALESCE($3, source),
             title = COALESCE($4, title),
             summary = CASE WHEN $5 THEN $6 ELSE summary END,
             status = COALESCE($7, status),
             assigned_counselor_user_id = CASE WHEN $8 THEN $9 ELSE assigned_counselor_user_id END,
             opened_on = COALESCE($10, opened_on),
             closed_on = CASE WHEN $11 THEN $12 ELSE closed_on END,
             updated_by_user_id = $13,
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(input.category.map(CaseCategory::as_db))
    .bind(input.source.map(CaseSource::as_db))
    .bind(&input.title)
    .bind(input.summary.is_changed())
    .bind(input.summary.value())
    .bind(input.status.map(CaseStatus::as_db))
    .bind(input.assigned_counselor_user_id.is_changed())
    .bind(input.assigned_counselor_user_id.value().copied())
    .bind((input.opened_on).map(jiff_sqlx::Date::from))
    .bind(closed_patch.is_changed())
    .bind((closed_patch.value().copied()).map(jiff_sqlx::Date::from))
    .bind(actor_uuid)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    find_by_id(pool, id).await
}

pub(in crate::modules::cases) async fn soft_delete_case(
    pool: &PgPool,
    id: Uuid,
    actor_uuid: Uuid,
) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE counseling_cases
         SET deleted_at = now(), updated_by_user_id = $2, updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(actor_uuid)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("Kasus konseling tidak ditemukan"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use jiff::civil::Date;

    use super::*;
    use crate::modules::cases::domain::CreateCaseInput;
    use crate::modules::cases::repo::incidents::sync_incidents;
    use crate::modules::cases::repo::queries::list_linked_incidents;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn build_input(student_id: Uuid, year: i32, idx: usize) -> CreateCaseInput {
        CreateCaseInput {
            student_id,
            semester_id: None,
            category: CaseCategory::Personal,
            source: CaseSource::CounselorInitiative,
            title: format!("Kasus #{idx}"),
            summary: None,
            status: Some(CaseStatus::Open),
            assigned_counselor_user_id: None,
            opened_on: Date::new(i16::try_from(year).unwrap_or(2026), 8, 12).ok(),
            closed_on: None,
            incident_ids: None,
        }
    }

    async fn insert_test_incident(pool: &PgPool, student_id: Uuid) -> Result<Uuid, sqlx::Error> {
        let user_id = Uuid::new_v4();
        sqlx::query_scalar(
            "INSERT INTO student_incidents
                (kind, student_id, student_user_id, student_name_snapshot, occurred_on,
                 severity, points, summary, reported_by_user_id, recorded_by_user_id)
             VALUES ('VIOLATION', $1, $2, 'Santri Uji', '2026-08-10', 'LIGHT', 5, 'Terlambat', $2, $2)
             RETURNING id",
        )
        .bind(student_id)
        .bind(user_id)
        .fetch_one(pool)
        .await
    }

    async fn insert_for_year(
        pool: &PgPool,
        student_id: Uuid,
        year: i32,
        idx: usize,
    ) -> Result<CaseRecord, AppError> {
        let input = build_input(student_id, year, idx);
        let opened = Date::new(i16::try_from(year).unwrap_or(2026), 8, 12)
            .unwrap_or_else(|_| jiff::civil::date(2026, 8, 12));
        let row = NewCase::from_input(
            &input,
            Uuid::new_v4(),
            Some("2026001"),
            "Santri Uji",
            None,
            None,
            None,
            opened,
            None,
            student_id,
        );
        insert_case(pool, &row, &[]).await
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn concurrent_case_creation_allocates_unique_sequential_case_numbers(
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
            .map(|c| c.case_number)
            .collect();
        numbers.sort();
        assert_eq!(
            numbers,
            vec![
                "BK-2026-0001",
                "BK-2026-0002",
                "BK-2026-0003",
                "BK-2026-0004",
                "BK-2026-0005",
            ]
        );
        let created_2027 = insert_for_year(&pool, student_id, 2027, 0).await?;
        assert_eq!(created_2027.case_number, "BK-2027-0001");
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn sync_incidents_rejects_other_student_or_deleted_and_replaces_valid_links(
        pool: PgPool,
    ) -> TestResult {
        let student_a = Uuid::new_v4();
        let inc_a1 = insert_test_incident(&pool, student_a).await?;
        let inc_a2 = insert_test_incident(&pool, student_a).await?;
        let inc_b = insert_test_incident(&pool, Uuid::new_v4()).await?;
        let inc_deleted = insert_test_incident(&pool, student_a).await?;
        sqlx::query("UPDATE student_incidents SET deleted_at = now() WHERE id = $1")
            .bind(inc_deleted)
            .execute(&pool)
            .await?;

        let input = build_input(student_a, 2026, 1);
        let opened = jiff::civil::date(2026, 8, 12);
        let row = NewCase::from_input(
            &input,
            Uuid::new_v4(),
            None,
            "Santri A",
            None,
            None,
            None,
            opened,
            None,
            student_a,
        );
        let created = insert_case(&pool, &row, &[inc_a1]).await?;
        assert_eq!(created.incident_count, 1);
        assert_eq!(
            sync_incidents(&pool, created.id, &[inc_a1, inc_b])
                .await
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        assert_eq!(
            sync_incidents(&pool, created.id, &[inc_deleted])
                .await
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );
        let synced = sync_incidents(&pool, created.id, &[inc_a2, inc_a2]).await?;
        assert_eq!(synced.incident_count, 1);
        let linked = list_linked_incidents(&pool, created.id).await?;
        assert_eq!(linked.len(), 1);
        assert_eq!(linked[0].id, inc_a2);
        Ok(())
    }
}
