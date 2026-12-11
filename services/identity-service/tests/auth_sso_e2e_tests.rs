use std::collections::HashMap;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE, COOKIE, HOST, ORIGIN, SET_COOKIE};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use identity_service::catalog;
use identity_service::config::IdentityConfig;
use identity_service::modules::{audit_logs, auth, sso};
use identity_service::state::IdentityState;
use jiff::{SignedDuration, Timestamp};
use jiff_sqlx::ToSqlx;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PROV_TOKEN: &str = "test-provisioning-token-32-chars!!";

fn test_config() -> Result<IdentityConfig, Box<dyn std::error::Error>> {
    let map = HashMap::from([
        ("DATABASE_URL".to_owned(), "postgresql://mts241:mts241@127.0.0.1:5433/postgres".to_owned()),
        ("NODE_ENV".to_owned(), "development".to_owned()),
        ("JWT_SECRET".to_owned(), "test-jwt-secret-key-at-least-32-bytes".to_owned()),
        ("PROVISIONING_SERVICE_TOKEN".to_owned(), PROV_TOKEN.to_owned()),
        ("FRONTEND_URL".to_owned(), "http://localhost:5180".to_owned()),
        ("SSO_ACCOUNTS_ORIGIN".to_owned(), "http://localhost:5180".to_owned()),
        (
            "SSO_APPS".to_owned(),
            "account=http://localhost:5180/oauth/callback,library=http://localhost:5183/oauth/callback,counseling=http://localhost:5185/oauth/callback,correspondence=http://localhost:5184/oauth/callback,admission=http://localhost:5186/oauth/callback".to_owned(),
        ),
    ]);
    Ok(IdentityConfig::from_map(&map)?)
}

fn build_auth_app(pool: PgPool) -> Result<(Router, IdentityState), Box<dyn std::error::Error>> {
    let state = IdentityState::from_config(pool, test_config()?, reqwest::Client::new());
    let app = auth::router().with_state(state.clone());
    Ok((app, state))
}

async fn seed_user(
    pool: &PgPool,
    identifier: &str,
    password_hash: Option<&str>,
    role_code: &str,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO users (id, identifier, password_hash, is_active) VALUES ($1, $2, $3, true)",
    )
    .bind(id)
    .bind(identifier)
    .bind(password_hash)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id) SELECT $1, id FROM roles WHERE code = $2",
    )
    .bind(id)
    .bind(role_code)
    .execute(pool)
    .await?;
    Ok(id)
}

async fn post_json(
    app: &Router,
    uri: &str,
    body: &Value,
    extra: &[(&str, &str)],
) -> Result<(StatusCode, HeaderMap, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(CONTENT_TYPE, "application/json")
        .header(HOST, "localhost:3000")
        .header(ORIGIN, "http://localhost:5180");
    for (k, v) in extra {
        builder = builder.header(*k, *v);
    }
    let resp = app
        .clone()
        .oneshot(builder.body(Body::from(body.to_string()))?)
        .await?;
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?;
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, headers, json))
}

fn cookie_pair(headers: &HeaderMap, name: &str) -> Option<String> {
    let prefix = format!("{name}=");
    headers.get_all(SET_COOKIE).iter().find_map(|v| {
        let pair = v.to_str().ok()?.split(';').next()?;
        pair.starts_with(&prefix).then(|| pair.to_owned())
    })
}

#[sqlx::test(migrations = "./migrations")]
async fn auth_login_upgrades_bcrypt_and_rejects_staff(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let (app, _) = build_auth_app(pool.clone())?;
    let staff_hash = bcrypt::hash("StaffPass123!", 4)?;
    seed_user(&pool, "staff.user", Some(&staff_hash), "TEACHER").await?;
    let (s_status, _, s_body) = post_json(
        &app,
        "/auth/login",
        &json!({ "identifier": "staff.user", "password": "StaffPass123!" }),
        &[],
    )
    .await?;
    assert_eq!(s_status, StatusCode::FORBIDDEN);
    assert_eq!(s_body["message"], "Staf masuk lewat akun sekolah");

    let app_hash = bcrypt::hash("ApplicantPass123!", 4)?;
    let applicant_id = seed_user(&pool, "pendaftar@test.id", Some(&app_hash), "APPLICANT").await?;
    let (status, headers, body) = post_json(
        &app,
        "/auth/login",
        &json!({ "identifier": "pendaftar@test.id", "password": "ApplicantPass123!" }),
        &[],
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert!(body["data"]["accessToken"].is_string());
    assert!(cookie_pair(&headers, "refresh_token").is_some());

    let upgraded: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(applicant_id)
        .fetch_one(&pool)
        .await?;
    assert!(upgraded.starts_with("$argon2id$"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn auth_refresh_grace_and_reuse_revocation(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let (app, _) = build_auth_app(pool.clone())?;
    let hash = bcrypt::hash("Pass123456!", 4)?;
    seed_user(&pool, "app.refresh", Some(&hash), "APPLICANT").await?;

    let (_, lh, _) = post_json(
        &app,
        "/auth/login",
        &json!({ "identifier": "app.refresh", "password": "Pass123456!" }),
        &[],
    )
    .await?;
    let c1 = cookie_pair(&lh, "refresh_token").ok_or("missing c1")?;

    let (r1, rh1, rb1) =
        post_json(&app, "/auth/refresh", &json!({}), &[(COOKIE.as_str(), &c1)]).await?;
    assert_eq!(r1, StatusCode::OK);
    assert!(rb1["data"]["accessToken"].is_string());
    let c2 = cookie_pair(&rh1, "refresh_token").ok_or("missing c2")?;
    assert_ne!(c1, c2);

    let (grace, gh, _) =
        post_json(&app, "/auth/refresh", &json!({}), &[(COOKIE.as_str(), &c1)]).await?;
    assert_eq!(grace, StatusCode::OK);
    assert!(cookie_pair(&gh, "refresh_token").is_none());

    sqlx::query("UPDATE auth_sessions SET previous_rotated_at = $1")
        .bind((Timestamp::now() - SignedDuration::from_secs(60)).to_sqlx())
        .execute(&pool)
        .await?;
    let (reuse, _, _) =
        post_json(&app, "/auth/refresh", &json!({}), &[(COOKIE.as_str(), &c1)]).await?;
    assert_eq!(reuse, StatusCode::UNAUTHORIZED);
    let (revoked, _, _) =
        post_json(&app, "/auth/refresh", &json!({}), &[(COOKIE.as_str(), &c2)]).await?;
    assert_eq!(revoked, StatusCode::UNAUTHORIZED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn auth_logout_clears_cookies_and_revokes_session(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let (app, state) = build_auth_app(pool.clone())?;
    let hash = state.password.hash("Pass123456!").await?;
    seed_user(&pool, "app.logout", Some(&hash), "APPLICANT").await?;

    let (_, lh, lb) = post_json(
        &app,
        "/auth/login",
        &json!({ "identifier": "app.logout", "password": "Pass123456!" }),
        &[],
    )
    .await?;
    let access = lb["data"]["accessToken"].as_str().ok_or("no access")?;
    let c1 = cookie_pair(&lh, "refresh_token").ok_or("missing cookie")?;

    let (st, headers, _) = post_json(
        &app,
        "/auth/logout",
        &json!({}),
        &[(AUTHORIZATION.as_str(), &format!("Bearer {access}"))],
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let cleared: Vec<String> = headers
        .get_all(SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok().map(ToOwned::to_owned))
        .collect();
    assert!(
        cleared
            .iter()
            .any(|c| c.starts_with("refresh_token=") && c.contains("Max-Age=0"))
    );
    assert!(
        cleared
            .iter()
            .any(|c| c.starts_with("sso_session=") && c.contains("Max-Age=0"))
    );

    let (after, _, _) =
        post_json(&app, "/auth/refresh", &json!({}), &[(COOKIE.as_str(), &c1)]).await?;
    assert_eq!(after, StatusCode::UNAUTHORIZED);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn auth_introspect_me_and_change_password(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let (app, state) = build_auth_app(pool.clone())?;
    let hash = state.password.hash("OldSecret123!").await?;
    let uid = seed_user(&pool, "app.me", Some(&hash), "APPLICANT").await?;

    let (_, _, la) = post_json(
        &app,
        "/auth/login",
        &json!({ "identifier": "app.me", "password": "OldSecret123!" }),
        &[],
    )
    .await?;
    let (_, _, lb) = post_json(
        &app,
        "/auth/login",
        &json!({ "identifier": "app.me", "password": "OldSecret123!" }),
        &[],
    )
    .await?;
    let ta = la["data"]["accessToken"].as_str().ok_or("no a")?;
    let tb = lb["data"]["accessToken"].as_str().ok_or("no b")?;
    let bearer_a = format!("Bearer {ta}");

    assert_eq!(
        post_json(&app, "/auth/introspect", &json!({ "token": ta }), &[])
            .await?
            .0,
        StatusCode::UNAUTHORIZED
    );
    let (io, _, ib) = post_json(
        &app,
        "/auth/introspect",
        &json!({ "token": ta }),
        &[("x-provisioning-token", PROV_TOKEN)],
    )
    .await?;
    assert_eq!(io, StatusCode::OK);
    assert_eq!(ib["data"]["active"], true);
    assert_eq!(ib["data"]["userId"], uid.to_string());

    let me_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/auth/me")
                .header(AUTHORIZATION, &bearer_a)
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(me_resp.status(), StatusCode::OK);

    assert_eq!(
        post_json(
            &app,
            "/auth/change-password",
            &json!({ "currentPassword": "Wrong", "newPassword": "NewSecret123!" }),
            &[(AUTHORIZATION.as_str(), &bearer_a)]
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        post_json(
            &app,
            "/auth/change-password",
            &json!({ "currentPassword": "OldSecret123!", "newPassword": "OldSecret123!" }),
            &[(AUTHORIZATION.as_str(), &bearer_a)]
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        post_json(
            &app,
            "/auth/change-password",
            &json!({ "currentPassword": "OldSecret123!", "newPassword": "NewSecret123!" }),
            &[(AUTHORIZATION.as_str(), &bearer_a)]
        )
        .await?
        .0,
        StatusCode::OK
    );

    let (_, _, ia) = post_json(
        &app,
        "/auth/introspect",
        &json!({ "token": ta }),
        &[("x-provisioning-token", PROV_TOKEN)],
    )
    .await?;
    let (_, _, ib2) = post_json(
        &app,
        "/auth/introspect",
        &json!({ "token": tb }),
        &[("x-provisioning-token", PROV_TOKEN)],
    )
    .await?;
    assert_eq!(ia["data"]["active"], true);
    assert_eq!(ib2["data"]["active"], false);
    Ok(())
}

fn build_auth_sso_app(pool: PgPool) -> Result<(Router, IdentityState), Box<dyn std::error::Error>> {
    let state = IdentityState::from_config(pool, test_config()?, reqwest::Client::new());
    let app = auth::router()
        .merge(sso::router())
        .merge(audit_logs::router())
        .with_state(state.clone());
    Ok((app, state))
}

#[sqlx::test(migrations = "./migrations")]
async fn sso_login_rejects_applicant_and_upgrades_staff_bcrypt(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let (app, _) = build_auth_sso_app(pool.clone())?;
    let app_hash = bcrypt::hash("ApplicantPass123!", 4)?;
    seed_user(&pool, "only.applicant", Some(&app_hash), "APPLICANT").await?;
    let (rej, _, _) = post_json(
        &app,
        "/sso/login",
        &json!({ "identifier": "only.applicant", "password": "ApplicantPass123!" }),
        &[],
    )
    .await?;
    assert_eq!(rej, StatusCode::FORBIDDEN);

    let lib_hash = bcrypt::hash("LibPass123!", 4)?;
    let lib_uid = seed_user(&pool, "pustakawan", Some(&lib_hash), "LIBRARIAN").await?;
    let (ok, lh, _) = post_json(
        &app,
        "/sso/login",
        &json!({ "identifier": "pustakawan", "password": "LibPass123!" }),
        &[],
    )
    .await?;
    assert_eq!(ok, StatusCode::NO_CONTENT);
    assert!(cookie_pair(&lh, "sso_session").is_some());
    let upgraded: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(lib_uid)
        .fetch_one(&pool)
        .await?;
    assert!(upgraded.starts_with("$argon2id$"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn sso_pkce_authorize_exchange_and_replay_revokes_family(pool: PgPool) -> TestResult {
    use axum::http::header::LOCATION;
    catalog::sync::sync_catalog(&pool).await?;
    let (app, state) = build_auth_sso_app(pool.clone())?;
    let lib_hash = state.password.hash("LibPass123!").await?;
    seed_user(&pool, "pustakawan.pkce", Some(&lib_hash), "LIBRARIAN").await?;
    let (_, lh, _) = post_json(
        &app,
        "/sso/login",
        &json!({ "identifier": "pustakawan.pkce", "password": "LibPass123!" }),
        &[],
    )
    .await?;
    let sso_cookie = cookie_pair(&lh, "sso_session").ok_or("missing sso_session")?;
    let verifier = "pkce-verifier-secret-string-at-least-43-chars-1234567890";
    let challenge = sso::policy::pkce_s256_challenge(verifier);

    let denied_uri = format!(
        "/sso/authorize?app=counseling&redirect_uri=http%3A%2F%2Flocalhost%3A5185%2Foauth%2Fcallback&code_challenge={challenge}&state=st1"
    );
    let denied = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(denied_uri)
                .header(COOKIE, &sso_cookie)
                .body(Body::empty())?,
        )
        .await?;
    assert!(
        denied
            .headers()
            .get(LOCATION)
            .and_then(|v| v.to_str().ok())
            .ok_or("loc")?
            .contains("?denied=counseling")
    );

    let ok_uri = format!(
        "/sso/authorize?app=library&redirect_uri=http%3A%2F%2Flocalhost%3A5183%2Foauth%2Fcallback&code_challenge={challenge}&state=st2"
    );
    let authz = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(ok_uri)
                .header(COOKIE, &sso_cookie)
                .body(Body::empty())?,
        )
        .await?;
    let loc = authz
        .headers()
        .get(LOCATION)
        .and_then(|v| v.to_str().ok())
        .ok_or("loc2")?;
    let code = reqwest::Url::parse(loc)?
        .query_pairs()
        .find(|(k, _)| k == "code")
        .map(|(_, v)| v.into_owned())
        .ok_or("no code")?;

    let ex_body = json!({ "code": code, "code_verifier": verifier, "redirect_uri": "http://localhost:5183/oauth/callback" });
    let (ex_st, ex_h, ex_j) = post_json(
        &app,
        "/sso/exchange",
        &ex_body,
        &[(ORIGIN.as_str(), "http://localhost:5183")],
    )
    .await?;
    assert_eq!(ex_st, StatusCode::OK);
    assert!(cookie_pair(&ex_h, "refresh_token").is_some());
    let access = ex_j["data"]["accessToken"].as_str().ok_or("no access")?;

    let (replay, _, _) = post_json(
        &app,
        "/sso/exchange",
        &ex_body,
        &[(ORIGIN.as_str(), "http://localhost:5183")],
    )
    .await?;
    assert_eq!(replay, StatusCode::BAD_REQUEST);
    let (_, _, intr) = post_json(
        &app,
        "/auth/introspect",
        &json!({ "token": access }),
        &[("x-provisioning-token", PROV_TOKEN)],
    )
    .await?;
    assert_eq!(intr["data"]["active"], false);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn sso_apps_accounts_redirect_and_audit_ingest(pool: PgPool) -> TestResult {
    use axum::http::header::LOCATION;
    catalog::sync::sync_catalog(&pool).await?;
    let (app, state) = build_auth_sso_app(pool.clone())?;
    let hash = state.password.hash("AdminPass123!").await?;
    let uid = seed_user(&pool, "super.test", Some(&hash), "SUPER_ADMIN").await?;
    let sid = Uuid::new_v4();
    let exp = (Timestamp::now() + SignedDuration::from_hours(24)).to_sqlx();
    sqlx::query("INSERT INTO auth_sessions (id, user_id, token_hash, expires_at, absolute_expires_at) VALUES ($1, $2, 'h', $3, $3)")
        .bind(sid).bind(uid).bind(exp).execute(&pool).await?;
    let tok = state
        .jwt
        .sign_access(&uid.to_string(), &sid.to_string(), "super.test", &[], &[])?;

    let apps_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/sso/apps")
                .header(AUTHORIZATION, format!("Bearer {tok}"))
                .body(Body::empty())?,
        )
        .await?;
    let apps_json: Value =
        serde_json::from_slice(&to_bytes(apps_resp.into_body(), usize::MAX).await?)?;
    let keys: Vec<&str> = apps_json["data"]
        .as_array()
        .ok_or("arr")?
        .iter()
        .filter_map(|v| v["key"].as_str())
        .collect();
    assert!(
        !keys.contains(&"account")
            && keys.contains(&"library")
            && keys.contains(&"counseling")
            && keys.contains(&"correspondence")
    );

    let safe = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/sso/accounts?path=%2Fprofile%3Ffrom%3Dlibrary")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(
        safe.headers().get(LOCATION).and_then(|v| v.to_str().ok()),
        Some("http://localhost:5180/profile?from=library")
    );
    let bad = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/sso/accounts?path=%2F%2Fevil.com")
                .body(Body::empty())?,
        )
        .await?;
    assert_eq!(
        bad.headers().get(LOCATION).and_then(|v| v.to_str().ok()),
        Some("http://localhost:5180/")
    );

    let (aud_st, _, aud_b) = post_json(
        &app, "/audit-logs", &json!({ "userId": uid, "action": "library.borrow", "resource": "loans", "metadata": { "ok": true } }),
        &[("x-provisioning-token", PROV_TOKEN)],
    ).await?;
    assert_eq!(aud_st, StatusCode::CREATED);
    assert_eq!(aud_b["data"]["action"], "library.borrow");
    Ok(())
}
