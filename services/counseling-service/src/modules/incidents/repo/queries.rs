use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::ethics::EthicsSeverity;
use crate::modules::incidents::domain::{IncidentKind, IncidentStatus};
use crate::modules::incidents::repo::{IncidentRecord, IncidentRecordRow};
use crate::modules::incidents::use_cases::list::ListIncidentsFilter;

pub(in crate::modules::incidents) struct EthicsRuleDefaults {
    pub severity: EthicsSeverity,
    pub points: i32,
}

#[derive(FromRow)]
struct EthicsRuleDefaultsRow {
    severity: String,
    points: i32,
}

const INCIDENT_COLUMNS: &str = "
    si.id, si.kind, si.student_id, si.student_user_id,
    si.student_nis_snapshot, si.student_name_snapshot,
    si.classroom_id, si.classroom_name_snapshot, si.semester_id,
    si.ethics_rule_id,
    er.code AS ethics_rule_code,
    er.article AS ethics_rule_article,
    er.title AS ethics_rule_title,
    si.occurred_on, si.occurred_time, si.severity, si.points,
    si.summary, si.chronology, si.location, si.action_taken, si.status,
    (SELECT COUNT(*) FROM incident_evidences ie WHERE ie.incident_id = si.id) AS evidence_count,
    si.reported_by_user_id, si.recorded_by_user_id,
    si.created_at, si.updated_at
";

const INCIDENT_FROM_WHERE: &str = "
    FROM student_incidents si
    LEFT JOIN ethics_rules er ON er.id = si.ethics_rule_id
    WHERE si.deleted_at IS NULL
      AND ($1::text IS NULL OR si.kind = $1)
      AND ($2::uuid IS NULL OR si.student_id = $2)
      AND ($3::uuid IS NULL OR si.classroom_id = $3)
      AND ($4::uuid IS NULL OR si.semester_id = $4)
      AND ($5::text IS NULL OR si.severity = $5)
      AND ($6::text IS NULL OR si.status = $6)
      AND ($7::date IS NULL OR si.occurred_on >= $7)
      AND ($8::date IS NULL OR si.occurred_on <= $8)
      AND ($9::text IS NULL
           OR si.student_name_snapshot ILIKE $9
           OR COALESCE(si.student_nis_snapshot, '') ILIKE $9
           OR COALESCE(si.classroom_name_snapshot, '') ILIKE $9
           OR si.summary ILIKE $9
           OR COALESCE(si.location, '') ILIKE $9
           OR COALESCE(er.code, '') ILIKE $9
           OR COALESCE(er.title, '') ILIKE $9)
";

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"))
}

pub(in crate::modules::incidents) async fn find_active_ethics_rule(
    pool: &PgPool,
    rule_id: Uuid,
) -> Result<EthicsRuleDefaults, AppError> {
    let row: Option<EthicsRuleDefaultsRow> = sqlx::query_as(
        "SELECT severity, points FROM ethics_rules WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(rule_id)
    .fetch_optional(pool)
    .await?;
    let row = row.ok_or_else(|| {
        AppError::bad_request_code("INVALID_REFERENCE", "Aturan kode etik tidak ditemukan")
    })?;
    Ok(EthicsRuleDefaults {
        severity: EthicsSeverity::from_db(&row.severity)?,
        points: row.points,
    })
}

pub(in crate::modules::incidents) async fn ensure_active_incident_exists(
    pool: &PgPool,
    id: Uuid,
) -> Result<IncidentKind, AppError> {
    let raw: Option<String> = sqlx::query_scalar(
        "SELECT kind FROM student_incidents WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let raw = raw.ok_or_else(|| AppError::not_found("Catatan insiden tidak ditemukan"))?;
    IncidentKind::from_db(&raw)
}

pub(in crate::modules::incidents) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<IncidentRecord, AppError> {
    let sql = format!(
        "SELECT {INCIDENT_COLUMNS}
         FROM student_incidents si
         LEFT JOIN ethics_rules er ON er.id = si.ethics_rule_id
         WHERE si.id = $1 AND si.deleted_at IS NULL"
    );
    let row: Option<IncidentRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let row = row.ok_or_else(|| AppError::not_found("Catatan insiden tidak ditemukan"))?;
    IncidentRecord::try_from(row)
}

async fn count_filtered(
    pool: &PgPool,
    filter: &ListIncidentsFilter,
    pattern: Option<&str>,
) -> Result<i64, AppError> {
    let sql = format!("SELECT COUNT(*) {INCIDENT_FROM_WHERE}");
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(filter.kind.map(IncidentKind::as_db))
        .bind(filter.student_id)
        .bind(filter.classroom_id)
        .bind(filter.semester_id)
        .bind(filter.severity.map(EthicsSeverity::as_db))
        .bind(filter.status.map(IncidentStatus::as_db))
        .bind((filter.date_from).map(jiff_sqlx::Date::from))
        .bind((filter.date_to).map(jiff_sqlx::Date::from))
        .bind(pattern)
        .fetch_one(pool)
        .await?;
    Ok(total)
}

pub(in crate::modules::incidents) async fn list_paged(
    pool: &PgPool,
    filter: &ListIncidentsFilter,
    page: NormalizedPagination,
) -> Result<(Vec<IncidentRecord>, i64), AppError> {
    let pattern = search_pattern(filter.search.as_deref());
    let total = count_filtered(pool, filter, pattern.as_deref()).await?;
    let order_col = filter.sort_by.as_sql_column();
    let order_dir = filter.sort_order.as_sql();
    let list_sql = format!(
        "SELECT {INCIDENT_COLUMNS}
         {INCIDENT_FROM_WHERE}
         ORDER BY {order_col} {order_dir}, si.id ASC
         LIMIT $10 OFFSET $11"
    );
    let rows: Vec<IncidentRecordRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(filter.kind.map(IncidentKind::as_db))
        .bind(filter.student_id)
        .bind(filter.classroom_id)
        .bind(filter.semester_id)
        .bind(filter.severity.map(EthicsSeverity::as_db))
        .bind(filter.status.map(IncidentStatus::as_db))
        .bind((filter.date_from).map(jiff_sqlx::Date::from))
        .bind((filter.date_to).map(jiff_sqlx::Date::from))
        .bind(pattern.as_deref())
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .into_iter()
        .map(IncidentRecord::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    use platform_core::pagination::{NormalizedPagination, SortOrder};

    use super::*;
    use crate::modules::incidents::domain::{IncidentSortBy, IncidentStatus};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    struct TestIncidentSeed<'a> {
        kind: &'a str,
        student_id: Uuid,
        classroom_id: Uuid,
        semester_id: Uuid,
        ethics_rule_id: Option<Uuid>,
        occurred_on: &'a str,
        severity: &'a str,
        status: &'a str,
        summary: &'a str,
    }

    async fn insert_test_incident(
        pool: &PgPool,
        seed: TestIncidentSeed<'_>,
    ) -> Result<Uuid, sqlx::Error> {
        let user_id = Uuid::new_v4();
        let date = (seed.occurred_on).parse::<Date>().unwrap_or_default();
        sqlx::query_scalar(
            "INSERT INTO student_incidents
                (kind, student_id, student_user_id, student_nis_snapshot, student_name_snapshot,
                 classroom_id, classroom_name_snapshot, semester_id, ethics_rule_id, occurred_on,
                 occurred_time, severity, points, summary, status, reported_by_user_id, recorded_by_user_id)
             VALUES ($1, $2, $3, '2026100', 'Budi Santoso', $4, 'VIII-B', $5, $6, $7,
                     '07:10', $8, 10, $9, $10, $3, $3)
             RETURNING id",
        )
        .bind(seed.kind)
        .bind(seed.student_id)
        .bind(user_id)
        .bind(seed.classroom_id)
        .bind(seed.semester_id)
        .bind(seed.ethics_rule_id)
        .bind(jiff_sqlx::Date::from(date))
        .bind(seed.severity)
        .bind(seed.summary)
        .bind(seed.status)
        .fetch_one(pool)
        .await
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn list_filters_all_dimensions_and_ties_order_by_id_asc(pool: PgPool) -> TestResult {
        let student_a = Uuid::new_v4();
        let student_b = Uuid::new_v4();
        let class_a = Uuid::new_v4();
        let class_b = Uuid::new_v4();
        let sem_a = Uuid::new_v4();
        let sem_b = Uuid::new_v4();

        let rule_id: Uuid = sqlx::query_scalar(
            "INSERT INTO ethics_rules (code, article, title, description, severity, points)
             VALUES ('ET-50', 'Pasal 3', 'Keterlambatan', 'Terlambat apel', 'LIGHT', 5)
             RETURNING id",
        )
        .fetch_one(&pool)
        .await?;

        let mut matching_ids = Vec::new();
        for idx in 0..3 {
            let summary = format!("Pelanggaran seragam #{idx}");
            let id = insert_test_incident(
                &pool,
                TestIncidentSeed {
                    kind: "VIOLATION",
                    student_id: student_a,
                    classroom_id: class_a,
                    semester_id: sem_a,
                    ethics_rule_id: Some(rule_id),
                    occurred_on: "2026-08-15",
                    severity: "MODERATE",
                    status: "FOLLOW_UP",
                    summary: &summary,
                },
            )
            .await?;
            matching_ids.push(id);
        }

        insert_test_incident(
            &pool,
            TestIncidentSeed {
                kind: "TARDINESS",
                student_id: student_a,
                classroom_id: class_a,
                semester_id: sem_a,
                ethics_rule_id: None,
                occurred_on: "2026-08-15",
                severity: "LIGHT",
                status: "OPEN",
                summary: "Terlambat pagi",
            },
        )
        .await?;
        insert_test_incident(
            &pool,
            TestIncidentSeed {
                kind: "VIOLATION",
                student_id: student_b,
                classroom_id: class_b,
                semester_id: sem_b,
                ethics_rule_id: None,
                occurred_on: "2026-08-10",
                severity: "SEVERE",
                status: "RESOLVED",
                summary: "Keluar tanpa izin",
            },
        )
        .await?;
        let deleted_id = insert_test_incident(
            &pool,
            TestIncidentSeed {
                kind: "VIOLATION",
                student_id: student_a,
                classroom_id: class_a,
                semester_id: sem_a,
                ethics_rule_id: Some(rule_id),
                occurred_on: "2026-08-15",
                severity: "MODERATE",
                status: "FOLLOW_UP",
                summary: "Pelanggaran seragam terhapus",
            },
        )
        .await?;
        sqlx::query("UPDATE student_incidents SET deleted_at = now() WHERE id = $1")
            .bind(deleted_id)
            .execute(&pool)
            .await?;

        let filter = ListIncidentsFilter {
            kind: Some(IncidentKind::Violation),
            student_id: Some(student_a),
            classroom_id: Some(class_a),
            semester_id: Some(sem_a),
            severity: Some(EthicsSeverity::Moderate),
            status: Some(IncidentStatus::FollowUp),
            date_from: Some(jiff::civil::date(2026, 8, 14)),
            date_to: Some(jiff::civil::date(2026, 8, 16)),
            search: Some("seragam".to_owned()),
            sort_by: IncidentSortBy::OccurredOn,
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
        matching_ids.sort();
        assert_eq!(actual, matching_ids);

        sqlx::query("UPDATE ethics_rules SET deleted_at = now() WHERE id = $1")
            .bind(rule_id)
            .execute(&pool)
            .await?;
        let fetched = find_by_id(&pool, matching_ids[0]).await?;
        assert_eq!(fetched.ethics_rule_code.as_deref(), Some("ET-50"));
        Ok(())
    }
}
