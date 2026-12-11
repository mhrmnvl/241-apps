use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::activities::domain::{ActivityCategory, ActivityStatus};
use crate::modules::activities::repo::{
    ActivityRecord, ActivityRecordRow, LinkedLetterRecord, LinkedLetterRow, ListActivitiesFilter,
};

const ACTIVITY_COLUMNS: &str = "
    sa.id, sa.title, sa.category, sa.semester_id, sa.academic_year_label,
    sa.start_date, sa.end_date, sa.location, sa.pic_user_id, sa.pic_name_snapshot,
    sa.participant_count, sa.status, sa.summary,
    (SELECT COUNT(*) FROM activity_documents ad
     JOIN counseling_attachments ca ON ca.id = ad.attachment_id
     WHERE ad.activity_id = sa.id AND ca.deleted_at IS NULL) AS document_count,
    (SELECT COUNT(*) FROM counseling_letters cl
     WHERE cl.activity_id = sa.id AND cl.deleted_at IS NULL) AS linked_letter_count,
    sa.created_by_user_id, sa.updated_by_user_id, sa.created_at, sa.updated_at
";

const ACTIVITY_FROM_WHERE: &str = "
    FROM student_activities sa
    WHERE sa.deleted_at IS NULL
      AND ($1::text IS NULL OR sa.category = $1)
      AND ($2::uuid IS NULL OR sa.semester_id = $2)
      AND ($3::text IS NULL OR sa.status = $3)
      AND ($4::text IS NULL
           OR sa.title ILIKE $4
           OR COALESCE(sa.location, '') ILIKE $4
           OR COALESCE(sa.pic_name_snapshot, '') ILIKE $4
           OR COALESCE(sa.academic_year_label, '') ILIKE $4
           OR COALESCE(sa.summary, '') ILIKE $4)
";

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| format!("%{v}%"))
}

pub(in crate::modules::activities) async fn ensure_active_activity_exists(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM student_activities WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    if found.is_none() {
        return Err(AppError::not_found("Kegiatan kesantrian tidak ditemukan"));
    }
    Ok(())
}

pub(in crate::modules::activities) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<ActivityRecord, AppError> {
    let sql = format!(
        "SELECT {ACTIVITY_COLUMNS} FROM student_activities sa WHERE sa.id = $1 AND sa.deleted_at IS NULL"
    );
    let row: Option<ActivityRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let row = row.ok_or_else(|| AppError::not_found("Kegiatan kesantrian tidak ditemukan"))?;
    ActivityRecord::try_from(row)
}

pub(in crate::modules::activities) async fn list_paged(
    pool: &PgPool,
    filter: &ListActivitiesFilter,
    page: NormalizedPagination,
) -> Result<(Vec<ActivityRecord>, i64), AppError> {
    let pattern = search_pattern(filter.search.as_deref());
    let count_sql = format!("SELECT COUNT(*) {ACTIVITY_FROM_WHERE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(count_sql))
        .bind(filter.category.map(ActivityCategory::as_db))
        .bind(filter.semester_id)
        .bind(filter.status.map(ActivityStatus::as_db))
        .bind(pattern.as_deref())
        .fetch_one(pool)
        .await?;
    let order_col = filter.sort_by.as_sql_column();
    let order_dir = filter.sort_order.as_sql();
    let list_sql = format!(
        "SELECT {ACTIVITY_COLUMNS} {ACTIVITY_FROM_WHERE}
         ORDER BY {order_col} {order_dir}, sa.id ASC
         LIMIT $5 OFFSET $6"
    );
    let rows: Vec<ActivityRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(filter.category.map(ActivityCategory::as_db))
        .bind(filter.semester_id)
        .bind(filter.status.map(ActivityStatus::as_db))
        .bind(pattern.as_deref())
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .into_iter()
        .map(ActivityRecord::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}

pub(in crate::modules::activities) async fn list_linked_letters(
    pool: &PgPool,
    activity_id: Uuid,
) -> Result<Vec<LinkedLetterRecord>, AppError> {
    let rows: Vec<LinkedLetterRow> = sqlx::query_as(
        "SELECT id, letter_type, letter_number, status, subject, letter_date
         FROM counseling_letters
         WHERE activity_id = $1 AND deleted_at IS NULL
         ORDER BY letter_date DESC, id ASC",
    )
    .bind(activity_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(LinkedLetterRecord::try_from).collect()
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    use platform_core::pagination::{NormalizedPagination, SortOrder};

    use super::*;
    use crate::modules::activities::domain::{ActivityCategory, ActivitySortBy, ActivityStatus};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    async fn seed_activity(
        pool: &PgPool,
        title: &str,
        category: &str,
        semester_id: Uuid,
        status: &str,
        start_date: &str,
    ) -> Result<Uuid, sqlx::Error> {
        let date = (start_date).parse::<Date>().unwrap_or_default();
        sqlx::query_scalar(
            "INSERT INTO student_activities
                (title, category, semester_id, start_date, end_date, location, status, created_by_user_id)
             VALUES ($1, $2, $3, $4, $4, 'Aula Madrasah', $5, $6)
             RETURNING id",
        )
        .bind(title)
        .bind(category)
        .bind(semester_id)
        .bind(jiff_sqlx::Date::from(date))
        .bind(status)
        .bind(Uuid::new_v4())
        .fetch_one(pool)
        .await
    }

    async fn seed_test_activities(pool: &PgPool, sem_a: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
        let mut matching_ids = Vec::new();
        for idx in 1..=3 {
            let id = seed_activity(
                pool,
                &format!("LDKS Angkatan #{idx}"),
                "LDKS",
                sem_a,
                "PLANNED",
                "2026-09-10",
            )
            .await?;
            matching_ids.push(id);
        }
        seed_activity(
            pool,
            "Mabit Santri",
            "MABIT",
            sem_a,
            "PLANNED",
            "2026-09-10",
        )
        .await?;
        seed_activity(
            pool,
            "LDKS Sem B",
            "LDKS",
            Uuid::new_v4(),
            "COMPLETED",
            "2026-09-10",
        )
        .await?;
        let deleted_id = seed_activity(
            pool,
            "LDKS Terhapus",
            "LDKS",
            sem_a,
            "PLANNED",
            "2026-09-10",
        )
        .await?;
        sqlx::query("UPDATE student_activities SET deleted_at = now() WHERE id = $1")
            .bind(deleted_id)
            .execute(pool)
            .await?;
        Ok(matching_ids)
    }

    async fn seed_test_letters(pool: &PgPool, activity_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
        let letter_user = Uuid::new_v4();
        let l_old: Uuid = sqlx::query_scalar(
            "INSERT INTO counseling_letters
                (letter_type, status, letter_year, letter_date, city, subject, subject_kind, body_text, activity_id, created_by_user_id)
             VALUES ('DISPENSATION', 'ISSUED', 2026, '2026-09-01', 'Bandung', 'Dispensasi Lama', 'STUDENT', 'Isi', $1, $2)
             RETURNING id",
        )
        .bind(activity_id)
        .bind(letter_user)
        .fetch_one(pool)
        .await?;
        let l_new: Uuid = sqlx::query_scalar(
            "INSERT INTO counseling_letters
                (letter_type, status, letter_year, letter_date, city, subject, subject_kind, body_text, activity_id, created_by_user_id)
             VALUES ('DISPENSATION', 'DRAFT', 2026, '2026-09-05', 'Bandung', 'Dispensasi Baru', 'STUDENT', 'Isi', $1, $2)
             RETURNING id",
        )
        .bind(activity_id)
        .bind(letter_user)
        .fetch_one(pool)
        .await?;
        sqlx::query(
            "INSERT INTO counseling_letters
                (letter_type, letter_year, letter_date, city, subject, subject_kind, body_text, activity_id, created_by_user_id, deleted_at)
             VALUES ('DISPENSATION', 2026, '2026-09-06', 'Bandung', 'Terhapus', 'STUDENT', 'Isi', $1, $2, now())",
        )
        .bind(activity_id)
        .bind(letter_user)
        .execute(pool)
        .await?;
        Ok(vec![l_new, l_old])
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn list_filters_tie_breaker_and_linked_letters_ordering(pool: PgPool) -> TestResult {
        let sem_a = Uuid::new_v4();
        let mut matching_ids = seed_test_activities(&pool, sem_a).await?;
        matching_ids.sort();
        let expected_letters = seed_test_letters(&pool, matching_ids[0]).await?;

        let filter = ListActivitiesFilter {
            category: Some(ActivityCategory::Ldks),
            semester_id: Some(sem_a),
            status: Some(ActivityStatus::Planned),
            search: Some("LDKS".to_owned()),
            sort_by: ActivitySortBy::StartDate,
            sort_order: SortOrder::Desc,
        };
        let p1 = list_paged(
            &pool,
            &filter,
            NormalizedPagination {
                page: 1,
                limit: 2,
                offset: 0,
            },
        )
        .await?;
        let p2 = list_paged(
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
        assert_eq!(actual, matching_ids);

        let linked = list_linked_letters(&pool, actual[0]).await?;
        let linked_ids: Vec<Uuid> = linked.into_iter().map(|l| l.id).collect();
        assert_eq!(linked_ids, expected_letters);
        Ok(())
    }
}
