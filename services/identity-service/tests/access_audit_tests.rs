#[allow(dead_code, reason = "shared helpers of the sign-in tests")]
mod auth_support;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{Method, Request};
use identity_service::state::IdentityState;
use identity_service::{app::build_router, catalog};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
type Row = (String, String, Option<Uuid>, Option<Uuid>, Option<Value>);

struct Office {
    pool: PgPool,
    app: Router,
    admin: Uuid,
    token: String,
}

impl Office {
    async fn open(pool: PgPool) -> TestResult<Self> {
        catalog::sync::sync_catalog(&pool).await?;
        let config = auth_support::test_config()?;
        let state = IdentityState::from_config(pool.clone(), config, reqwest::Client::new());
        let admin = auth_support::seed_user(&pool, "admin", None, "SUPER_ADMIN").await?;
        let session: Uuid = sqlx::query_scalar(
            "INSERT INTO auth_sessions (user_id, token_hash, expires_at, absolute_expires_at) \
             VALUES ($1, 'h', now() + interval '1 day', now() + interval '1 day') RETURNING id",
        )
        .bind(admin)
        .fetch_one(&pool)
        .await?;
        let token =
            state
                .jwt
                .sign_access(&admin.to_string(), &session.to_string(), "admin", &[], &[])?;
        Ok(Self {
            pool,
            app: build_router(state),
            admin,
            token,
        })
    }

    async fn send(&self, method: Method, uri: &str, body: &Value) -> TestResult<Value> {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header(AUTHORIZATION, format!("Bearer {}", self.token))
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))?;
        let response = self.app.clone().oneshot(request).await?;
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 1024 * 1024).await?;
        let answer: Value = serde_json::from_slice(&bytes).unwrap_or_default();
        if status.is_success() {
            return Ok(answer);
        }
        Err(format!("{uri} {status} {}", answer["code"]).into())
    }

    async fn take_records(&self) -> TestResult<Vec<Row>> {
        Ok(sqlx::query_as(
            "WITH taken AS (DELETE FROM audit_logs RETURNING *) \
             SELECT action, resource, user_id, resource_id, metadata FROM taken ORDER BY created_at",
        )
        .fetch_all(&self.pool)
        .await?)
    }

    async fn assert_record(
        &self,
        action: &str,
        id: Option<Uuid>,
        metadata: Option<Value>,
    ) -> TestResult {
        let resource = action.split('.').next().unwrap_or_default().to_owned();
        let expected = (action.to_owned(), resource, Some(self.admin), id, metadata);
        assert_eq!(self.take_records().await?, [expected]);
        Ok(())
    }
}

fn id_of(answer: &Value) -> TestResult<Uuid> {
    Ok(answer["data"]["id"].as_str().ok_or("id")?.parse()?)
}

#[sqlx::test(migrations = "./migrations")]
async fn role_changes_are_recorded(pool: PgPool) -> TestResult {
    let office = Office::open(pool).await?;
    let body = json!({ "name": "Petugas Arsip", "code": "ARCHIVIST" });
    let role = id_of(&office.send(Method::POST, "/roles", &body).await?)?;
    office
        .assert_record("roles.create", Some(role), None)
        .await?;
    assert!(office.send(Method::POST, "/roles", &body).await.is_err());
    assert_eq!(office.take_records().await?, []);

    let uri = format!("/roles/{role}");
    let change = json!({ "description": "Rahasia" });
    office.send(Method::PATCH, &uri, &change).await?;
    let fields = json!({ "fields": ["description"] });
    office
        .assert_record("roles.update", Some(role), Some(fields))
        .await?;

    let user = auth_support::seed_user(&office.pool, "arsip", None, "TEACHER").await?;
    let member = json!({ "userId": user });
    office
        .send(Method::POST, &format!("{uri}/assign"), &member)
        .await?;
    office
        .assert_record("roles.assign", Some(role), Some(member.clone()))
        .await?;
    office
        .send(Method::DELETE, &format!("{uri}/users/{user}"), &json!({}))
        .await?;
    office
        .assert_record("roles.unassign", Some(role), Some(member))
        .await?;

    office.send(Method::DELETE, &uri, &json!({})).await?;
    office.assert_record("roles.delete", Some(role), None).await
}

#[sqlx::test(migrations = "./migrations")]
async fn permission_changes_are_recorded(pool: PgPool) -> TestResult {
    let office = Office::open(pool).await?;
    let body = json!({ "module": "archives", "action": "read" });
    let permission = id_of(&office.send(Method::POST, "/permissions", &body).await?)?;
    office
        .assert_record("permissions.create", Some(permission), None)
        .await?;

    let role: Uuid = sqlx::query_scalar("SELECT id FROM roles WHERE code = 'TEACHER'")
        .fetch_one(&office.pool)
        .await?;
    let uri = format!("/permissions/roles/{role}");
    let grant = json!({ "permissionId": permission });
    office.send(Method::POST, &uri, &grant).await?;
    office
        .assert_record("roles.add-permission", Some(role), Some(grant.clone()))
        .await?;
    let removal = format!("{uri}/permissions/{permission}");
    office.send(Method::DELETE, &removal, &json!({})).await?;
    office
        .assert_record("roles.remove-permission", Some(role), Some(grant))
        .await?;

    let uri = format!("/permissions/{permission}");
    let change = json!({ "description": "Rahasia" });
    office.send(Method::PATCH, &uri, &change).await?;
    let fields = json!({ "fields": ["description"] });
    office
        .assert_record("permissions.update", Some(permission), Some(fields))
        .await?;
    office.send(Method::DELETE, &uri, &json!({})).await?;
    office
        .assert_record("permissions.delete", Some(permission), None)
        .await?;
    office
        .send(Method::POST, "/permissions/sync", &json!({}))
        .await?;
    office.assert_record("permissions.sync", None, None).await
}

#[sqlx::test(migrations = "./migrations")]
async fn one_filter_finds_the_deletions_of_every_service(pool: PgPool) -> TestResult {
    let office = Office::open(pool).await?;
    sqlx::query(
        "INSERT INTO audit_logs (action, resource) VALUES \
         ('students.delete', 'students'), ('library-fines.delete', 'library-fines'), \
         ('students.update', 'students')",
    )
    .execute(&office.pool)
    .await?;
    for (query, total) in [
        ("action=.delete", 2),
        ("resource=stud", 2),
        ("action=%25", 0),
    ] {
        let answer = office
            .send(Method::GET, &format!("/audit-logs?{query}"), &json!({}))
            .await?;
        assert_eq!(answer["meta"]["total"], total, "{query}");
    }
    Ok(())
}
