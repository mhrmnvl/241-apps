use std::collections::HashMap;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{Method, Request, StatusCode};
use identity_service::catalog;
use identity_service::config::{IdentityConfig, S3PresignConfig};
use identity_service::modules::{accounts, profiles, reference_data, school_units, sso};
use identity_service::state::IdentityState;
use jiff::{SignedDuration, Timestamp};
use jiff_sqlx::ToSqlx;
use platform_core::storage::{HttpS3Storage, S3StorageConfig};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, ResponseTemplate};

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
    profiles::router()
        .merge(reference_data::router())
        .merge(school_units::router())
        .with_state(state)
}

async fn seed_user_with_profile(
    pool: &PgPool,
    state: &IdentityState,
    username: &str,
    nik: &str,
    role: &str,
) -> Result<(Uuid, String), Box<dyn std::error::Error>> {
    let uid = Uuid::new_v4();
    let sid = Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, username, is_active) VALUES ($1, $2, true)")
        .bind(uid)
        .bind(username)
        .execute(pool)
        .await?;
    sqlx::query(
        "INSERT INTO user_roles (user_id, role_id) SELECT $1, id FROM roles WHERE code = $2",
    )
    .bind(uid)
    .bind(role)
    .execute(pool)
    .await?;
    let religion_id: Uuid = sqlx::query_scalar("SELECT id FROM religions WHERE name = 'Islam'")
        .fetch_one(pool)
        .await?;
    sqlx::query("INSERT INTO profiles (user_id, name, nik, gender, birth_place, birth_date, email, phone, religion_id, marital_status) VALUES ($1, 'Ahmad Fauzi', $2, 'MALE', 'Bandung', '1990-05-10', 'ahmad@mts241.sch.id', '08123456789', $3, 'MARRIED')")
        .bind(uid).bind(nik).bind(religion_id).execute(pool).await?;
    let exp = (Timestamp::now() + SignedDuration::from_hours(24)).to_sqlx();
    sqlx::query("INSERT INTO auth_sessions (id, user_id, token_hash, expires_at, absolute_expires_at) VALUES ($1, $2, 'h', $3, $3)")
        .bind(sid).bind(uid).bind(exp).execute(pool).await?;
    let tok = state
        .jwt
        .sign_access(&uid.to_string(), &sid.to_string(), username, &[], &[])?;
    Ok((uid, format!("Bearer {tok}")))
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    body: Option<&Value>,
    headers: &[(&str, &str)],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut b = Request::builder().method(method).uri(uri);
    for (k, v) in headers {
        b = b.header(*k, *v);
    }
    let req = match body {
        Some(v) => b
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))?,
        None => b.body(Body::empty())?,
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let raw = to_bytes(resp.into_body(), usize::MAX).await?;
    let json = serde_json::from_slice(&raw).unwrap_or(Value::Null);
    Ok((status, json))
}

#[sqlx::test(migrations = "./migrations")]
async fn profile_me_get_and_patch_clears_nullable_fields_with_patch_field(
    pool: PgPool,
) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());
    let (_, bearer) =
        seed_user_with_profile(&pool, &state, "u.prof", "3204010101900001", "TEACHER").await?;

    let (st, body) = send_json(
        &app,
        Method::GET,
        "/profiles/me",
        None,
        &[(AUTHORIZATION.as_str(), &bearer)],
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"]["religion"]["name"], "Islam");
    assert_eq!(body["data"]["email"], "ahmad@mts241.sch.id");

    let patch = json!({ "email": null, "religionId": null, "maritalStatus": null, "birthDate": "1991-06-15T00:00:00.000Z" });
    let (pst, pbody) = send_json(
        &app,
        Method::PATCH,
        "/profiles/me",
        Some(&patch),
        &[(AUTHORIZATION.as_str(), &bearer)],
    )
    .await?;
    assert_eq!(pst, StatusCode::OK);
    assert!(pbody["data"]["email"].is_null());
    assert!(pbody["data"]["religion"].is_null());
    assert!(pbody["data"]["maritalStatus"].is_null());
    assert_eq!(pbody["data"]["phone"], "08123456789");
    assert_eq!(pbody["data"]["birthDate"], "1991-06-15");

    let bad_rel = json!({ "religionId": Uuid::new_v4() });
    assert_eq!(
        send_json(
            &app,
            Method::PATCH,
            "/profiles/me",
            Some(&bad_rel),
            &[(AUTHORIZATION.as_str(), &bearer)]
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn profile_photo_503_when_unconfigured_and_upload_presign_with_s3(
    pool: PgPool,
) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let uncfg_state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let (_, bearer) =
        seed_user_with_profile(&pool, &uncfg_state, "u.pic", "3204010101900002", "TEACHER").await?;
    let uncfg_app = build_app(uncfg_state);

    let boundary = "----TestBoundary";
    let mut mp_body = Vec::new();
    mp_body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.avif\"\r\nContent-Type: image/avif\r\n\r\n").as_bytes());
    mp_body.extend_from_slice(b"\x00\x00\x00\x1cftypavif\x00\x00\x00\x00mif1avif");
    mp_body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

    let r503 = uncfg_app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/profiles/me/photo")
                .header(AUTHORIZATION, &bearer)
                .header(
                    CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(mp_body.clone()))?,
        )
        .await?;
    assert_eq!(r503.status(), StatusCode::SERVICE_UNAVAILABLE);

    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;

    let s3_cfg = S3StorageConfig {
        endpoint: server.uri(),
        region: "us-east-1".to_owned(),
        bucket: "mts241".to_owned(),
        access_key_id: "ak".to_owned(),
        secret_access_key: "sk".to_owned(),
    };
    let presign_cfg = S3PresignConfig {
        public_endpoint: server.uri(),
        region: "us-east-1".to_owned(),
        bucket: "mts241".to_owned(),
        access_key_id: "ak".to_owned(),
        secret_access_key: "sk".to_owned(),
        url_ttl: std::time::Duration::from_hours(1),
    };
    let storage = Arc::new(HttpS3Storage::new(
        reqwest::Client::new(),
        s3_cfg,
        std::time::Duration::from_secs(5),
    ));
    let state = IdentityState::from_config(pool, base_cfg()?, reqwest::Client::new())
        .with_storage(Some(storage), Some(presign_cfg));
    let app = build_app(state);

    let up = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/profiles/me/photo")
                .header(AUTHORIZATION, &bearer)
                .header(
                    CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(mp_body))?,
        )
        .await?;
    assert_eq!(up.status(), StatusCode::CREATED);
    let up_json: Value = serde_json::from_slice(&to_bytes(up.into_body(), usize::MAX).await?)?;
    assert!(
        up_json["data"]["avatarUrl"]
            .as_str()
            .ok_or("no url")?
            .contains("X-Amz-Signature=")
    );

    let (del_st, del_body) = send_json(
        &app,
        Method::DELETE,
        "/profiles/me/photo",
        None,
        &[(AUTHORIZATION.as_str(), &bearer)],
    )
    .await?;
    assert_eq!(del_st, StatusCode::OK);
    assert!(del_body["data"]["avatarUrl"].is_null());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn profile_addresses_enforce_region_chain_and_primary_flag(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let tsv = "32\tJawa Barat\tPROVINCE\t\n32.04\tKab. Bandung\tREGENCY\t32\n32.04.01\tCileunyi\tDISTRICT\t32.04\n32.04.01.2001\tCibiru Wetan\tVILLAGE\t32.04.01\n";
    catalog::seed_regions::seed_regions_from_reader(&pool, tsv.as_bytes()).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());
    let (_, bearer) =
        seed_user_with_profile(&pool, &state, "u.addr", "3204010101900003", "TEACHER").await?;

    let bad = json!({ "street": "Jl 1", "rt": "01", "rw": "02", "village": "X", "district": "Y", "city": "Z", "province": "P", "postalCode": "40625", "provinceCode": "32" });
    assert_eq!(
        send_json(
            &app,
            Method::POST,
            "/profiles/me/addresses",
            Some(&bad),
            &[(AUTHORIZATION.as_str(), &bearer)]
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );

    let good = json!({
        "street": "Jl Raya", "rt": "01", "rw": "02", "village": "ignored", "district": "ignored", "city": "ignored", "province": "ignored", "postalCode": "40625",
        "provinceCode": "32", "regencyCode": "32.04", "districtCode": "32.04.01", "villageCode": "32.04.01.2001", "isPrimary": true
    });
    let (st, created) = send_json(
        &app,
        Method::POST,
        "/profiles/me/addresses",
        Some(&good),
        &[(AUTHORIZATION.as_str(), &bearer)],
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(created["data"]["province"], "Jawa Barat");
    assert_eq!(created["data"]["village"], "Cibiru Wetan");
    let addr_id = created["data"]["id"].as_str().ok_or("no addr id")?;

    let (pst, patched) = send_json(
        &app,
        Method::PATCH,
        &format!("/profiles/me/addresses/{addr_id}"),
        Some(&json!({ "village": "Manual Edit" })),
        &[(AUTHORIZATION.as_str(), &bearer)],
    )
    .await?;
    assert_eq!(pst, StatusCode::OK);
    assert!(patched["data"]["villageCode"].is_null());

    assert_eq!(
        send_json(
            &app,
            Method::DELETE,
            &format!("/profiles/me/addresses/{addr_id}"),
            None,
            &[(AUTHORIZATION.as_str(), &bearer)]
        )
        .await?
        .0,
        StatusCode::NO_CONTENT
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn batch_profiles_reference_pickers_and_school_profile(pool: PgPool) -> TestResult {
    catalog::sync::sync_catalog(&pool).await?;
    let tsv = "32\tJawa Barat\tPROVINCE\t\n32.04\tKab. Bandung\tREGENCY\t32\n";
    catalog::seed_regions::seed_regions_from_reader(&pool, tsv.as_bytes()).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = build_app(state.clone());
    let (uid, bearer) =
        seed_user_with_profile(&pool, &state, "u.ref", "3204010101900004", "TEACHER").await?;

    let (bst, bbody) = send_json(
        &app,
        Method::POST,
        "/profiles/by-ids",
        Some(&json!({ "userIds": [uid], "actorId": uid })),
        &[("x-provisioning-token", PROV_TOKEN)],
    )
    .await?;
    assert_eq!(bst, StatusCode::OK);
    assert_eq!(bbody["data"][0]["religionName"], "Islam");

    let (rst, rbody) = send_json(
        &app,
        Method::GET,
        "/religions?limit=10",
        None,
        &[(AUTHORIZATION.as_str(), &bearer)],
    )
    .await?;
    assert_eq!(rst, StatusCode::OK);
    assert_eq!(rbody["meta"]["total"], 6);

    let (btst, btbody) = send_json(
        &app,
        Method::GET,
        "/blood-types?limit=10",
        None,
        &[(AUTHORIZATION.as_str(), &bearer)],
    )
    .await?;
    assert_eq!(btst, StatusCode::OK);
    assert_eq!(btbody["meta"]["total"], 8);

    let (pst, pbody) = send_json(
        &app,
        Method::GET,
        "/regions/provinces",
        None,
        &[(AUTHORIZATION.as_str(), &bearer)],
    )
    .await?;
    assert_eq!(pst, StatusCode::OK);
    assert_eq!(pbody["data"][0]["code"], "32");

    let (cst, cbody) = send_json(
        &app,
        Method::GET,
        "/regions/32/children",
        None,
        &[(AUTHORIZATION.as_str(), &bearer)],
    )
    .await?;
    assert_eq!(cst, StatusCode::OK);
    assert_eq!(cbody["data"][0]["code"], "32.04");

    let (sst, sbody) = send_json(
        &app,
        Method::GET,
        "/school-units/profile",
        None,
        &[("x-provisioning-token", PROV_TOKEN)],
    )
    .await?;
    assert_eq!(sst, StatusCode::OK);
    assert!(sbody["data"].is_null());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn accounts_provision_bcrypt_lookup_and_sso_upgrade(pool: PgPool) -> TestResult {
    use axum::http::header::{HOST, ORIGIN};
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = accounts::router().merge(sso::router()).with_state(state);
    let prov = [("x-provisioning-token", PROV_TOKEN)];

    let plain = json!({ "username": "bad.plain", "passwordHash": "plaintext123" });
    assert_eq!(
        send_json(&app, Method::POST, "/accounts", Some(&plain), &prov)
            .await?
            .0,
        StatusCode::BAD_REQUEST
    );

    let bhash = bcrypt::hash("LegacyStaff123!", 4)?;
    let req_body = json!({
        "username": "guru.prov",
        "passwordHash": bhash,
        "roleCode": "TEACHER",
        "profile": {
            "name": "Budi Santoso", "nik": "3204010101800099", "gender": "MALE",
            "birthPlace": "Bandung", "birthDate": "1980-06-15T00:00:00.000Z",
            "address": { "street": "Jl Guru", "rt": "01", "rw": "02", "village": "Cibiru", "district": "Cileunyi", "city": "Bandung", "province": "Jawa Barat", "postalCode": "40625" }
        }
    });
    let (st, created) = send_json(&app, Method::POST, "/accounts", Some(&req_body), &prov).await?;
    assert_eq!(st, StatusCode::CREATED);
    let uid = created["data"]["id"].as_str().ok_or("no id")?;

    let (dup, _) = send_json(&app, Method::POST, "/accounts", Some(&req_body), &prov).await?;
    assert_eq!(dup, StatusCode::CONFLICT);

    let (lst, lbody) = send_json(
        &app,
        Method::GET,
        "/accounts/lookup?username=guru.prov&nik=3204010101800099",
        None,
        &prov,
    )
    .await?;
    assert_eq!(lst, StatusCode::OK);
    assert_eq!(lbody["data"]["usernameTaken"], true);
    assert_eq!(lbody["data"]["nikOwnerId"], uid);

    let login = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/sso/login")
                .header(CONTENT_TYPE, "application/json")
                .header(HOST, "localhost:3000")
                .header(ORIGIN, "http://localhost:5180")
                .body(Body::from(
                    json!({ "login": "guru.prov", "password": "LegacyStaff123!" }).to_string(),
                ))?,
        )
        .await?;
    assert_eq!(login.status(), StatusCode::NO_CONTENT);
    let upgraded: String =
        sqlx::query_scalar("SELECT password_hash FROM users WHERE username = 'guru.prov'")
            .fetch_one(&pool)
            .await?;
    assert!(upgraded.starts_with("$argon2id$"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn accounts_profile_upsert_roles_lifecycle_and_batch_password_reset(
    pool: PgPool,
) -> TestResult {
    use axum::http::header::CACHE_CONTROL;
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let app = accounts::router()
        .merge(accounts::bulk_router())
        .with_state(state.clone());
    let prov = [("x-provisioning-token", PROV_TOKEN)];

    let hash = state.password.hash("InitPass123!").await?;
    let (_, created) = send_json(
        &app,
        Method::POST,
        "/accounts",
        Some(&json!({ "username": "no.prof", "passwordHash": hash })),
        &prov,
    )
    .await?;
    let uid = created["data"]["id"].as_str().ok_or("no id")?;

    assert_eq!(
        send_json(
            &app,
            Method::PATCH,
            &format!("/accounts/{uid}/profile"),
            Some(&json!({ "name": "Only Name" })),
            &prov
        )
        .await?
        .0,
        StatusCode::BAD_REQUEST
    );
    let full_prof = json!({ "name": "Siti Aminah", "nik": "3204010101880077", "gender": "FEMALE", "birthPlace": "Garut", "birthDate": "1988-02-14" });
    let (up_st, up_b) = send_json(
        &app,
        Method::PATCH,
        &format!("/accounts/{uid}/profile"),
        Some(&full_prof),
        &prov,
    )
    .await?;
    assert_eq!(up_st, StatusCode::OK);
    assert_eq!(up_b["data"]["name"], "Siti Aminah");

    assert_eq!(
        send_json(
            &app,
            Method::POST,
            &format!("/accounts/{uid}/roles"),
            Some(&json!({ "roleCode": "LIBRARIAN" })),
            &prov
        )
        .await?
        .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        send_json(&app, Method::GET, &format!("/accounts/{uid}"), None, &prov)
            .await?
            .0,
        StatusCode::OK
    );
    assert_eq!(
        send_json(
            &app,
            Method::PATCH,
            &format!("/accounts/{uid}"),
            Some(&json!({ "isActive": false })),
            &prov
        )
        .await?
        .0,
        StatusCode::OK
    );

    let reset_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/accounts/passwords/reset")
                .header(CONTENT_TYPE, "application/json")
                .header("x-provisioning-token", PROV_TOKEN)
                .body(Body::from(
                    json!({ "userIds": [uid], "actorId": uid }).to_string(),
                ))?,
        )
        .await?;
    assert_eq!(reset_resp.status(), StatusCode::OK);
    assert_eq!(reset_resp.headers()[CACHE_CONTROL], "no-store");
    let rjson: Value =
        serde_json::from_slice(&to_bytes(reset_resp.into_body(), usize::MAX).await?)?;
    assert_eq!(
        rjson["data"][0]["password"].as_str().ok_or("pwd")?.len(),
        16
    );

    let audit_cnt: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_logs WHERE action = 'users.reset-passwords' AND user_id = $1::uuid",
    )
    .bind(uid)
    .fetch_one(&pool)
    .await?;
    assert_eq!(audit_cnt, 1);

    assert_eq!(
        send_json(
            &app,
            Method::DELETE,
            &format!("/accounts/{uid}"),
            None,
            &prov
        )
        .await?
        .0,
        StatusCode::NO_CONTENT
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn build_router_enforces_profile_json_body_limit_and_routes_bulk_reset(
    pool: PgPool,
) -> TestResult {
    use axum::http::header::CACHE_CONTROL;
    catalog::sync::sync_catalog(&pool).await?;
    let state = IdentityState::from_config(pool.clone(), base_cfg()?, reqwest::Client::new());
    let (uid, bearer) =
        seed_user_with_profile(&pool, &state, "u.limit", "3204010101900099", "TEACHER").await?;
    let app = identity_service::app::build_router(state);

    let oversized = json!({ "name": "a".repeat(1_200_000) });
    let (st_big, _) = send_json(
        &app,
        Method::PATCH,
        "/profiles/me",
        Some(&oversized),
        &[(AUTHORIZATION.as_str(), &bearer)],
    )
    .await?;
    assert_eq!(st_big, StatusCode::PAYLOAD_TOO_LARGE);

    let reset_resp = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/accounts/passwords/reset")
                .header(CONTENT_TYPE, "application/json")
                .header("x-provisioning-token", PROV_TOKEN)
                .body(Body::from(json!({ "userIds": [uid] }).to_string()))?,
        )
        .await?;
    assert_eq!(reset_resp.status(), StatusCode::OK);
    assert_eq!(
        reset_resp
            .headers()
            .get(CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("no-store")
    );
    Ok(())
}
