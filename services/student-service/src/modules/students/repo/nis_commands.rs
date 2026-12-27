use service_kit::error::AppError;
use sqlx::PgConnection;
use uuid::Uuid;

pub(crate) async fn clear(conn: &mut PgConnection, ids: &[Uuid]) -> Result<(), AppError> {
    sqlx::query("UPDATE students SET nis = '' WHERE id = ANY($1) AND deleted_at IS NULL")
        .bind(ids)
        .execute(conn)
        .await?;
    Ok(())
}

pub(crate) async fn find_taken(
    conn: &mut PgConnection,
    numbers: &[String],
) -> Result<Option<String>, AppError> {
    let taken = sqlx::query_scalar(
        "SELECT nis FROM students
         WHERE nis = ANY($1) AND deleted_at IS NULL
         ORDER BY nis LIMIT 1",
    )
    .bind(numbers)
    .fetch_optional(conn)
    .await?;
    Ok(taken)
}

pub(crate) async fn save(
    conn: &mut PgConnection,
    ids: &[Uuid],
    numbers: &[String],
) -> Result<Vec<Uuid>, AppError> {
    let saved = sqlx::query_scalar(
        "UPDATE students s SET nis = asked.nis
         FROM UNNEST($1::uuid[], $2::text[]) AS asked (id, nis)
         WHERE s.id = asked.id AND s.deleted_at IS NULL
         RETURNING s.id",
    )
    .bind(ids)
    .bind(numbers)
    .fetch_all(conn)
    .await?;
    Ok(saved)
}
