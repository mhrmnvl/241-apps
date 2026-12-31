use axum::http::StatusCode;
use service_kit::error::AppError;
use sqlx::PgPool;

#[sqlx::test(migrations = false)]
async fn only_explicit_trigger_codes_are_public(pool: PgPool) -> Result<(), sqlx::Error> {
    sqlx::query(
        "CREATE FUNCTION refuse_write(text, text) RETURNS void LANGUAGE plpgsql AS $$
         BEGIN RAISE EXCEPTION USING ERRCODE = $1, MESSAGE = $2; END $$",
    )
    .execute(&pool)
    .await?;
    for (state, message, status, code) in [
        (
            "P0001",
            "ROW_BUSY",
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_SERVER_ERROR",
        ),
        (
            "P4090",
            "",
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_SERVER_ERROR",
        ),
        (
            "P4090",
            "unsafe detail",
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_SERVER_ERROR",
        ),
        (
            "P4090",
            "ROW:42",
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_SERVER_ERROR",
        ),
        ("P4090", "ROW_42_BUSY", StatusCode::CONFLICT, "ROW_42_BUSY"),
    ] {
        let result = sqlx::query("SELECT refuse_write($1, $2)")
            .bind(state)
            .bind(message)
            .execute(&pool)
            .await;
        let Err(error) = result else {
            return Err(sqlx::Error::RowNotFound);
        };
        let error = AppError::from(error);
        assert_eq!(error.status_code(), status, "{message}");
        assert_eq!(error.into_refusal().code, code);
    }
    Ok(())
}
