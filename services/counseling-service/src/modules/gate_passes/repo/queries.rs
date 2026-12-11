use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::gate_passes::domain::{GatePassDirection, GatePassStatus};
use crate::modules::gate_passes::repo::{GatePassRecord, GatePassRecordRow, ListGatePassesFilter};

const GATE_PASS_COLUMNS: &str = "
    gp.id, gp.pass_number, gp.student_id, gp.student_user_id,
    gp.student_nis_snapshot, gp.student_name_snapshot,
    gp.classroom_id, gp.classroom_name_snapshot, gp.semester_id,
    gp.pass_date, gp.direction, gp.reason_category, gp.reason,
    gp.departure_time, gp.expected_return_time, gp.actual_return_time,
    gp.pickup_person_name, gp.pickup_person_relation, gp.status,
    gp.approved_by_user_id, gp.notes, gp.created_at, gp.updated_at
";

const GATE_PASS_FROM_WHERE: &str = "
    FROM student_gate_passes gp
    WHERE gp.deleted_at IS NULL
      AND ($1::uuid IS NULL OR gp.student_id = $1)
      AND ($2::uuid IS NULL OR gp.classroom_id = $2)
      AND ($3::uuid IS NULL OR gp.semester_id = $3)
      AND ($4::date IS NULL OR gp.pass_date = $4)
      AND ($5::date IS NULL OR gp.pass_date >= $5)
      AND ($6::date IS NULL OR gp.pass_date <= $6)
      AND ($7::text IS NULL OR gp.direction = $7)
      AND ($8::text IS NULL OR gp.status = $8)
      AND ($9::text IS NULL
           OR gp.pass_number ILIKE $9
           OR gp.student_name_snapshot ILIKE $9
           OR COALESCE(gp.student_nis_snapshot, '') ILIKE $9
           OR COALESCE(gp.classroom_name_snapshot, '') ILIKE $9
           OR gp.reason ILIKE $9
           OR COALESCE(gp.pickup_person_name, '') ILIKE $9)
";

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| format!("%{v}%"))
}

pub(in crate::modules::gate_passes) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<GatePassRecord, AppError> {
    let sql = format!(
        "SELECT {GATE_PASS_COLUMNS}
         FROM student_gate_passes gp
         WHERE gp.id = $1 AND gp.deleted_at IS NULL"
    );
    let row: Option<GatePassRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let row = row.ok_or_else(|| AppError::not_found("Catatan izin keluar tidak ditemukan"))?;
    GatePassRecord::try_from(row)
}

async fn count_filtered(
    pool: &PgPool,
    filter: &ListGatePassesFilter,
    pattern: Option<&str>,
) -> Result<i64, AppError> {
    let sql = format!("SELECT COUNT(*) {GATE_PASS_FROM_WHERE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(filter.student_id)
        .bind(filter.classroom_id)
        .bind(filter.semester_id)
        .bind((filter.pass_date).map(jiff_sqlx::Date::from))
        .bind((filter.date_from).map(jiff_sqlx::Date::from))
        .bind((filter.date_to).map(jiff_sqlx::Date::from))
        .bind(filter.direction.map(GatePassDirection::as_db))
        .bind(filter.status.map(GatePassStatus::as_db))
        .bind(pattern)
        .fetch_one(pool)
        .await?;
    Ok(total)
}

pub(in crate::modules::gate_passes) async fn list_paged(
    pool: &PgPool,
    filter: &ListGatePassesFilter,
    page: NormalizedPagination,
) -> Result<(Vec<GatePassRecord>, i64), AppError> {
    let pattern = search_pattern(filter.search.as_deref());
    let total = count_filtered(pool, filter, pattern.as_deref()).await?;
    let order_col = filter.sort_by.as_sql_column();
    let order_dir = filter.sort_order.as_sql();
    let sql = format!(
        "SELECT {GATE_PASS_COLUMNS}
         {GATE_PASS_FROM_WHERE}
         ORDER BY {order_col} {order_dir}, gp.id ASC
         LIMIT $10 OFFSET $11"
    );
    let rows: Vec<GatePassRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.student_id)
        .bind(filter.classroom_id)
        .bind(filter.semester_id)
        .bind((filter.pass_date).map(jiff_sqlx::Date::from))
        .bind((filter.date_from).map(jiff_sqlx::Date::from))
        .bind((filter.date_to).map(jiff_sqlx::Date::from))
        .bind(filter.direction.map(GatePassDirection::as_db))
        .bind(filter.status.map(GatePassStatus::as_db))
        .bind(pattern.as_deref())
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .into_iter()
        .map(GatePassRecord::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    use platform_core::pagination::{NormalizedPagination, SortOrder};

    use super::*;
    use crate::modules::gate_passes::domain::{
        GatePassDirection, GatePassReasonCategory, GatePassSortBy, GatePassStatus,
    };

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    struct SeedPass<'a> {
        pass_number: &'a str,
        student_id: Uuid,
        classroom_id: Uuid,
        semester_id: Uuid,
        pass_date: &'a str,
        direction: &'a str,
        status: &'a str,
        reason: &'a str,
    }

    async fn insert_seed(pool: &PgPool, s: SeedPass<'_>) -> Result<Uuid, sqlx::Error> {
        let uid = Uuid::new_v4();
        let date = (s.pass_date).parse::<Date>().unwrap_or_default();
        sqlx::query_scalar(
            "INSERT INTO student_gate_passes
                (pass_number, student_id, student_user_id, student_nis_snapshot, student_name_snapshot,
                 classroom_id, classroom_name_snapshot, semester_id, pass_date, direction,
                 reason_category, reason, departure_time, status, approved_by_user_id)
             VALUES ($1, $2, $3, '2026001', 'Ahmad Fauzi', $4, 'VII-A', $5, $6, $7,
                     'FAMILY', $8, '09:30', $9, $3)
             RETURNING id",
        )
        .bind(s.pass_number)
        .bind(s.student_id)
        .bind(uid)
        .bind(s.classroom_id)
        .bind(s.semester_id)
        .bind(jiff_sqlx::Date::from(date))
        .bind(s.direction)
        .bind(s.reason)
        .bind(s.status)
        .fetch_one(pool)
        .await
    }

    async fn seed_extra_passes(
        pool: &PgPool,
        student_a: Uuid,
        class_a: Uuid,
        sem_a: Uuid,
    ) -> Result<(), sqlx::Error> {
        insert_seed(
            pool,
            SeedPass {
                pass_number: "IZ-2026-0004",
                student_id: student_a,
                classroom_id: class_a,
                semester_id: sem_a,
                pass_date: "2026-08-15",
                direction: "EXIT_EARLY",
                status: "COMPLETED",
                reason: "Kontrol kesehatan gigi",
            },
        )
        .await?;
        insert_seed(
            pool,
            SeedPass {
                pass_number: "IZ-2026-0005",
                student_id: Uuid::new_v4(),
                classroom_id: Uuid::new_v4(),
                semester_id: Uuid::new_v4(),
                pass_date: "2026-08-10",
                direction: "EXIT_RETURN",
                status: "OUT",
                reason: "Acara keluarga",
            },
        )
        .await?;
        let deleted_id = insert_seed(
            pool,
            SeedPass {
                pass_number: "IZ-2026-0006",
                student_id: student_a,
                classroom_id: class_a,
                semester_id: sem_a,
                pass_date: "2026-08-15",
                direction: "EXIT_RETURN",
                status: "OUT",
                reason: "Kontrol kesehatan gigi terhapus",
            },
        )
        .await?;
        sqlx::query("UPDATE student_gate_passes SET deleted_at = now() WHERE id = $1")
            .bind(deleted_id)
            .execute(pool)
            .await?;
        Ok(())
    }

    async fn seed_test_passes(
        pool: &PgPool,
        student_a: Uuid,
        class_a: Uuid,
        sem_a: Uuid,
    ) -> Result<Vec<Uuid>, sqlx::Error> {
        let mut matching_ids = Vec::new();
        for idx in 1..=3 {
            let num = format!("IZ-2026-000{idx}");
            let id = insert_seed(
                pool,
                SeedPass {
                    pass_number: &num,
                    student_id: student_a,
                    classroom_id: class_a,
                    semester_id: sem_a,
                    pass_date: "2026-08-15",
                    direction: "EXIT_RETURN",
                    status: "OUT",
                    reason: "Kontrol kesehatan gigi",
                },
            )
            .await?;
            matching_ids.push(id);
        }
        seed_extra_passes(pool, student_a, class_a, sem_a).await?;
        Ok(matching_ids)
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn list_filters_all_dimensions_and_ties_order_by_id_asc(pool: PgPool) -> TestResult {
        let student_a = Uuid::new_v4();
        let class_a = Uuid::new_v4();
        let sem_a = Uuid::new_v4();
        let mut matching_ids = seed_test_passes(&pool, student_a, class_a, sem_a).await?;

        let filter = ListGatePassesFilter {
            student_id: Some(student_a),
            classroom_id: Some(class_a),
            semester_id: Some(sem_a),
            pass_date: Some(jiff::civil::date(2026, 8, 15)),
            date_from: Some(jiff::civil::date(2026, 8, 14)),
            date_to: Some(jiff::civil::date(2026, 8, 16)),
            direction: Some(GatePassDirection::ExitReturn),
            status: Some(GatePassStatus::Out),
            search: Some("gigi".to_owned()),
            sort_by: GatePassSortBy::PassDate,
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
        matching_ids.sort();
        assert_eq!(actual, matching_ids);
        let fetched = find_by_id(&pool, matching_ids[0]).await?;
        assert_eq!(fetched.reason_category, GatePassReasonCategory::Family);
        Ok(())
    }
}
