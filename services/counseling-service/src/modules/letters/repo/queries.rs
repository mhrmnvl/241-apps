use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::letters::domain::{LetterStatus, LetterType};
use crate::modules::letters::repo::{LetterRecord, LetterRecordRow};
use crate::modules::letters::use_cases::list::ListLettersFilter;

const LETTER_COLUMNS: &str = "
    cl.id, cl.letter_type, cl.warning_level, cl.status, cl.semester_id,
    cl.academic_year_label, cl.letter_year, cl.sequence_number, cl.letter_number,
    cl.letter_date, cl.city, cl.subject, cl.attachment_label, cl.subject_kind,
    cl.student_id, cl.student_user_id, cl.student_nis_snapshot, cl.student_name_snapshot,
    cl.classroom_name_snapshot, cl.birth_place_date_snapshot, cl.parent_name_snapshot,
    cl.recipient_name, cl.recipient_address, cl.details_json, cl.body_text,
    cl.incident_id, cl.case_id, cl.activity_id, cl.primary_signer_id, cl.secondary_signer_id,
    cl.include_student_signature, cl.include_parent_signature,
    cl.use_digital_signature, cl.use_digital_stamp,
    cl.letterhead_snapshot, cl.signers_snapshot, cl.signed_archive_attachment_id,
    cl.issued_at, cl.issued_by_user_id, cl.voided_at, cl.voided_by_user_id, cl.void_reason,
    cl.notes, cl.created_by_user_id, cl.updated_by_user_id, cl.created_at, cl.updated_at,
    (SELECT COUNT(*) FROM counseling_letter_subjects s WHERE s.letter_id = cl.id) AS subject_count,
    (SELECT COUNT(*) FROM counseling_letter_attachments la WHERE la.letter_id = cl.id) AS attachment_count
";

const LETTER_FROM_WHERE: &str = "
    FROM counseling_letters cl
    WHERE cl.deleted_at IS NULL
      AND ($1::text IS NULL OR cl.letter_type = $1)
      AND ($2::text IS NULL OR cl.status = $2)
      AND ($3::uuid IS NULL
           OR cl.student_id = $3
           OR EXISTS (
               SELECT 1 FROM counseling_letter_subjects s
               WHERE s.letter_id = cl.id AND s.student_id = $3
           ))
      AND ($4::uuid IS NULL OR cl.semester_id = $4)
      AND ($5::int IS NULL OR cl.letter_year = $5)
      AND ($6::uuid IS NULL OR cl.activity_id = $6)
      AND ($7::text IS NULL
           OR COALESCE(cl.letter_number, '') ILIKE $7
           OR cl.subject ILIKE $7
           OR COALESCE(cl.student_name_snapshot, '') ILIKE $7
           OR COALESCE(cl.student_nis_snapshot, '') ILIKE $7
           OR COALESCE(cl.recipient_name, '') ILIKE $7
           OR EXISTS (
               SELECT 1 FROM counseling_letter_subjects s
               WHERE s.letter_id = cl.id
                 AND (s.name_snapshot ILIKE $7
                      OR COALESCE(s.student_nis_snapshot, '') ILIKE $7)
           ))
";

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"))
}

pub(in crate::modules::letters) async fn find_letter_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<LetterRecord, AppError> {
    let sql = format!(
        "SELECT {LETTER_COLUMNS}
         FROM counseling_letters cl
         WHERE cl.id = $1 AND cl.deleted_at IS NULL"
    );
    let row: Option<LetterRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let row = row.ok_or_else(|| AppError::not_found("Surat tidak ditemukan"))?;
    LetterRecord::try_from(row)
}

pub(in crate::modules::letters) async fn find_letter_status(
    pool: &PgPool,
    id: Uuid,
) -> Result<LetterStatus, AppError> {
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT status FROM counseling_letters WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let raw = raw.ok_or_else(|| AppError::not_found("Surat tidak ditemukan"))?;
    LetterStatus::from_db(&raw)
}

async fn count_filtered(
    pool: &PgPool,
    filter: &ListLettersFilter,
    pattern: Option<&str>,
) -> Result<i64, AppError> {
    let sql = format!("SELECT COUNT(*) {LETTER_FROM_WHERE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(filter.letter_type.map(LetterType::as_db))
        .bind(filter.status.map(LetterStatus::as_db))
        .bind(filter.student_id)
        .bind(filter.semester_id)
        .bind(filter.letter_year)
        .bind(filter.activity_id)
        .bind(pattern)
        .fetch_one(pool)
        .await?;
    Ok(total)
}

pub(in crate::modules::letters) async fn list_letters_paged(
    pool: &PgPool,
    filter: &ListLettersFilter,
    page: NormalizedPagination,
) -> Result<(Vec<LetterRecord>, i64), AppError> {
    let pattern = search_pattern(filter.search.as_deref());
    let total = count_filtered(pool, filter, pattern.as_deref()).await?;
    let order_col = filter.sort_by.as_sql_column();
    let order_dir = filter.sort_order.as_sql();
    let sql = format!(
        "SELECT {LETTER_COLUMNS}
         {LETTER_FROM_WHERE}
         ORDER BY {order_col} {order_dir}, cl.id ASC
         LIMIT $8 OFFSET $9"
    );
    let rows: Vec<LetterRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.letter_type.map(LetterType::as_db))
        .bind(filter.status.map(LetterStatus::as_db))
        .bind(filter.student_id)
        .bind(filter.semester_id)
        .bind(filter.letter_year)
        .bind(filter.activity_id)
        .bind(pattern.as_deref())
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .into_iter()
        .map(LetterRecord::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use platform_core::pagination::{NormalizedPagination, SortOrder};
    use serde_json::json;

    use super::*;
    use crate::modules::letters::domain::LetterSortBy;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[sqlx::test(migrations = "./migrations")]
    async fn list_letters_ties_order_by_id_asc_and_matches_dispensation_subjects(
        pool: PgPool,
    ) -> TestResult {
        let user_id = Uuid::new_v4();
        let student_b = Uuid::new_v4();
        let details = json!({
            "type": "DISPENSATION",
            "activityName": "POSPEDA",
            "startDate": "2026-09-02",
            "endDate": "2026-09-03",
            "reason": "Lomba"
        });
        let date = NaiveDate::from_ymd_opt(2026, 9, 1).ok_or("bad date")?;
        let mut seeded_ids = Vec::new();
        for idx in 1..=3 {
            let lid: Uuid = sqlx::query_scalar(
                "INSERT INTO counseling_letters
                    (letter_type, letter_year, letter_date, city, subject, subject_kind, details_json, body_text, created_by_user_id)
                 VALUES ('DISPENSATION', 2026, $1, 'Bandung', $2, 'STUDENT', $3, 'Isi', $4)
                 RETURNING id",
            )
            .bind(date)
            .bind(format!("Dispensasi #{idx}"))
            .bind(&details)
            .bind(user_id)
            .fetch_one(&pool)
            .await?;
            sqlx::query(
                "INSERT INTO counseling_letter_subjects (letter_id, student_id, name_snapshot)
                 VALUES ($1, $2, 'Zaid Al-Farisi')",
            )
            .bind(lid)
            .bind(student_b)
            .execute(&pool)
            .await?;
            seeded_ids.push(lid);
        }
        let filter = ListLettersFilter {
            letter_type: Some(LetterType::Dispensation),
            status: None,
            student_id: Some(student_b),
            semester_id: None,
            letter_year: Some(2026),
            activity_id: None,
            search: Some("Zaid".to_owned()),
            sort_by: LetterSortBy::LetterDate,
            sort_order: SortOrder::Desc,
        };
        let p1 = list_letters_paged(
            &pool,
            &filter,
            NormalizedPagination {
                page: 1,
                limit: 2,
                offset: 0,
            },
        )
        .await?;
        let p2 = list_letters_paged(
            &pool,
            &filter,
            NormalizedPagination {
                page: 2,
                limit: 2,
                offset: 2,
            },
        )
        .await?;
        assert_eq!(p1.1, 3);
        let actual: Vec<Uuid> = p1.0.into_iter().chain(p2.0).map(|r| r.id).collect();
        seeded_ids.sort();
        assert_eq!(actual, seeded_ids);
        Ok(())
    }
}
