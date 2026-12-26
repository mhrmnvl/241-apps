mod auth_support;

use auth_support::{build_auth_app, post_json, seed_user};
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::Request;
use axum::http::header::AUTHORIZATION;
use identity_service::catalog;
use identity_service::modules::{audit_logs, users};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

type Error = Box<dyn std::error::Error>;
type TestResult = Result<(), Error>;

const PASSPHRASE: &str = "valid passphrase";

struct World {
    app: Router,
    token: String,
    teacher: Uuid,
}

impl World {
    async fn start(pool: &PgPool) -> Result<Self, Error> {
        catalog::sync::sync_catalog(pool).await?;
        let (auth, state) = build_auth_app(pool.clone())?;
        let app = auth
            .merge(users::router().with_state(state.clone()))
            .merge(audit_logs::router().with_state(state.clone()));
        let hash = state.password.hash(PASSPHRASE).await?;
        let admin = seed_user(pool, "super.admin", Some(&hash), "APPLICANT").await?;
        let login = json!({ "login": "super.admin", "password": PASSPHRASE });
        let (_, _, body) = post_json(&app, "/auth/login", &login, &[]).await?;
        let token = body["data"]["accessToken"].as_str().ok_or("no token")?;
        add_role(pool, admin, "SUPER_ADMIN").await?;
        let teacher = seed_user(pool, "guru.budi", None, "TEACHER").await?;
        sqlx::query(
            "INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date)
             VALUES ($1, 'Budi Santoso', '3204010101900001', 'MALE', 'Bandung', '1990-01-01')",
        )
        .bind(teacher)
        .execute(pool)
        .await?;
        add_role(pool, teacher, "EMPLOYEE").await?;
        Ok(Self {
            token: token.to_owned(),
            app,
            teacher,
        })
    }

    async fn get(&self, uri: &str) -> Result<Value, Error> {
        let request = Request::get(uri)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .body(Body::empty())?;
        let response = tower::ServiceExt::oneshot(self.app.clone(), request).await?;
        let body = to_bytes(response.into_body(), usize::MAX).await?;
        Ok(serde_json::from_slice(&body)?)
    }
}

async fn add_role(pool: &PgPool, user: Uuid, code: &str) -> TestResult {
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id) SELECT $1, id FROM roles WHERE code = $2",
    )
    .bind(user)
    .bind(code)
    .execute(pool)
    .await?;
    Ok(())
}

fn role_codes(user: &Value) -> Vec<&str> {
    let roles = user["roles"].as_array().map_or(&[][..], Vec::as_slice);
    roles.iter().filter_map(|r| r["code"].as_str()).collect()
}

#[sqlx::test(migrations = "./migrations")]
async fn users_come_with_their_name_and_roles(pool: PgPool) -> TestResult {
    let world = World::start(&pool).await?;

    let list = world.get("/users?search=budi").await?;
    let one = world.get(&format!("/users/{}", world.teacher)).await?;
    for user in [&list["data"][0], &one["data"]] {
        assert_eq!(user["username"], "guru.budi");
        assert_eq!(user["name"], "Budi Santoso");
        let mut codes = role_codes(user);
        codes.sort_unstable();
        assert_eq!(codes, ["EMPLOYEE", "TEACHER"]);
        assert!(user["roles"][0]["name"].is_string());
        assert!(user.get("nik").is_none());
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_user_without_profile_or_role_has_no_name_and_no_roles(pool: PgPool) -> TestResult {
    let world = World::start(&pool).await?;
    let id = seed_user(&pool, "akun.kosong", None, "NO_SUCH_ROLE").await?;

    let user = world.get(&format!("/users/{id}")).await?;
    assert_eq!(user["data"]["name"], Value::Null);
    assert_eq!(user["data"]["roles"], json!([]));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn audit_logs_name_the_account_also_after_its_removal(pool: PgPool) -> TestResult {
    let world = World::start(&pool).await?;
    sqlx::query(
        "INSERT INTO audit_logs (user_id, action, resource) VALUES ($1, 'roles.update', 'roles'), (NULL, 'permissions.sync', 'permissions')",
    )
    .bind(world.teacher)
    .execute(&pool)
    .await?;
    sqlx::query("UPDATE users SET deleted_at = now() WHERE id = $1")
        .bind(world.teacher)
        .execute(&pool)
        .await?;

    let named = world.get("/audit-logs?action=roles.update").await?;
    assert_eq!(named["data"][0]["username"], "guru.budi");
    assert_eq!(named["data"][0]["userId"], json!(world.teacher));
    let system = world.get("/audit-logs?action=permissions.sync").await?;
    assert_eq!(system["data"][0]["username"], Value::Null);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_null_character_is_a_bad_request_and_not_a_server_error(pool: PgPool) -> TestResult {
    let world = World::start(&pool).await?;
    let body = world.get("/users?search=%00").await?;
    assert_eq!(body["statusCode"], 400);
    assert_eq!(body["code"], "INVALID_REQUEST");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_user_says_until_when_the_account_is_locked(pool: PgPool) -> TestResult {
    let world = World::start(&pool).await?;
    let one = format!("/users/{}", world.teacher);
    assert_eq!(world.get(&one).await?["data"]["lockedUntil"], Value::Null);

    sqlx::query(
        "INSERT INTO login_lockouts (user_id, lock_level, locked_until) VALUES ($1, 1, now() + interval '15 minutes')",
    )
    .bind(world.teacher)
    .execute(&pool)
    .await?;
    assert!(world.get(&one).await?["data"]["lockedUntil"].is_string());
    let list = world.get("/users?search=budi").await?;
    assert!(list["data"][0]["lockedUntil"].is_string());

    sqlx::query("UPDATE login_lockouts SET locked_until = now() - interval '1 minute'")
        .execute(&pool)
        .await?;
    assert_eq!(world.get(&one).await?["data"]["lockedUntil"], Value::Null);
    Ok(())
}
