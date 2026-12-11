use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::ethics::domain::{
    CreateEthicsRuleInput, EthicsRule, EthicsSeverity, ListEthicsFilter, UpdateEthicsRuleInput,
};

#[derive(FromRow)]
struct EthicsRuleRow {
    id: Uuid,
    code: String,
    article: String,
    title: String,
    description: String,
    severity: String,
    points: i32,
    default_sanction: Option<String>,
    is_active: bool,
    sort_order: i32,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

impl TryFrom<EthicsRuleRow> for EthicsRule {
    type Error = AppError;

    fn try_from(row: EthicsRuleRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            code: row.code,
            article: row.article,
            title: row.title,
            description: row.description,
            severity: EthicsSeverity::from_db(&row.severity)?,
            points: row.points,
            default_sanction: row.default_sanction,
            is_active: row.is_active,
            sort_order: row.sort_order,
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        })
    }
}

const RULE_COLUMNS: &str = "
    id, code, article, title, description, severity, points,
    default_sanction, is_active, sort_order, created_at, updated_at
";

fn search_pattern(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("%{value}%"))
}

pub(super) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<EthicsRule, AppError> {
    let sql =
        format!("SELECT {RULE_COLUMNS} FROM ethics_rules WHERE id = $1 AND deleted_at IS NULL");
    let row: Option<EthicsRuleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    let row = row.ok_or_else(|| AppError::not_found("Aturan kode etik tidak ditemukan"))?;
    EthicsRule::try_from(row)
}

pub(super) async fn list_paged(
    pool: &PgPool,
    filter: &ListEthicsFilter,
    page: NormalizedPagination,
) -> Result<(Vec<EthicsRule>, i64), AppError> {
    let severity = filter.severity.map(EthicsSeverity::as_db);
    let pattern = search_pattern(filter.search.as_deref());
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM ethics_rules
         WHERE deleted_at IS NULL
           AND ($1::text IS NULL OR severity = $1)
           AND ($2::bool IS NULL OR is_active = $2)
           AND ($3::text IS NULL OR code ILIKE $3 OR article ILIKE $3 OR title ILIKE $3 OR description ILIKE $3)",
    )
    .bind(severity)
    .bind(filter.is_active)
    .bind(&pattern)
    .fetch_one(pool)
    .await?;

    let order_col = filter.sort_by.as_sql_column();
    let order_dir = filter.sort_order.as_sql();
    let list_sql = format!(
        "SELECT {RULE_COLUMNS}
         FROM ethics_rules
         WHERE deleted_at IS NULL
           AND ($1::text IS NULL OR severity = $1)
           AND ($2::bool IS NULL OR is_active = $2)
           AND ($3::text IS NULL OR code ILIKE $3 OR article ILIKE $3 OR title ILIKE $3 OR description ILIKE $3)
         ORDER BY {order_col} {order_dir}, id ASC
         LIMIT $4 OFFSET $5"
    );
    let rows: Vec<EthicsRuleRow> = sqlx::query_as(sqlx::AssertSqlSafe(list_sql))
        .bind(severity)
        .bind(filter.is_active)
        .bind(&pattern)
        .bind(page.limit)
        .bind(page.offset)
        .fetch_all(pool)
        .await?;
    let items = rows
        .into_iter()
        .map(EthicsRule::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((items, total))
}

pub(super) async fn insert(
    pool: &PgPool,
    input: &CreateEthicsRuleInput,
) -> Result<EthicsRule, AppError> {
    let sql = format!(
        "INSERT INTO ethics_rules
            (code, article, title, description, severity, points, default_sanction, is_active, sort_order)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
         RETURNING {RULE_COLUMNS}"
    );
    let row: EthicsRuleRow = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(&input.code)
        .bind(&input.article)
        .bind(&input.title)
        .bind(&input.description)
        .bind(input.severity.as_db())
        .bind(input.points.unwrap_or(0))
        .bind(&input.default_sanction)
        .bind(input.is_active.unwrap_or(true))
        .bind(input.sort_order.unwrap_or(0))
        .fetch_one(pool)
        .await?;
    EthicsRule::try_from(row)
}

pub(super) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateEthicsRuleInput,
) -> Result<EthicsRule, AppError> {
    let sql = format!(
        "UPDATE ethics_rules
         SET code = COALESCE($2, code),
             article = COALESCE($3, article),
             title = COALESCE($4, title),
             description = COALESCE($5, description),
             severity = COALESCE($6, severity),
             points = COALESCE($7, points),
             default_sanction = CASE WHEN $8 THEN $9 ELSE default_sanction END,
             is_active = COALESCE($10, is_active),
             sort_order = COALESCE($11, sort_order),
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING {RULE_COLUMNS}"
    );
    let row: Option<EthicsRuleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(&input.code)
        .bind(&input.article)
        .bind(&input.title)
        .bind(&input.description)
        .bind(input.severity.map(EthicsSeverity::as_db))
        .bind(input.points)
        .bind(input.default_sanction.is_changed())
        .bind(input.default_sanction.value())
        .bind(input.is_active)
        .bind(input.sort_order)
        .fetch_optional(pool)
        .await?;
    let row = row.ok_or_else(|| AppError::not_found("Aturan kode etik tidak ditemukan"))?;
    EthicsRule::try_from(row)
}

pub(super) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE ethics_rules
         SET deleted_at = now(), updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("Aturan kode etik tidak ditemukan"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use platform_core::pagination::{NormalizedPagination, SortOrder};

    use super::*;
    use crate::modules::ethics::domain::{EthicsSeverity, EthicsSortBy};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn rule_input(
        code: &str,
        severity: EthicsSeverity,
        sort_order: i32,
        is_active: bool,
    ) -> CreateEthicsRuleInput {
        CreateEthicsRuleInput {
            code: code.to_owned(),
            article: "Pasal 2".to_owned(),
            title: format!("Aturan {code}"),
            description: format!("Deskripsi pelanggaran {code}"),
            severity,
            points: Some(10),
            default_sanction: Some("Pembinaan".to_owned()),
            is_active: Some(is_active),
            sort_order: Some(sort_order),
        }
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn duplicate_active_code_returns_conflict_and_soft_deleted_code_can_be_recreated(
        pool: PgPool,
    ) -> TestResult {
        let created = insert(&pool, &rule_input("ET-10", EthicsSeverity::Light, 1, true)).await?;
        assert_eq!(created.code, "ET-10");

        let dup_err = insert(&pool, &rule_input("ET-10", EthicsSeverity::Severe, 2, true))
            .await
            .err()
            .ok_or("expected duplicate active code conflict")?;
        assert_eq!(dup_err.status_code(), StatusCode::CONFLICT);
        assert!(matches!(
            dup_err,
            AppError::Conflict { code: Some(ref c), .. } if c == "DUPLICATE_RECORD"
        ));

        soft_delete(&pool, created.id).await?;
        assert_eq!(
            find_by_id(&pool, created.id)
                .await
                .err()
                .map(|e| e.status_code()),
            Some(StatusCode::NOT_FOUND)
        );

        let recreated = insert(
            &pool,
            &rule_input("ET-10", EthicsSeverity::Moderate, 3, true),
        )
        .await?;
        assert_ne!(recreated.id, created.id);
        Ok(())
    }

    #[sqlx::test(migrations = "./migrations")]
    async fn list_filters_by_severity_is_active_search_and_ties_order_by_id_asc(
        pool: PgPool,
    ) -> TestResult {
        let mut created_ids = Vec::new();
        for idx in 0..4 {
            let row = insert(
                &pool,
                &rule_input(&format!("ET-TIE-{idx}"), EthicsSeverity::Moderate, 10, true),
            )
            .await?;
            created_ids.push(row.id);
        }
        let inactive = insert(
            &pool,
            &rule_input("ET-OFF", EthicsSeverity::Severe, 1, false),
        )
        .await?;
        let deleted = insert(
            &pool,
            &rule_input("ET-DEL", EthicsSeverity::Moderate, 10, true),
        )
        .await?;
        soft_delete(&pool, deleted.id).await?;

        let filter = ListEthicsFilter {
            severity: Some(EthicsSeverity::Moderate),
            is_active: Some(true),
            search: Some("ET-TIE".to_owned()),
            sort_by: EthicsSortBy::SortOrder,
            sort_order: SortOrder::Asc,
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
        assert_eq!(p1.1, 4);
        assert_eq!(p1.0.len(), 2);
        assert_eq!(p2.0.len(), 2);

        let actual_ids: Vec<Uuid> = p1.0.into_iter().chain(p2.0).map(|r| r.id).collect();
        let mut expected_ids = created_ids;
        expected_ids.sort();
        assert_eq!(actual_ids, expected_ids);

        let inactive_filter = ListEthicsFilter {
            severity: Some(EthicsSeverity::Severe),
            is_active: Some(false),
            search: Some("ET-OFF".to_owned()),
            sort_by: EthicsSortBy::CreatedAt,
            sort_order: SortOrder::Desc,
        };
        let (off_items, off_total) = list_paged(
            &pool,
            &inactive_filter,
            NormalizedPagination {
                page: 1,
                limit: 20,
                offset: 0,
            },
        )
        .await?;
        assert_eq!(off_total, 1);
        assert_eq!(off_items[0].id, inactive.id);
        Ok(())
    }
}
