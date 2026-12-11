use std::collections::HashMap;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{Method, Request, StatusCode};
use identity_service::catalog;
use identity_service::config::IdentityConfig;
use identity_service::modules::{auth, reference_data, school_units};
use identity_service::state::IdentityState;
use jiff::{SignedDuration, Timestamp};
use jiff_sqlx::ToSqlx;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PROV_TOKEN: &str = "test-provisioning-token-32-chars!!";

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
            PROV_TOKEN.to_owned(),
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
    reference_data::router()
        .merge(school_units::router())
        .merge(auth::router())
        .with_state(state)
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
    let tok = state
        .jwt
        .sign_access(&uid.to_string(), &sid.to_string(), identifier, &[], &[])?;
    Ok((uid, tok))
}

async fn send_bearer(
    app: &Router,
    method: Method,
    uri: &str,
    token: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut b = Request::builder()
        .method(method)
        .uri(uri)
        .header(AUTHORIZATION, format!("Bearer {token}"));
    let req = if let Some(val) = body {
        b = b.header(CONTENT_TYPE, "application/json");
        b.body(Body::from(val.to_string()))?
    } else {
        b.body(Body::empty())?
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

async fn send_prov(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut b = Request::builder()
        .method(method)
        .uri(uri)
        .header("x-provisioning-token", PROV_TOKEN);
    let req = if let Some(val) = body {
        b = b.header(CONTENT_TYPE, "application/json");
        b.body(Body::from(val.to_string()))?
    } else {
        b.body(Body::empty())?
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
async fn reference_data_crud_orphan_conflicts_and_internal_batches(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());
    let (admin_uid, admin_tok) = seed_actor(&pool, &state, "ref_admin", "SUPER_ADMIN").await?;

    let (st_c, created_r) = send_bearer(
        &app,
        Method::POST,
        "/religions",
        &admin_tok,
        Some(json!({ "name": "Kepercayaan Test", "isActive": true })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let rel_id = created_r["data"]["id"].as_str().ok_or("rel id")?;

    let (st_dup, _) = send_bearer(
        &app,
        Method::POST,
        "/religions",
        &admin_tok,
        Some(json!({ "name": "Kepercayaan Test" })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);

    let (st_bt, created_bt) = send_bearer(
        &app,
        Method::POST,
        "/blood-types",
        &admin_tok,
        Some(json!({ "name": "Z+", "isActive": true })),
    )
    .await?;
    assert_eq!(st_bt, StatusCode::CREATED);
    let bt_id = created_bt["data"]["id"].as_str().ok_or("bt id")?;

    sqlx::query(
        "INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date, religion_id, blood_type_id)
         VALUES ($1, 'Ref Holder', '3204010101920003', 'MALE', 'Bandung', '1992-03-03', $2::uuid, $3::uuid)",
    )
    .bind(admin_uid)
    .bind(rel_id)
    .bind(bt_id)
    .execute(&pool)
    .await?;

    let (st_del_r, _) = send_bearer(
        &app,
        Method::DELETE,
        &format!("/religions/{rel_id}"),
        &admin_tok,
        None,
    )
    .await?;
    assert_eq!(st_del_r, StatusCode::CONFLICT);
    let (st_del_bt, _) = send_bearer(
        &app,
        Method::DELETE,
        &format!("/blood-types/{bt_id}"),
        &admin_tok,
        None,
    )
    .await?;
    assert_eq!(st_del_bt, StatusCode::CONFLICT);

    verify_reference_batches(&pool, &app, rel_id, bt_id).await
}

async fn verify_reference_batches(
    pool: &PgPool,
    app: &Router,
    rel_id: &str,
    bt_id: &str,
) -> TestResult {
    let (st_act, act) = send_prov(app, Method::GET, "/religions/active", None).await?;
    assert_eq!(st_act, StatusCode::OK);
    assert!(act["data"].as_array().ok_or("arr")?.len() >= 7);

    let missing_id = Uuid::new_v4().to_string();
    let (rel_status, rel_body) = send_prov(
        app,
        Method::POST,
        "/religions/by-ids",
        Some(json!({ "ids": [rel_id, missing_id] })),
    )
    .await?;
    assert_eq!(rel_status, StatusCode::OK);
    assert_eq!(rel_body["data"].as_array().ok_or("arr")?.len(), 1);

    let (blood_status, blood_body) = send_prov(
        app,
        Method::POST,
        "/blood-types/by-ids",
        Some(json!({ "ids": [bt_id, missing_id] })),
    )
    .await?;
    assert_eq!(blood_status, StatusCode::OK);
    assert_eq!(blood_body["data"].as_array().ok_or("arr")?.len(), 1);

    verify_regions_by_codes(pool, app).await
}

async fn verify_regions_by_codes(pool: &PgPool, app: &Router) -> TestResult {
    sqlx::query("INSERT INTO regions (code, name, level) VALUES ('32', 'Jawa Barat', 'PROVINCE')")
        .execute(pool)
        .await?;
    let (st_reg, reg) = send_prov(
        app,
        Method::POST,
        "/regions/by-codes",
        Some(json!({ "codes": ["32"] })),
    )
    .await?;
    assert_eq!(st_reg, StatusCode::OK);
    assert_eq!(reg["data"][0]["name"], "Jawa Barat");

    let (st_bad, _) = send_prov(
        app,
        Method::POST,
        "/regions/by-codes",
        Some(json!({ "codes": ["bad-code"] })),
    )
    .await?;
    assert_eq!(st_bad, StatusCode::BAD_REQUEST);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn school_units_singleton_letterhead_address_socials_and_types(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());
    let (_, admin_tok) = seed_actor(&pool, &state, "su_admin", "SUPER_ADMIN").await?;
    let (_, teacher_tok) = seed_actor(&pool, &state, "su_teacher", "TEACHER").await?;

    let (st_t, created_t) = send_bearer(
        &app,
        Method::POST,
        "/school-unit-types",
        &admin_tok,
        Some(json!({ "code": "MTS", "name": "Madrasah Tsanawiyah", "isActive": true })),
    )
    .await?;
    assert_eq!(st_t, StatusCode::CREATED);
    let type_id = created_t["data"]["id"].as_str().ok_or("type id")?;

    let payload = json!({
        "name": "MTs Persis 241 Al-Ikhlash",
        "surname": "MTs 241",
        "nsm": "121232040001",
        "npsn": "20278001",
        "status": "PRIVATE",
        "typeId": type_id,
        "npwp": "01.234.567.8-429.000",
        "phone": "0221234567",
        "email": "info@mts241.sch.id",
        "website": "https://mts241.sch.id"
    });
    let (st_u, _) = send_bearer(
        &app,
        Method::POST,
        "/school-units",
        &admin_tok,
        Some(payload.clone()),
    )
    .await?;
    assert_eq!(st_u, StatusCode::CREATED);
    let (st_u2, _) = send_bearer(
        &app,
        Method::POST,
        "/school-units",
        &admin_tok,
        Some(payload),
    )
    .await?;
    assert_eq!(st_u2, StatusCode::CONFLICT);

    verify_school_address_letterhead_and_socials(&pool, &app, &admin_tok, &teacher_tok).await?;

    let (st_dt, del_t) = send_bearer(
        &app,
        Method::DELETE,
        &format!("/school-unit-types/{type_id}"),
        &admin_tok,
        None,
    )
    .await?;
    assert_eq!(st_dt, StatusCode::OK);
    assert_eq!(del_t["data"]["success"], true);
    Ok(())
}

async fn verify_school_address_letterhead_and_socials(
    pool: &PgPool,
    app: &Router,
    admin_tok: &str,
    teacher_tok: &str,
) -> TestResult {
    let addr = json!({
        "street": "Pendidikan No. 1",
        "rt": "001",
        "rw": "002",
        "village": "Ciparay",
        "district": "Ciparay",
        "city": "Kab. Bandung",
        "province": "Jawa Barat",
        "postalCode": "40381"
    });
    let (st_a1, _) = send_bearer(
        app,
        Method::POST,
        "/school-unit-addresses",
        admin_tok,
        Some(addr.clone()),
    )
    .await?;
    assert_eq!(st_a1, StatusCode::CREATED);
    let (st_a2, _) = send_bearer(
        app,
        Method::POST,
        "/school-unit-addresses",
        admin_tok,
        Some(addr),
    )
    .await?;
    assert_eq!(st_a2, StatusCode::CONFLICT);

    verify_letterhead_formats(app, admin_tok, teacher_tok).await?;
    verify_school_socials(pool, app, admin_tok).await
}

async fn verify_letterhead_formats(app: &Router, admin_tok: &str, teacher_tok: &str) -> TestResult {
    let (st_lh, lh) = send_bearer(
        app,
        Method::GET,
        "/school-units/letterhead",
        teacher_tok,
        None,
    )
    .await?;
    assert_eq!(st_lh, StatusCode::OK);
    assert_eq!(
        lh["data"]["address"],
        "Jl. Pendidikan No. 1, RT 001/RW 002, Ciparay, Ciparay, Kab. Bandung, Jawa Barat, 40381"
    );

    let (st_pa, _) = send_bearer(
        app,
        Method::PATCH,
        "/school-unit-addresses",
        admin_tok,
        Some(json!({ "rt": "", "rw": "" })),
    )
    .await?;
    assert_eq!(st_pa, StatusCode::OK);
    let (_, lh2) = send_bearer(
        app,
        Method::GET,
        "/school-units/letterhead",
        teacher_tok,
        None,
    )
    .await?;
    assert_eq!(
        lh2["data"]["address"],
        "Jl. Pendidikan No. 1, Ciparay, Ciparay, Kab. Bandung, Jawa Barat, 40381"
    );
    Ok(())
}

async fn verify_school_socials(pool: &PgPool, app: &Router, admin_tok: &str) -> TestResult {
    let platform_id: Uuid = sqlx::query_scalar(
        "INSERT INTO social_medias (name, base_url) VALUES ('Instagram', 'https://instagram.com/') RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let (social_created, created_body) = send_bearer(
        app,
        Method::POST,
        "/school-unit-social-medias",
        admin_tok,
        Some(json!({ "socialMediaId": platform_id, "username": "mts241" })),
    )
    .await?;
    assert_eq!(social_created, StatusCode::CREATED);
    let (social_dup, _) = send_bearer(
        app,
        Method::POST,
        "/school-unit-social-medias",
        admin_tok,
        Some(json!({ "socialMediaId": platform_id, "username": "dup" })),
    )
    .await?;
    assert_eq!(social_dup, StatusCode::CONFLICT);
    let sid = created_body["data"]["id"].as_str().ok_or("sid")?;
    let (social_del, _) = send_bearer(
        app,
        Method::DELETE,
        &format!("/school-unit-social-medias/{sid}"),
        admin_tok,
        None,
    )
    .await?;
    assert_eq!(social_del, StatusCode::NO_CONTENT);
    Ok(())
}

async fn send_anon(
    app: &Router,
    uri: &str,
    body: Value,
) -> Result<(StatusCode, bool, Value), Box<dyn std::error::Error>> {
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let has_cookie = resp.headers().contains_key(axum::http::header::SET_COOKIE);
    let bytes = to_bytes(resp.into_body(), 2 * 1024 * 1024).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, has_cookie, parsed))
}

async fn seed_native_user(
    pool: &PgPool,
    identifier: &str,
    password_hash: &str,
    role_code: &str,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let uid = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO users (id, identifier, password_hash, is_active) VALUES ($1, $2, $3, true)",
    )
    .bind(uid)
    .bind(identifier)
    .bind(password_hash)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id) SELECT $1, id FROM roles WHERE code = $2",
    )
    .bind(uid)
    .bind(role_code)
    .execute(pool)
    .await?;
    Ok(uid)
}

#[sqlx::test(migrations = "./migrations")]
async fn native_exam_auth_roles_device_binding_recovery_and_logout(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());

    let bcrypt_hash = bcrypt::hash("ExamPass123", 4)?;
    let student_id = seed_native_user(&pool, "nis202601", &bcrypt_hash, "STUDENT").await?;
    seed_native_user(&pool, "lib202601", &bcrypt_hash, "LIBRARIAN").await?;

    let (forb_st, _, forb_body) = send_anon(
        &app,
        "/auth/native/login",
        json!({ "identifier": "lib202601", "password": "ExamPass123", "deviceId": "tab-01" }),
    )
    .await?;
    assert_eq!(forb_st, StatusCode::FORBIDDEN);
    assert_eq!(
        forb_body["message"],
        "Akun ini tidak dapat masuk lewat aplikasi ujian"
    );

    let (ok_st, has_cookie, body) = send_anon(
        &app,
        "/auth/native/login",
        json!({ "identifier": "nis202601", "password": "ExamPass123", "deviceId": "tab-01" }),
    )
    .await?;
    assert_eq!(ok_st, StatusCode::OK);
    assert!(!has_cookie);
    let r1 = body["data"]["refreshToken"]
        .as_str()
        .ok_or("missing refreshToken")?
        .to_owned();
    let upgraded_hash: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(student_id)
        .fetch_one(&pool)
        .await?;
    assert!(upgraded_hash.starts_with("$argon2id$"));

    let ua: Option<String> =
        sqlx::query_scalar("SELECT user_agent FROM auth_sessions WHERE user_id = $1")
            .bind(student_id)
            .fetch_one(&pool)
            .await?;
    assert_eq!(ua.as_deref(), Some("native:tab-01"));

    verify_native_refresh_recovery_and_logout(&pool, &app, student_id, &r1).await
}

async fn verify_native_refresh_recovery_and_logout(
    pool: &PgPool,
    app: &Router,
    student_id: Uuid,
    r1: &str,
) -> TestResult {
    let (bad_dev, _, _) = send_anon(
        app,
        "/auth/native/refresh",
        json!({ "refreshToken": r1, "deviceId": "wrong-tab" }),
    )
    .await?;
    assert_eq!(bad_dev, StatusCode::UNAUTHORIZED);

    let (rot_st, _, rot_body) = send_anon(
        app,
        "/auth/native/refresh",
        json!({ "refreshToken": r1, "deviceId": "tab-01" }),
    )
    .await?;
    assert_eq!(rot_st, StatusCode::OK);
    let r2 = rot_body["data"]["refreshToken"]
        .as_str()
        .ok_or("missing r2")?
        .to_owned();
    assert_ne!(r1, r2);

    sqlx::query(
        "UPDATE auth_sessions SET previous_rotated_at = now() - interval '2 minutes' WHERE user_id = $1",
    )
    .bind(student_id)
    .execute(pool)
    .await?;
    let (rec_st, _, rec_body) = send_anon(
        app,
        "/auth/native/refresh",
        json!({ "refreshToken": r1, "deviceId": "tab-01" }),
    )
    .await?;
    assert_eq!(rec_st, StatusCode::OK);
    let r3 = rec_body["data"]["refreshToken"]
        .as_str()
        .ok_or("missing r3")?
        .to_owned();
    let access3 = rec_body["data"]["accessToken"]
        .as_str()
        .ok_or("missing access3")?
        .to_owned();

    verify_native_logout_and_introspect(app, &r3, &access3).await
}

async fn verify_native_logout_and_introspect(
    app: &Router,
    refresh_token: &str,
    access_token: &str,
) -> TestResult {
    let (out_bad, _, _) = send_anon(
        app,
        "/auth/native/logout",
        json!({ "refreshToken": "bad.jwt" }),
    )
    .await?;
    assert_eq!(out_bad, StatusCode::NO_CONTENT);
    let (out_ok, _, _) = send_anon(
        app,
        "/auth/native/logout",
        json!({ "refreshToken": refresh_token }),
    )
    .await?;
    assert_eq!(out_ok, StatusCode::NO_CONTENT);

    let (_, intro) = send_prov(
        app,
        Method::POST,
        "/auth/introspect",
        Some(json!({ "token": access_token })),
    )
    .await?;
    assert_eq!(intro["data"]["active"], false);
    Ok(())
}
