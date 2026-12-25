use sqlx::PgPool;
use uuid::Uuid;

pub async fn insert_semester_type(
    pool: &PgPool,
    name: &str,
    sequence: i32,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO semester_types (code, name, sequence)
         VALUES (CASE WHEN $2 % 2 = 1 THEN 'ODD' ELSE 'EVEN' END, $1, $2) RETURNING id",
    )
    .bind(name)
    .bind(sequence)
    .fetch_one(pool)
    .await
}
