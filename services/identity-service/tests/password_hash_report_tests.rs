use std::process::Command;

use identity_service::shared::password::hash_argon2id_sync;
use sqlx::PgPool;

#[sqlx::test(migrations = "./migrations")]
async fn cli_reports_counts_only_without_starting_the_server(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error>> {
    let argon = hash_argon2id_sync("sample passphrase")?;
    let legacy = bcrypt::hash("sample passphrase", 4)?;
    sqlx::query("INSERT INTO users (username, password_hash) VALUES ('first',$1), ('second',$1), ('third',$2), ('fourth',NULL)")
        .bind(&argon).bind(&legacy).execute(&pool).await?;
    let name: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await?;
    let mut url = reqwest::Url::parse(&std::env::var("DATABASE_URL")?)?;
    url.set_path(&name);
    let output = Command::new(env!("CARGO_BIN_EXE_identity-service"))
        .env_clear()
        .env("DATABASE_URL", url.as_str())
        .arg("--report-password-hashes")
        .output()?;
    assert!(output.status.success());
    assert_eq!(output.stderr.len(), 0);
    assert!(output.stdout == b"argon2id=2 bcrypt=1 none=1\n");
    let preserved: bool =
        sqlx::query_scalar("SELECT password_hash = $1 FROM users WHERE username = 'third'")
            .bind(legacy)
            .fetch_one(&pool)
            .await?;
    assert!(preserved);
    Ok(())
}
