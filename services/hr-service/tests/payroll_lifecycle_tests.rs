use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chrono::NaiveDate;
use chrono_tz::Asia::Jakarta;
use hr_service::app::build_router;
use hr_service::modules::payroll::assignments::find_effective_on;
use hr_service::modules::payroll::domain::MAX_MONEY_AMOUNT;
use hr_service::platform::academic_lookup::HttpAcademicLookup;
use hr_service::platform::account_provisioning::HttpAccountProvisioning;
use hr_service::platform::presence_lookup::HttpPresenceLookup;
use hr_service::platform::profile_lookup::HttpProfileLookup;
use hr_service::shared::password::PasswordHasher;
use hr_service::state::HrState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const ALL_PAYROLL_PERMS: &[&str] = &[
    "payroll-components.read",
    "payroll-components.create",
    "payroll-components.update",
    "payroll-components.delete",
    "payroll-salaries.read",
    "payroll-salaries.update",
];

fn make_app(pool: PgPool, mock_uri: &str) -> Result<Router, Box<dyn std::error::Error>> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    let state = HrState {
        pool,
        tz: Jakarta,
        provisioning_token: "prov-123".to_owned(),
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            IdentityCacheConfig {
                ttl: Duration::ZERO,
                ..IdentityCacheConfig::default()
            },
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        password_hasher: Arc::new(PasswordHasher::new(2)),
        account_provisioning: Arc::new(HttpAccountProvisioning::new(
            http,
            mock_uri,
            "prov-123",
            Duration::from_secs(3),
        )),
        profile_lookup: Arc::new(HttpProfileLookup::with_max_entries(
            client.clone(),
            mock_uri.to_owned(),
            Duration::ZERO,
            0,
        )),
        academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri)),
        presence_lookup: Arc::new(HttpPresenceLookup::new(client, mock_uri)),
    };
    Ok(build_router(state))
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(tok) = bearer {
        req = req.header("authorization", format!("Bearer {tok}"));
    }
    let payload = if let Some(val) = body {
        req = req.header("content-type", "application/json");
        Body::from(serde_json::to_vec(&val)?)
    } else {
        Body::empty()
    };
    let resp = app.clone().oneshot(req.body(payload)?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

async fn mount_identity(server: &MockServer, actor_id: Uuid, roles: &[&str], perms: &[&str]) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": actor_id.to_string(),
                "identifier": "payroll-tester@mts241",
                "sessionId": "sess-payroll",
                "roles": roles,
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn mount_profiles(server: &MockServer, entries: &[(Uuid, &str)]) {
    let data: Vec<Value> = entries
        .iter()
        .map(|(uid, name)| {
            json!({
                "userId": uid.to_string(),
                "identifier": format!("emp-{uid}"),
                "isActive": true,
                "name": name,
                "nik": "3205010101900001",
                "gender": "MALE",
                "birthPlace": "Garut",
                "birthDate": "1990-01-01"
            })
        })
        .collect();
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
        .mount(server)
        .await;
}

async fn create_component(
    app: &Router,
    code: &str,
    name: &str,
    comp_type: &str,
    driver: Option<&str>,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let body = json!({ "code": code, "name": name, "type": comp_type, "driver": driver });
    let (st, resp) = send_json(
        app,
        Method::POST,
        "/payroll/components",
        Some("t"),
        Some(body),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "component create failed: {resp}");
    let id = resp["data"]["id"].as_str().ok_or("missing component id")?;
    Ok(Uuid::parse_str(id)?)
}

fn data_codes(body: &Value) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let arr = body["data"].as_array().ok_or("expected data array")?;
    arr.iter()
        .map(|item| {
            item["code"]
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| "missing code".into())
        })
        .collect()
}

fn d(y: i32, m: u32, day: u32) -> Result<NaiveDate, Box<dyn std::error::Error>> {
    NaiveDate::from_ymd_opt(y, m, day).ok_or_else(|| "invalid date".into())
}

#[sqlx::test(migrations = "./migrations")]
async fn payroll_component_and_assignment_routes_enforce_auth_and_permissions(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, Uuid::new_v4(), &[], &[]).await;
    let app = make_app(pool, &mock.uri())?;
    let id = Uuid::new_v4();
    let routes = vec![
        (Method::GET, "/payroll/components".to_owned(), None),
        (
            Method::POST,
            "/payroll/components".to_owned(),
            Some(json!({})),
        ),
        (
            Method::PATCH,
            format!("/payroll/components/{id}"),
            Some(json!({})),
        ),
        (Method::DELETE, format!("/payroll/components/{id}"), None),
        (Method::GET, "/payroll/assignments".to_owned(), None),
        (Method::GET, format!("/payroll/assignments/user/{id}"), None),
        (
            Method::POST,
            "/payroll/assignments".to_owned(),
            Some(json!({})),
        ),
        (Method::DELETE, format!("/payroll/assignments/{id}"), None),
    ];
    for (m, uri, payload) in routes {
        let (s401, _) = send_json(&app, m.clone(), &uri, None, payload.clone()).await?;
        assert_eq!(s401, StatusCode::UNAUTHORIZED, "expected 401 on {m} {uri}");
        let (s403, _) = send_json(&app, m.clone(), &uri, Some("t"), payload).await?;
        assert_eq!(s403, StatusCode::FORBIDDEN, "expected 403 on {m} {uri}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn components_list_uses_natural_type_sort_and_include_inactive_flag(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, Uuid::new_v4(), &[], ALL_PAYROLL_PERMS).await;
    let app = make_app(pool, &mock.uri())?;

    let ded_id = create_component(&app, "POT_BPJS", "Potongan BPJS", "DEDUCTION", None).await?;
    create_component(&app, "TUNJ_B", "Tunjangan B", "ALLOWANCE", None).await?;
    create_component(&app, "TUNJ_A", "Tunjangan A", "ALLOWANCE", None).await?;
    create_component(
        &app,
        "HADIR",
        "Uang Hadir",
        "ATTENDANCE_DRIVEN",
        Some("PRESENT_DAYS"),
    )
    .await?;
    create_component(&app, "GAPOK", "Gaji Pokok", "BASE", None).await?;

    let (st_list, list) =
        send_json(&app, Method::GET, "/payroll/components", Some("t"), None).await?;
    assert_eq!(st_list, StatusCode::OK);
    assert_eq!(
        data_codes(&list)?,
        vec!["GAPOK", "TUNJ_A", "TUNJ_B", "HADIR", "POT_BPJS"]
    );

    let (st_patch, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/payroll/components/{ded_id}"),
        Some("t"),
        Some(json!({ "isActive": false })),
    )
    .await?;
    assert_eq!(st_patch, StatusCode::OK);

    let (_, active_only) =
        send_json(&app, Method::GET, "/payroll/components", Some("t"), None).await?;
    assert_eq!(
        data_codes(&active_only)?,
        vec!["GAPOK", "TUNJ_A", "TUNJ_B", "HADIR"]
    );

    let (_, with_inactive) = send_json(
        &app,
        Method::GET,
        "/payroll/components?includeInactive=true",
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(
        data_codes(&with_inactive)?,
        vec!["GAPOK", "TUNJ_A", "TUNJ_B", "HADIR", "POT_BPJS"]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn components_create_validates_code_driver_and_duplicate(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, Uuid::new_v4(), &[], ALL_PAYROLL_PERMS).await;
    let app = make_app(pool, &mock.uri())?;

    for bad_code in ["a", "lowercase", "1BAD", "BAD-CODE"] {
        let (st, _) = send_json(
            &app,
            Method::POST,
            "/payroll/components",
            Some("t"),
            Some(json!({ "code": bad_code, "name": "Valid Name", "type": "BASE" })),
        )
        .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    let (st_422_a, body_a) = send_json(
        &app,
        Method::POST,
        "/payroll/components",
        Some("t"),
        Some(json!({ "code": "HADIR", "name": "Hadir", "type": "ATTENDANCE_DRIVEN" })),
    )
    .await?;
    assert_eq!(st_422_a, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body_a["statusCode"], 422);
    assert_eq!(body_a["data"], Value::Null);

    let (st_422_b, _) = send_json(
        &app,
        Method::POST,
        "/payroll/components",
        Some("t"),
        Some(json!({
            "code": "GAPOK",
            "name": "Gaji Pokok",
            "type": "BASE",
            "driver": "PRESENT_DAYS"
        })),
    )
    .await?;
    assert_eq!(st_422_b, StatusCode::UNPROCESSABLE_ENTITY);

    create_component(&app, "GAPOK", "Gaji Pokok", "BASE", None).await?;
    let (st_409, _) = send_json(
        &app,
        Method::POST,
        "/payroll/components",
        Some("t"),
        Some(json!({ "code": "GAPOK", "name": "Duplikat", "type": "BASE" })),
    )
    .await?;
    assert_eq!(st_409, StatusCode::CONFLICT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn components_patch_flip_mode_rules_and_delete_returns_200(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let uid = Uuid::new_v4();
    mount_identity(&mock, Uuid::new_v4(), &[], ALL_PAYROLL_PERMS).await;
    mount_profiles(&mock, &[(uid, "Budi Santoso")]).await;
    let app = make_app(pool, &mock.uri())?;

    let comp_id = create_component(&app, "POT_FLEX", "Potongan Flex", "DEDUCTION", None).await?;
    let patch_uri = format!("/payroll/components/{comp_id}");

    let (st_flip_ok, flipped) = send_json(
        &app,
        Method::PATCH,
        &patch_uri,
        Some("t"),
        Some(json!({ "driver": "ABSENT_DAYS" })),
    )
    .await?;
    assert_eq!(st_flip_ok, StatusCode::OK);
    assert_eq!(flipped["data"]["driver"], "ABSENT_DAYS");

    let (st_assign, assigned) = send_json(
        &app,
        Method::POST,
        "/payroll/assignments",
        Some("t"),
        Some(json!({
            "userId": uid,
            "componentId": comp_id,
            "rate": 50_000,
            "effectiveFrom": "2026-01-01"
        })),
    )
    .await?;
    assert_eq!(st_assign, StatusCode::CREATED);
    let assign_id = assigned["data"]["id"].as_str().ok_or("missing assign id")?;

    let (st_flip_blocked, _) = send_json(
        &app,
        Method::PATCH,
        &patch_uri,
        Some("t"),
        Some(json!({ "driver": null })),
    )
    .await?;
    assert_eq!(st_flip_blocked, StatusCode::CONFLICT);

    let (st_same_mode, switched) = send_json(
        &app,
        Method::PATCH,
        &patch_uri,
        Some("t"),
        Some(json!({ "driver": "LATE_COUNT" })),
    )
    .await?;
    assert_eq!(st_same_mode, StatusCode::OK);
    assert_eq!(switched["data"]["driver"], "LATE_COUNT");

    let (st_del_409, _) = send_json(&app, Method::DELETE, &patch_uri, Some("t"), None).await?;
    assert_eq!(st_del_409, StatusCode::CONFLICT);

    let (st_del_assign, del_assign) = send_json(
        &app,
        Method::DELETE,
        &format!("/payroll/assignments/{assign_id}"),
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_del_assign, StatusCode::OK);
    assert_eq!(del_assign["data"]["id"], assign_id);

    let (st_del_comp, del_comp) =
        send_json(&app, Method::DELETE, &patch_uri, Some("t"), None).await?;
    assert_eq!(st_del_comp, StatusCode::OK);
    assert_eq!(del_comp["data"]["id"], comp_id.to_string());
    assert_eq!(del_comp["data"]["isActive"], false);

    create_component(&app, "POT_FLEX", "Potongan Flex Baru", "DEDUCTION", None).await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn assignments_crud_validation_holder_enrichment_and_filtering(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let actor = Uuid::new_v4();
    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();
    mount_identity(&mock, actor, &[], ALL_PAYROLL_PERMS).await;
    mount_profiles(&mock, &[(user_a, "Ahmad"), (user_b, "Zahra")]).await;
    let app = make_app(pool, &mock.uri())?;

    let fixed_id = create_component(&app, "GAPOK", "Gaji Pokok", "BASE", None).await?;
    let driven_id = create_component(
        &app,
        "HADIR",
        "Uang Hadir",
        "ATTENDANCE_DRIVEN",
        Some("PRESENT_DAYS"),
    )
    .await?;

    let (st_wrong, _) = send_json(
        &app,
        Method::POST,
        "/payroll/assignments",
        Some("t"),
        Some(json!({
            "userId": user_a,
            "componentId": fixed_id,
            "rate": 100_000,
            "effectiveFrom": "2026-01-01"
        })),
    )
    .await?;
    assert_eq!(st_wrong, StatusCode::UNPROCESSABLE_ENTITY);

    let (st_fixed, fixed_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/assignments",
        Some("t"),
        Some(json!({
            "userId": user_a,
            "componentId": fixed_id,
            "amount": 3_500_000,
            "effectiveFrom": "2026-01-01T00:00:00Z"
        })),
    )
    .await?;
    assert_eq!(st_fixed, StatusCode::CREATED);
    assert_eq!(fixed_resp["data"]["amount"], 3_500_000);
    assert_eq!(fixed_resp["data"]["rate"], Value::Null);
    assert_eq!(fixed_resp["data"]["effectiveFrom"], "2026-01-01");
    assert_eq!(fixed_resp["data"]["effectiveTo"], Value::Null);
    assert_eq!(fixed_resp["data"]["createdBy"], actor.to_string());
    assert_eq!(fixed_resp["data"]["holder"]["displayName"], "Ahmad");

    let (st_driven, driven_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/assignments",
        Some("t"),
        Some(json!({
            "userId": user_b,
            "componentId": driven_id,
            "rate": MAX_MONEY_AMOUNT,
            "effectiveFrom": "2026-02-01"
        })),
    )
    .await?;
    assert_eq!(st_driven, StatusCode::CREATED);
    assert_eq!(driven_resp["data"]["rate"], MAX_MONEY_AMOUNT);
    assert_eq!(driven_resp["data"]["holder"]["displayName"], "Zahra");

    let (st_all, all_resp) =
        send_json(&app, Method::GET, "/payroll/assignments", Some("t"), None).await?;
    assert_eq!(st_all, StatusCode::OK);
    assert_eq!(all_resp["data"].as_array().map(Vec::len), Some(2));

    let (st_by_q, q_resp) = send_json(
        &app,
        Method::GET,
        &format!("/payroll/assignments?userId={user_a}"),
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_by_q, StatusCode::OK);
    assert_eq!(q_resp["data"].as_array().map(Vec::len), Some(1));

    let (st_by_path, path_resp) = send_json(
        &app,
        Method::GET,
        &format!("/payroll/assignments/user/{user_b}"),
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_by_path, StatusCode::OK);
    assert_eq!(path_resp["data"].as_array().map(Vec::len), Some(1));
    assert_eq!(path_resp["data"][0]["component"]["code"], "HADIR");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn assignments_reject_inactive_component_but_find_effective_on_keeps_it(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let uid = Uuid::new_v4();
    mount_identity(&mock, Uuid::new_v4(), &[], ALL_PAYROLL_PERMS).await;
    mount_profiles(&mock, &[(uid, "Siti")]).await;
    let app = make_app(pool.clone(), &mock.uri())?;

    let comp_id = create_component(&app, "TUNJ_LAMA", "Tunjangan Lama", "ALLOWANCE", None).await?;
    let (st_first, _) = send_json(
        &app,
        Method::POST,
        "/payroll/assignments",
        Some("t"),
        Some(json!({
            "userId": uid,
            "componentId": comp_id,
            "amount": 250_000,
            "effectiveFrom": "2026-01-01"
        })),
    )
    .await?;
    assert_eq!(st_first, StatusCode::CREATED);

    let (st_deact, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/payroll/components/{comp_id}"),
        Some("t"),
        Some(json!({ "isActive": false })),
    )
    .await?;
    assert_eq!(st_deact, StatusCode::OK);

    let (st_404, _) = send_json(
        &app,
        Method::POST,
        "/payroll/assignments",
        Some("t"),
        Some(json!({
            "userId": uid,
            "componentId": comp_id,
            "amount": 300_000,
            "effectiveFrom": "2026-03-01"
        })),
    )
    .await?;
    assert_eq!(st_404, StatusCode::NOT_FOUND);

    let effective = find_effective_on(&pool, &[uid], d(2026, 3, 31)?).await?;
    assert_eq!(effective.len(), 1);
    assert_eq!(effective[0].component_id, comp_id);
    assert_eq!(effective[0].amount, Some(250_000));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn assignments_supersede_prior_open_row_and_resolve_same_day_newest(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let uid = Uuid::new_v4();
    mount_identity(&mock, Uuid::new_v4(), &[], ALL_PAYROLL_PERMS).await;
    mount_profiles(&mock, &[(uid, "Hendra")]).await;
    let app = make_app(pool.clone(), &mock.uri())?;

    let comp_id = create_component(&app, "GAPOK", "Gaji Pokok", "BASE", None).await?;
    let (s1, _) = send_json(
        &app,
        Method::POST,
        "/payroll/assignments",
        Some("t"),
        Some(json!({
            "userId": uid,
            "componentId": comp_id,
            "amount": 3_000_000,
            "effectiveFrom": "2026-01-01"
        })),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);

    let (s2, _) = send_json(
        &app,
        Method::POST,
        "/payroll/assignments",
        Some("t"),
        Some(json!({
            "userId": uid,
            "componentId": comp_id,
            "amount": 3_500_000,
            "effectiveFrom": "2026-06-01"
        })),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);

    let (_, list) = send_json(
        &app,
        Method::GET,
        &format!("/payroll/assignments/user/{uid}"),
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(list["data"][0]["effectiveFrom"], "2026-06-01");
    assert_eq!(list["data"][0]["effectiveTo"], Value::Null);
    assert_eq!(list["data"][1]["effectiveFrom"], "2026-01-01");
    assert_eq!(list["data"][1]["effectiveTo"], "2026-05-31");

    let jan_eff = find_effective_on(&pool, &[uid], d(2026, 5, 31)?).await?;
    assert_eq!(jan_eff.len(), 1);
    assert_eq!(jan_eff[0].amount, Some(3_000_000));

    tokio::time::sleep(Duration::from_millis(10)).await;
    let (s3, _) = send_json(
        &app,
        Method::POST,
        "/payroll/assignments",
        Some("t"),
        Some(json!({
            "userId": uid,
            "componentId": comp_id,
            "amount": 3_750_000,
            "effectiveFrom": "2026-06-01"
        })),
    )
    .await?;
    assert_eq!(s3, StatusCode::CREATED);

    let jun_eff = find_effective_on(&pool, &[uid], d(2026, 6, 30)?).await?;
    assert_eq!(jun_eff.len(), 1);
    assert_eq!(jun_eff[0].amount, Some(3_750_000));
    assert_eq!(
        find_effective_on(&pool, &[uid], d(2025, 12, 31)?)
            .await?
            .len(),
        0
    );
    assert_eq!(
        find_effective_on(&pool, &[], d(2026, 6, 30)?).await?.len(),
        0
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn components_patch_enforces_duplicate_code_driver_coherence_and_404(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    mount_identity(&mock, Uuid::new_v4(), &["SUPER_ADMIN"], &[]).await;
    let app = make_app(pool, &mock.uri())?;

    let first = create_component(&app, "GAPOK", "Gaji Pokok", "BASE", None).await?;
    let second = create_component(
        &app,
        "HADIR",
        "Uang Hadir",
        "ATTENDANCE_DRIVEN",
        Some("PRESENT_DAYS"),
    )
    .await?;

    let (st_dup, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/payroll/components/{second}"),
        Some("t"),
        Some(json!({ "code": "GAPOK" })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);

    let (st_bad_type, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/payroll/components/{second}"),
        Some("t"),
        Some(json!({ "type": "BASE" })),
    )
    .await?;
    assert_eq!(st_bad_type, StatusCode::UNPROCESSABLE_ENTITY);

    let (st_flip, flipped) = send_json(
        &app,
        Method::PATCH,
        &format!("/payroll/components/{second}"),
        Some("t"),
        Some(json!({ "type": "BASE", "driver": null })),
    )
    .await?;
    assert_eq!(st_flip, StatusCode::OK);
    assert_eq!(flipped["data"]["type"], "BASE");
    assert_eq!(flipped["data"]["driver"], Value::Null);

    let (st_self, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/payroll/components/{first}"),
        Some("t"),
        Some(json!({ "code": "GAPOK", "name": "Gaji Pokok Baru" })),
    )
    .await?;
    assert_eq!(st_self, StatusCode::OK);

    let missing = Uuid::new_v4();
    let (st_404_p, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/payroll/components/{missing}"),
        Some("t"),
        Some(json!({ "name": "Nope" })),
    )
    .await?;
    let (st_404_d, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/payroll/components/{missing}"),
        Some("t"),
        None,
    )
    .await?;
    let (st_404_a, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/payroll/assignments/{missing}"),
        Some("t"),
        None,
    )
    .await?;
    assert_eq!(st_404_p, StatusCode::NOT_FOUND);
    assert_eq!(st_404_d, StatusCode::NOT_FOUND);
    assert_eq!(st_404_a, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn assignments_parallel_superseding_serializes_with_advisory_lock(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let uid = Uuid::new_v4();
    mount_identity(&mock, Uuid::new_v4(), &[], ALL_PAYROLL_PERMS).await;
    mount_profiles(&mock, &[(uid, "Race User")]).await;
    let app = make_app(pool.clone(), &mock.uri())?;

    let comp_id = create_component(&app, "RACE_GAPOK", "Race Gapok", "BASE", None).await?;
    let (s0, _) = send_json(
        &app,
        Method::POST,
        "/payroll/assignments",
        Some("t"),
        Some(json!({
            "userId": uid,
            "componentId": comp_id,
            "amount": 2_000_000,
            "effectiveFrom": "2026-01-01"
        })),
    )
    .await?;
    assert_eq!(s0, StatusCode::CREATED);

    let body_a = json!({
        "userId": uid,
        "componentId": comp_id,
        "amount": 2_500_000,
        "effectiveFrom": "2026-03-01"
    });
    let body_b = json!({
        "userId": uid,
        "componentId": comp_id,
        "amount": 3_000_000,
        "effectiveFrom": "2026-06-01"
    });
    let (res_a, res_b) = tokio::join!(
        send_json(
            &app,
            Method::POST,
            "/payroll/assignments",
            Some("t"),
            Some(body_a)
        ),
        send_json(
            &app,
            Method::POST,
            "/payroll/assignments",
            Some("t"),
            Some(body_b)
        ),
    );
    assert_eq!(res_a?.0, StatusCode::CREATED);
    assert_eq!(res_b?.0, StatusCode::CREATED);

    let rows: Vec<(NaiveDate, Option<NaiveDate>)> = sqlx::query_as(
        "SELECT effective_from, effective_to FROM salary_assignments \
         WHERE user_id = $1 AND component_id = $2 AND deleted_at IS NULL \
         ORDER BY effective_from ASC",
    )
    .bind(uid)
    .bind(comp_id)
    .fetch_all(&pool)
    .await?;
    assert_eq!(rows.len(), 3);
    assert!(rows[0].1.is_some());
    assert!(rows[0].1 >= Some(rows[0].0));
    assert_eq!(rows[2].0, d(2026, 6, 1)?);
    assert_eq!(rows[2].1, None);
    assert_eq!(
        find_effective_on(&pool, &[uid], d(2026, 1, 31)?).await?[0].amount,
        Some(2_000_000)
    );
    assert_eq!(
        find_effective_on(&pool, &[uid], d(2026, 4, 30)?).await?[0].amount,
        Some(2_500_000)
    );
    assert_eq!(
        find_effective_on(&pool, &[uid], d(2026, 6, 30)?).await?[0].amount,
        Some(3_000_000)
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn assignments_enforce_i64_bounds_and_reject_invalid_dates(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let uid = Uuid::new_v4();
    mount_identity(&mock, Uuid::new_v4(), &[], ALL_PAYROLL_PERMS).await;
    mount_profiles(&mock, &[(uid, "Bounds User")]).await;
    let app = make_app(pool, &mock.uri())?;
    let comp_id = create_component(&app, "BOUND_BASE", "Bound Base", "BASE", None).await?;

    for bad_amount in [-1_i64, MAX_MONEY_AMOUNT + 1] {
        let (st, body) = send_json(
            &app,
            Method::POST,
            "/payroll/assignments",
            Some("t"),
            Some(json!({
                "userId": uid,
                "componentId": comp_id,
                "amount": bad_amount,
                "effectiveFrom": "2026-01-01"
            })),
        )
        .await?;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body["statusCode"], 422);
    }

    let (st_bad_date, _) = send_json(
        &app,
        Method::POST,
        "/payroll/assignments",
        Some("t"),
        Some(json!({
            "userId": uid,
            "componentId": comp_id,
            "amount": 0,
            "effectiveFrom": "not-a-date"
        })),
    )
    .await?;
    assert_eq!(st_bad_date, StatusCode::BAD_REQUEST);

    let (st_zero, zero_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/assignments",
        Some("t"),
        Some(json!({
            "userId": uid,
            "componentId": comp_id,
            "amount": 0,
            "effectiveFrom": "2026-01-01"
        })),
    )
    .await?;
    assert_eq!(st_zero, StatusCode::CREATED);
    assert_eq!(zero_resp["data"]["amount"], 0);
    Ok(())
}
