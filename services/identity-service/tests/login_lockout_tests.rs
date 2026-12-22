mod auth_support;

use auth_support::{build_auth_app, post_json, seed_user};
use axum::{Router, http::StatusCode};
use identity_service::{
    catalog,
    modules::{accounts, sso, users},
    state::IdentityState,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

type Error = Box<dyn std::error::Error>;
type TestResult = Result<(), Error>;

async fn setup(pool: &PgPool) -> Result<(Router, IdentityState, Uuid), Error> {
    catalog::sync::sync_catalog(pool).await?;
    let (app, state) = build_auth_app(pool.clone())?;
    let hash = bcrypt::hash("valid passphrase", 4)?;
    let uid = seed_user(pool, "sample", Some(&hash), "APPLICANT").await?;
    let app = app
        .merge(sso::router().with_state(state.clone()))
        .merge(users::router().with_state(state.clone()));
    Ok((app, state, uid))
}

async fn attempt(app: &Router, route: &str, password: &str) -> Result<(StatusCode, Value), Error> {
    let (status, _, body) = post_json(
        app,
        route,
        &json!({"identifier":"sample", "password":password, "deviceId":"test-device"}),
        &[],
    )
    .await?;
    Ok((status, body))
}

async fn fail_five(app: &Router, minutes: i32) -> TestResult {
    for _ in 0..4 {
        assert_eq!(
            attempt(app, "/auth/login", "wrong").await?.0,
            StatusCode::UNAUTHORIZED
        );
    }
    let (status, body) = attempt(app, "/auth/login", "wrong").await?;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["code"], "ACCOUNT_LOCKED");
    assert_eq!(
        body["message"],
        format!("Terlalu banyak percobaan login. Coba lagi dalam {minutes} menit.")
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn lock_escalates_and_applies_to_all_password_entries(pool: PgPool) -> TestResult {
    let (app, _, _) = setup(&pool).await?;
    fail_five(&app, 15).await?;
    for route in ["/auth/login", "/auth/native/login", "/sso/login"] {
        let (status, body) = attempt(&app, route, "valid passphrase").await?;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(body["code"], "ACCOUNT_LOCKED");
    }
    sqlx::query("UPDATE login_lockouts SET locked_until = now() - interval '1 second'")
        .execute(&pool)
        .await?;
    fail_five(&app, 30).await?;
    sqlx::query("UPDATE login_lockouts SET locked_until = now() - interval '1 second', lock_level = 100, failed_count = 4").execute(&pool).await?;
    let (_, body) = attempt(&app, "/auth/login", "wrong").await?;
    assert_eq!(
        body["message"],
        "Terlalu banyak percobaan login. Coba lagi dalam 1440 menit."
    );
    sqlx::query(
        "UPDATE login_lockouts SET locked_until = now() - interval '1 second', failed_count = 3",
    )
    .execute(&pool)
    .await?;
    assert_eq!(
        attempt(&app, "/auth/login", "valid passphrase").await?.0,
        StatusCode::OK
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM login_lockouts WHERE failed_count <> 0 OR lock_level <> 0"
        )
        .fetch_one(&pool)
        .await?,
        0
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn unknown_account_has_no_counter_and_concurrent_failures_lock_once(
    pool: PgPool,
) -> TestResult {
    let (app, state, uid) = setup(&pool).await?;
    let (status, _, _) = post_json(
        &app,
        "/auth/login",
        &json!({"identifier":"missing","password":"wrong"}),
        &[],
    )
    .await?;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM login_lockouts")
            .fetch_one(&pool)
            .await?,
        0
    );
    sqlx::query("INSERT INTO login_lockouts (user_id, failed_count) VALUES ($1, 4)")
        .bind(uid)
        .execute(&pool)
        .await?;
    let (a, b) = tokio::join!(
        attempt(&app, "/auth/login", "wrong"),
        attempt(&app, "/auth/login", "wrong")
    );
    assert_eq!(a?.0, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(b?.0, StatusCode::TOO_MANY_REQUESTS);
    let row: (i32,i32,i64) = sqlx::query_as("SELECT failed_count, lock_level, (SELECT count(*) FROM audit_logs WHERE action='ACCOUNT_LOCKED') FROM login_lockouts").fetch_one(&pool).await?;
    assert_eq!(row, (0, 1, 1));
    accounts::use_cases::reset_passwords::execute(&state, &[uid]).await?;
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM login_lockouts")
            .fetch_one(&pool)
            .await?,
        0
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn unlock_requires_permission_and_records_actor(pool: PgPool) -> TestResult {
    let (app, state, uid) = setup(&pool).await?;
    fail_five(&app, 15).await?;
    let actor = seed_user(&pool, "manager", None, "APPLICANT").await?;
    let sid: Uuid = sqlx::query_scalar("INSERT INTO auth_sessions (user_id, token_hash, expires_at, absolute_expires_at) VALUES ($1, 'fixture', now()+interval '1 hour', now()+interval '1 day') RETURNING id").bind(actor).fetch_one(&pool).await?;
    let token = state
        .jwt
        .sign_access(&actor.to_string(), &sid.to_string(), "manager", &[], &[])?;
    let auth = format!("Bearer {token}");
    let path = format!("/users/{uid}/unlock");
    let headers = [("authorization", auth.as_str())];
    assert_eq!(
        post_json(&app, &path, &json!({}), &headers).await?.0,
        StatusCode::FORBIDDEN
    );
    sqlx::query("INSERT INTO role_permissions (role_id, permission_id) SELECT ur.role_id, p.id FROM user_roles ur CROSS JOIN permissions p WHERE ur.user_id=$1 AND p.code='users.update'").bind(actor).execute(&pool).await?;
    assert_eq!(
        post_json(&app, &path, &json!({}), &headers).await?.0,
        StatusCode::NO_CONTENT
    );
    let logged: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM audit_logs WHERE action='ACCOUNT_UNLOCKED' AND user_id=$1 AND resource_id=$2)").bind(actor).bind(uid).fetch_one(&pool).await?;
    assert!(logged);
    assert_eq!(
        attempt(&app, "/auth/login", "valid passphrase").await?.0,
        StatusCode::OK
    );
    Ok(())
}
