mod auth_support;

use auth_support::{build_auth_app, post_json, seed_user, test_config};
use axum::Router;
use axum::http::StatusCode;
use identity_service::catalog;
use identity_service::modules::profiles;
use identity_service::state::IdentityState;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

async fn refuse_writes(pool: &PgPool, table: &str, event: &str) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
        "CREATE FUNCTION refuse_write() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN RAISE EXCEPTION 'refused by the test'; END $$;
         CREATE TRIGGER refuse_write BEFORE {event} ON {table}
         FOR EACH ROW EXECUTE FUNCTION refuse_write();"
    )))
    .execute(pool)
    .await?;
    Ok(())
}

async fn log_in(app: &Router, password: &str) -> Result<String, Box<dyn std::error::Error>> {
    let body = json!({ "login": "budi.santoso", "password": password });
    let (_, _, login) = post_json(app, "/auth/login", &body, &[]).await?;
    let token = login["data"]["accessToken"].as_str().ok_or("no token")?;
    Ok(format!("Bearer {token}"))
}

#[sqlx::test(migrations = "./migrations")]
async fn a_password_changes_only_together_with_the_sign_out_elsewhere(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let (app, state) = build_auth_app(pool.clone())?;
    let hash = state.password.hash("CurrentSecret!").await?;
    let user = seed_user(&pool, "budi.santoso", Some(&hash), "APPLICANT").await?;
    log_in(&app, "CurrentSecret!").await?;
    let bearer = log_in(&app, "CurrentSecret!").await?;
    let change = json!({ "currentPassword": "CurrentSecret!", "newPassword": "kuda lari pagi" });
    let headers = [("authorization", bearer.as_str())];

    refuse_writes(&pool, "auth_sessions", "UPDATE").await?;
    let (status, _, _) = post_json(&app, "/auth/change-password", &change, &headers).await?;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    let kept: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(user)
        .fetch_one(&pool)
        .await?;
    assert_eq!(kept, hash);

    sqlx::query("DROP TRIGGER refuse_write ON auth_sessions")
        .execute(&pool)
        .await?;
    let (status, _, _) = post_json(&app, "/auth/change-password", &change, &headers).await?;
    assert_eq!(status, StatusCode::OK);
    let open: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM auth_sessions WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(user)
    .fetch_one(&pool)
    .await?;
    assert_eq!(open, 1);
    Ok(())
}

struct Resident {
    app: Router,
    bearer: String,
}

async fn resident(pool: &PgPool) -> Result<Resident, Box<dyn std::error::Error>> {
    catalog::sync::sync_catalog(pool).await?;
    let state = IdentityState::from_config(pool.clone(), test_config()?, reqwest::Client::new());
    let user = seed_user(pool, "budi.santoso", None, "TEACHER").await?;
    sqlx::query(
        "INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date)
         VALUES ($1, 'Budi', '3204010101900003', 'MALE', 'Garut', '1990-01-01')",
    )
    .bind(user)
    .execute(pool)
    .await?;
    let session = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO auth_sessions (id, user_id, token_hash, expires_at, absolute_expires_at)
         VALUES ($1, $2, 'fixture', now() + interval '1 hour', now() + interval '1 day')",
    )
    .bind(session)
    .bind(user)
    .execute(pool)
    .await?;
    let token = state.jwt.sign_access(
        &user.to_string(),
        &session.to_string(),
        "budi.santoso",
        &[],
        &[],
    )?;
    Ok(Resident {
        app: profiles::router().with_state(state),
        bearer: format!("Bearer {token}"),
    })
}

impl Resident {
    async fn add(&self, street: &str) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        let body = json!({
            "street": street, "rt": "01", "rw": "02", "village": "Cibiru", "district": "Cileunyi",
            "city": "Bandung", "province": "Jawa Barat", "postalCode": "40625", "isPrimary": true
        });
        let headers = [("authorization", self.bearer.as_str())];
        let (status, _, answer) =
            post_json(&self.app, "/profiles/me/addresses", &body, &headers).await?;
        Ok((status, answer))
    }
}

async fn primary_streets(pool: &PgPool) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT street FROM addresses WHERE is_primary AND deleted_at IS NULL")
        .fetch_all(pool)
        .await
}

#[sqlx::test(migrations = "./migrations")]
async fn a_failed_new_address_leaves_the_main_one(pool: PgPool) -> TestResult {
    let resident = resident(&pool).await?;
    let (status, body) = resident.add("Jl. Lama").await?;
    assert_eq!(status, StatusCode::CREATED, "{body}");

    refuse_writes(&pool, "addresses", "INSERT").await?;
    let (status, _) = resident.add("Jl. Baru").await?;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(primary_streets(&pool).await?, vec!["Jl. Lama".to_owned()]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn main_addresses_added_at_the_same_time_leave_one(pool: PgPool) -> TestResult {
    let resident = resident(&pool).await?;
    let (first, second, third) = tokio::try_join!(
        resident.add("Jl. A"),
        resident.add("Jl. B"),
        resident.add("Jl. C"),
    )?;

    for (status, body) in [first, second, third] {
        assert_eq!(status, StatusCode::CREATED, "{body}");
    }
    assert_eq!(primary_streets(&pool).await?.len(), 1);
    Ok(())
}
