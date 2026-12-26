mod common;

use std::collections::BTreeSet;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use common::{TOKEN, TestResult, build_app, send_json};
use employee_service::openapi::build_openapi_document;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const PERSONAL_KEYS: [&str; 5] = ["birthDate", "birthPlace", "email", "nik", "phone"];
const NIK: &str = "3201010000000099";

struct Office {
    app: Router,
    employee: Uuid,
}

async fn mount_identity(server: &MockServer, user_id: Uuid) {
    let common = ["employees.read", "employees.update"];
    for (token, permissions) in [
        ("staff", common.to_vec()),
        (
            "office",
            [common.as_slice(), &["employees.read-personal"]].concat(),
        ),
        ("self", vec!["employees.read-own"]),
    ] {
        Mock::given(method("POST"))
            .and(path("/auth/introspect"))
            .and(body_partial_json(json!({ "token": token })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {
                "active": true, "userId": user_id, "username": token,
                "sessionId": token, "roles": [], "permissions": permissions
            } })))
            .mount(server)
            .await;
    }
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [{
            "userId": user_id, "username": "emp-1", "isActive": true, "name": "Budi",
            "nik": NIK, "gender": "MALE", "birthPlace": "Garut", "birthDate": "1985-04-10",
            "email": "budi@example.com", "phone": "08123456789"
        }] })))
        .mount(server)
        .await;
}

impl Office {
    async fn new(pool: PgPool, server: &MockServer) -> Result<Self, Box<dyn std::error::Error>> {
        let user_id = Uuid::new_v4();
        mount_identity(server, user_id).await;
        let employee: Uuid = sqlx::query_scalar(
            "INSERT INTO employees (user_id, nip, employment_type_id)
             SELECT $1, 'NIP-1', id FROM employment_types WHERE code = 'PNS' RETURNING id",
        )
        .bind(user_id)
        .fetch_one(&pool)
        .await?;
        Ok(Self {
            app: build_app(pool, &server.uri())?,
            employee,
        })
    }

    async fn send(
        &self,
        token: &str,
        verb: Method,
        uri: &str,
        body: Option<Value>,
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        send_json(&self.app, token, verb, uri, body).await
    }
}

fn personal_keys(value: &Value) -> BTreeSet<&str> {
    let mut found = BTreeSet::new();
    match value {
        Value::Array(items) => found.extend(items.iter().flat_map(personal_keys)),
        Value::Object(fields) => {
            for (key, inner) in fields {
                if PERSONAL_KEYS.contains(&key.as_str()) {
                    found.insert(key.as_str());
                }
                found.extend(personal_keys(inner));
            }
        }
        _ => {}
    }
    found
}

#[sqlx::test(migrations = "./migrations")]
async fn personal_data_of_staff_needs_its_own_permission(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let office = Office::new(pool, &server).await?;
    let detail = format!("/employees/{}", office.employee);
    for uri in ["/employees", &detail] {
        let (status, body) = office.send("staff", Method::GET, uri, None).await?;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert!(body.to_string().contains("Budi"), "{uri}");
        assert!(personal_keys(&body).is_empty(), "{uri}: {body}");
        let (_, body) = office.send("office", Method::GET, uri, None).await?;
        assert_eq!(personal_keys(&body), PERSONAL_KEYS.into(), "{uri}");
    }
    let (_, own) = office
        .send("self", Method::GET, "/employees/me", None)
        .await?;
    assert_eq!(own["data"]["personal"]["nik"], NIK);
    let (_, found) = office
        .send(
            "staff",
            Method::GET,
            &format!("/employees?search={NIK}"),
            None,
        )
        .await?;
    assert_eq!(found["meta"]["total"], 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn changes_and_exports_do_not_reveal_personal_data_of_staff(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let office = Office::new(pool, &server).await?;
    let detail = format!("/employees/{}", office.employee);
    let change = Some(json!({ "nip": "NIP-2" }));
    let (status, body) = office.send("staff", Method::PATCH, &detail, change).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["nip"], "NIP-2");
    assert!(personal_keys(&body).is_empty(), "{body}");

    let profile = format!("{detail}/profile");
    let (status, _) = office
        .send(
            "staff",
            Method::PATCH,
            &profile,
            Some(json!({ "name": "Budi S" })),
        )
        .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    for (token, expected) in [("staff", StatusCode::FORBIDDEN), ("office", StatusCode::OK)] {
        let (status, _) = office
            .send(token, Method::GET, "/employees/export", None)
            .await?;
        assert_eq!(status, expected, "{token}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn options_hold_only_what_a_picker_shows(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let office = Office::new(pool, &server).await?;
    let (status, body) = office
        .send("staff", Method::GET, "/employees/options", None)
        .await?;
    assert_eq!(status, StatusCode::OK);
    let row = body["data"][0].as_object().cloned().unwrap_or_default();
    let keys: BTreeSet<&str> = row.keys().map(String::as_str).collect();
    let expected = ["id", "isActive", "name", "nip", "userId", "username"];
    assert_eq!(keys, expected.into());
    assert_eq!(row["name"], "Budi");

    for (query, total) in [
        ("search=bud", 1),
        ("search=EMP-1", 1),
        ("search=nip-1", 1),
        ("search=siti", 0),
        ("isActive=false", 0),
    ] {
        let uri = format!("/employees/options?{query}");
        let (_, body) = office.send("staff", Method::GET, &uri, None).await?;
        assert_eq!(body["meta"]["total"], total, "{query}");
    }
    let (status, _) = office
        .send("self", Method::GET, "/employees/options", None)
        .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    for (token, expected) in [(TOKEN, StatusCode::OK), ("wrong", StatusCode::UNAUTHORIZED)] {
        let request = Request::get("/employees/options")
            .header("x-provisioning-token", token)
            .body(Body::empty())?;
        let status = office.app.clone().oneshot(request).await?.status();
        assert_eq!(status, expected, "{token}");
    }
    Ok(())
}

#[test]
fn only_known_answers_of_the_contract_hold_personal_fields() -> TestResult {
    let document = serde_json::to_value(build_openapi_document())?;
    let schemas = document["components"]["schemas"]
        .as_object()
        .ok_or("schemas missing")?;
    let holders: Vec<_> = schemas
        .iter()
        .filter(|(name, _)| !name.ends_with("Input"))
        .filter(|(_, schema)| !personal_keys(schema).is_empty())
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(
        holders,
        [
            "AccountProfile",
            "ApiResponse_AccountProfile",
            "BulkImportEmployeeRowDto",
            "PersonalDto"
        ]
    );
    Ok(())
}
