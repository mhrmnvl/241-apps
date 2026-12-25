use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use employee_service::app::build_router;
use employee_service::clients::academic_lookup::HttpAcademicLookup;
use employee_service::clients::account_provisioning::HttpAccountProvisioning;
use employee_service::clients::presence_lookup::HttpPresenceLookup;
use employee_service::state::EmployeeState;
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::password::PasswordHasher;
use platform_core::profiles::{FullProfile, ProfileBatchClient};
use platform_core::service_client::ServiceClient;
use platform_core::time::jakarta_tz;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const TOKEN: &str = "prov-123";
const TIMEOUT: Duration = Duration::from_secs(3);

struct School {
    app: Router,
    pool: PgPool,
    server: MockServer,
}

struct Holder<'a> {
    name: &'a str,
    position: &'a str,
    hired: &'a str,
    primary: bool,
    active: bool,
}

const HEAD: Holder<'static> = Holder {
    name: "Kepala",
    position: "Kepala Madrasah",
    hired: "2024-07-01",
    primary: true,
    active: true,
};

impl School {
    async fn new(pool: PgPool) -> Result<Self, Box<dyn std::error::Error>> {
        let server = MockServer::start().await;
        let uri = server.uri();
        let http = ServiceClient::build_http_client()?;
        let client = ServiceClient::new(http.clone(), TOKEN.to_owned(), TIMEOUT);
        let ttl = Duration::ZERO;
        let app = build_router(EmployeeState {
            pool: pool.clone(),
            tz: jakarta_tz(),
            provisioning_token: TOKEN.to_owned(),
            bulk_request_timeout: Duration::from_secs(60),
            identity: Arc::new(HttpIdentityClient::new(
                http.clone(),
                &uri,
                TOKEN.to_owned(),
                IdentityCacheConfig {
                    ttl,
                    ..IdentityCacheConfig::default()
                },
            )),
            audit_log: Arc::new(HttpAuditLogClient::new(
                http,
                &uri,
                TOKEN.to_owned(),
                TIMEOUT,
            )),
            password_hasher: Arc::new(PasswordHasher::new(2)),
            account_provisioning: Arc::new(HttpAccountProvisioning::new(client.clone(), &uri)),
            profile_lookup: Arc::new(ProfileBatchClient::<FullProfile>::new(
                client.clone(),
                uri.clone(),
                ttl,
            )),
            academic_lookup: Arc::new(HttpAcademicLookup::new(client.clone(), &uri)),
            presence_lookup: Arc::new(HttpPresenceLookup::new(client, &uri)),
        });
        Ok(Self { app, pool, server })
    }

    async fn employ(&self, holders: &[Holder<'_>]) -> TestResult {
        let mut profiles = Vec::new();
        for holder in holders {
            let user_id = Uuid::new_v4();
            sqlx::query(
                "WITH person AS (
                     INSERT INTO employees (user_id, nip, employment_type_id)
                     SELECT $1, $2, id FROM employment_types WHERE code = 'PNS' RETURNING id
                 )
                 INSERT INTO employee_positions (employee_id, position_id, hire_date, is_primary)
                 SELECT person.id, p.id, $3::date, $4 FROM person, positions p WHERE p.name = $5",
            )
            .bind(user_id)
            .bind(format!("NIP {}", holder.name))
            .bind(holder.hired)
            .bind(holder.primary)
            .bind(holder.position)
            .execute(&self.pool)
            .await?;
            profiles.push(json!({
                "userId": user_id, "username": holder.name, "isActive": holder.active,
                "name": holder.name, "nik": "3201010000000099", "gender": "MALE",
                "birthPlace": "Garut", "birthDate": "1985-04-10"
            }));
        }
        Mock::given(method("POST"))
            .and(path("/profiles/by-ids"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": profiles })))
            .mount(&self.server)
            .await;
        Ok(())
    }

    async fn login(&self, permissions: &[&str]) {
        Mock::given(method("POST"))
            .and(path("/auth/introspect"))
            .and(body_partial_json(json!({ "token": "staff" })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": {
                "active": true, "userId": Uuid::new_v4(), "username": "staff",
                "sessionId": "s", "roles": [], "permissions": permissions
            } })))
            .mount(&self.server)
            .await;
    }

    async fn send(
        &self,
        verb: Method,
        uri: &str,
        header: (&str, &str),
        body: Option<Value>,
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        let request = Request::builder()
            .method(verb)
            .uri(uri)
            .header(header.0, header.1)
            .header("content-type", "application/json")
            .body(body.map_or_else(Body::empty, |value| Body::from(value.to_string())))?;
        let response = self.app.clone().oneshot(request).await?;
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 1024 * 1024).await?;
        Ok((
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        ))
    }

    async fn officials(&self, codes: &str) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
        let uri = format!("/employees/officials?codes={codes}");
        let service = ("x-provisioning-token", TOKEN);
        let (status, body) = self.send(Method::GET, &uri, service, None).await?;
        assert_eq!(status, StatusCode::OK, "{body}");
        Ok(body["data"].as_array().cloned().unwrap_or_default())
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn the_holder_of_a_position_is_the_official(pool: PgPool) -> TestResult {
    let school = School::new(pool).await?;
    let curriculum = Holder {
        name: "Wakamad",
        position: "Wakamad Kurikulum",
        ..HEAD
    };
    school.employ(&[curriculum, HEAD]).await?;
    let found = school
        .officials("PRINCIPAL,VICE_PRINCIPAL_CURRICULUM,TREASURER")
        .await?;
    let shown: Vec<_> = found
        .iter()
        .map(|row| (&row["code"], &row["name"], &row["title"], &row["nip"]))
        .collect();
    assert_eq!(
        json!(shown),
        json!([
            ["PRINCIPAL", "Kepala", "Kepala Madrasah", "NIP Kepala"],
            [
                "VICE_PRINCIPAL_CURRICULUM",
                "Wakamad",
                "Wakamad Kurikulum",
                "NIP Wakamad"
            ]
        ])
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn the_main_and_then_the_newest_holder_comes_first(pool: PgPool) -> TestResult {
    let school = School::new(pool).await?;
    let side = |name, hired| Holder {
        name,
        hired,
        primary: false,
        ..HEAD
    };
    school
        .employ(&[side("Lama", "2020-07-01"), side("Baru", "2026-07-01"), HEAD])
        .await?;
    let found = school.officials("PRINCIPAL").await?;
    let names: Vec<_> = found.iter().map(|row| &row["name"]).collect();
    assert_eq!(names, ["Kepala", "Baru", "Lama"]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn former_and_inactive_holders_are_left_out(pool: PgPool) -> TestResult {
    let school = School::new(pool.clone()).await?;
    let inactive = Holder {
        name: "Nonaktif",
        active: false,
        ..HEAD
    };
    school.employ(&[inactive, HEAD]).await?;
    assert_eq!(school.officials("PRINCIPAL").await?.len(), 1);

    for (end, restore) in [
        (
            "UPDATE employee_positions SET deleted_at = now()",
            "UPDATE employee_positions SET deleted_at = NULL",
        ),
        (
            "UPDATE positions SET is_active = false",
            "UPDATE positions SET is_active = true",
        ),
        (
            "UPDATE employees SET deleted_at = now()",
            "UPDATE employees SET deleted_at = NULL",
        ),
    ] {
        sqlx::query(end).execute(&pool).await?;
        assert!(school.officials("PRINCIPAL").await?.is_empty(), "{end}");
        sqlx::query(restore).execute(&pool).await?;
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_login_or_a_service_may_ask_for_known_codes(pool: PgPool) -> TestResult {
    let school = School::new(pool).await?;
    school.login(&[]).await;
    let login = ("authorization", "Bearer staff");
    let uri = "/employees/officials?codes=PRINCIPAL";
    let (status, body) = school.send(Method::GET, uri, login, None).await?;
    assert_eq!((status, &body["data"]), (StatusCode::OK, &json!([])));
    let (status, _) = school
        .send(Method::GET, uri, ("x-provisioning-token", "wrong"), None)
        .await?;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    for codes in ["PRINCIPAL,JANITOR", ""] {
        let uri = format!("/employees/officials?codes={codes}");
        let (status, body) = school.send(Method::GET, &uri, login, None).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["code"], "INVALID_OFFICIAL_CODE");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_official_code_belongs_to_one_position(pool: PgPool) -> TestResult {
    let school = School::new(pool.clone()).await?;
    school
        .login(&["positions.read", "positions.create", "positions.update"])
        .await;
    let login = ("authorization", "Bearer staff");
    let category: Uuid =
        sqlx::query_scalar("SELECT id FROM position_categories WHERE code = 'LEADERSHIP'")
            .fetch_one(&pool)
            .await?;
    let head: Uuid = sqlx::query_scalar("SELECT id FROM positions WHERE code = 'PRINCIPAL'")
        .fetch_one(&pool)
        .await?;
    let deputy =
        json!({ "name": "Plt Kepala Madrasah", "categoryId": category, "code": "PRINCIPAL" });
    let (status, body) = school
        .send(Method::POST, "/positions", login, Some(deputy.clone()))
        .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["code"], "POSITION_CODE_EXISTS");

    let uri = format!("/positions/{head}");
    let renamed = Some(json!({ "name": "Kepala Sekolah" }));
    let (_, body) = school.send(Method::PATCH, &uri, login, renamed).await?;
    assert_eq!(body["data"]["code"], "PRINCIPAL");
    let cleared = Some(json!({ "code": null }));
    let (_, body) = school.send(Method::PATCH, &uri, login, cleared).await?;
    assert!(body["data"]["code"].is_null());
    let (status, body) = school
        .send(Method::POST, "/positions", login, Some(deputy))
        .await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["code"], "PRINCIPAL");
    Ok(())
}
