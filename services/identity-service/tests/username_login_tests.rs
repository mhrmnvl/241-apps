mod auth_support;

use auth_support::{build_auth_app, post_json, seed_user};
use axum::{Router, http::StatusCode};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use identity_service::catalog;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

type Error = Box<dyn std::error::Error>;
type TestResult = Result<(), Error>;

async fn profile(pool: &PgPool, user_id: Uuid, email: &str, nik: &str) -> TestResult {
    sqlx::query(
        "INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date, email)
         VALUES ($1, 'Sample', $2, 'MALE', 'Bandung', '2000-01-01', $3)",
    )
    .bind(user_id)
    .bind(nik)
    .bind(email)
    .execute(pool)
    .await?;
    Ok(())
}

async fn login(app: &Router, login: &str, password: &str) -> Result<(StatusCode, Value), Error> {
    let (status, _, body) = post_json(
        app,
        "/auth/login",
        &json!({"login": login, "password": password}),
        &[],
    )
    .await?;
    Ok((status, body))
}

async fn recovery(app: &Router, login: &str) -> Result<Value, Error> {
    let (status, _, body) =
        post_json(app, "/auth/forgot-password", &json!({"login": login}), &[]).await?;
    assert_eq!(status, StatusCode::OK);
    Ok(body)
}

#[sqlx::test(migrations = "./migrations")]
async fn mixed_case_username_and_profile_email_issue_canonical_username(
    pool: PgPool,
) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let (app, state) = build_auth_app(pool.clone())?;
    let hash = state.password.hash("valid passphrase").await?;
    let id = seed_user(&pool, "budi.santoso", Some(&hash), "APPLICANT").await?;
    profile(&pool, id, "budi@mail.com", "01").await?;
    for input in ["Budi.Santoso", "BUDI@MAIL.COM"] {
        let (status, body) = login(&app, input, "valid passphrase").await?;
        assert_eq!(status, StatusCode::OK);
        let user = &body["data"]["user"];
        assert_eq!(user["username"], "budi.santoso");
        assert!(user.get("identifier").is_none());
        let token = body["data"]["accessToken"]
            .as_str()
            .ok_or("missing token")?;
        let payload = token.split('.').nth(1).ok_or("missing claims")?;
        let claims: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(payload)?)?;
        assert_eq!(claims["username"], "budi.santoso");
        assert!(claims.get("identifier").is_none());
        assert!(recovery(&app, input).await?["data"]["debugToken"].is_string());
    }
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM password_reset_tokens WHERE user_id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(count, 2);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn wrong_unknown_and_inactive_are_indistinguishable(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let (app, _) = build_auth_app(pool.clone())?;
    let hash = bcrypt::hash("valid passphrase", 4)?;
    let id = seed_user(&pool, "active", Some(&hash), "APPLICANT").await?;
    profile(&pool, id, "active@example.org", "01").await?;
    let unknown = login(&app, "missing", "wrong").await?;
    assert_eq!(unknown.0, StatusCode::UNAUTHORIZED);
    assert_eq!(login(&app, "ACTIVE@example.org", "wrong").await?, unknown);
    sqlx::query("UPDATE users SET is_active = false WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await?;
    assert_eq!(login(&app, "Active", "valid passphrase").await?, unknown);
    assert_eq!(
        recovery(&app, "active@example.org").await?,
        recovery(&app, "unknown").await?
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn email_username_fallback_is_limited_and_fails_closed_on_collision(
    pool: PgPool,
) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let (app, _) = build_auth_app(pool.clone())?;
    let hash = bcrypt::hash("valid passphrase", 4)?;
    let address = "applicant@example.org";
    let applicant = seed_user(&pool, address, Some(&hash), "APPLICANT").await?;
    assert_eq!(
        login(&app, "APPLICANT@example.org", "valid passphrase")
            .await?
            .0,
        StatusCode::OK
    );
    assert!(recovery(&app, address).await?["data"]["debugToken"].is_string());
    let staff = seed_user(&pool, "staff@example.org", Some(&hash), "TEACHER").await?;
    let unknown = login(&app, "missing", "wrong").await?;
    let generic = recovery(&app, "missing").await?;
    assert_eq!(
        login(&app, "staff@example.org", "valid passphrase").await?,
        unknown
    );
    assert_eq!(recovery(&app, "staff@example.org").await?, generic);
    profile(&pool, staff, "Applicant@example.org", "02").await?;
    assert_eq!(login(&app, address, "valid passphrase").await?, unknown);
    assert_eq!(recovery(&app, address).await?, generic);
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM password_reset_tokens")
            .fetch_one(&pool)
            .await?,
        1
    );
    profile(&pool, applicant, "new@example.org", "03").await?;
    assert_eq!(
        login(&app, "NEW@example.org", "valid passphrase").await?.0,
        StatusCode::OK
    );
    assert_eq!(
        login(&app, address, "valid passphrase").await?.0,
        StatusCode::FORBIDDEN
    );
    Ok(())
}

#[sqlx::test(migrations = false)]
async fn duplicate_email_blocks_migration_then_retry_preserves_accounts(
    pool: PgPool,
) -> TestResult {
    sqlx::raw_sql(include_str!(
        "../migrations/0001_create_identity_schema.sql"
    ))
    .execute(&pool)
    .await?;
    sqlx::raw_sql(include_str!("../migrations/0002_add_login_lockouts.sql"))
        .execute(&pool)
        .await?;
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "INSERT INTO users (identifier) VALUES ('First'), ('Second') RETURNING id",
    )
    .fetch_all(&pool)
    .await?;
    profile(&pool, ids[0], "a@x.com", "01").await?;
    profile(&pool, ids[1], "A@x.com", "02").await?;
    let migration = include_str!("../migrations/0003_rename_identifier_to_username.sql");
    let mut tx = pool.begin().await?;
    let error = sqlx::raw_sql(migration)
        .execute(&mut *tx)
        .await
        .err()
        .ok_or("expected duplicate rejection")?;
    assert!(error.to_string().contains("profiles.email"));
    tx.rollback().await?;
    sqlx::query("UPDATE profiles SET email = NULL WHERE user_id = $1")
        .bind(ids[1])
        .execute(&pool)
        .await?;
    sqlx::raw_sql(migration).execute(&pool).await?;
    let names: Vec<String> = sqlx::query_scalar("SELECT username FROM users ORDER BY username")
        .fetch_all(&pool)
        .await?;
    assert_eq!(names, ["First", "Second"]);
    let err = sqlx::query("UPDATE profiles SET email = 'A@x.com' WHERE user_id = $1")
        .bind(ids[1])
        .execute(&pool)
        .await
        .err()
        .ok_or("expected unique email")?;
    assert_eq!(
        err.as_database_error().and_then(|e| e.constraint()),
        Some("profiles_email_lower_key")
    );
    let err = sqlx::query("INSERT INTO users (username) VALUES ('FIRST')")
        .execute(&pool)
        .await
        .err()
        .ok_or("expected unique username")?;
    assert_eq!(
        err.as_database_error().and_then(|e| e.constraint()),
        Some("users_username_lower_key")
    );
    Ok(())
}

#[sqlx::test(migrations = false)]
async fn migration_rejects_ambiguous_usernames_without_disclosing_them(pool: PgPool) -> TestResult {
    sqlx::raw_sql(include_str!(
        "../migrations/0001_create_identity_schema.sql"
    ))
    .execute(&pool)
    .await?;
    sqlx::query("INSERT INTO users (identifier) VALUES ('ExampleAccount'), ('exampleaccount')")
        .execute(&pool)
        .await?;
    let error = sqlx::raw_sql(include_str!(
        "../migrations/0003_rename_identifier_to_username.sql"
    ))
    .execute(&pool)
    .await
    .err()
    .ok_or("expected duplicate rejection")?;
    assert!(error.to_string().contains("users.identifier"));
    assert!(!error.to_string().to_lowercase().contains("exampleaccount"));
    Ok(())
}
