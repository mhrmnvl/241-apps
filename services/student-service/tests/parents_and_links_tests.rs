mod common;

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::modules::parents::domain::IncomeRange;
use student_service::modules::parents::{ParentsApi, router};
use student_service::modules::student_parents::domain::ParentRelation;
use student_service::modules::student_parents::{
    StudentParentsApi, router as student_parents_router,
};
use tower::ServiceExt;
use utoipa::OpenApi;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::{
    MockIdentityPort, PROVISIONING_TOKEN, TestResult, build_single_server_state,
    sample_profile_summary,
};

fn build_app(
    pool: PgPool,
    mock_uri: &str,
    identity: Arc<MockIdentityPort>,
) -> Result<Router, Box<dyn std::error::Error>> {
    let state = build_single_server_state(pool, mock_uri, identity)?;
    Ok(router().with_state(state))
}

const READER: &[&str] = &["parents.read", "students.read", "students.read-personal"];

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
                    "students.read-personal",
                ],
            )
            .with_user("read-token", Uuid::new_v4(), READER),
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
    assert_eq!(created["data"]["personal"]["nik"], "3204010101700001");
    assert_eq!(created["data"]["personal"]["birthDate"], "1970-01-01");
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
    assert_eq!(body["meta"], json!({ "page": 1, "limit": 100, "total": 4 }));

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
    assert_eq!(preserved["data"]["personal"]["email"], "hendra@example.com");
    assert_eq!(preserved["data"]["personal"]["phone"], "081234500001");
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
    assert!(cleared["data"]["personal"]["email"].is_null());
    assert!(cleared["data"]["personal"]["phone"].is_null());
    assert!(cleared["data"]["educationId"].is_null());
    assert!(cleared["data"]["education"].is_null());
    assert!(cleared["data"]["income"].is_null());
    assert_eq!(cleared["data"]["occupationId"], occ_b.to_string());
    assert_eq!(cleared["data"]["occupation"]["name"], "Pedagang");
    assert_eq!(cleared["data"]["personal"]["birthDate"], "1981-05-20");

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

fn build_links_app(
    pool: PgPool,
    mock_uri: &str,
    identity: Arc<MockIdentityPort>,
) -> Result<Router, Box<dyn std::error::Error>> {
    let state = build_single_server_state(pool, mock_uri, identity)?;
    Ok(student_parents_router().with_state(state))
}

fn student_identities() -> Arc<MockIdentityPort> {
    Arc::new(
        MockIdentityPort::new()
            .with_user(
                "admin-token",
                Uuid::new_v4(),
                &[
                    "students.read",
                    "students.create",
                    "students.update",
                    "students.delete",
                ],
            )
            .with_user("read-token", Uuid::new_v4(), READER),
    )
}

async fn mount_profiles_batch(server: &MockServer, profiles: Vec<Value>) {
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "statusCode": 200,
            "data": profiles
        })))
        .mount(server)
        .await;
}

async fn insert_student_full(
    pool: &PgPool,
    user_id: Uuid,
    nis: &str,
    nisn: &str,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO students (user_id, nis, nisn, status, deleted_at) \
         VALUES ($1, $2, $3, 'ACTIVE', CASE WHEN $4 THEN now() ELSE NULL END) \
         RETURNING id",
    )
    .bind(user_id)
    .bind(nis)
    .bind(nisn)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

async fn insert_parent_full(
    pool: &PgPool,
    name: &str,
    nik: &str,
    occupation_id: Uuid,
    education_id: Option<Uuid>,
    deleted: bool,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO parents (name, nik, birth_place, birth_date, email, phone, occupation_id, education_id, deleted_at) \
         VALUES ($1, $2, 'Bandung', DATE '1978-05-14', 'ortu@example.com', '081234567890', $3, $4, CASE WHEN $5 THEN now() ELSE NULL END) \
         RETURNING id",
    )
    .bind(name)
    .bind(nik)
    .bind(occupation_id)
    .bind(education_id)
    .bind(deleted)
    .fetch_one(pool)
    .await
}

#[test]
fn parent_relation_serializes_exact_screaming_snake_case_and_openapi_exposes_all_five_operations()
-> TestResult {
    let expected = [
        (ParentRelation::Father, "\"FATHER\""),
        (ParentRelation::Mother, "\"MOTHER\""),
        (ParentRelation::Guardian, "\"GUARDIAN\""),
    ];
    for (variant, wire) in expected {
        assert_eq!(serde_json::to_string(&variant)?, wire);
        assert_eq!(serde_json::from_str::<ParentRelation>(wire)?, variant);
    }

    let doc = serde_json::to_value(StudentParentsApi::openapi())?;
    let paths = doc["paths"]
        .as_object()
        .ok_or("openapi paths object missing")?;
    assert!(paths["/student-parents"]["get"].is_object());
    assert!(paths["/student-parents"]["post"].is_object());
    assert!(paths["/student-parents/{id}"]["get"].is_object());
    assert!(paths["/student-parents/{id}"]["patch"].is_object());
    assert!(paths["/student-parents/{id}"]["delete"].is_object());
    assert_eq!(
        doc["components"]["schemas"]["ParentRelation"]["enum"],
        json!(["FATHER", "MOTHER", "GUARDIAN"])
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn create_and_update_student_parent_toggle_single_primary_atomically_and_reject_duplicate_pair_409(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_links_app(pool.clone(), &server.uri(), student_identities())?;

    let occ_id = Uuid::new_v4();
    let edu_id = Uuid::new_v4();
    let student_user_id = Uuid::new_v4();

    let mut profile = sample_profile_summary(student_user_id, "Ahmad Fauzi");
    profile.username = "241010".to_owned();
    mount_profiles_batch(&server, vec![serde_json::to_value(&profile)?]).await;
    mount_reference_batches(
        &server,
        vec![json!({ "id": occ_id, "name": "Guru", "isActive": true })],
        vec![json!({ "id": edu_id, "name": "S1" })],
    )
    .await;

    let student_id =
        insert_student_full(&pool, student_user_id, "241010", "0010101010", false).await?;
    let other_student_id =
        insert_student_full(&pool, Uuid::new_v4(), "241011", "0010101011", false).await?;
    let deleted_student_id =
        insert_student_full(&pool, Uuid::new_v4(), "241099", "0010101099", true).await?;
    let parent_a = insert_parent_full(
        &pool,
        "Hasan Basri",
        "3204010000010001",
        occ_id,
        Some(edu_id),
        false,
    )
    .await?;
    let parent_b =
        insert_parent_full(&pool, "Siti Rahma", "3204010000010002", occ_id, None, false).await?;
    let parent_c =
        insert_parent_full(&pool, "Pak Wali", "3204010000010003", occ_id, None, false).await?;
    let parent_race =
        insert_parent_full(&pool, "Race Wali", "3204010000010004", occ_id, None, false).await?;
    let deleted_parent = insert_parent_full(
        &pool,
        "Ghost Parent",
        "3204010000010099",
        occ_id,
        None,
        true,
    )
    .await?;
    let other_student_link_id =
        insert_parent_link(&pool, other_student_id, parent_a, "FATHER", true, false).await?;

    let (unauth, _) = send_json(
        &app,
        Method::POST,
        "/student-parents",
        None,
        None,
        Some(json!({})),
    )
    .await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let (forbid, _) = send_json(
        &app,
        Method::POST,
        "/student-parents",
        Some("read-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "parentId": parent_a,
            "relation": "FATHER",
            "isPrimary": true
        })),
    )
    .await?;
    assert_eq!(forbid, StatusCode::FORBIDDEN);

    for (sid, pid) in [
        (Uuid::new_v4(), parent_a),
        (deleted_student_id, parent_a),
        (student_id, Uuid::new_v4()),
        (student_id, deleted_parent),
    ] {
        let (not_found, _) = send_json(
            &app,
            Method::POST,
            "/student-parents",
            Some("admin-token"),
            None,
            Some(json!({
                "studentId": sid,
                "parentId": pid,
                "relation": "FATHER",
                "isPrimary": true
            })),
        )
        .await?;
        assert_eq!(not_found, StatusCode::NOT_FOUND);
    }

    let (s1, link1_body) = send_json(
        &app,
        Method::POST,
        "/student-parents",
        Some("admin-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "parentId": parent_a,
            "relation": "FATHER",
            "isPrimary": true
        })),
    )
    .await?;
    assert_eq!(s1, StatusCode::CREATED);
    assert_eq!(link1_body["data"]["studentId"], student_id.to_string());
    assert_eq!(link1_body["data"]["parentId"], parent_a.to_string());
    assert_eq!(link1_body["data"]["relation"], "FATHER");
    assert_eq!(link1_body["data"]["isPrimary"], true);
    assert_eq!(link1_body["data"]["parent"]["occupation"]["name"], "Guru");
    assert_eq!(link1_body["data"]["parent"]["education"]["name"], "S1");
    assert_eq!(
        link1_body["data"]["student"]["user"]["profile"]["name"],
        "Ahmad Fauzi"
    );
    let link1_id = Uuid::parse_str(
        link1_body["data"]["id"]
            .as_str()
            .ok_or("link1 id missing")?,
    )?;

    let (dup_status, _) = send_json(
        &app,
        Method::POST,
        "/student-parents",
        Some("admin-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "parentId": parent_a,
            "relation": "GUARDIAN",
            "isPrimary": true
        })),
    )
    .await?;
    assert_eq!(dup_status, StatusCode::CONFLICT);
    let link1_after_dup: bool =
        sqlx::query_scalar("SELECT is_primary FROM student_parents WHERE id = $1")
            .bind(link1_id)
            .fetch_one(&pool)
            .await?;
    assert!(link1_after_dup);

    let (s2, link2_body) = send_json(
        &app,
        Method::POST,
        "/student-parents",
        Some("admin-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "parentId": parent_b,
            "relation": "MOTHER",
            "isPrimary": true
        })),
    )
    .await?;
    assert_eq!(s2, StatusCode::CREATED);
    assert_eq!(link2_body["data"]["isPrimary"], true);
    let link2_id = Uuid::parse_str(
        link2_body["data"]["id"]
            .as_str()
            .ok_or("link2 id missing")?,
    )?;

    let link1_primary: bool =
        sqlx::query_scalar("SELECT is_primary FROM student_parents WHERE id = $1")
            .bind(link1_id)
            .fetch_one(&pool)
            .await?;
    assert!(!link1_primary);

    let (s3, link3_body) = send_json(
        &app,
        Method::POST,
        "/student-parents",
        Some("admin-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "parentId": parent_c,
            "relation": "GUARDIAN"
        })),
    )
    .await?;
    assert_eq!(s3, StatusCode::CREATED);
    assert_eq!(link3_body["data"]["isPrimary"], false);

    let link2_still_primary: bool =
        sqlx::query_scalar("SELECT is_primary FROM student_parents WHERE id = $1")
            .bind(link2_id)
            .fetch_one(&pool)
            .await?;
    assert!(link2_still_primary);

    let (forbid_patch, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-parents/{link1_id}"),
        Some("read-token"),
        None,
        Some(json!({ "isPrimary": true })),
    )
    .await?;
    assert_eq!(forbid_patch, StatusCode::FORBIDDEN);

    let (patch_status, patched) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-parents/{link1_id}"),
        Some("admin-token"),
        None,
        Some(json!({
            "relation": "GUARDIAN",
            "isPrimary": true
        })),
    )
    .await?;
    assert_eq!(patch_status, StatusCode::OK);
    assert_eq!(patched["data"]["relation"], "GUARDIAN");
    assert_eq!(patched["data"]["isPrimary"], true);

    let link2_cleared: bool =
        sqlx::query_scalar("SELECT is_primary FROM student_parents WHERE id = $1")
            .bind(link2_id)
            .fetch_one(&pool)
            .await?;
    assert!(!link2_cleared);

    let (preserve_status, preserved) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-parents/{link1_id}"),
        Some("admin-token"),
        None,
        Some(json!({ "relation": "FATHER" })),
    )
    .await?;
    assert_eq!(preserve_status, StatusCode::OK);
    assert_eq!(preserved["data"]["relation"], "FATHER");
    assert_eq!(preserved["data"]["isPrimary"], true);

    let (missing_patch, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-parents/{}", Uuid::new_v4()),
        Some("admin-token"),
        None,
        Some(json!({ "isPrimary": true })),
    )
    .await?;
    assert_eq!(missing_patch, StatusCode::NOT_FOUND);

    let app_a = app.clone();
    let app_b = app.clone();
    let (toggle_a, toggle_b) = tokio::join!(
        tokio::spawn(async move {
            send_json(
                &app_a,
                Method::PATCH,
                &format!("/student-parents/{link1_id}"),
                Some("admin-token"),
                None,
                Some(json!({ "isPrimary": true })),
            )
            .await
            .map_or(StatusCode::INTERNAL_SERVER_ERROR, |(status, _)| status)
        }),
        tokio::spawn(async move {
            send_json(
                &app_b,
                Method::PATCH,
                &format!("/student-parents/{link2_id}"),
                Some("admin-token"),
                None,
                Some(json!({ "isPrimary": true })),
            )
            .await
            .map_or(StatusCode::INTERNAL_SERVER_ERROR, |(status, _)| status)
        }),
    );
    assert_eq!(toggle_a?, StatusCode::OK);
    assert_eq!(toggle_b?, StatusCode::OK);

    let primary_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)::bigint FROM student_parents \
         WHERE student_id = $1 AND is_primary = true AND deleted_at IS NULL",
    )
    .bind(student_id)
    .fetch_one(&pool)
    .await?;
    assert_eq!(primary_count, 1);

    let other_student_primary: bool =
        sqlx::query_scalar("SELECT is_primary FROM student_parents WHERE id = $1")
            .bind(other_student_link_id)
            .fetch_one(&pool)
            .await?;
    assert!(other_student_primary);

    let race_payload = json!({
        "studentId": student_id,
        "parentId": parent_race,
        "relation": "GUARDIAN",
        "isPrimary": false
    });
    let app_c = app.clone();
    let app_d = app.clone();
    let payload_c = race_payload.clone();
    let payload_d = race_payload;
    let (dup_a, dup_b) = tokio::join!(
        tokio::spawn(async move {
            send_json(
                &app_c,
                Method::POST,
                "/student-parents",
                Some("admin-token"),
                None,
                Some(payload_c),
            )
            .await
            .map_or(StatusCode::INTERNAL_SERVER_ERROR, |(status, _)| status)
        }),
        tokio::spawn(async move {
            send_json(
                &app_d,
                Method::POST,
                "/student-parents",
                Some("admin-token"),
                None,
                Some(payload_d),
            )
            .await
            .map_or(StatusCode::INTERNAL_SERVER_ERROR, |(status, _)| status)
        }),
    );
    let pair = (dup_a?, dup_b?);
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
async fn list_student_parents_works_without_student_id_enriches_student_name_and_filters_by_student_name_search(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_links_app(pool.clone(), &server.uri(), student_identities())?;

    let occ_a = Uuid::new_v4();
    let occ_b = Uuid::new_v4();
    let edu_s1 = Uuid::new_v4();

    let user_ahmad = Uuid::new_v4();
    let user_zainab = Uuid::new_v4();
    let user_deleted = Uuid::new_v4();

    let mut p_ahmad = sample_profile_summary(user_ahmad, "Ahmad Syarif");
    p_ahmad.username = "241201".to_owned();
    let mut p_zainab = sample_profile_summary(user_zainab, "Zainab Putri");
    p_zainab.username = "241202".to_owned();
    p_zainab.is_active = false;
    let p_deleted = sample_profile_summary(user_deleted, "Deleted Ahmad");

    mount_profiles_batch(
        &server,
        vec![
            serde_json::to_value(&p_ahmad)?,
            serde_json::to_value(&p_zainab)?,
            serde_json::to_value(&p_deleted)?,
        ],
    )
    .await;
    mount_reference_batches(
        &server,
        vec![
            json!({ "id": occ_a, "name": "Petani", "isActive": true }),
            json!({ "id": occ_b, "name": "Pedagang", "isActive": true }),
        ],
        vec![json!({ "id": edu_s1, "name": "S1" })],
    )
    .await;

    let s_ahmad = insert_student_full(&pool, user_ahmad, "NIS201", "0099887701", false).await?;
    let s_zainab = insert_student_full(&pool, user_zainab, "NIS202", "0099887702", false).await?;
    let s_deleted = insert_student_full(&pool, user_deleted, "NIS299", "0099887799", true).await?;

    let parent_1 = insert_parent_full(
        &pool,
        "Budi Hartono",
        "3204010000020001",
        occ_a,
        Some(edu_s1),
        false,
    )
    .await?;
    let parent_2 =
        insert_parent_full(&pool, "Siti Aminah", "3204010000020002", occ_b, None, false).await?;
    let parent_deleted =
        insert_parent_full(&pool, "Ghost Wali", "3204010000020099", occ_a, None, true).await?;

    let link_primary_mother =
        insert_parent_link(&pool, s_zainab, parent_2, "MOTHER", true, false).await?;
    let link_primary_father =
        insert_parent_link(&pool, s_ahmad, parent_1, "FATHER", true, false).await?;
    let link_secondary_guardian =
        insert_parent_link(&pool, s_ahmad, parent_2, "GUARDIAN", false, false).await?;
    insert_parent_link(&pool, s_deleted, parent_1, "FATHER", true, false).await?;
    insert_parent_link(&pool, s_ahmad, parent_deleted, "GUARDIAN", false, false).await?;
    insert_parent_link(&pool, s_zainab, parent_1, "FATHER", false, true).await?;

    let (status, body) = send_json(
        &app,
        Method::GET,
        "/student-parents?page=0&limit=500",
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["meta"]["page"], 1);
    assert_eq!(body["meta"]["limit"], 100);
    assert_eq!(body["meta"]["total"], 3);

    let items = body["data"].as_array().ok_or("data array missing")?;
    assert_eq!(items.len(), 3);
    assert_eq!(items[0]["id"], link_primary_father.to_string());
    assert_eq!(items[1]["id"], link_primary_mother.to_string());
    assert_eq!(items[2]["id"], link_secondary_guardian.to_string());

    assert_eq!(items[0]["student"]["id"], s_ahmad.to_string());
    assert_eq!(items[0]["student"]["userId"], user_ahmad.to_string());
    assert_eq!(items[0]["student"]["user"]["id"], user_ahmad.to_string());
    assert_eq!(items[0]["student"]["user"]["username"], "241201");
    assert_eq!(items[0]["student"]["user"]["isActive"], true);
    assert_eq!(
        items[0]["student"]["user"]["profile"]["name"],
        "Ahmad Syarif"
    );
    assert_eq!(items[0]["parent"]["occupation"]["name"], "Petani");
    assert_eq!(items[0]["parent"]["education"]["name"], "S1");
    assert_eq!(items[1]["student"]["user"]["isActive"], false);
    assert!(items[1]["parent"]["education"].is_null());

    let before_page2 = server
        .received_requests()
        .await
        .ok_or("received_requests unavailable")?
        .len();
    let (page2_status, page2_body) = send_json(
        &app,
        Method::GET,
        "/student-parents?page=2&limit=1&search=%20%20",
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(page2_status, StatusCode::OK);
    assert_eq!(page2_body["meta"]["total"], 3);
    let page2_items = page2_body["data"].as_array().ok_or("page2 data missing")?;
    assert_eq!(page2_items.len(), 1);
    assert_eq!(page2_items[0]["id"], link_primary_mother.to_string());

    let page2_requests = server
        .received_requests()
        .await
        .ok_or("received_requests unavailable")?;
    let page2_profile_req = page2_requests[before_page2..]
        .iter()
        .find(|req| req.url.path() == "/profiles/batch")
        .ok_or("missing /profiles/batch request for page 2")?;
    let page2_profile_body: Value = serde_json::from_slice(&page2_profile_req.body)?;
    assert_eq!(page2_profile_body["userIds"], json!([user_zainab]));

    let (ahmad_status, ahmad_body) = send_json(
        &app,
        Method::GET,
        "/student-parents?search=Ahmad",
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(ahmad_status, StatusCode::OK);
    assert_eq!(ahmad_body["meta"]["total"], 2);
    let ahmad_items = ahmad_body["data"].as_array().ok_or("ahmad data missing")?;
    assert_eq!(ahmad_items.len(), 2);
    assert_eq!(ahmad_items[0]["id"], link_primary_father.to_string());
    assert_eq!(ahmad_items[1]["id"], link_secondary_guardian.to_string());

    let before_ahmad_p2 = server
        .received_requests()
        .await
        .ok_or("received_requests unavailable")?
        .len();
    let (ahmad_p2_status, ahmad_p2_body) = send_json(
        &app,
        Method::GET,
        "/student-parents?search=ahmad&page=2&limit=1",
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(ahmad_p2_status, StatusCode::OK);
    assert_eq!(ahmad_p2_body["meta"]["total"], 2);
    let ahmad_p2_items = ahmad_p2_body["data"]
        .as_array()
        .ok_or("ahmad page 2 data missing")?;
    assert_eq!(ahmad_p2_items.len(), 1);
    assert_eq!(ahmad_p2_items[0]["id"], link_secondary_guardian.to_string());

    let ahmad_p2_requests = server
        .received_requests()
        .await
        .ok_or("received_requests unavailable")?;
    let ahmad_p2_occ_req = ahmad_p2_requests[before_ahmad_p2..]
        .iter()
        .find(|req| req.url.path() == "/occupations/by-ids")
        .ok_or("missing /occupations/by-ids request for search page 2")?;
    let ahmad_p2_occ_body: Value = serde_json::from_slice(&ahmad_p2_occ_req.body)?;
    assert_eq!(ahmad_p2_occ_body["ids"], json!([occ_b]));

    for (query, expected_total, expected_first) in [
        ("search=nis202", 1, link_primary_mother),
        ("search=0099887702", 1, link_primary_mother),
        ("search=HARTONO", 1, link_primary_father),
        ("search=0000020001", 1, link_primary_father),
        (&format!("studentId={s_zainab}"), 1, link_primary_mother),
        (&format!("parentId={parent_1}"), 1, link_primary_father),
        ("relation=GUARDIAN", 1, link_secondary_guardian),
        ("isPrimary=false", 1, link_secondary_guardian),
        ("isPrimary=true", 2, link_primary_father),
    ] {
        let (s, b) = send_json(
            &app,
            Method::GET,
            &format!("/student-parents?{query}"),
            Some("read-token"),
            None,
            None,
        )
        .await?;
        assert_eq!(s, StatusCode::OK, "failed query {query}");
        assert_eq!(
            b["meta"]["total"], expected_total,
            "unexpected total for {query}"
        );
        assert_eq!(
            b["data"][0]["id"],
            expected_first.to_string(),
            "unexpected first item for {query}"
        );
    }

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn get_student_parent_by_id_returns_parent_occupation_and_student_profile_name(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_links_app(pool.clone(), &server.uri(), student_identities())?;

    let occ_id = Uuid::new_v4();
    let edu_id = Uuid::new_v4();
    let student_user_id = Uuid::new_v4();
    let mut profile = sample_profile_summary(student_user_id, "Fulanah Az-Zahra");
    profile.username = "241301".to_owned();

    mount_profiles_batch(&server, vec![serde_json::to_value(&profile)?]).await;
    mount_reference_batches(
        &server,
        vec![json!({ "id": occ_id, "name": "Wiraswasta", "isActive": true })],
        vec![json!({ "id": edu_id, "name": "S2" })],
    )
    .await;

    let student_id =
        insert_student_full(&pool, student_user_id, "241301", "0033445566", false).await?;
    let parent_id = insert_parent_full(
        &pool,
        "Ustadz Mahmud",
        "3204010000030001",
        occ_id,
        Some(edu_id),
        false,
    )
    .await?;
    let link_id = insert_parent_link(&pool, student_id, parent_id, "FATHER", true, false).await?;

    let deleted_student =
        insert_student_full(&pool, Uuid::new_v4(), "241398", "0033445598", true).await?;
    let deleted_parent = insert_parent_full(
        &pool,
        "Deleted Parent",
        "3204010000030099",
        occ_id,
        None,
        true,
    )
    .await?;
    let link_deleted_student =
        insert_parent_link(&pool, deleted_student, parent_id, "FATHER", false, false).await?;
    let link_deleted_parent =
        insert_parent_link(&pool, student_id, deleted_parent, "MOTHER", false, false).await?;
    let link_soft_deleted =
        insert_parent_link(&pool, student_id, parent_id, "GUARDIAN", false, true).await?;

    let (status, body) = send_json(
        &app,
        Method::GET,
        &format!("/student-parents/{link_id}"),
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["id"], link_id.to_string());
    assert_eq!(body["data"]["studentId"], student_id.to_string());
    assert_eq!(body["data"]["parentId"], parent_id.to_string());
    assert_eq!(body["data"]["relation"], "FATHER");
    assert_eq!(body["data"]["isPrimary"], true);
    assert_eq!(body["data"]["parent"]["id"], parent_id.to_string());
    assert_eq!(body["data"]["parent"]["name"], "Ustadz Mahmud");
    assert_eq!(
        body["data"]["parent"]["personal"],
        json!({ "nik": "3204010000030001", "birthPlace": "Bandung", "birthDate": "1978-05-14",
            "email": "ortu@example.com", "phone": "081234567890" })
    );
    assert_eq!(body["data"]["parent"]["occupationId"], occ_id.to_string());
    assert_eq!(body["data"]["parent"]["educationId"], edu_id.to_string());
    assert_eq!(
        body["data"]["parent"]["occupation"]["id"],
        occ_id.to_string()
    );
    assert_eq!(body["data"]["parent"]["occupation"]["name"], "Wiraswasta");
    assert_eq!(
        body["data"]["parent"]["education"]["id"],
        edu_id.to_string()
    );
    assert_eq!(body["data"]["parent"]["education"]["name"], "S2");
    assert_eq!(body["data"]["student"]["id"], student_id.to_string());
    assert_eq!(
        body["data"]["student"]["userId"],
        student_user_id.to_string()
    );
    assert_eq!(
        body["data"]["student"]["user"]["id"],
        student_user_id.to_string()
    );
    assert_eq!(body["data"]["student"]["user"]["username"], "241301");
    assert_eq!(body["data"]["student"]["user"]["isActive"], true);
    assert_eq!(
        body["data"]["student"]["user"]["profile"]["name"],
        "Fulanah Az-Zahra"
    );

    for hidden_id in [
        Uuid::new_v4(),
        link_deleted_student,
        link_deleted_parent,
        link_soft_deleted,
    ] {
        let (not_found, _) = send_json(
            &app,
            Method::GET,
            &format!("/student-parents/{hidden_id}"),
            Some("read-token"),
            None,
            None,
        )
        .await?;
        assert_eq!(not_found, StatusCode::NOT_FOUND);
    }

    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn soft_delete_student_parent_returns_204_hides_from_reads_and_allows_relinking(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let app = build_links_app(pool.clone(), &server.uri(), student_identities())?;

    let occ_id = Uuid::new_v4();
    let student_user_id = Uuid::new_v4();
    let profile = sample_profile_summary(student_user_id, "Salman Al-Farisi");

    mount_profiles_batch(&server, vec![serde_json::to_value(&profile)?]).await;
    mount_reference_batches(
        &server,
        vec![json!({ "id": occ_id, "name": "PNS", "isActive": true })],
        vec![],
    )
    .await;

    let student_id =
        insert_student_full(&pool, student_user_id, "241401", "0044556677", false).await?;
    let parent_id =
        insert_parent_full(&pool, "Ibu Salma", "3204010000040001", occ_id, None, false).await?;

    let (created_status, created) = send_json(
        &app,
        Method::POST,
        "/student-parents",
        Some("admin-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "parentId": parent_id,
            "relation": "MOTHER",
            "isPrimary": true
        })),
    )
    .await?;
    assert_eq!(created_status, StatusCode::CREATED);
    let link_id = created["data"]["id"].as_str().ok_or("link id missing")?;

    let (forbid_del, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/student-parents/{link_id}"),
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(forbid_del, StatusCode::FORBIDDEN);

    let (del_status, del_body) = send_json(
        &app,
        Method::DELETE,
        &format!("/student-parents/{link_id}"),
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
        &format!("/student-parents/{link_id}"),
        Some("admin-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(del_again, StatusCode::NOT_FOUND);

    let (get_deleted, _) = send_json(
        &app,
        Method::GET,
        &format!("/student-parents/{link_id}"),
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(get_deleted, StatusCode::NOT_FOUND);

    let (patch_deleted, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/student-parents/{link_id}"),
        Some("admin-token"),
        None,
        Some(json!({ "isPrimary": false })),
    )
    .await?;
    assert_eq!(patch_deleted, StatusCode::NOT_FOUND);

    let (list_status, list_body) = send_json(
        &app,
        Method::GET,
        "/student-parents",
        Some("read-token"),
        None,
        None,
    )
    .await?;
    assert_eq!(list_status, StatusCode::OK);
    assert_eq!(list_body["meta"]["total"], 0);

    let (recreate_status, recreated) = send_json(
        &app,
        Method::POST,
        "/student-parents",
        Some("admin-token"),
        None,
        Some(json!({
            "studentId": student_id,
            "parentId": parent_id,
            "relation": "GUARDIAN",
            "isPrimary": true
        })),
    )
    .await?;
    assert_eq!(recreate_status, StatusCode::CREATED);
    assert_eq!(recreated["data"]["relation"], "GUARDIAN");
    assert_ne!(recreated["data"]["id"].as_str(), Some(link_id));
    Ok(())
}
