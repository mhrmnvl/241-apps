use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use hr_service::app::build_router;
use hr_service::modules::payroll::assignments::find_effective_on;
use hr_service::modules::payroll::domain::MAX_MONEY_AMOUNT;
use hr_service::modules::payroll::payslips::MyPayslipQuery;
use hr_service::modules::payroll::runs::PayrollRunQuery;
use hr_service::platform::academic_lookup::HttpAcademicLookup;
use hr_service::platform::account_provisioning::HttpAccountProvisioning;
use hr_service::platform::presence_lookup::HttpPresenceLookup;
use hr_service::platform::profile_lookup::HttpProfileLookup;
use hr_service::shared::password::PasswordHasher;
use hr_service::state::HrState;
use jiff::civil::Date;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_partial_json, method, path};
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
        tz: jakarta_tz(),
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

fn d(y: i16, m: i8, day: i8) -> Result<Date, Box<dyn std::error::Error>> {
    Date::new(y, m, day).map_err(Into::into)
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

    let rows: Vec<(jiff_sqlx::Date, Option<jiff_sqlx::Date>)> = sqlx::query_as(
        "SELECT effective_from, effective_to FROM salary_assignments \
         WHERE user_id = $1 AND component_id = $2 AND deleted_at IS NULL \
         ORDER BY effective_from ASC",
    )
    .bind(uid)
    .bind(comp_id)
    .fetch_all(&pool)
    .await?;
    let rows: Vec<(Date, Option<Date>)> = rows
        .into_iter()
        .map(|(f, t)| (f.to_jiff(), t.map(jiff_sqlx::Date::to_jiff)))
        .collect();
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

const FULL_PAYROLL_PERMS: &[&str] = &[
    "payroll-components.read",
    "payroll-components.create",
    "payroll-components.update",
    "payroll-components.delete",
    "payroll-salaries.read",
    "payroll-salaries.update",
    "payroll-runs.read",
    "payroll-runs.create",
    "payroll-runs.update",
    "payroll-runs.approve",
    "payroll-payslips.read",
    "payroll-payslips.read-own",
];

async fn mount_audit(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/audit-logs"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "data": { "ok": true } })))
        .mount(server)
        .await;
}

async fn mount_token_identity(
    server: &MockServer,
    token: &str,
    actor_id: Uuid,
    roles: &[&str],
    perms: &[&str],
) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(body_partial_json(json!({ "token": token })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": actor_id.to_string(),
                "identifier": format!("id-{actor_id}"),
                "sessionId": format!("sess-{token}"),
                "roles": roles,
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn mount_profiles_with_status(server: &MockServer, entries: &[(Uuid, &str, &str, bool)]) {
    let data: Vec<Value> = entries
        .iter()
        .map(|(uid, name, identifier, is_active)| {
            json!({
                "userId": uid.to_string(),
                "identifier": identifier,
                "isActive": is_active,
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

async fn mount_period_closed(server: &MockServer, year: i32, month: i32, closed: bool) {
    Mock::given(method("GET"))
        .and(path(format!("/presence/periods/{year}/{month}/closed")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "closed": closed }
        })))
        .mount(server)
        .await;
}

async fn mount_monthly_summary(server: &MockServer, summaries: Value) {
    Mock::given(method("POST"))
        .and(path("/daily-presences/monthly-summary"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": summaries
        })))
        .mount(server)
        .await;
}

async fn seed_employee(pool: &PgPool, user_id: Uuid) -> Result<(), Box<dyn std::error::Error>> {
    let emp_type_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM employment_types WHERE code = 'PNS' AND deleted_at IS NULL LIMIT 1",
    )
    .fetch_one(pool)
    .await?;
    sqlx::query("INSERT INTO employees (user_id, employment_type_id) VALUES ($1, $2)")
        .bind(user_id)
        .bind(emp_type_id)
        .execute(pool)
        .await?;
    Ok(())
}

async fn send_internal(
    app: &Router,
    uri: &str,
    token: Option<&str>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(Method::GET).uri(uri);
    if let Some(tok) = token {
        req = req.header("x-provisioning-token", tok);
    }
    let resp = app.clone().oneshot(req.body(Body::empty())?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

async fn audit_events(server: &MockServer) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let received = server
        .received_requests()
        .await
        .ok_or("wiremock request recording disabled")?;
    let mut out = Vec::new();
    for req in received {
        if req.url.path() == "/audit-logs" && req.method.as_str() == "POST" {
            out.push(serde_json::from_slice(&req.body)?);
        }
    }
    Ok(out)
}

async fn count_requests_to(
    server: &MockServer,
    target_path: &str,
) -> Result<usize, Box<dyn std::error::Error>> {
    let received = server
        .received_requests()
        .await
        .ok_or("wiremock request recording disabled")?;
    Ok(received
        .iter()
        .filter(|req| req.url.path() == target_path)
        .count())
}

async fn assign_fixed(
    app: &Router,
    token: &str,
    user_id: Uuid,
    component_id: Uuid,
    amount: i64,
    effective_from: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let (st, resp) = send_json(
        app,
        Method::POST,
        "/payroll/assignments",
        Some(token),
        Some(json!({
            "userId": user_id,
            "componentId": component_id,
            "amount": amount,
            "effectiveFrom": effective_from
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "assign_fixed failed: {resp}");
    Ok(())
}

async fn assign_driven(
    app: &Router,
    token: &str,
    user_id: Uuid,
    component_id: Uuid,
    rate: i64,
    effective_from: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let (st, resp) = send_json(
        app,
        Method::POST,
        "/payroll/assignments",
        Some(token),
        Some(json!({
            "userId": user_id,
            "componentId": component_id,
            "rate": rate,
            "effectiveFrom": effective_from
        })),
    )
    .await?;
    assert_eq!(st, StatusCode::CREATED, "assign_driven failed: {resp}");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn runs_create_enforces_closed_period_active_roster_unconfigured_and_kind_rules(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let maker = Uuid::new_v4();
    let emp_a = Uuid::new_v4();
    let emp_b = Uuid::new_v4();
    let emp_inactive = Uuid::new_v4();
    mount_audit(&mock).await;
    mount_token_identity(&mock, "maker", maker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_period_closed(&mock, 2026, 6, false).await;
    mount_period_closed(&mock, 2026, 7, true).await;
    mount_period_closed(&mock, 2026, 8, true).await;
    mount_monthly_summary(&mock, json!([])).await;

    seed_employee(&pool, emp_inactive).await?;
    mount_profiles_with_status(&mock, &[(emp_inactive, "Nonaktif", "emp-inactive", false)]).await;
    let app = make_app(pool.clone(), &mock.uri())?;

    let (st_open, _) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 6 })),
    )
    .await?;
    assert_eq!(st_open, StatusCode::CONFLICT);

    let (st_empty, empty_body) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7 })),
    )
    .await?;
    assert_eq!(st_empty, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(empty_body["message"], "No active employees for this period");

    let (st_no_orig, _) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 8, "kind": "ADJUSTMENT" })),
    )
    .await?;
    assert_eq!(st_no_orig, StatusCode::CONFLICT);

    let mock2 = MockServer::start().await;
    mount_audit(&mock2).await;
    mount_token_identity(&mock2, "maker", maker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_period_closed(&mock2, 2026, 7, true).await;
    mount_monthly_summary(
        &mock2,
        json!([
            {
                "userId": emp_a,
                "presentDays": 20,
                "absentDays": 0,
                "lateCount": 0,
                "lateMinutes": 0,
                "earlyLeaveCount": 0,
                "leaveDays": 0,
                "officialDutyDays": 0
            },
            {
                "userId": emp_b,
                "presentDays": 18,
                "absentDays": 1,
                "lateCount": 2,
                "lateMinutes": 15,
                "earlyLeaveCount": 0,
                "leaveDays": 1,
                "officialDutyDays": 0
            }
        ]),
    )
    .await;
    mount_profiles_with_status(
        &mock2,
        &[
            (maker, "Admin Pembuat", "admin-maker", true),
            (emp_a, "Ahmad", "emp-a", true),
            (emp_b, "Budi", "emp-b", true),
            (emp_inactive, "Nonaktif", "emp-inactive", false),
        ],
    )
    .await;
    seed_employee(&pool, emp_a).await?;
    seed_employee(&pool, emp_b).await?;
    let app2 = make_app(pool, &mock2.uri())?;

    let (st_comp, comp_resp) = send_json(
        &app2,
        Method::POST,
        "/payroll/components",
        Some("maker"),
        Some(json!({ "code": "GAPOK", "name": "Gaji Pokok", "type": "BASE" })),
    )
    .await?;
    assert_eq!(st_comp, StatusCode::CREATED);
    let gapok_id = Uuid::parse_str(comp_resp["data"]["id"].as_str().ok_or("missing comp id")?)?;
    assign_fixed(&app2, "maker", emp_b, gapok_id, 4_000_000, "2026-01-01").await?;

    let (st_unconf, unconf_body) = send_json(
        &app2,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7 })),
    )
    .await?;
    assert_eq!(st_unconf, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        unconf_body["message"],
        "The following employees have no salary components"
    );
    assert_eq!(unconf_body["employees"], json!(["Ahmad"]));
    assert_eq!(
        count_requests_to(&mock2, "/daily-presences/monthly-summary").await?,
        0
    );

    assign_fixed(&app2, "maker", emp_a, gapok_id, 3_500_000, "2026-01-01").await?;
    let (st_created, created) = send_json(
        &app2,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7, "note": "Gaji Juli" })),
    )
    .await?;
    assert_eq!(st_created, StatusCode::CREATED, "create failed: {created}");
    assert_eq!(created["data"]["kind"], "ORIGINAL");
    assert_eq!(created["data"]["sequence"], 1);
    assert_eq!(created["data"]["status"], "DRAFT");
    assert_eq!(created["data"]["note"], "Gaji Juli");
    assert_eq!(created["data"]["totals"]["employeeCount"], 2);
    assert_eq!(created["data"]["totals"]["gross"], 7_500_000);
    assert_eq!(created["data"]["totals"]["deductions"], 0);
    assert_eq!(created["data"]["totals"]["net"], 7_500_000);
    assert!(created["data"]["totals"]["net"].is_i64());
    assert_eq!(created["data"]["createdBy"]["displayName"], "Admin Pembuat");

    let audits = audit_events(&mock2).await?;
    assert_eq!(audits.len(), 1);
    assert_eq!(audits[0]["action"], "payroll.run.create");
    assert_eq!(audits[0]["resource"], "payroll");
    assert_eq!(audits[0]["metadata"]["year"], 2026);
    assert_eq!(audits[0]["metadata"]["month"], 7);
    assert_eq!(audits[0]["metadata"]["kind"], "ORIGINAL");
    assert_eq!(audits[0]["metadata"]["net"], 7_500_000);

    let (st_dup, dup_body) = send_json(
        &app2,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7 })),
    )
    .await?;
    assert_eq!(st_dup, StatusCode::CONFLICT);
    let dup_msg = dup_body["message"]
        .as_str()
        .ok_or("missing dup message")?
        .to_lowercase();
    assert!(dup_msg.contains("adjustment"), "got: {dup_msg}");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn runs_create_parallel_original_and_adjustment_race_with_advisory_lock(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let maker = Uuid::new_v4();
    let emp = Uuid::new_v4();
    mount_audit(&mock).await;
    mount_token_identity(&mock, "maker", maker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_period_closed(&mock, 2026, 7, true).await;
    mount_monthly_summary(&mock, json!([])).await;
    mount_profiles_with_status(
        &mock,
        &[(maker, "Maker", "maker", true), (emp, "Ahmad", "emp", true)],
    )
    .await;
    seed_employee(&pool, emp).await?;
    let app = make_app(pool.clone(), &mock.uri())?;

    let (st_c, comp_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/components",
        Some("maker"),
        Some(json!({ "code": "GAPOK", "name": "Gaji Pokok", "type": "BASE" })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let comp_id = Uuid::parse_str(comp_resp["data"]["id"].as_str().ok_or("missing id")?)?;
    assign_fixed(&app, "maker", emp, comp_id, 3_000_000, "2026-01-01").await?;

    let payload_orig = json!({ "year": 2026, "month": 7 });
    let (o1, o2) = tokio::join!(
        send_json(
            &app,
            Method::POST,
            "/payroll/runs",
            Some("maker"),
            Some(payload_orig.clone())
        ),
        send_json(
            &app,
            Method::POST,
            "/payroll/runs",
            Some("maker"),
            Some(payload_orig)
        ),
    );
    let mut orig_statuses = vec![o1?.0, o2?.0];
    orig_statuses.sort_by_key(StatusCode::as_u16);
    assert_eq!(
        orig_statuses,
        vec![StatusCode::CREATED, StatusCode::CONFLICT]
    );

    let payload_adj = json!({ "year": 2026, "month": 7, "kind": "ADJUSTMENT" });
    let (a1, a2, a3) = tokio::join!(
        send_json(
            &app,
            Method::POST,
            "/payroll/runs",
            Some("maker"),
            Some(payload_adj.clone())
        ),
        send_json(
            &app,
            Method::POST,
            "/payroll/runs",
            Some("maker"),
            Some(payload_adj.clone())
        ),
        send_json(
            &app,
            Method::POST,
            "/payroll/runs",
            Some("maker"),
            Some(payload_adj.clone())
        ),
    );
    let mut seqs = Vec::new();
    for res in [a1?, a2?, a3?] {
        assert_eq!(res.0, StatusCode::CREATED, "adj race failed: {}", res.1);
        seqs.push(res.1["data"]["sequence"].as_i64().ok_or("missing seq")?);
    }
    seqs.sort_unstable();
    assert_eq!(seqs, vec![1, 2, 3]);

    sqlx::query(
        "UPDATE payroll_runs SET deleted_at = now() \
         WHERE year = 2026 AND month = 7 AND kind = 'ADJUSTMENT' AND sequence = 3",
    )
    .execute(&pool)
    .await?;
    let (st_a4, a4) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(payload_adj),
    )
    .await?;
    assert_eq!(st_a4, StatusCode::CREATED);
    assert_eq!(a4["data"]["sequence"], 4);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn runs_recalculate_reports_changed_only_emits_audit_and_races_safely_with_submit(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let maker = Uuid::new_v4();
    let emp_a = Uuid::new_v4();
    let emp_b = Uuid::new_v4();
    mount_audit(&mock).await;
    mount_token_identity(&mock, "maker", maker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_period_closed(&mock, 2026, 7, true).await;
    mount_monthly_summary(&mock, json!([])).await;
    mount_profiles_with_status(
        &mock,
        &[
            (maker, "Maker", "maker", true),
            (emp_a, "Ahmad", "emp-a", true),
            (emp_b, "Budi", "emp-b", true),
        ],
    )
    .await;
    seed_employee(&pool, emp_a).await?;
    seed_employee(&pool, emp_b).await?;
    let app = make_app(pool.clone(), &mock.uri())?;

    let (st_c, comp_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/components",
        Some("maker"),
        Some(json!({ "code": "GAPOK", "name": "Gaji Pokok", "type": "BASE" })),
    )
    .await?;
    assert_eq!(st_c, StatusCode::CREATED);
    let comp_id = Uuid::parse_str(comp_resp["data"]["id"].as_str().ok_or("missing id")?)?;
    assign_fixed(&app, "maker", emp_a, comp_id, 3_000_000, "2026-01-01").await?;
    assign_fixed(&app, "maker", emp_b, comp_id, 4_000_000, "2026-01-01").await?;

    let (st_run, run_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7 })),
    )
    .await?;
    assert_eq!(st_run, StatusCode::CREATED);
    let run_id = run_resp["data"]["id"].as_str().ok_or("missing run id")?;

    assign_fixed(&app, "maker", emp_a, comp_id, 3_400_000, "2026-07-01").await?;
    let (st_recalc, recalc) = send_json(
        &app,
        Method::POST,
        &format!("/payroll/runs/{run_id}/recalculate"),
        Some("maker"),
        None,
    )
    .await?;
    assert_eq!(st_recalc, StatusCode::OK, "recalc failed: {recalc}");
    assert_eq!(recalc["data"]["totals"]["net"], 7_400_000);
    assert_eq!(recalc["data"]["previousDraft"]["net"], 7_000_000);
    let changed = recalc["data"]["previousDraft"]["changedPayslips"]
        .as_array()
        .ok_or("missing changedPayslips")?;
    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0]["userId"], emp_a.to_string());
    assert_eq!(changed[0]["displayName"], "Ahmad");
    assert_eq!(changed[0]["previousNet"], 3_000_000);
    assert_eq!(changed[0]["currentNet"], 3_400_000);

    let audits = audit_events(&mock).await?;
    let recalc_audit = audits
        .iter()
        .find(|e| e["action"] == "payroll.run.recalculate")
        .ok_or("missing recalculate audit")?;
    assert_eq!(recalc_audit["metadata"]["changed"], 1);
    assert_eq!(recalc_audit["metadata"]["net"], 7_400_000);

    assign_fixed(&app, "maker", emp_a, comp_id, 3_600_000, "2026-07-15").await?;
    let recalc_uri = format!("/payroll/runs/{run_id}/recalculate");
    let submit_uri = format!("/payroll/runs/{run_id}/submit");
    let (r_res, s_res) = tokio::join!(
        send_json(&app, Method::POST, &recalc_uri, Some("maker"), None),
        send_json(&app, Method::POST, &submit_uri, Some("maker"), None),
    );
    let (r_status, _) = r_res?;
    let (s_status, _) = s_res?;
    assert_eq!(s_status, StatusCode::OK);
    assert!(
        r_status == StatusCode::OK || r_status == StatusCode::CONFLICT,
        "unexpected race status: {r_status}"
    );
    let (st_after, after_run) = send_json(
        &app,
        Method::GET,
        &format!("/payroll/runs/{run_id}"),
        Some("maker"),
        None,
    )
    .await?;
    assert_eq!(st_after, StatusCode::OK);
    assert_eq!(after_run["data"]["status"], "SUBMITTED");
    if r_status == StatusCode::CONFLICT {
        assert_eq!(after_run["data"]["totals"]["net"], 7_400_000);
    } else {
        assert_eq!(after_run["data"]["totals"]["net"], 7_600_000);
    }

    let (st_sub_recalc, _) =
        send_json(&app, Method::POST, &recalc_uri, Some("maker"), None).await?;
    assert_eq!(st_sub_recalc, StatusCode::CONFLICT);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn runs_submit_approve_lifecycle_enforces_maker_checker_and_terminal_approved(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let maker = Uuid::new_v4();
    let checker = Uuid::new_v4();
    let emp = Uuid::new_v4();
    mount_audit(&mock).await;
    mount_token_identity(&mock, "maker", maker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_token_identity(&mock, "checker", checker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_period_closed(&mock, 2026, 7, true).await;
    mount_monthly_summary(&mock, json!([])).await;
    mount_profiles_with_status(
        &mock,
        &[
            (maker, "Pembuat", "maker", true),
            (checker, "Penyetuju", "checker", true),
            (emp, "Ahmad", "emp", true),
        ],
    )
    .await;
    seed_employee(&pool, emp).await?;
    let app = make_app(pool.clone(), &mock.uri())?;

    let (_, comp_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/components",
        Some("maker"),
        Some(json!({ "code": "GAPOK", "name": "Gaji Pokok", "type": "BASE" })),
    )
    .await?;
    let comp_id = Uuid::parse_str(comp_resp["data"]["id"].as_str().ok_or("missing id")?)?;
    assign_fixed(&app, "maker", emp, comp_id, 3_500_000, "2026-01-01").await?;

    let (_, run_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7 })),
    )
    .await?;
    let run_id = run_resp["data"]["id"].as_str().ok_or("missing run id")?;
    let submit_uri = format!("/payroll/runs/{run_id}/submit");
    let approve_uri = format!("/payroll/runs/{run_id}/approve");
    let recalc_uri = format!("/payroll/runs/{run_id}/recalculate");

    let (st_app_draft, _) =
        send_json(&app, Method::POST, &approve_uri, Some("checker"), None).await?;
    assert_eq!(st_app_draft, StatusCode::CONFLICT);

    let (st_sub, sub_resp) =
        send_json(&app, Method::POST, &submit_uri, Some("maker"), None).await?;
    assert_eq!(st_sub, StatusCode::OK);
    assert_eq!(sub_resp["data"]["status"], "SUBMITTED");
    assert_eq!(sub_resp["data"]["submittedBy"]["displayName"], "Pembuat");
    assert!(sub_resp["data"]["submittedAt"].is_string());

    let (st_self, _) = send_json(&app, Method::POST, &approve_uri, Some("maker"), None).await?;
    assert_eq!(st_self, StatusCode::FORBIDDEN);

    let (st_app, app_resp) =
        send_json(&app, Method::POST, &approve_uri, Some("checker"), None).await?;
    assert_eq!(st_app, StatusCode::OK);
    assert_eq!(app_resp["data"]["status"], "APPROVED");
    assert_eq!(app_resp["data"]["approvedBy"]["displayName"], "Penyetuju");
    assert!(app_resp["data"]["approvedAt"].is_string());

    for uri in [&recalc_uri, &submit_uri, &approve_uri] {
        let (st, body) = send_json(&app, Method::POST, uri, Some("checker"), None).await?;
        assert_eq!(st, StatusCode::CONFLICT);
        let msg = body["message"]
            .as_str()
            .ok_or("missing conflict msg")?
            .to_lowercase();
        assert!(msg.contains("adjustment"), "got: {msg}");
    }

    let audits = audit_events(&mock).await?;
    let actions: Vec<&str> = audits.iter().filter_map(|e| e["action"].as_str()).collect();
    assert!(actions.contains(&"payroll.run.submit"));
    assert!(actions.contains(&"payroll.payslip.denied"));
    assert!(actions.contains(&"payroll.run.approve"));
    let approve_audit = audits
        .iter()
        .find(|e| e["action"] == "payroll.run.approve")
        .ok_or("missing approve audit")?;
    assert_eq!(approve_audit["metadata"]["net"], 3_500_000);
    assert_eq!(approve_audit["metadata"]["employees"], 1);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn runs_list_and_internal_runs_enforce_token_i64_and_adjustment_ordering(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let maker = Uuid::new_v4();
    let checker = Uuid::new_v4();
    let emp = Uuid::new_v4();
    mount_audit(&mock).await;
    mount_token_identity(&mock, "maker", maker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_token_identity(&mock, "checker", checker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_period_closed(&mock, 2026, 6, true).await;
    mount_period_closed(&mock, 2026, 7, true).await;
    mount_monthly_summary(&mock, json!([])).await;
    mount_profiles_with_status(
        &mock,
        &[
            (maker, "Maker", "maker", true),
            (checker, "Checker", "checker", true),
            (emp, "Ahmad", "emp", true),
        ],
    )
    .await;
    seed_employee(&pool, emp).await?;
    let app = make_app(pool.clone(), &mock.uri())?;

    let (_, comp_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/components",
        Some("maker"),
        Some(json!({ "code": "GAPOK", "name": "Gaji Pokok", "type": "BASE" })),
    )
    .await?;
    let comp_id = Uuid::parse_str(comp_resp["data"]["id"].as_str().ok_or("missing id")?)?;
    assign_fixed(&app, "maker", emp, comp_id, 3_500_000, "2026-01-01").await?;

    let (_, jun_orig) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 6 })),
    )
    .await?;
    let (_, jul_orig) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7 })),
    )
    .await?;
    let (_, jul_adj1) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7, "kind": "ADJUSTMENT" })),
    )
    .await?;
    let (_, jul_adj2) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7, "kind": "ADJUSTMENT" })),
    )
    .await?;

    let jul_adj1_id = jul_adj1["data"]["id"].as_str().ok_or("missing id")?;
    send_json(
        &app,
        Method::POST,
        &format!("/payroll/runs/{jul_adj1_id}/submit"),
        Some("maker"),
        None,
    )
    .await?;
    send_json(
        &app,
        Method::POST,
        &format!("/payroll/runs/{jul_adj1_id}/approve"),
        Some("checker"),
        None,
    )
    .await?;

    let (st_pub, pub_list) = send_json(
        &app,
        Method::GET,
        "/payroll/runs?year=2026",
        Some("maker"),
        None,
    )
    .await?;
    assert_eq!(st_pub, StatusCode::OK);
    let ids: Vec<&str> = pub_list["data"]
        .as_array()
        .ok_or("expected array")?
        .iter()
        .filter_map(|r| r["id"].as_str())
        .collect();
    assert_eq!(
        ids,
        vec![
            jul_adj2["data"]["id"].as_str().ok_or("missing")?,
            jul_adj1_id,
            jul_orig["data"]["id"].as_str().ok_or("missing")?,
            jun_orig["data"]["id"].as_str().ok_or("missing")?,
        ]
    );

    let (st_401_missing, _) = send_internal(&app, "/payroll/internal/runs", None).await?;
    let (st_401_wrong, _) = send_internal(&app, "/payroll/internal/runs", Some("bad")).await?;
    assert_eq!(st_401_missing, StatusCode::UNAUTHORIZED);
    assert_eq!(st_401_wrong, StatusCode::UNAUTHORIZED);

    let (st_int, int_body) = send_internal(
        &app,
        "/payroll/internal/runs?status=APPROVED&year=",
        Some("prov-123"),
    )
    .await?;
    assert_eq!(st_int, StatusCode::OK);
    let int_arr = int_body["data"].as_array().ok_or("expected array")?;
    assert_eq!(int_arr.len(), 1);
    assert_eq!(int_arr[0]["id"], jul_adj1_id);
    assert_eq!(int_arr[0]["totals"]["gross"], 3_500_000);
    assert_eq!(int_arr[0]["totals"]["deductions"], 0);
    assert_eq!(int_arr[0]["totals"]["net"], 3_500_000);
    assert!(int_arr[0]["totals"]["net"].is_i64());

    for bad_q in [
        "/payroll/internal/runs?status=BOGUS",
        "/payroll/internal/runs?year=abc",
        "/payroll/internal/runs?year[]=2026",
    ] {
        let (st_bad, _) = send_internal(&app, bad_q, Some("prov-123")).await?;
        assert_eq!(st_bad, StatusCode::BAD_REQUEST, "expected 400 on {bad_q}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn payslips_enforce_approved_only_adjustment_precedence_line_sort_and_audit(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let maker = Uuid::new_v4();
    let checker = Uuid::new_v4();
    let emp_a = Uuid::new_v4();
    let emp_z = Uuid::new_v4();
    mount_audit(&mock).await;
    mount_token_identity(&mock, "maker", maker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_token_identity(&mock, "checker", checker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_token_identity(
        &mock,
        "emp-a",
        emp_a,
        &["EMPLOYEE"],
        &["payroll-payslips.read-own"],
    )
    .await;
    mount_period_closed(&mock, 2026, 7, true).await;
    mount_monthly_summary(
        &mock,
        json!([
            {
                "userId": emp_a,
                "presentDays": 20,
                "absentDays": 1,
                "lateCount": 0,
                "lateMinutes": 0,
                "earlyLeaveCount": 0,
                "leaveDays": 0,
                "officialDutyDays": 0
            },
            {
                "userId": emp_z,
                "presentDays": 22,
                "absentDays": 0,
                "lateCount": 0,
                "lateMinutes": 0,
                "earlyLeaveCount": 0,
                "leaveDays": 0,
                "officialDutyDays": 0
            }
        ]),
    )
    .await;
    mount_profiles_with_status(
        &mock,
        &[
            (maker, "Maker", "maker", true),
            (checker, "Checker", "checker", true),
            (emp_a, "Ahmad", "19800101", true),
            (emp_z, "Zahra", "19800102", true),
        ],
    )
    .await;
    seed_employee(&pool, emp_z).await?;
    seed_employee(&pool, emp_a).await?;
    let app = make_app(pool.clone(), &mock.uri())?;

    let c_ded = Uuid::parse_str(
        send_json(
            &app,
            Method::POST,
            "/payroll/components",
            Some("maker"),
            Some(json!({ "code": "POT_ABSEN", "name": "Potongan Absen", "type": "DEDUCTION", "driver": "ABSENT_DAYS" })),
        )
        .await?
        .1["data"]["id"]
            .as_str()
            .ok_or("missing")?,
    )?;
    let c_att = Uuid::parse_str(
        send_json(
            &app,
            Method::POST,
            "/payroll/components",
            Some("maker"),
            Some(json!({ "code": "UANG_HADIR", "name": "Uang Hadir", "type": "ATTENDANCE_DRIVEN", "driver": "PRESENT_DAYS" })),
        )
        .await?
        .1["data"]["id"]
            .as_str()
            .ok_or("missing")?,
    )?;
    let c_allow = Uuid::parse_str(
        send_json(
            &app,
            Method::POST,
            "/payroll/components",
            Some("maker"),
            Some(json!({ "code": "TUNJ_JAB", "name": "Tunjangan Jabatan", "type": "ALLOWANCE" })),
        )
        .await?
        .1["data"]["id"]
            .as_str()
            .ok_or("missing")?,
    )?;
    let c_base = Uuid::parse_str(
        send_json(
            &app,
            Method::POST,
            "/payroll/components",
            Some("maker"),
            Some(json!({ "code": "GAPOK", "name": "Gaji Pokok", "type": "BASE" })),
        )
        .await?
        .1["data"]["id"]
            .as_str()
            .ok_or("missing")?,
    )?;

    assign_fixed(&app, "maker", emp_a, c_base, 3_000_000, "2026-01-01").await?;
    assign_fixed(&app, "maker", emp_a, c_allow, 500_000, "2026-01-01").await?;
    assign_driven(&app, "maker", emp_a, c_att, 50_000, "2026-01-01").await?;
    assign_driven(&app, "maker", emp_a, c_ded, 100_000, "2026-01-01").await?;
    assign_fixed(&app, "maker", emp_z, c_base, 4_000_000, "2026-01-01").await?;

    let (_, orig_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7 })),
    )
    .await?;
    let orig_id = orig_resp["data"]["id"].as_str().ok_or("missing orig id")?;

    let (st_me_draft, _) = send_json(
        &app,
        Method::GET,
        "/payroll/payslips/me",
        Some("emp-a"),
        None,
    )
    .await?;
    assert_eq!(st_me_draft, StatusCode::NOT_FOUND);

    let audits_before_latest = audit_events(&mock).await?.len();
    let (st_latest_none, latest_none) = send_json(
        &app,
        Method::GET,
        "/payroll/payslips/me/latest-period",
        Some("emp-a"),
        None,
    )
    .await?;
    assert_eq!(st_latest_none, StatusCode::OK);
    assert_eq!(latest_none["data"], Value::Null);
    assert_eq!(audit_events(&mock).await?.len(), audits_before_latest);

    let (st_run_slips, run_slips) = send_json(
        &app,
        Method::GET,
        &format!("/payroll/runs/{orig_id}/payslips"),
        Some("maker"),
        None,
    )
    .await?;
    assert_eq!(st_run_slips, StatusCode::OK);
    let slips_arr = run_slips["data"].as_array().ok_or("expected array")?;
    assert_eq!(slips_arr.len(), 2);
    assert_eq!(slips_arr[0]["employee"]["displayName"], "Ahmad");
    assert_eq!(slips_arr[1]["employee"]["displayName"], "Zahra");
    assert_eq!(slips_arr[0]["gross"], 4_500_000);
    assert_eq!(slips_arr[0]["deductions"], 100_000);
    assert_eq!(slips_arr[0]["net"], 4_400_000);

    let ahmad_slip_id = slips_arr[0]["id"].as_str().ok_or("missing slip id")?;
    let (st_detail, detail) = send_json(
        &app,
        Method::GET,
        &format!("/payroll/payslips/{ahmad_slip_id}"),
        Some("maker"),
        None,
    )
    .await?;
    assert_eq!(st_detail, StatusCode::OK);
    let line_types: Vec<&str> = detail["data"]["lines"]
        .as_array()
        .ok_or("expected lines")?
        .iter()
        .filter_map(|l| l["componentType"].as_str())
        .collect();
    assert_eq!(
        line_types,
        vec!["BASE", "ALLOWANCE", "ATTENDANCE_DRIVEN", "DEDUCTION"]
    );

    send_json(
        &app,
        Method::POST,
        &format!("/payroll/runs/{orig_id}/submit"),
        Some("maker"),
        None,
    )
    .await?;
    let (st_me_sub, _) = send_json(
        &app,
        Method::GET,
        "/payroll/payslips/me",
        Some("emp-a"),
        None,
    )
    .await?;
    assert_eq!(st_me_sub, StatusCode::NOT_FOUND);

    send_json(
        &app,
        Method::POST,
        &format!("/payroll/runs/{orig_id}/approve"),
        Some("checker"),
        None,
    )
    .await?;

    let audits_before_latest2 = audit_events(&mock).await?.len();
    let (st_latest, latest) = send_json(
        &app,
        Method::GET,
        "/payroll/payslips/me/latest-period",
        Some("emp-a"),
        None,
    )
    .await?;
    assert_eq!(st_latest, StatusCode::OK);
    assert_eq!(latest["data"], json!({ "year": 2026, "month": 7 }));
    assert_eq!(audit_events(&mock).await?.len(), audits_before_latest2);

    let (st_me_orig, me_orig) = send_json(
        &app,
        Method::GET,
        "/payroll/payslips/me?year=2026&month=7",
        Some("emp-a"),
        None,
    )
    .await?;
    assert_eq!(st_me_orig, StatusCode::OK);
    assert_eq!(me_orig["data"]["run"]["id"], orig_id);
    assert_eq!(me_orig["data"]["run"]["kind"], "ORIGINAL");
    assert_eq!(me_orig["data"]["net"], 4_400_000);

    assign_fixed(&app, "maker", emp_a, c_base, 3_250_000, "2026-07-01").await?;
    let (_, adj_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7, "kind": "ADJUSTMENT" })),
    )
    .await?;
    let adj_id = adj_resp["data"]["id"].as_str().ok_or("missing adj id")?;
    assert_eq!(adj_resp["data"]["sequence"], 1);
    send_json(
        &app,
        Method::POST,
        &format!("/payroll/runs/{adj_id}/submit"),
        Some("maker"),
        None,
    )
    .await?;
    send_json(
        &app,
        Method::POST,
        &format!("/payroll/runs/{adj_id}/approve"),
        Some("checker"),
        None,
    )
    .await?;

    let (st_me_adj, me_adj) = send_json(
        &app,
        Method::GET,
        "/payroll/payslips/me?year=2026&month=7",
        Some("emp-a"),
        None,
    )
    .await?;
    assert_eq!(st_me_adj, StatusCode::OK);
    assert_eq!(me_adj["data"]["run"]["id"], adj_id);
    assert_eq!(me_adj["data"]["run"]["kind"], "ADJUSTMENT");
    assert_eq!(me_adj["data"]["net"], 4_650_000);

    let (st_me_default, me_default) = send_json(
        &app,
        Method::GET,
        "/payroll/payslips/me",
        Some("emp-a"),
        None,
    )
    .await?;
    assert_eq!(st_me_default, StatusCode::OK);
    assert_eq!(me_default["data"]["run"]["id"], adj_id);
    assert_eq!(me_default["data"]["run"]["kind"], "ADJUSTMENT");

    let audits = audit_events(&mock).await?;
    assert!(audits.iter().any(|e| {
        e["action"] == "payroll.payslip.read"
            && e["metadata"]["scope"] == "run"
            && e["metadata"]["count"] == 2
    }));
    assert!(audits.iter().any(|e| {
        e["action"] == "payroll.payslip.read"
            && e["metadata"]["owner"] == emp_a.to_string()
            && e["metadata"]["runId"] == orig_id
    }));
    assert!(audits.iter().any(|e| {
        e["action"] == "payroll.payslip.read-own"
            && e["metadata"]["runId"] == adj_id
            && e["metadata"]["year"] == 2026
            && e["metadata"]["month"] == 7
    }));
    Ok(())
}

#[test]
fn payroll_raw_query_dtos_emit_openapi_parameter_in_query() -> TestResult {
    use utoipa::IntoParams;

    let run_params = PayrollRunQuery::into_params(|| None);
    assert_eq!(run_params.len(), 2);
    for p in &run_params {
        assert_eq!(serde_json::to_value(p)?["in"], "query");
    }

    let payslip_params = MyPayslipQuery::into_params(|| None);
    assert_eq!(payslip_params.len(), 2);
    for p in &payslip_params {
        assert_eq!(serde_json::to_value(p)?["in"], "query");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn run_payslips_returns_empty_when_parent_run_is_soft_deleted(pool: PgPool) -> TestResult {
    let mock = MockServer::start().await;
    let maker = Uuid::new_v4();
    let emp = Uuid::new_v4();
    mount_audit(&mock).await;
    mount_token_identity(&mock, "maker", maker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_period_closed(&mock, 2026, 7, true).await;
    mount_monthly_summary(&mock, json!([])).await;
    mount_profiles_with_status(
        &mock,
        &[(maker, "Maker", "maker", true), (emp, "Ahmad", "emp", true)],
    )
    .await;
    seed_employee(&pool, emp).await?;
    let app = make_app(pool.clone(), &mock.uri())?;

    let (_, comp_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/components",
        Some("maker"),
        Some(json!({ "code": "GAPOK", "name": "Gaji Pokok", "type": "BASE" })),
    )
    .await?;
    let comp_id = Uuid::parse_str(comp_resp["data"]["id"].as_str().ok_or("missing id")?)?;
    assign_fixed(&app, "maker", emp, comp_id, 3_000_000, "2026-01-01").await?;

    let (_, run_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7 })),
    )
    .await?;
    let run_id_str = run_resp["data"]["id"].as_str().ok_or("missing run id")?;
    let run_id = Uuid::parse_str(run_id_str)?;

    sqlx::query("UPDATE payroll_runs SET deleted_at = now() WHERE id = $1")
        .bind(run_id)
        .execute(&pool)
        .await?;

    let (st, body) = send_json(
        &app,
        Method::GET,
        &format!("/payroll/runs/{run_id_str}/payslips"),
        Some("maker"),
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body["data"], json!([]));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn run_mutations_emit_audit_even_when_post_commit_profile_lookup_fails(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let maker = Uuid::new_v4();
    let checker = Uuid::new_v4();
    let emp = Uuid::new_v4();
    mount_audit(&mock).await;
    mount_token_identity(&mock, "maker", maker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_token_identity(&mock, "checker", checker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_period_closed(&mock, 2026, 7, true).await;
    mount_monthly_summary(&mock, json!([])).await;

    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .and(body_partial_json(json!({ "userIds": [emp] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "userId": emp.to_string(),
                "identifier": "emp-1",
                "isActive": true,
                "name": "Ahmad",
                "nik": "3205010101900001",
                "gender": "MALE",
                "birthPlace": "Garut",
                "birthDate": "1990-01-01"
            }]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&mock)
        .await;

    seed_employee(&pool, emp).await?;
    let app = make_app(pool.clone(), &mock.uri())?;
    let comp_id: Uuid = sqlx::query_scalar(
        "INSERT INTO salary_components (code, name, type) VALUES ('GAPOK', 'Gaji Pokok', 'BASE') RETURNING id",
    )
    .fetch_one(&pool)
    .await?;
    sqlx::query(
        "INSERT INTO salary_assignments (user_id, component_id, amount, effective_from, created_by) \
         VALUES ($1, $2, 3000000, '2026-01-01', $3)",
    )
    .bind(emp)
    .bind(comp_id)
    .bind(maker)
    .execute(&pool)
    .await?;

    let (st_create, _) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7 })),
    )
    .await?;
    assert_eq!(st_create, StatusCode::SERVICE_UNAVAILABLE);
    let run_id: Uuid = sqlx::query_scalar("SELECT id FROM payroll_runs LIMIT 1")
        .fetch_one(&pool)
        .await?;

    let (st_recalc, _) = send_json(
        &app,
        Method::POST,
        &format!("/payroll/runs/{run_id}/recalculate"),
        Some("maker"),
        None,
    )
    .await?;
    assert_eq!(st_recalc, StatusCode::SERVICE_UNAVAILABLE);

    let (st_sub, _) = send_json(
        &app,
        Method::POST,
        &format!("/payroll/runs/{run_id}/submit"),
        Some("maker"),
        None,
    )
    .await?;
    assert_eq!(st_sub, StatusCode::SERVICE_UNAVAILABLE);

    let (st_app, _) = send_json(
        &app,
        Method::POST,
        &format!("/payroll/runs/{run_id}/approve"),
        Some("checker"),
        None,
    )
    .await?;
    assert_eq!(st_app, StatusCode::SERVICE_UNAVAILABLE);

    let audits = audit_events(&mock).await?;
    let actions: Vec<&str> = audits.iter().filter_map(|e| e["action"].as_str()).collect();
    assert_eq!(
        actions,
        vec![
            "payroll.run.create",
            "payroll.run.recalculate",
            "payroll.run.submit",
            "payroll.run.approve",
        ]
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn runs_recalculate_rejects_empty_active_roster_and_preserves_existing_draft_payslips(
    pool: PgPool,
) -> TestResult {
    let mock = MockServer::start().await;
    let maker = Uuid::new_v4();
    let emp = Uuid::new_v4();
    mount_audit(&mock).await;
    mount_token_identity(&mock, "maker", maker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_period_closed(&mock, 2026, 7, true).await;
    mount_monthly_summary(&mock, json!([])).await;
    mount_profiles_with_status(
        &mock,
        &[(maker, "Maker", "maker", true), (emp, "Ahmad", "emp", true)],
    )
    .await;
    seed_employee(&pool, emp).await?;
    let app = make_app(pool.clone(), &mock.uri())?;

    let (_, comp_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/components",
        Some("maker"),
        Some(json!({ "code": "GAPOK", "name": "Gaji Pokok", "type": "BASE" })),
    )
    .await?;
    let comp_id = Uuid::parse_str(comp_resp["data"]["id"].as_str().ok_or("missing id")?)?;
    assign_fixed(&app, "maker", emp, comp_id, 3_000_000, "2026-01-01").await?;

    let (st_run, run_resp) = send_json(
        &app,
        Method::POST,
        "/payroll/runs",
        Some("maker"),
        Some(json!({ "year": 2026, "month": 7 })),
    )
    .await?;
    assert_eq!(st_run, StatusCode::CREATED);
    let run_id_str = run_resp["data"]["id"].as_str().ok_or("missing run id")?;
    let run_id = Uuid::parse_str(run_id_str)?;

    mock.reset().await;
    mount_audit(&mock).await;
    mount_token_identity(&mock, "maker", maker, &["ADMIN"], FULL_PAYROLL_PERMS).await;
    mount_monthly_summary(&mock, json!([])).await;
    mount_profiles_with_status(
        &mock,
        &[
            (maker, "Maker", "maker", true),
            (emp, "Ahmad", "emp", false),
        ],
    )
    .await;

    let (st_recalc, body) = send_json(
        &app,
        Method::POST,
        &format!("/payroll/runs/{run_id_str}/recalculate"),
        Some("maker"),
        None,
    )
    .await?;
    assert_eq!(st_recalc, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(body["code"], "EMPTY_ROSTER");
    assert_eq!(body["message"], "No active employees for this period");

    let (count, total_net): (i64, i64) = sqlx::query_as(
        "SELECT COUNT(*), COALESCE(SUM(net_amount), 0)::BIGINT FROM payslips WHERE payroll_run_id = $1",
    )
    .bind(run_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(count, 1);
    assert_eq!(total_net, 3_000_000);
    Ok(())
}
