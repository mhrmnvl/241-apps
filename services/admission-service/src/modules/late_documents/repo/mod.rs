mod commands;
mod queries;
mod rows;

use uuid::Uuid;

use crate::shared::enums::{AdmissionDocumentStatus, AdmissionStatus};

pub(in crate::modules::late_documents) use commands::{
    decide_late_document_tx, save_late_document_tx,
};
pub(in crate::modules::late_documents) use queries::{
    find_pair, find_tracked_pairs, resolve_ppdb_year_id,
};

#[derive(Debug, Clone)]
pub(in crate::modules::late_documents) struct LateDocumentTypeRow {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub late_due_months: Option<i32>,
}

#[derive(Debug, Clone)]
pub(in crate::modules::late_documents) struct LateDocumentFileInfo {
    pub id: Uuid,
    pub file_id: Uuid,
    pub file_name: String,
    pub file_mime_type: String,
    pub status: AdmissionDocumentStatus,
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
pub(in crate::modules::late_documents) struct LateDocumentPair {
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub application_status: AdmissionStatus,
    pub wave_id: Uuid,
    pub wave_name: String,
    pub grade_level: Option<i32>,
    pub document_type: LateDocumentTypeRow,
    pub document: Option<LateDocumentFileInfo>,
}

#[derive(Debug, Clone)]
pub(in crate::modules::late_documents) struct SaveLateDocumentDbInput {
    pub application_id: Uuid,
    pub document_type_id: Uuid,
    pub uploaded_by_id: Uuid,
    pub filename: String,
    pub original_name: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub storage_key: String,
}

#[cfg(test)]
mod tests {

    use platform_core::error::AppError;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_wave(
        pool: &PgPool,
        ay_id: Uuid,
        start_day: i64,
        is_active: bool,
    ) -> Result<Uuid, sqlx::Error> {
        let wave_id = Uuid::new_v4();
        let base = jiff::civil::date(2026, 1, 1);
        let start = base.saturating_add(jiff::Span::new().days(start_day));
        let end = start.saturating_add(jiff::Span::new().days(30));
        sqlx::query(
            "INSERT INTO admission_waves \
                (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee, is_active) \
             VALUES ($1, 'Gel', $2, $3, $4, $5, 10, 100000, $6)",
        )
        .bind(wave_id)
        .bind(format!("LD{}", &wave_id.to_string()[..6]))
        .bind(ay_id)
        .bind(jiff_sqlx::Date::from(start))
        .bind(jiff_sqlx::Date::from(end))
        .bind(is_active)
        .execute(pool)
        .await?;
        Ok(wave_id)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn resolves_ppdb_year_and_tracks_later_pairs_and_blocks_approved_upload(
        pool: PgPool,
    ) -> TestResult {
        assert_eq!(resolve_ppdb_year_id(&pool).await?, None);

        let y_inactive = Uuid::new_v4();
        let _w_inactive = seed_wave(&pool, y_inactive, 100, false).await?;
        assert_eq!(resolve_ppdb_year_id(&pool).await?, Some(y_inactive));

        let y_active_old = Uuid::new_v4();
        let y_active_new = Uuid::new_v4();
        let _w1 = seed_wave(&pool, y_active_old, 10, true).await?;
        let w2 = seed_wave(&pool, y_active_new, 50, true).await?;
        assert_eq!(resolve_ppdb_year_id(&pool).await?, Some(y_active_new));

        let dt_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO admission_document_types \
                (id, code, name, is_required, requirement, late_due_months, sort_order) \
             VALUES ($1, 'IJAZAH_L', 'Ijazah Asli', false, 'LATER', 2, 15)",
        )
        .bind(dt_id)
        .execute(&pool)
        .await?;

        let app_ok = Uuid::new_v4();
        let app_draft = Uuid::new_v4();
        for (app_id, reg, status) in [
            (app_ok, "LD-001", "ENROLLED"),
            (app_draft, "LD-002", "DRAFT"),
        ] {
            sqlx::query(
                "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status) \
                 VALUES ($1, $2, $3, $4, 'Santri', $5)",
            )
            .bind(app_id)
            .bind(Uuid::new_v4())
            .bind(w2)
            .bind(reg)
            .bind(status)
            .execute(&pool)
            .await?;
        }

        let pairs = find_tracked_pairs(&pool, y_active_new).await?;
        assert_eq!(pairs.len(), 1);
        assert_eq!(pairs[0].application_id, app_ok);

        let admin = Uuid::new_v4();
        let saved = save_late_document_tx(
            &pool,
            &SaveLateDocumentDbInput {
                application_id: app_ok,
                document_type_id: dt_id,
                uploaded_by_id: admin,
                filename: "ijazah.pdf".to_owned(),
                original_name: "ijazah.pdf".to_owned(),
                mime_type: "application/pdf".to_owned(),
                size_bytes: 120,
                storage_key: "admission/documents/IJAZAH_L/a.pdf".to_owned(),
            },
        )
        .await?;
        decide_late_document_tx(
            &pool,
            app_ok,
            saved.id,
            AdmissionDocumentStatus::Approved,
            None,
            admin,
        )
        .await?;

        let reupload = save_late_document_tx(
            &pool,
            &SaveLateDocumentDbInput {
                application_id: app_ok,
                document_type_id: dt_id,
                uploaded_by_id: admin,
                filename: "ijazah2.pdf".to_owned(),
                original_name: "ijazah2.pdf".to_owned(),
                mime_type: "application/pdf".to_owned(),
                size_bytes: 120,
                storage_key: "admission/documents/IJAZAH_L/b.pdf".to_owned(),
            },
        )
        .await;
        assert!(matches!(reupload, Err(AppError::Conflict { .. })));
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn save_late_document_rejects_deactivated_or_reclassified_type_in_tx(
        pool: PgPool,
    ) -> TestResult {
        let wave_id = seed_wave(&pool, Uuid::new_v4(), 10, true).await?;
        let dt_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO admission_document_types \
                (id, code, name, is_required, requirement, late_due_months, sort_order, is_active) \
             VALUES ($1, 'SKL_L', 'SKL Asli', false, 'LATER', 2, 16, true)",
        )
        .bind(dt_id)
        .execute(&pool)
        .await?;
        let app_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status) \
             VALUES ($1, $2, $3, 'LD-003', 'Santri', 'ENROLLED')",
        )
        .bind(app_id)
        .bind(Uuid::new_v4())
        .bind(wave_id)
        .execute(&pool)
        .await?;

        sqlx::query("UPDATE admission_document_types SET is_active = false WHERE id = $1")
            .bind(dt_id)
            .execute(&pool)
            .await?;
        let input = SaveLateDocumentDbInput {
            application_id: app_id,
            document_type_id: dt_id,
            uploaded_by_id: Uuid::new_v4(),
            filename: "skl.pdf".to_owned(),
            original_name: "skl.pdf".to_owned(),
            mime_type: "application/pdf".to_owned(),
            size_bytes: 120,
            storage_key: "admission/documents/SKL_L/a.pdf".to_owned(),
        };
        assert!(matches!(
            save_late_document_tx(&pool, &input).await,
            Err(AppError::Conflict { .. })
        ));

        sqlx::query(
            "UPDATE admission_document_types \
             SET is_active = true, requirement = 'OPTIONAL', late_due_months = NULL \
             WHERE id = $1",
        )
        .bind(dt_id)
        .execute(&pool)
        .await?;
        assert!(matches!(
            save_late_document_tx(&pool, &input).await,
            Err(AppError::Conflict { .. })
        ));

        let missing_input = SaveLateDocumentDbInput {
            document_type_id: Uuid::new_v4(),
            ..input
        };
        assert!(matches!(
            save_late_document_tx(&pool, &missing_input).await,
            Err(AppError::NotFound { .. })
        ));
        Ok(())
    }
}
