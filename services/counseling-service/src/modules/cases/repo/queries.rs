use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::cases::domain::{CaseCategory, CaseStatus};
use crate::modules::cases::repo::incidents::LinkedCaseIncidentRow;
use crate::modules::cases::repo::{CaseRecord, CaseRecordRow, LinkedCaseIncidentRecord};
use crate::modules::cases::use_cases::list::ListCasesFilter;

const CASE_COLUMNS: &str = "
    cc.id, cc.case_number, cc.student_id, cc.student_user_id,
    cc.student_nis_snapshot, cc.student_name_snapshot,
    cc.classroom_id, cc.classroom_name_snapshot, cc.semester_id,
    cc.category, cc.source, cc.title, cc.summary, cc.status,
    cc.assigned_counselor_user_id, cc.opened_on, cc.closed_on,
    (SELECT COUNT(*) FROM counseling_sessions cs
     WHERE cs.case_id = cc.id AND cs.deleted_at IS NULL) AS session_count,
    (SELECT COUNT(*) FROM counseling_case_incidents cci
     JOIN student_incidents si ON si.id = cci.incident_id
     WHERE cci.case_id = cc.id AND si.deleted_at IS NULL) AS incident_count,
    cc.created_at, cc.updated_at
";

const CASE_FROM_WHERE: &str = "
    FROM counseling_cases cc
    WHERE cc.deleted_at IS NULL
      AND ($1::uuid IS NULL OR cc.student_id = $1)
      AND ($2::text IS NULL OR cc.category = $2)
      AND ($3::text IS NULL OR cc.status = $3)
      AND ($4::uuid IS NULL OR cc.assigned_counselor_user_id = $4)
      AND ($5::uuid IS NULL OR cc.semester_id = $5)
      AND ($6::text IS NULL
           OR cc.case_number ILIKE $6
           OR cc.student_name_snapshot ILIKE $6
           OR COALESCE(cc.student_nis_snapshot, '') ILIKE $6
           OR COALESCE(cc.classroom_name_snapshot, '') ILIKE $6
           OR cc.title ILIKE $6
           OR COALESCE(cc.summary, '') ILIKE $6)
";

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"))
}

pub(in crate::modules::cases) async fn ensure_active_case_exists(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    let found: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM counseling_cases WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    found
        .map(|_| ())
        .ok_or_else(|| AppError::not_found("Kasus konseling tidak ditemukan"))
}

pub(in crate::modules::cases) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<CaseRecord, AppError> {
    let sql = format!(
        "SELECT {CASE_COLUMNS}
         FROM counseling_cases cc
         WHERE cc.id = $1 AND cc.deleted_at IS NULL"
    );
    let row: Option<CaseRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let row = row.ok_or_else(|| AppError::not_found("Kasus konseling tidak ditemukan"))?;
    CaseRecord::try_from(row)
}

pub(in crate::modules::cases) async fn list_linked_incidents(
    pool: &PgPool,
    case_id: Uuid,
) -> Result<Vec<LinkedCaseIncidentRecord>, AppError> {
    let rows: Vec<LinkedCaseIncidentRow> = sqlx::query_as(
        "SELECT si.id, si.kind, si.ethics_rule_id,
                er.code AS ethics_rule_code,
                er.title AS ethics_rule_title,
                si.occurred_on, si.occurred_time, si.severity, si.points,
                si.summary, si.status
         FROM counseling_case_incidents cci
         JOIN student_incidents si ON si.id = cci.incident_id
         LEFT JOIN ethics_rules er ON er.id = si.ethics_rule_id
         WHERE cci.case_id = $1 AND si.deleted_at IS NULL
         ORDER BY si.occurred_on DESC, si.created_at DESC, si.id ASC",
    )
    .bind(case_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(LinkedCaseIncidentRecord::try_from)
        .collect()
}

async fn count_filtered(
    pool: &PgPool,
    filter: &ListCasesFilter,
    pattern: Option<&str>,
) -> Result<i64, AppError> {
    let sql = format!("SELECT COUNT(*) {CASE_FROM_WHERE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(filter.student_id)
        .bind(filter.category.map(CaseCategory::as_db))
        .bind(filter.status.map(CaseStatus::as_db))
        .bind(filter.assigned_counselor_user_id)
        .bind(filter.semester_id)
        .bind(pattern)
        .fetch_one(pool)
        .await?;
    Ok(total)
}

pub(in crate::modules::cases) async fn list_paged(
    pool: &PgPool,
    filter: &ListCasesFilter,
    page: NormalizedPagination,
) -> Result<(Vec<CaseRecord>, i64), AppError> {
    let pattern = search_pattern(filter.search.as_deref());
    let total = count_filtered(pool, filter, pattern.as_deref()).await?;
    let order_col = filter.sort_by.as_sql_column();
    let order_dir = filter.sort_order.as_sql();
    let list_sql = format!(
        "SELECT {CASE_COLUMNS}
         {CASE_FROM_WHERE}
         ORDER BY {order_col} {order_dir}, cc.id ASC
         LIMIT $7 OFFSET $8"
    );
    let rows: Vec<CaseRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(filter.student_id)
        .bind(filter.category.map(CaseCategory::as_db))
        .bind(filter.status.map(CaseStatus::as_db))
        .bind(filter.assigned_counselor_user_id)
        .bind(filter.semester_id)
        .bind(pattern.as_deref())
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .into_iter()
        .map(CaseRecord::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    use platform_core::pagination::{NormalizedPagination, SortOrder};

    use super::*;
    use crate::modules::cases::domain::{CaseCategory, CaseSortBy, CaseStatus};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    struct SeedCase<'a> {
        case_number: &'a str,
        student_id: Uuid,
        semester_id: Uuid,
        counselor_user_id: Uuid,
        category: &'a str,
        status: &'a str,
        opened_on: &'a str,
        title: &'a str,
    }

    async fn insert_seed_case(pool: &PgPool, seed: SeedCase<'_>) -> Result<Uuid, sqlx::Error> {
        let opened = (seed.opened_on).parse::<Date>().unwrap_or_default();
        sqlx::query_scalar(
            "INSERT INTO counseling_cases
                (case_number, student_id, student_user_id, student_nis_snapshot, student_name_snapshot,
                 classroom_id, classroom_name_snapshot, semester_id, category, source, title, summary,
                 status, assigned_counselor_user_id, opened_on, created_by_user_id)
             VALUES ($1, $2, $3, '2026001', 'Ahmad Fauzi', $4, 'VIII-A', $5, $6, 'HOMEROOM_REFERRAL',
                     $7, 'Ringkasan pendampingan', $8, $9, $10, $9)
             RETURNING id",
        )
        .bind(seed.case_number)
        .bind(seed.student_id)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .bind(seed.semester_id)
        .bind(seed.category)
        .bind(seed.title)
        .bind(seed.status)
        .bind(seed.counselor_user_id)
        .bind(jiff_sqlx::Date::from(opened))
        .fetch_one(pool)
        .await
    }

    struct TestIds {
        student_a: Uuid,
        sem_a: Uuid,
        counselor_a: Uuid,
        matching_ids: Vec<Uuid>,
    }

    async fn insert_matching_case(
        pool: &PgPool,
        ids: (Uuid, Uuid, Uuid),
        idx: usize,
    ) -> Result<Uuid, sqlx::Error> {
        let code = format!("BK-2026-000{idx}");
        let title = format!("Pendampingan disiplin #{idx}");
        insert_seed_case(
            pool,
            SeedCase {
                case_number: &code,
                student_id: ids.0,
                semester_id: ids.1,
                counselor_user_id: ids.2,
                category: "DISCIPLINE",
                status: "IN_PROGRESS",
                opened_on: "2026-08-15",
                title: &title,
            },
        )
        .await
    }

    async fn seed_list_dataset(pool: &PgPool) -> Result<TestIds, sqlx::Error> {
        let ids = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        let mut matching_ids = Vec::new();
        for idx in 1..=3 {
            matching_ids.push(insert_matching_case(pool, ids, idx).await?);
        }
        let other = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
        insert_seed_case(
            pool,
            SeedCase {
                case_number: "BK-2026-0004",
                student_id: other.0,
                semester_id: other.1,
                counselor_user_id: other.2,
                category: "CAREER",
                status: "OPEN",
                opened_on: "2026-08-14",
                title: "Konseling karir",
            },
        )
        .await?;
        let deleted_id = insert_matching_case(pool, ids, 5).await?;
        sqlx::query("UPDATE counseling_cases SET deleted_at = now() WHERE id = $1")
            .bind(deleted_id)
            .execute(pool)
            .await?;
        Ok(TestIds {
            student_a: ids.0,
            sem_a: ids.1,
            counselor_a: ids.2,
            matching_ids,
        })
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn list_filters_all_dimensions_and_ties_order_by_id_asc(pool: PgPool) -> TestResult {
        let mut seeded = seed_list_dataset(&pool).await?;
        let filter = ListCasesFilter {
            student_id: Some(seeded.student_a),
            category: Some(CaseCategory::Discipline),
            status: Some(CaseStatus::InProgress),
            assigned_counselor_user_id: Some(seeded.counselor_a),
            semester_id: Some(seeded.sem_a),
            search: Some("disiplin".to_owned()),
            sort_by: CaseSortBy::OpenedOn,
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
        assert_eq!(p1.0.len(), 2);
        assert_eq!(p2.0.len(), 1);
        let actual: Vec<Uuid> = p1.0.into_iter().chain(p2.0).map(|r| r.id).collect();
        seeded.matching_ids.sort();
        assert_eq!(actual, seeded.matching_ids);
        Ok(())
    }
}
