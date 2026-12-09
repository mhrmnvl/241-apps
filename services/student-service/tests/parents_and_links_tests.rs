mod common;

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::modules::parents::domain::IncomeRange;
use student_service::modules::parents::{ParentsApi, router};
use tower::ServiceExt;
use utoipa::OpenApi;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::{MockIdentityPort, PROVISIONING_TOKEN, TestResult, build_single_server_state};

fn build_app(
    pool: PgPool,
    mock_uri: &str,
    identity: Arc<MockIdentityPort>,
) -> Result<Router, Box<dyn std::error::Error>> {
    let state = build_single_server_state(pool, mock_uri, identity)?;
    Ok(router().with_state(state))
}

fn parent_identities() -> Arc<MockIdentityPort> {
    Arc::new(
        MockIdentityPort::new()
            .with_user(
                "admin-token",
                Uuid::new_v4(),
                &[
                    "parents.read",
                    "parents.create",
                    "parents.update",
                    "parents.delete",
                ],
            )
            .with_user("read-token", Uuid::new_v4(), &["parents.read"]),
    )
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    bearer: Option<&str>,
    prov_token: Option<&str>,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = bearer {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    if let Some(token) = prov_token {
        builder = builder.header("x-provisioning-token", token);
    }
    let req = if let Some(payload) = body {
        builder
            .header("content-type", "application/json")
            .body(Body::from(payload.to_string()))?
    } else {
        builder.body(Body::empty())?
    };
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await?;
    let parsed = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)?
    };
    Ok((status, parsed))
}

async fn mount_occupation_summary(server: &MockServer, id: Uuid, summary: Option<(&str, bool)>) {
    let data = summary.map_or(
        Value::Null,
        |(name, is_active)| json!({ "id": id, "name": name, "isActive": is_active }),
    );
    Mock::given(method("GET"))
        .and(path(format!("/occupations/{id}/summary")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": data
        })))
        .mount(server)
        .await;
}

async fn mount_reference_batches(
    server: &MockServer,
    occupations: Vec<Value>,
    educations: Vec<Value>,
) {
    Mock::given(method("POST"))
        .and(path("/occupations/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": occupations
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/educations/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": educations
        })))
        .mount(server)
        .await;
}

async fn insert_student(pool: &PgPool, nis: &str, deleted: bool) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO students (user_id, nis, nisn, status, deleted_at) \
         VALUES ($1, $2, '', 'ACTIVE', CASE WHEN $3 THEN now() ELSE NULL END) \
         RETURNING id",
    )
    .bind(Uuid::new_v4())
    .bind(nis)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_parent_link(
    pool: &PgPool,
    student_id: Uuid,
    parent_id: Uuid,
    relation: &str,
    is_primary: bool,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO student_parents (student_id, parent_id, relation, is_primary, deleted_at) \
         VALUES ($1, $2, $3, $4, CASE WHEN $5 THEN now() ELSE NULL END) \
         RETURNING id",
    )
    .bind(student_id)
    .bind(parent_id)
    .bind(relation)
    .bind(is_primary)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

#[test]
fn income_range_serializes_exact_screaming_snake_case_and_openapi_exposes_all_six_operations()
-> TestResult {
    let expected = [
        (IncomeRange::Below500K, "\"BELOW_500K\""),
        (IncomeRange::Between500K1M, "\"BETWEEN_500K_1M\""),
        (IncomeRange::Between1M2M, "\"BETWEEN_1M_2M\""),
        (IncomeRange::Between2M3M, "\"BETWEEN_2M_3M\""),
        (IncomeRange::Above3M, "\"ABOVE_3M\""),
    ];
    for (variant, wire) in expected {
        assert_eq!(serde_json::to_string(&variant)?, wire);
        assert_eq!(serde_json::from_str::<IncomeRange>(wire)?, variant);
    }

    let doc = serde_json::to_value(ParentsApi::openapi())?;
    let paths = doc["paths"]
        .as_object()
        .ok_or("openapi paths object missing")?;
    assert!(paths["/parents"]["get"].is_object());
    assert!(paths["/parents"]["post"].is_object());
    assert!(paths["/parents/{id}"]["get"].is_object());
    assert!(paths["/parents/{id}"]["patch"].is_object());
    assert!(paths["/parents/{id}"]["delete"].is_object());
    assert!(paths["/parents/count-by-occupation/{occupationId}"]["get"].is_object());
    assert_eq!(
        doc["components"]["schemas"]["IncomeRange"]["enum"],
        json!([
            "BELOW_500K",
            "BETWEEN_500K_1M",
            "BETWEEN_1M_2M",
            "BETWEEN_2M_3M",
            "ABOVE_3M"
        ])
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_parent_rejects_duplicate_nik_409_missing_occupation_404_and_inactive_occupation_409(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool, &server.uri(), parent_identities())?;

    let active_occ = Uuid::new_v4();
    let missing_occ = Uuid::new_v4();
    let inactive_occ = Uuid::new_v4();
    let edu_id = Uuid::new_v4();

    mount_occupation_summary(&server, active_occ, Some(("Wiraswasta", true))).await;
    mount_occupation_summary(&server, missing_occ, None).await;
    mount_occupation_summary(&server, inactive_occ, Some(("Arsip Lama", false))).await;
    mount_reference_batches(
        &server,
        vec![json!({ "id": active_occ, "name": "Wiraswasta", "isActive": true })],
        vec![json!({ "id": edu_id, "name": "S1" })],
    )
    .await;

    let (unauth, _) =
        send_json(&app, Method::POST, "/parents", None, None, Some(json!({}))).await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let (forbid, _) = send_json(
        &app,
        Method::POST,
        "/parents",
        Some("read-token"),
        None,
        Some(json!({
            "name": "Budi",
            "nik": "3204010101700001",
            "birthPlace": "Bandung",
            "birthDate": "1970-01-01",
            "occupationId": active_occ
        })),
    )
    .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);

    let (bad_nik, _) = send_json(
        &app,
        Method::POST,
        "/parents",
        Some("admin-token"),
        None,
        Some(json!({
            "name": "Budi",
            "nik": "12345678901234567",
            "birthPlace": "Bandung",
            "birthDate": "1970-01-01",
            "occupationId": active_occ
        })),
    )
    .await?;
    assert_eq!(bad_nik, StatusCode::BAD_REQUEST);

    let (bad_date, _) = send_json(
        &app,
        Method::POST,
        "/parents",
        Some("admin-token"),
        None,
        Some(json!({
            "name": "Budi",
            "nik": "3204010101700001",
            "birthPlace": "Bandung",
            "birthDate": "01-01-1970",
            "occupationId": active_occ
        })),
    )
    .await?;
    assert_eq!(bad_date, StatusCode::BAD_REQUEST);

    let (missing_status, _) = send_json(
        &app,
        Method::POST,
        "/parents",
        Some("admin-token"),
        None,
        Some(json!({
            "name": "Budi",
            "nik": "3204010101700001",
            "birthPlace": "Bandung",
            "birthDate": "1970-01-01",
            "occupationId": missing_occ
        })),
    )
    .await?;
    assert_eq!(missing_status, StatusCode::NOT_FOUND);

    let (inactive_status, _) = send_json(
        &app,
        Method::POST,
        "/parents",
        Some("admin-token"),
        None,
        Some(json!({
            "name": "Budi",
            "nik": "3204010101700001",
            "birthPlace": "Bandung",
            "birthDate": "1970-01-01",
            "occupationId": inactive_occ
        })),
    )
    .await?;
    assert_eq!(inactive_status, StatusCode::CONFLICT);

    let payload = json!({
        "name": "Budi Santoso",
        "nik": "3204010101700001",
        "birthPlace": "Bandung",
        "birthDate": "1970-01-01T00:00:00.000Z",
        "email": "budi@example.com",
        "phone": "081234567890",
        "occupationId": active_occ,
        "educationId": edu_id,
        "income": "BETWEEN_1M_2M"
    });
    let (created_status, created) = send_json(
        &app,
        Method::POST,
        "/parents",
        Some("admin-token"),
        None,
        Some(payload.clone()),
    )
    .await?;
    assert_eq!(created_status, StatusCode::CREATED);
    assert_eq!(created["data"]["name"], "Budi Santoso");
    assert_eq!(created["data"]["nik"], "3204010101700001");
    assert_eq!(created["data"]["birthDate"], "1970-01-01");
    assert_eq!(created["data"]["income"], "BETWEEN_1M_2M");
    assert_eq!(created["data"]["occupation"]["name"], "Wiraswasta");
    assert_eq!(created["data"]["education"]["name"], "S1");

    let (dup_status, _) = send_json(
        &app,
        Method::POST,
        "/parents",
        Some("admin-token"),
        None,
        Some(payload),
    )
    .await?;
    assert_eq!(dup_status, StatusCode::CONFLICT);

    let race_payload = json!({
        "name": "Race Parent",
        "nik": "3204010101709999",
        "birthPlace": "Garut",
        "birthDate": "1975-06-15",
        "occupationId": active_occ
    });
    let app_a = app.clone();
    let app_b = app.clone();
    let p_a = race_payload.clone();
    let p_b = race_payload;
    let (res_a, res_b) = tokio::join!(
        tokio::spawn(async move {
            send_json(
                &app_a,
                Method::POST,
                "/parents",
                Some("admin-token"),
                None,
                Some(p_a),
            )
            .await
            .map_or(StatusCode::INTERNAL_SERVER_ERROR, |(status, _)| status)
        }),
        tokio::spawn(async move {
            send_json(
                &app_b,
                Method::POST,
                "/parents",
                Some("admin-token"),
                None,
                Some(p_b),
            )
            .await
            .map_or(StatusCode::INTERNAL_SERVER_ERROR, |(status, _)| status)
        }),
    );
    let pair = (res_a?, res_b?);
    assert!(
        matches!(
            pair,
            (StatusCode::CREATED, StatusCode::CONFLICT)
                | (StatusCode::CONFLICT, StatusCode::CREATED)
        ),
        "expected one 201 and one 409, got {pair:?}"
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn list_parents_searches_name_nik_email_phone_clamps_limit_100_orders_name_asc_id_asc_and_attaches_count(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool.clone(), &server.uri(), parent_identities())?;

    let occ_a = Uuid::new_v4();
    let occ_b = Uuid::new_v4();
    let edu_s1 = Uuid::new_v4();
    mount_reference_batches(
        &server,
        vec![
            json!({ "id": occ_a, "name": "Petani", "isActive": true }),
            json!({ "id": occ_b, "name": "Guru", "isActive": true }),
        ],
        vec![json!({ "id": edu_s1, "name": "S1" })],
    )
    .await;

    let id_low = Uuid::parse_str("00000000-0000-0000-0000-000000000010")?;
    let id_high = Uuid::parse_str("00000000-0000-0000-0000-000000000020")?;
    let id_alpha = Uuid::parse_str("00000000-0000-0000-0000-000000000030")?;
    let id_wild = Uuid::parse_str("00000000-0000-0000-0000-000000000040")?;

    for (id, name, nik, email, phone, occ, edu) in [
        (
            id_high,
            "Ahmad",
            "3204010000000002",
            Some("ahmad.high@mail.test"),
            Some("0811111111"),
            occ_a,
            Some(edu_s1),
        ),
        (
            id_low,
            "Ahmad",
            "3204010000000001",
            Some("ahmad.low@mail.test"),
            Some("0822222222"),
            occ_a,
            None,
        ),
        (
            id_alpha,
            "Aisyah",
            "3204010000000003",
            Some("unique.email@mail.test"),
            Some("0899887766"),
            occ_b,
            Some(edu_s1),
        ),
        (
            id_wild,
            "Zaki 100%_Parent",
            "3204010000000004",
            None,
            None,
            occ_b,
            None,
        ),
    ] {
        sqlx::query(
            "INSERT INTO parents (id, name, nik, birth_place, birth_date, email, phone, occupation_id, education_id) \
             VALUES ($1, $2, $3, 'Bandung', DATE '1980-02-03', $4, $5, $6, $7)",
        )
        .bind(id)
        .bind(name)
        .bind(nik)
        .bind(email)
        .bind(phone)
        .bind(occ)
        .bind(edu)
        .execute(&pool)
        .await?;
    }

    let live_s1 = insert_student(&pool, "241001", false).await?;
    let live_s2 = insert_student(&pool, "241002", false).await?;
    let deleted_s = insert_student(&pool, "241003", true).await?;

    insert_parent_link(&pool, live_s1, id_low, "FATHER", true, false).await?;
    insert_parent_link(&pool, live_s2, id_low, "FATHER", false, false).await?;
    insert_parent_link(&pool, deleted_s, id_low, "FATHER", false, false).await?;
    insert_parent_link(&pool, live_s1, id_high, "FATHER", false, true).await?;

    let (status, body) = send_json(
        &app,
        Method::GET,
        "/parents?page=0&limit=500",
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["meta"]["page"], 1);
    assert_eq!(body["meta"]["limit"], 100);
    assert_eq!(body["meta"]["total"], 4);

    let items = body["data"].as_array().ok_or("data array missing")?;
    assert_eq!(items.len(), 4);
    assert_eq!(items[0]["id"], id_low.to_string());
    assert_eq!(items[1]["id"], id_high.to_string());
    assert_eq!(items[2]["id"], id_alpha.to_string());
    assert_eq!(items[3]["id"], id_wild.to_string());
    assert_eq!(items[0]["_count"]["studentParents"], 2);
    assert_eq!(items[1]["_count"]["studentParents"], 0);
    assert!(items[0].get("students").is_none());
    assert_eq!(items[0]["occupation"]["name"], "Petani");
    assert_eq!(items[1]["education"]["name"], "S1");
    assert!(items[0]["education"].is_null());

    for (query, expected_id) in [
        ("search=aisyah", id_alpha),
        ("search=0000000003", id_alpha),
        ("search=UNIQUE.EMAIL", id_alpha),
        ("search=8998877", id_alpha),
        ("search=100%25_", id_wild),
    ] {
        let (s, b) = send_json(
            &app,
            Method::GET,
            &format!("/parents?{query}"),
            Some("read-token"),
            None,
            None,
        )
        .await?;
        assert_eq!(s, StatusCode::OK);
        let found = b["data"].as_array().ok_or("search data array missing")?;
        assert_eq!(found.len(), 1, "unexpected search results for {query}");
        assert_eq!(found[0]["id"], expected_id.to_string());
    }

    let (occ_status, occ_body) = send_json(
        &app,
        Method::GET,
        &format!("/parents?occupationId={occ_b}"),
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(occ_status, StatusCode::OK);
    assert_eq!(occ_body["meta"]["total"], 2);

    let (detail_status, detail) = send_json(
        &app,
        Method::GET,
        &format!("/parents/{id_low}"),
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(detail_status, StatusCode::OK);
    assert_eq!(detail["data"]["_count"]["studentParents"], 2);
    let students = detail["data"]["students"]
        .as_array()
        .ok_or("detail students missing")?;
    assert_eq!(students.len(), 2);
    assert_eq!(students[0]["studentId"], live_s1.to_string());
    assert_eq!(students[0]["isPrimary"], true);
    assert_eq!(students[1]["studentId"], live_s2.to_string());
    assert_eq!(students[1]["isPrimary"], false);

    let (missing_status, _) = send_json(
        &app,
        Method::GET,
        &format!("/parents/{}", Uuid::new_v4()),
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(missing_status, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn patch_parent_clears_nullable_fields_with_null_and_preserves_omitted_fields(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool.clone(), &server.uri(), parent_identities())?;

    let occ_a = Uuid::new_v4();
    let occ_b = Uuid::new_v4();
    let occ_inactive = Uuid::new_v4();
    let occ_missing = Uuid::new_v4();
    let edu_id = Uuid::new_v4();

    mount_occupation_summary(&server, occ_a, Some(("Petani", true))).await;
    mount_occupation_summary(&server, occ_b, Some(("Pedagang", true))).await;
    mount_occupation_summary(&server, occ_inactive, Some(("Nonaktif", false))).await;
    mount_occupation_summary(&server, occ_missing, None).await;
    mount_reference_batches(
        &server,
        vec![
            json!({ "id": occ_a, "name": "Petani", "isActive": true }),
            json!({ "id": occ_b, "name": "Pedagang", "isActive": true }),
        ],
        vec![json!({ "id": edu_id, "name": "SMA" })],
    )
    .await;

    let (s1, p1) = send_json(
        &app,
        Method::POST,
        "/parents",
        Some("admin-token"),
        None,
        Some(json!({
            "name": "Hendra",
            "nik": "3204010101800001",
            "birthPlace": "Bandung",
            "birthDate": "1980-03-10",
            "email": "hendra@example.com",
            "phone": "081234500001",
            "occupationId": occ_a,
            "educationId": edu_id,
            "income": "ABOVE_3M"
        })),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    let parent_id = p1["data"]["id"].as_str().ok_or("parent id missing")?;

    let (s2, _) = send_json(
        &app,
        Method::POST,
        "/parents",
        Some("admin-token"),
        None,
        Some(json!({
            "name": "Other Parent",
            "nik": "3204010101800002",
            "birthPlace": "Garut",
            "birthDate": "1982-04-11",
            "occupationId": occ_a
        })),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);

    let (forbid, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/parents/{parent_id}"),
        Some("read-token"),
        None,
        Some(json!({ "name": "No Perm" })),
    )
    .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);

    let (preserve_status, preserved) = send_json(
        &app,
        Method::PATCH,
        &format!("/parents/{parent_id}"),
        Some("admin-token"),
        None,
        Some(json!({
            "name": "Hendra Wijaya",
            "nik": "3204010101800001"
        })),
    )
    .await?;
    assert_eq!(preserve_status, StatusCode::OK);
    assert_eq!(preserved["data"]["name"], "Hendra Wijaya");
    assert_eq!(preserved["data"]["email"], "hendra@example.com");
    assert_eq!(preserved["data"]["phone"], "081234500001");
    assert_eq!(preserved["data"]["educationId"], edu_id.to_string());
    assert_eq!(preserved["data"]["income"], "ABOVE_3M");

    let (dup_status, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/parents/{parent_id}"),
        Some("admin-token"),
        None,
        Some(json!({ "nik": "3204010101800002" })),
    )
    .await?;
    assert_eq!(dup_status, StatusCode::CONFLICT);

    let (missing_occ_status, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/parents/{parent_id}"),
        Some("admin-token"),
        None,
        Some(json!({ "occupationId": occ_missing })),
    )
    .await?;
    assert_eq!(missing_occ_status, StatusCode::NOT_FOUND);

    let (inactive_occ_status, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/parents/{parent_id}"),
        Some("admin-token"),
        None,
        Some(json!({ "occupationId": occ_inactive })),
    )
    .await?;
    assert_eq!(inactive_occ_status, StatusCode::CONFLICT);

    let (clear_status, cleared) = send_json(
        &app,
        Method::PATCH,
        &format!("/parents/{parent_id}"),
        Some("admin-token"),
        None,
        Some(json!({
            "email": null,
            "phone": null,
            "educationId": null,
            "income": null,
            "occupationId": occ_b,
            "birthDate": "1981-05-20"
        })),
    )
    .await?;
    assert_eq!(clear_status, StatusCode::OK);
    assert!(cleared["data"]["email"].is_null());
    assert!(cleared["data"]["phone"].is_null());
    assert!(cleared["data"]["educationId"].is_null());
    assert!(cleared["data"]["education"].is_null());
    assert!(cleared["data"]["income"].is_null());
    assert_eq!(cleared["data"]["occupationId"], occ_b.to_string());
    assert_eq!(cleared["data"]["occupation"]["name"], "Pedagang");
    assert_eq!(cleared["data"]["birthDate"], "1981-05-20");

    let parsed_id = Uuid::parse_str(parent_id)?;
    let (db_email, db_phone, db_edu, db_income): (
        Option<String>,
        Option<String>,
        Option<Uuid>,
        Option<String>,
    ) = sqlx::query_as("SELECT email, phone, education_id, income FROM parents WHERE id = $1")
        .bind(parsed_id)
        .fetch_one(&pool)
        .await?;
    assert!(db_email.is_none());
    assert!(db_phone.is_none());
    assert!(db_edu.is_none());
    assert!(db_income.is_none());

    let (not_found, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/parents/{}", Uuid::new_v4()),
        Some("admin-token"),
        None,
        Some(json!({ "name": "Ghost" })),
    )
    .await?;
    assert_eq!(not_found, StatusCode::NOT_FOUND);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn soft_delete_parent_excludes_from_reads_and_internal_count_by_occupation(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_app(pool, &server.uri(), parent_identities())?;

    let occ_id = Uuid::new_v4();
    mount_occupation_summary(&server, occ_id, Some(("Guru", true))).await;
    mount_reference_batches(
        &server,
        vec![json!({ "id": occ_id, "name": "Guru", "isActive": true })],
        vec![],
    )
    .await;

    let (s1, p1) = send_json(
        &app,
        Method::POST,
        "/parents",
        Some("admin-token"),
        None,
        Some(json!({
            "name": "Siti Aminah",
            "nik": "3204010101850001",
            "birthPlace": "Bandung",
            "birthDate": "1985-01-01",
            "occupationId": occ_id
        })),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    let p1_id = p1["data"]["id"].as_str().ok_or("p1 id missing")?;

    let (s2, p2) = send_json(
        &app,
        Method::POST,
        "/parents",
        Some("admin-token"),
        None,
        Some(json!({
            "name": "Umar Bakri",
            "nik": "3204010101850002",
            "birthPlace": "Bandung",
            "birthDate": "1985-02-02",
            "occupationId": occ_id
        })),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);
    let p2_id = p2["data"]["id"].as_str().ok_or("p2 id missing")?;

    let (unauth_count, _) = send_json(
        &app,
        Method::GET,
        &format!("/parents/count-by-occupation/{occ_id}"),
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(unauth_count, StatusCode::UNAUTHORIZED);

    let (bad_token_count, _) = send_json(
        &app,
        Method::GET,
        &format!("/parents/count-by-occupation/{occ_id}"),
        None,
        Some("wrong-token"),
        None,
    )
    .await?;
    assert_eq!(bad_token_count, StatusCode::UNAUTHORIZED);

    let (count_before_status, count_before) = send_json(
        &app,
        Method::GET,
        &format!("/parents/count-by-occupation/{occ_id}"),
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(count_before_status, StatusCode::OK);
    assert_eq!(count_before["data"]["count"], 2);

    let (forbid_delete, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/parents/{p1_id}"),
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(forbid_delete, StatusCode::FORBIDDEN);

    let (del_status, del_body) = send_json(
        &app,
        Method::DELETE,
        &format!("/parents/{p1_id}"),
        Some("admin-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(del_status, StatusCode::NO_CONTENT);
    assert_eq!(del_body, Value::Null);

    let (del_again, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/parents/{p1_id}"),
        Some("admin-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(del_again, StatusCode::NOT_FOUND);

    let (get_deleted, _) = send_json(
        &app,
        Method::GET,
        &format!("/parents/{p1_id}"),
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(get_deleted, StatusCode::NOT_FOUND);

    let (patch_deleted, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/parents/{p1_id}"),
        Some("admin-token"),
        None,
        Some(json!({ "name": "Revive?" })),
    )
    .await?;
    assert_eq!(patch_deleted, StatusCode::NOT_FOUND);

    let (list_status, list_body) = send_json(
        &app,
        Method::GET,
        "/parents",
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(list_status, StatusCode::OK);
    assert_eq!(list_body["meta"]["total"], 1);
    assert_eq!(list_body["data"][0]["id"], p2_id);

    let (count_after_status, count_after) = send_json(
        &app,
        Method::GET,
        &format!("/parents/count-by-occupation/{occ_id}"),
        None,
        Some(PROVISIONING_TOKEN),
        None,
    )
    .await?;
    assert_eq!(count_after_status, StatusCode::OK);
    assert_eq!(count_after["data"]["count"], 1);

    let (recreate_status, _) = send_json(
        &app,
        Method::POST,
        "/parents",
        Some("admin-token"),
        None,
        Some(json!({
            "name": "Siti Aminah Reborn",
            "nik": "3204010101850001",
            "birthPlace": "Bandung",
            "birthDate": "1985-01-01",
            "occupationId": occ_id
        })),
    )
    .await?;
    assert_eq!(recreate_status, StatusCode::CREATED);
    Ok(())
}
