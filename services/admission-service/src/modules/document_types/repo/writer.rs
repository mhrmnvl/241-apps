use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::reader::find_by_id;
use crate::modules::document_types::domain::DocumentTypeRow;
use crate::shared::enums::AdmissionDocumentRequirement;

pub(in crate::modules::document_types) async fn create_document_type(
    pool: &PgPool,
    code: &str,
    name: &str,
    requirement: AdmissionDocumentRequirement,
    late_due_months: Option<i32>,
    sort_order: i32,
    is_active: bool,
) -> Result<DocumentTypeRow, AppError> {
    let id = Uuid::new_v4();
    let is_required = requirement == AdmissionDocumentRequirement::Required;
    let res = sqlx::query(
        "INSERT INTO admission_document_types \
            (id, code, name, is_required, requirement, late_due_months, sort_order, is_active) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(id)
    .bind(code)
    .bind(name)
    .bind(is_required)
    .bind(requirement.as_str())
    .bind(late_due_months)
    .bind(sort_order)
    .bind(is_active)
    .execute(pool)
    .await;

    if let Err(sqlx::Error::Database(ref db_err)) = res
        && db_err.code().as_deref() == Some("23505")
    {
        return Err(AppError::conflict(
            "DUPLICATE_DOCUMENT_TYPE",
            "Nama jenis berkas sudah ada",
        ));
    }
    res?;
    find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::internal("created document type missing"))
}

pub(in crate::modules::document_types) async fn update_document_type(
    pool: &PgPool,
    id: Uuid,
    name: &str,
    requirement: AdmissionDocumentRequirement,
    late_due_months: Option<i32>,
    is_active: bool,
) -> Result<DocumentTypeRow, AppError> {
    let is_required = requirement == AdmissionDocumentRequirement::Required;
    sqlx::query(
        "UPDATE admission_document_types \
         SET name = $2, is_required = $3, requirement = $4, late_due_months = $5, is_active = $6 \
         WHERE id = $1",
    )
    .bind(id)
    .bind(name)
    .bind(is_required)
    .bind(requirement.as_str())
    .bind(late_due_months)
    .bind(is_active)
    .execute(pool)
    .await?;

    find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("Jenis berkas tidak ditemukan"))
}

pub(in crate::modules::document_types) async fn reorder_document_types(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<(), AppError> {
    let orders: Vec<i32> = (1..=i32::try_from(ids.len()).unwrap_or(i32::MAX)).collect();
    let mut tx = pool.begin().await?;
    sqlx::query(
        "UPDATE admission_document_types AS dt \
         SET sort_order = v.ord \
         FROM UNNEST($1::uuid[], $2::int4[]) AS v(id, ord) \
         WHERE dt.id = v.id",
    )
    .bind(ids)
    .bind(&orders)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

pub(in crate::modules::document_types) async fn delete_document_type(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    let res = sqlx::query("DELETE FROM admission_document_types WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await;
    match res {
        Ok(done) if done.rows_affected() == 0 => {
            Err(AppError::not_found("Jenis berkas tidak ditemukan"))
        }
        Ok(_) => Ok(()),
        Err(sqlx::Error::Database(ref db_err)) if db_err.code().as_deref() == Some("23503") => {
            Err(AppError::conflict(
                "DOCUMENT_TYPE_IN_USE",
                "Jenis berkas sudah dipakai, nonaktifkan saja",
            ))
        }
        Err(err) => Err(AppError::from(err)),
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::modules::document_types::repo::reader::find_all;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn reorders_and_blocks_deleting_referenced_document_type(pool: PgPool) -> TestResult {
        let all = find_all(&pool).await?;
        assert_eq!(all.len(), 7);
        let reversed: Vec<Uuid> = all.iter().rev().map(|r| r.id).collect();
        reorder_document_types(&pool, &reversed).await?;
        let after = find_all(&pool).await?;
        assert_eq!(after[0].id, reversed[0]);
        assert_eq!(after[0].sort_order, 1);

        let ay_id = Uuid::new_v4();
        let wave_id = Uuid::new_v4();
        let app_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();
        let file_id = Uuid::new_v4();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).ok_or("d")?;
        let end = NaiveDate::from_ymd_opt(2026, 12, 31).ok_or("d")?;

        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'Gel', 'DR1', $2, $3, $4, 10, 100000)",
        )
        .bind(wave_id)
        .bind(ay_id)
        .bind(start)
        .bind(end)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name) \
             VALUES ($1, $2, $3, 'DR1-0001', 'A')",
        )
        .bind(app_id)
        .bind(user_id)
        .bind(wave_id)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO files (id, application_id, filename, original_name, mime_type, size_bytes, storage_key) \
             VALUES ($1, $2, 'a.pdf', 'a.pdf', 'application/pdf', 10, 'admission/documents/a.pdf')",
        )
        .bind(file_id)
        .bind(app_id)
        .execute(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO admission_documents (application_id, document_type_id, file_id, status) \
             VALUES ($1, $2, $3, 'APPROVED')",
        )
        .bind(app_id)
        .bind(all[0].id)
        .bind(file_id)
        .execute(&pool)
        .await?;

        let err = delete_document_type(&pool, all[0].id)
            .await
            .err()
            .ok_or("expected fk conflict")?;
        assert_eq!(err.status_code(), axum::http::StatusCode::CONFLICT);
        Ok(())
    }
}
