mod commands;
mod context;
mod queries;
mod send_commands;

use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::modules::document_reviews::domain::dto::{
    ReviewDocumentDto, SaveDocumentDecisionStatus,
};
use crate::shared::enums::AdmissionDocumentStatus;

pub(in crate::modules::document_reviews) use commands::save_decision;
pub(in crate::modules::document_reviews) use context::find_context;
pub(in crate::modules::document_reviews) use queries::find_queue;
pub(in crate::modules::document_reviews) use send_commands::{
    mark_revision_needed, record_approval,
};

#[derive(Debug, Clone)]
pub(in crate::modules::document_reviews) struct ReviewQueueRecord {
    pub application_id: Uuid,
    pub registration_number: String,
    pub applicant_name: String,
    pub wave_name: String,
    pub status: crate::shared::enums::AdmissionStatus,
    pub revision_note: Option<String>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub documents: Vec<(Uuid, AdmissionDocumentStatus)>,
}

#[derive(Debug, Clone)]
pub(in crate::modules::document_reviews) struct SaveDecisionInput {
    pub application_id: Uuid,
    pub document_id: Uuid,
    pub status: SaveDocumentDecisionStatus,
    pub note: Option<String>,
    pub admin_id: Uuid,
}

#[derive(Debug, Clone)]
pub(in crate::modules::document_reviews) enum SaveDecisionOutcome {
    Saved(ReviewDocumentDto),
    NotFound,
    NotSubmitted,
    LaterType,
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use sqlx::PgPool;
    use uuid::Uuid;

    use super::*;
    use crate::modules::document_reviews::domain::dto::DocumentReviewTab;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_wave(pool: &PgPool) -> Result<Uuid, sqlx::Error> {
        let wave_id = Uuid::new_v4();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap_or(NaiveDate::MIN);
        let end = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap_or(NaiveDate::MIN);
        sqlx::query(
            "INSERT INTO admission_waves (id, name, code, academic_year_id, start_date, end_date, quota, registration_fee) \
             VALUES ($1, 'Gel 1', $2, $3, $4, $5, 10, 100000)",
        )
        .bind(wave_id)
        .bind(format!("DR{}", &wave_id.to_string()[..6]))
        .bind(Uuid::new_v4())
        .bind(start)
        .bind(end)
        .execute(pool)
        .await?;
        Ok(wave_id)
    }

    async fn seed_app(
        pool: &PgPool,
        wave_id: Uuid,
        reg: &str,
        name: &str,
        status: &str,
    ) -> Result<Uuid, sqlx::Error> {
        let app_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO admission_applications (id, user_id, wave_id, registration_number, full_name, status, submitted_at) \
             VALUES ($1, $2, $3, $4, $5, $6, NOW())",
        )
        .bind(app_id)
        .bind(Uuid::new_v4())
        .bind(wave_id)
        .bind(reg)
        .bind(name)
        .bind(status)
        .execute(pool)
        .await?;
        Ok(app_id)
    }

    async fn seed_doc(
        pool: &PgPool,
        app_id: Uuid,
        doc_type_code: &str,
        status: &str,
    ) -> Result<Uuid, sqlx::Error> {
        let file_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO files (id, application_id, filename, original_name, mime_type, size_bytes, storage_key) \
             VALUES ($1, $2, 'doc.pdf', 'doc.pdf', 'application/pdf', 100, $3)",
        )
        .bind(file_id)
        .bind(app_id)
        .bind(format!("admission/documents/{file_id}.pdf"))
        .execute(pool)
        .await?;
        let type_id: Uuid =
            sqlx::query_scalar("SELECT id FROM admission_document_types WHERE code = $1")
                .bind(doc_type_code)
                .fetch_one(pool)
                .await?;
        let doc_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO admission_documents (id, application_id, document_type_id, file_id, status) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(doc_id)
        .bind(app_id)
        .bind(type_id)
        .bind(file_id)
        .bind(status)
        .execute(pool)
        .await?;
        Ok(doc_id)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn find_queue_partitions_tabs_and_counts(pool: PgPool) -> TestResult {
        let wave_id = seed_wave(&pool).await?;
        let _draft = seed_app(&pool, wave_id, "DR-000", "Draft", "DRAFT").await?;
        let waiting = seed_app(&pool, wave_id, "DR-001", "Waiting", "SUBMITTED").await?;
        let revision = seed_app(&pool, wave_id, "DR-002", "Rev", "REVISION_NEEDED").await?;
        let done_sub = seed_app(&pool, wave_id, "DR-003", "DoneSub", "SUBMITTED").await?;
        let _done_ver = seed_app(&pool, wave_id, "DR-004", "DoneVer", "VERIFIED").await?;
        for code in ["FAMILY_CARD", "BIRTH_CERTIFICATE", "PHOTO"] {
            seed_doc(&pool, done_sub, code, "APPROVED").await?;
        }
        seed_doc(&pool, waiting, "FAMILY_CARD", "APPROVED").await?;

        let (rows, total, counts, req_ids) =
            find_queue(&pool, DocumentReviewTab::Waiting, None, None, 20, 0).await?;
        assert_eq!(req_ids.len(), 3);
        assert_eq!(total, 1);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].application_id, waiting);
        assert_eq!(counts.waiting, 1);
        assert_eq!(counts.revision, 1);
        assert_eq!(counts.done, 2);

        let (rev_rows, _, _, _) = find_queue(
            &pool,
            DocumentReviewTab::Revision,
            None,
            Some(wave_id),
            20,
            0,
        )
        .await?;
        assert_eq!(rev_rows.len(), 1);
        assert_eq!(rev_rows[0].application_id, revision);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn save_decision_rejects_later_and_non_submitted_and_dedups_approval(
        pool: PgPool,
    ) -> TestResult {
        sqlx::query(
            "INSERT INTO admission_document_types (code, name, is_required, requirement, late_due_months, sort_order) \
             VALUES ('LATE_DOC', 'Susulan', false, 'LATER', 3, 20)",
        )
        .execute(&pool)
        .await?;
        let wave_id = seed_wave(&pool).await?;
        let app_id = seed_app(&pool, wave_id, "DR-010", "Ahmad", "SUBMITTED").await?;
        let rev_id = seed_app(&pool, wave_id, "DR-011", "Budi", "REVISION_NEEDED").await?;
        let kk_id = seed_doc(&pool, app_id, "FAMILY_CARD", "PENDING").await?;
        let akta_id = seed_doc(&pool, app_id, "BIRTH_CERTIFICATE", "PENDING").await?;
        let photo_id = seed_doc(&pool, app_id, "PHOTO", "PENDING").await?;
        let late_id = seed_doc(&pool, app_id, "LATE_DOC", "PENDING").await?;
        let rev_doc = seed_doc(&pool, rev_id, "FAMILY_CARD", "PENDING").await?;
        let admin_id = Uuid::new_v4();

        assert!(matches!(
            save_decision(
                &pool,
                &SaveDecisionInput {
                    application_id: app_id,
                    document_id: late_id,
                    status: SaveDocumentDecisionStatus::Approved,
                    note: None,
                    admin_id,
                }
            )
            .await?,
            SaveDecisionOutcome::LaterType
        ));
        assert!(matches!(
            save_decision(
                &pool,
                &SaveDecisionInput {
                    application_id: rev_id,
                    document_id: rev_doc,
                    status: SaveDocumentDecisionStatus::Approved,
                    note: None,
                    admin_id,
                }
            )
            .await?,
            SaveDecisionOutcome::NotSubmitted
        ));

        for doc_id in [kk_id, akta_id, photo_id] {
            assert!(matches!(
                save_decision(
                    &pool,
                    &SaveDecisionInput {
                        application_id: app_id,
                        document_id: doc_id,
                        status: SaveDocumentDecisionStatus::Approved,
                        note: None,
                        admin_id,
                    }
                )
                .await?,
                SaveDecisionOutcome::Saved(_)
            ));
        }

        assert!(record_approval(&pool, app_id).await?);
        assert!(!record_approval(&pool, app_id).await?);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn mark_revision_needed_rechecks_rejected_docs_in_tx_and_inserts_notification(
        pool: PgPool,
    ) -> TestResult {
        sqlx::query(
            "INSERT INTO admission_document_types (code, name, is_required, requirement, late_due_months, sort_order) \
             VALUES ('LATE_REV', 'Susulan', false, 'LATER', 3, 25)",
        )
        .execute(&pool)
        .await?;
        let wave_id = seed_wave(&pool).await?;
        let app_id = seed_app(&pool, wave_id, "DR-020", "Zaid", "SUBMITTED").await?;
        let _late_rejected = seed_doc(&pool, app_id, "LATE_REV", "REJECTED").await?;

        assert!(!mark_revision_needed(&pool, app_id, None).await?);
        let status_after_noop: String =
            sqlx::query_scalar("SELECT status FROM admission_applications WHERE id = $1")
                .bind(app_id)
                .fetch_one(&pool)
                .await?;
        assert_eq!(status_after_noop, "SUBMITTED");

        let kk_doc = seed_doc(&pool, app_id, "FAMILY_CARD", "REJECTED").await?;
        sqlx::query("UPDATE admission_documents SET note = 'Foto terpotong' WHERE id = $1")
            .bind(kk_doc)
            .execute(&pool)
            .await?;

        assert!(mark_revision_needed(&pool, app_id, Some("NIK kurang 1 digit")).await?);
        let (st, rev_note): (String, Option<String>) = sqlx::query_as(
            "SELECT status, revision_note FROM admission_applications WHERE id = $1",
        )
        .bind(app_id)
        .fetch_one(&pool)
        .await?;
        assert_eq!(st, "REVISION_NEEDED");
        let note_text = rev_note.ok_or("missing revision_note")?;
        assert!(note_text.contains("Kartu Keluarga: Foto terpotong"));
        assert!(note_text.contains("Catatan data: NIK kurang 1 digit"));

        let notif_msg: String = sqlx::query_scalar(
            "SELECT message FROM admission_notifications WHERE application_id = $1 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(app_id)
        .fetch_one(&pool)
        .await?;
        assert!(notif_msg.contains("Kartu Keluarga: Foto terpotong"));

        assert!(!mark_revision_needed(&pool, app_id, Some("lagi")).await?);
        Ok(())
    }
}
