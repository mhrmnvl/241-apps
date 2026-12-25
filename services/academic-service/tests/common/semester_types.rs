use sqlx::PgPool;
use uuid::Uuid;

pub(crate) async fn insert_semester_type(
    pool: &PgPool,
    name: &str,
    sequence: i32,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO semester_types (code, name, sequence)
         VALUES (CASE WHEN $2 % 2 = 1 THEN 'ODD' ELSE 'EVEN' END, $1, $2)
         ON CONFLICT (code) WHERE deleted_at IS NULL DO UPDATE SET code = EXCLUDED.code
         RETURNING id",
    )
    .bind(name)
    .bind(sequence)
    .fetch_one(pool)
    .await
}
