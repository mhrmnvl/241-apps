use std::collections::HashMap;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{Method, Request, StatusCode};
use identity_service::catalog;
use identity_service::config::IdentityConfig;
use identity_service::modules::{audit_logs, auth, permissions, profiles, roles, sessions, users};
use identity_service::state::IdentityState;
use jiff::{SignedDuration, Timestamp};
use jiff_sqlx::ToSqlx;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn base_cfg() -> Result<IdentityConfig, Box<dyn std::error::Error>> {
    let map = HashMap::from([
        (
            "DATABASE_URL".to_owned(),
            "postgresql://mts241:mts241@127.0.0.1:5433/postgres".to_owned(),
        ),
        ("NODE_ENV".to_owned(), "development".to_owned()),
        (
            "JWT_SECRET".to_owned(),
            "test-jwt-secret-key-at-least-32-bytes".to_owned(),
        ),
        (
            "PROVISIONING_SERVICE_TOKEN".to_owned(),
            "test-provisioning-token-32-chars!!".to_owned(),
        ),
        (
            "SSO_ACCOUNTS_ORIGIN".to_owned(),
            "http://localhost:5180".to_owned(),
        ),
        (
            "SSO_APPS".to_owned(),
            "account=http://localhost:5180/oauth/callback".to_owned(),
        ),
    ]);
    Ok(IdentityConfig::from_map(&map)?)
}

fn build_app(state: IdentityState) -> Router {
    users::router()
        .merge(roles::router())
        .merge(permissions::router())
        .merge(sessions::router())
        .merge(audit_logs::router())
        .merge(profiles::router())
        .merge(auth::router())
        .with_state(state)
}

const PROV_TOKEN: &str = "test-provisioning-token-32-chars!!";

async fn send_prov(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("x-provisioning-token", PROV_TOKEN);
    let req = if let Some(val) = body {
        builder = builder.header(CONTENT_TYPE, "application/json");
        builder.body(Body::from(val.to_string()))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, parsed))
}

async fn seed_actor(
    pool: &PgPool,
    state: &IdentityState,
    identifier: &str,
    role_code: &str,
) -> Result<(Uuid, String), Box<dyn std::error::Error>> {
    let uid = Uuid::new_v4();
    let sid = Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, identifier, is_active) VALUES ($1, $2, true)")
        .bind(uid)
        .bind(identifier)
        .execute(pool)
        .await?;
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id) SELECT $1, id FROM roles WHERE code = $2",
    )
    .bind(uid)
    .bind(role_code)
    .execute(pool)
    .await?;
    let exp = (Timestamp::now() + SignedDuration::from_hours(24)).to_sqlx();
    sqlx::query(
        "INSERT INTO auth_sessions (id, user_id, token_hash, expires_at, absolute_expires_at)
         VALUES ($1, $2, 'h', $3, $3)",
    )
    .bind(sid)
    .bind(uid)
    .bind(exp)
    .execute(pool)
    .await?;
    let token = state
        .jwt
        .sign_access(&uid.to_string(), &sid.to_string(), identifier, &[], &[])?;
    Ok((uid, token))
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"));
    let req = if let Some(val) = body {
        builder = builder.header(CONTENT_TYPE, "application/json");
        builder.body(Body::from(val.to_string()))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, parsed))
}

#[sqlx::test(migrations = "./migrations")]
async fn users_crud_argon2_search_summary_and_session_revocation(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());
    let (_, admin_tok) = seed_actor(&pool, &state, "super_admin", "SUPER_ADMIN").await?;

    let (st, created) = send_json(
        &app,
        Method::POST,
        "/users",
        &admin_tok,
        Some(json!({ "identifier": "guru.baru", "password": "Password123!" })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    let uid = created["data"]["id"].as_str().ok_or("missing id")?;
    let hash: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1::uuid")
        .bind(uid)
        .fetch_one(&pool)
        .await?;
    assert!(hash.starts_with("$argon2id$"));

    let (dup, _) = send_json(
        &app,
        Method::POST,
        "/users",
        &admin_tok,
        Some(json!({ "identifier": "guru.baru", "password": "Password123!" })),
    )
    .await?;
    assert_eq!(dup, StatusCode::CONFLICT);

    let (pst, patched) = send_json(
        &app,
        Method::PATCH,
        &format!("/users/{uid}"),
        &admin_tok,
        Some(json!({ "identifier": "guru.updated", "password": "NewPassword123!" })),
    )
    .await?;
    assert_eq!(pst, StatusCode::OK);
    assert_eq!(patched["data"]["identifier"], "guru.updated");
    let hash2: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1::uuid")
        .bind(uid)
        .fetch_one(&pool)
        .await?;
    assert!(hash2.starts_with("$argon2id$"));
    assert_ne!(hash, hash2);

    verify_users_search_summary_and_delete(&pool, &app, &admin_tok, uid).await
}

async fn verify_users_search_summary_and_delete(
    pool: &PgPool,
    app: &Router,
    admin_tok: &str,
    uid: &str,
) -> TestResult {
    seed_profile_teacher_and_session(pool, uid).await?;

    let (lst, list_body) = send_json(
        app,
        Method::GET,
        "/users?roleCode=TEACHER&search=Salman",
        admin_tok,
        None,
    )
    .await?;
    assert_eq!(lst, StatusCode::OK);
    assert_eq!(list_body["meta"]["total"], 1);
    assert_eq!(list_body["data"][0]["id"], uid);

    let (sst, stats) = send_json(app, Method::GET, "/users/summary", admin_tok, None).await?;
    assert_eq!(sst, StatusCode::OK);
    assert_eq!(stats["data"]["total"], 2);
    assert_eq!(stats["data"]["active"], 2);

    verify_user_delete_revokes_sessions(pool, app, admin_tok, uid).await
}

async fn verify_user_delete_revokes_sessions(
    pool: &PgPool,
    app: &Router,
    admin_tok: &str,
    uid: &str,
) -> TestResult {
    let (dst, _) = send_json(
        app,
        Method::DELETE,
        &format!("/users/{uid}"),
        admin_tok,
        None,
    )
    .await?;
    assert_eq!(dst, StatusCode::NO_CONTENT);
    let active_sessions: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM auth_sessions WHERE user_id = $1::uuid AND revoked_at IS NULL",
    )
    .bind(uid)
    .fetch_one(pool)
    .await?;
    assert_eq!(active_sessions, 0);
    let (gst, _) = send_json(app, Method::GET, &format!("/users/{uid}"), admin_tok, None).await?;
    assert_eq!(gst, StatusCode::NOT_FOUND);
    Ok(())
}

async fn seed_profile_teacher_and_session(pool: &PgPool, uid: &str) -> TestResult {
    sqlx::query(
        "INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date)
         VALUES ($1::uuid, 'Ustadz Salman', '3204010101900001', 'MALE', 'Bandung', '1990-01-01')",
    )
    .bind(uid)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id) SELECT $1::uuid, id FROM roles WHERE code = 'TEACHER'",
    )
    .bind(uid)
    .execute(pool)
    .await?;
    let exp = (Timestamp::now() + SignedDuration::from_hours(12)).to_sqlx();
    sqlx::query(
        "INSERT INTO auth_sessions (user_id, token_hash, expires_at, absolute_expires_at)
         VALUES ($1::uuid, 'tok', $2, $2)",
    )
    .bind(uid)
    .bind(exp)
    .execute(pool)
    .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn roles_break_glass_isolation_and_custom_role_lifecycle(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());

    let (_, bg_tok) = seed_actor(&pool, &state, "bg_user", "SUPER_ADMIN").await?;
    let (mgr_uid, mgr_tok) = seed_actor(&pool, &state, "role_mgr", "OPERATOR").await?;
    grant_role_perms(&pool, mgr_uid).await?;
    let (target_uid, _) = seed_actor(&pool, &state, "target_u", "TEACHER").await?;

    let bg_role_id: Uuid = sqlx::query_scalar("SELECT id FROM roles WHERE code = 'SUPER_ADMIN'")
        .fetch_one(&pool)
        .await?;

    let (st_list, mgr_roles) = send_json(&app, Method::GET, "/roles", &mgr_tok, None).await?;
    assert_eq!(st_list, StatusCode::OK);
    let codes: Vec<&str> = mgr_roles["data"]
        .as_array()
        .ok_or("array")?
        .iter()
        .filter_map(|r| r["code"].as_str())
        .collect();
    assert!(!codes.contains(&"SUPER_ADMIN"));

    let (st_get, _) = send_json(
        &app,
        Method::GET,
        &format!("/roles/{bg_role_id}"),
        &mgr_tok,
        None,
    )
    .await?;
    assert_eq!(st_get, StatusCode::NOT_FOUND);
    let (st_asg, _) = send_json(
        &app,
        Method::POST,
        &format!("/roles/{bg_role_id}/assign"),
        &mgr_tok,
        Some(json!({ "userId": target_uid })),
    )
    .await?;
    assert_eq!(st_asg, StatusCode::NOT_FOUND);

    let (st_bg_get, _) = send_json(
        &app,
        Method::GET,
        &format!("/roles/{bg_role_id}"),
        &bg_tok,
        None,
    )
    .await?;
    assert_eq!(st_bg_get, StatusCode::OK);
    let (st_bg_patch, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/roles/{bg_role_id}"),
        &bg_tok,
        Some(json!({ "name": "Hacked" })),
    )
    .await?;
    assert_eq!(st_bg_patch, StatusCode::FORBIDDEN);

    verify_structural_delete_and_custom_role(&pool, &app, &bg_tok, target_uid).await
}

async fn grant_role_perms(pool: &PgPool, user_id: Uuid) -> TestResult {
    let custom_role: Uuid = sqlx::query_scalar(
        "INSERT INTO roles (name, code, is_system) VALUES ('Role Mgr', 'ROLE_MGR_TEST', false) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    sqlx::query(
        "INSERT INTO role_permissions (role_id, permission_id)
         SELECT $1, id FROM permissions WHERE code IN ('roles.read', 'roles.create', 'roles.update', 'roles.delete', 'roles.assign')",
    )
    .bind(custom_role)
    .execute(pool)
    .await?;
    sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2)")
        .bind(user_id)
        .bind(custom_role)
        .execute(pool)
        .await?;
    Ok(())
}

async fn verify_structural_delete_and_custom_role(
    pool: &PgPool,
    app: &Router,
    bg_tok: &str,
    target_uid: Uuid,
) -> TestResult {
    let teacher_role_id: Uuid = sqlx::query_scalar("SELECT id FROM roles WHERE code = 'TEACHER'")
        .fetch_one(pool)
        .await?;
    let (st_del_sys, _) = send_json(
        app,
        Method::DELETE,
        &format!("/roles/{teacher_role_id}"),
        bg_tok,
        None,
    )
    .await?;
    assert_eq!(st_del_sys, StatusCode::FORBIDDEN);

    let perm_ids: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM permissions ORDER BY code ASC LIMIT 2")
            .fetch_all(pool)
            .await?;
    let (st_cr, created) = send_json(
        app,
        Method::POST,
        "/roles",
        bg_tok,
        Some(json!({ "name": "Koordinator Lab", "code": "LAB_COORD", "permissionIds": [perm_ids[0]] })),
    )
    .await?;
    assert_eq!(st_cr, StatusCode::CREATED);
    let rid = created["data"]["id"].as_str().ok_or("missing role id")?;
    assert_eq!(
        created["data"]["permissions"]
            .as_array()
            .ok_or("arr")?
            .len(),
        1
    );

    let (st_patch, updated) = send_json(
        app,
        Method::PATCH,
        &format!("/roles/{rid}"),
        bg_tok,
        Some(json!({ "name": "Koordinator Lab Baru", "permissionIds": [perm_ids[1]] })),
    )
    .await?;
    assert_eq!(st_patch, StatusCode::OK);
    assert_eq!(
        updated["data"]["permissions"][0]["id"],
        perm_ids[1].to_string()
    );

    verify_role_assignment_and_delete(app, bg_tok, rid, target_uid).await
}

async fn verify_role_assignment_and_delete(
    app: &Router,
    bg_tok: &str,
    rid: &str,
    target_uid: Uuid,
) -> TestResult {
    let (st_a, _) = send_json(
        app,
        Method::POST,
        &format!("/roles/{rid}/assign"),
        bg_tok,
        Some(json!({ "userId": target_uid })),
    )
    .await?;
    assert_eq!(st_a, StatusCode::OK);
    let (st_dup, _) = send_json(
        app,
        Method::POST,
        &format!("/roles/{rid}/assign"),
        bg_tok,
        Some(json!({ "userId": target_uid })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    let (st_revoke, _) = send_json(
        app,
        Method::DELETE,
        &format!("/roles/{rid}/users/{target_uid}"),
        bg_tok,
        None,
    )
    .await?;
    assert_eq!(st_revoke, StatusCode::NO_CONTENT);
    let (st_rm, _) = send_json(app, Method::DELETE, &format!("/roles/{rid}"), bg_tok, None).await?;
    assert_eq!(st_rm, StatusCode::NO_CONTENT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn permissions_catalog_crud_sync_and_role_assignment(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());
    let (_, bg_tok) = seed_actor(&pool, &state, "perm_admin", "SUPER_ADMIN").await?;

    let (st_list, list_body) = send_json(&app, Method::GET, "/permissions", &bg_tok, None).await?;
    assert_eq!(st_list, StatusCode::OK);
    let items = list_body["data"].as_array().ok_or("array")?;
    assert_eq!(items.len(), 499);
    assert!(
        items
            .iter()
            .any(|p| p["code"] == "library-catalog.read" && p["app"] == "library")
    );

    let (st_cr, created) = send_json(
        &app,
        Method::POST,
        "/permissions",
        &bg_tok,
        Some(json!({ "module": "inventory", "action": "export-custom", "description": "Export" })),
    )
    .await?;
    assert_eq!(st_cr, StatusCode::CREATED);
    assert_eq!(created["data"]["code"], "inventory.export-custom");
    let pid = created["data"]["id"].as_str().ok_or("pid")?;

    let (st_dup, _) = send_json(
        &app,
        Method::POST,
        "/permissions",
        &bg_tok,
        Some(json!({ "module": "inventory", "action": "export-custom" })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);

    let (st_patch, patched) = send_json(
        &app,
        Method::PATCH,
        &format!("/permissions/{pid}"),
        &bg_tok,
        Some(json!({ "description": "Export CSV" })),
    )
    .await?;
    assert_eq!(st_patch, StatusCode::OK);
    assert_eq!(patched["data"]["description"], "Export CSV");

    let custom_role: Uuid = sqlx::query_scalar(
        "INSERT INTO roles (name, code, is_system) VALUES ('Temp', 'TEMP_PERM_TEST', false) RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    let (st_a, _) = send_json(
        &app,
        Method::POST,
        &format!("/permissions/roles/{custom_role}"),
        &bg_tok,
        Some(json!({ "permissionId": pid })),
    )
    .await?;
    assert_eq!(st_a, StatusCode::OK);
    let (st_a2, _) = send_json(
        &app,
        Method::POST,
        &format!("/permissions/roles/{custom_role}"),
        &bg_tok,
        Some(json!({ "permissionId": pid })),
    )
    .await?;
    assert_eq!(st_a2, StatusCode::CONFLICT);
    let (st_rm, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/permissions/roles/{custom_role}/permissions/{pid}"),
        &bg_tok,
        None,
    )
    .await?;
    assert_eq!(st_rm, StatusCode::NO_CONTENT);
    let (st_sync, sync_body) =
        send_json(&app, Method::POST, "/permissions/sync", &bg_tok, None).await?;
    assert_eq!(st_sync, StatusCode::OK);
    assert!(sync_body["data"]["message"].as_str().is_some());
    let (st_del, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/permissions/{pid}"),
        &bg_tok,
        None,
    )
    .await?;
    assert_eq!(st_del, StatusCode::NO_CONTENT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn sessions_list_revoke_family_and_revoke_all(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());
    let (_, admin_tok) = seed_actor(&pool, &state, "sess_admin", "SUPER_ADMIN").await?;
    let (target_uid, target_tok) = seed_actor(&pool, &state, "sess_target", "TEACHER").await?;

    let extra_sid = Uuid::new_v4();
    let exp = (Timestamp::now() + SignedDuration::from_hours(24)).to_sqlx();
    sqlx::query(
        "INSERT INTO auth_sessions (id, user_id, token_hash, expires_at, absolute_expires_at)
         VALUES ($1, $2, 'h2', $3, $3)",
    )
    .bind(extra_sid)
    .bind(target_uid)
    .bind(exp)
    .execute(&pool)
    .await?;

    let (st_l, listed) = send_json(
        &app,
        Method::GET,
        &format!("/sessions/users/{target_uid}"),
        &admin_tok,
        None,
    )
    .await?;
    assert_eq!(st_l, StatusCode::OK);
    assert_eq!(listed["data"].as_array().ok_or("arr")?.len(), 2);

    let (st_r1, _) = send_json(
        &app,
        Method::POST,
        &format!("/sessions/{extra_sid}/revoke"),
        &admin_tok,
        None,
    )
    .await?;
    assert_eq!(st_r1, StatusCode::OK);

    let (st_rall, _) = send_json(
        &app,
        Method::POST,
        &format!("/sessions/users/{target_uid}/revoke-all"),
        &admin_tok,
        None,
    )
    .await?;
    assert_eq!(st_rall, StatusCode::OK);

    let (st_intro, intro) = send_prov(
        &app,
        Method::POST,
        "/auth/introspect",
        Some(json!({ "token": target_tok })),
    )
    .await?;
    assert_eq!(st_intro, StatusCode::OK);
    assert_eq!(intro["data"]["active"], false);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn audit_logs_list_filters_and_summary_window(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());
    let (admin_uid, admin_tok) = seed_actor(&pool, &state, "audit_admin", "SUPER_ADMIN").await?;

    sqlx::query(
        "INSERT INTO audit_logs (user_id, action, resource, ip_address, created_at)
         VALUES ($1, 'user.login', 'auth', '10.0.0.1', now()),
                ($1, 'user.delete', 'users', '10.0.0.2', now() - interval '48 hours')",
    )
    .bind(admin_uid)
    .execute(&pool)
    .await?;

    let (st_list, body) = send_json(
        &app,
        Method::GET,
        &format!("/audit-logs?userId={admin_uid}&action=user.login&search=10.0.0.1"),
        &admin_tok,
        None,
    )
    .await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(body["meta"]["total"], 1);
    assert_eq!(body["data"][0]["resource"], "auth");

    let (st_sum, sum) =
        send_json(&app, Method::GET, "/audit-logs/summary", &admin_tok, None).await?;
    assert_eq!(st_sum, StatusCode::OK);
    assert_eq!(sum["data"]["total"], 2);
    assert_eq!(sum["data"]["since"], 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn profiles_admin_and_internal_addresses_batch(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());
    let (_, admin_tok) = seed_actor(&pool, &state, "prof_admin", "SUPER_ADMIN").await?;
    let (target_uid, plain_tok) = seed_actor(&pool, &state, "guru_01", "TEACHER").await?;
    let (no_prof_uid, _) = seed_actor(&pool, &state, "guru_02", "TEACHER").await?;

    sqlx::query(
        "INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date)
         VALUES ($1, 'Guru Satu', '3204010101910002', 'MALE', 'Garut', '1991-02-02')",
    )
    .bind(target_uid)
    .execute(&pool)
    .await?;

    let (st_forb, _) = send_json(
        &app,
        Method::GET,
        &format!("/profiles/{target_uid}"),
        &plain_tok,
        None,
    )
    .await?;
    assert_eq!(st_forb, StatusCode::FORBIDDEN);

    let (st_adm, adm_prof) = send_json(
        &app,
        Method::PATCH,
        &format!("/profiles/{target_uid}"),
        &admin_tok,
        Some(json!({ "name": "Guru Satu Revisi" })),
    )
    .await?;
    assert_eq!(st_adm, StatusCode::OK);
    assert_eq!(adm_prof["data"]["name"], "Guru Satu Revisi");

    verify_internal_role_and_address_batch(&app, target_uid, no_prof_uid).await
}

async fn verify_internal_role_and_address_batch(
    app: &Router,
    target_uid: Uuid,
    no_prof_uid: Uuid,
) -> TestResult {
    let (st_role, by_role) = send_prov(app, Method::GET, "/profiles/by-role/TEACHER", None).await?;
    assert_eq!(st_role, StatusCode::OK);
    let ids = by_role["data"].as_array().ok_or("arr")?;
    assert_eq!(ids.len(), 2);
    assert_eq!(ids[0], target_uid.to_string());

    let (st_rec, rec) = send_prov(
        app,
        Method::POST,
        "/addresses",
        Some(json!({
            "userId": target_uid,
            "street": "Jl. Madrasah 1",
            "rt": "001",
            "rw": "002",
            "village": "Ciparay",
            "district": "Ciparay",
            "city": "Kab. Bandung",
            "province": "Jawa Barat",
            "postalCode": "40381",
            "isPrimary": true
        })),
    )
    .await?;
    assert_eq!(st_rec, StatusCode::CREATED);
    assert_eq!(rec["data"]["street"], "Jl. Madrasah 1");

    let (st_b, batch) = send_prov(
        app,
        Method::POST,
        "/addresses/by-user-ids",
        Some(json!({ "userIds": [target_uid, no_prof_uid] })),
    )
    .await?;
    assert_eq!(st_b, StatusCode::OK);
    let entries = batch["data"].as_array().ok_or("arr")?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["userId"], target_uid.to_string());
    assert_eq!(entries[0]["addresses"].as_array().ok_or("arr")?.len(), 1);

    let too_many: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
    let (st_over, _) = send_prov(
        app,
        Method::POST,
        "/addresses/by-user-ids",
        Some(json!({ "userIds": too_many })),
    )
    .await?;
    assert_eq!(st_over, StatusCode::BAD_REQUEST);
    Ok(())
}

async fn grant_user_manage_perms(pool: &PgPool, user_id: Uuid) -> TestResult {
    let custom_role: Uuid = sqlx::query_scalar(
        "INSERT INTO roles (name, code, is_system) VALUES ('User Mgr', 'USER_MGR_TEST', false) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    sqlx::query(
        "INSERT INTO role_permissions (role_id, permission_id)
         SELECT $1, id FROM permissions WHERE code IN ('users.read', 'users.update', 'users.delete')",
    )
    .bind(custom_role)
    .execute(pool)
    .await?;
    sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2)")
        .bind(user_id)
        .bind(custom_role)
        .execute(pool)
        .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn non_break_glass_cannot_modify_or_delete_break_glass_and_password_patch_revokes_sessions(
    pool: PgPool,
) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());

    let (bg_uid, _) = seed_actor(&pool, &state, "bg_protected", "SUPER_ADMIN").await?;
    let (mgr_uid, mgr_tok) = seed_actor(&pool, &state, "user_mgr", "OPERATOR").await?;
    grant_user_manage_perms(&pool, mgr_uid).await?;
    let (normal_uid, _) = seed_actor(&pool, &state, "normal_user", "TEACHER").await?;

    let (st_patch_bg, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/users/{bg_uid}"),
        &mgr_tok,
        Some(json!({ "password": "Takeover123!" })),
    )
    .await?;
    assert_eq!(st_patch_bg, StatusCode::FORBIDDEN);

    let (st_del_bg, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/users/{bg_uid}"),
        &mgr_tok,
        None,
    )
    .await?;
    assert_eq!(st_del_bg, StatusCode::FORBIDDEN);

    let (st_patch_norm, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/users/{normal_uid}"),
        &mgr_tok,
        Some(json!({ "password": "ChangedPass123!" })),
    )
    .await?;
    assert_eq!(st_patch_norm, StatusCode::OK);

    let active_sessions: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM auth_sessions WHERE user_id = $1 AND revoked_at IS NULL",
    )
    .bind(normal_uid)
    .fetch_one(&pool)
    .await?;
    assert_eq!(active_sessions, 0);
    Ok(())
}
