use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use axum::body::{Body, to_bytes};
use axum::extract::{Path, State};
use axum::http::{Method, Request, StatusCode};
use axum::middleware::from_fn;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use platform_core::audit_log::{AuditLogClient, AuditLogEntry, safe_write_audit};
use platform_core::auth::{AuthenticatedUser, HasIdentityPort};
use platform_core::change_log::{add_change_detail, skip_change_log, with_change_log};
use platform_core::error::AppError;
use platform_core::identity::{Identity, IdentityPort};
use serde_json::{Value, json};
use tower::ServiceExt;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const RECORD: &str = "6f0c2f4e-3c0f-4a55-9d0a-0d8a8f0e7a01";
const CREATED: &str = "6f0c2f4e-3c0f-4a55-9d0a-0d8a8f0e7a02";
const ACTOR: &str = "6f0c2f4e-3c0f-4a55-9d0a-0d8a8f0e7a03";

struct OneUser;

#[async_trait]
impl IdentityPort for OneUser {
    async fn resolve(&self, _access_token: &str) -> Result<Option<Identity>, AppError> {
        Ok(Some(Identity {
            user_id: ACTOR.to_owned(),
            username: "tu".to_owned(),
            session_id: RECORD.to_owned(),
            roles: Vec::new(),
            permissions: Vec::new(),
        }))
    }
}

#[derive(Default)]
struct Recorded(Mutex<Vec<AuditLogEntry>>);

#[async_trait]
impl AuditLogClient for Recorded {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        self.0
            .lock()
            .map_err(|_| AppError::internal("poisoned"))?
            .push(entry);
        Ok(())
    }
}

#[derive(Clone)]
struct World {
    log: Arc<Recorded>,
}

impl HasIdentityPort for World {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::new(OneUser)
    }
}

async fn create(_user: AuthenticatedUser) -> (StatusCode, Json<Value>) {
    (
        StatusCode::CREATED,
        Json(json!({ "statusCode": 201, "data": { "id": CREATED, "name": "VII-A" } })),
    )
}

async fn change(_user: AuthenticatedUser, Path(_id): Path<String>) -> StatusCode {
    add_change_detail("reason", "moved");
    StatusCode::NO_CONTENT
}

async fn change_answer(_user: AuthenticatedUser) -> StatusCode {
    StatusCode::OK
}

async fn refuse(_user: AuthenticatedUser) -> AppError {
    AppError::conflict("CLASS_FULL")
}

async fn read(_user: AuthenticatedUser) -> StatusCode {
    StatusCode::OK
}

async fn without_user() -> StatusCode {
    StatusCode::OK
}

async fn detailed(State(world): State<World>, _user: AuthenticatedUser) -> StatusCode {
    safe_write_audit(
        world.log.as_ref(),
        AuditLogEntry {
            user_id: Some(ACTOR.to_owned()),
            action: "payment.voided".to_owned(),
            resource: "payment".to_owned(),
            resource_id: None,
            metadata: None,
            ip_address: None,
            user_agent: None,
        },
    )
    .await;
    StatusCode::OK
}

fn build() -> (Router, Arc<Recorded>) {
    let log = Arc::new(Recorded::default());
    let client: Arc<dyn AuditLogClient> = log.clone();
    let router = Router::new()
        .route("/classrooms", get(read).post(create))
        .route("/classrooms/by-ids", post(read))
        .route("/classrooms/full", post(refuse))
        .route("/classrooms/{id}", patch(change).delete(change))
        .route("/classrooms/{id}/close", post(change))
        .route("/internal/sync", post(without_user))
        .route("/payments/void", post(detailed))
        .merge(
            Router::new()
                .route("/answers", post(change_answer))
                .layer(from_fn(skip_change_log)),
        )
        .with_state(World { log: log.clone() });
    (with_change_log(router, client), log)
}

async fn send(
    router: &Router,
    method: Method,
    uri: &str,
) -> Result<(StatusCode, Vec<u8>), Box<dyn std::error::Error>> {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", "Bearer token")
        .header("user-agent", "test-browser")
        .body(Body::empty())?;
    let response = router.clone().oneshot(request).await?;
    let status = response.status();
    Ok((status, to_bytes(response.into_body(), 4096).await?.to_vec()))
}

fn entries(log: &Recorded) -> Result<Vec<AuditLogEntry>, Box<dyn std::error::Error>> {
    Ok(log.0.lock().map_err(|_| "poisoned")?.clone())
}

#[tokio::test]
async fn records_who_changed_which_record() -> TestResult {
    let (router, log) = build();
    let (status, _) = send(
        &router,
        Method::PATCH,
        &format!("/classrooms/{RECORD}?note=private"),
    )
    .await?;
    assert_eq!(status, StatusCode::NO_CONTENT);
    send(&router, Method::DELETE, &format!("/classrooms/{RECORD}")).await?;
    send(
        &router,
        Method::POST,
        &format!("/classrooms/{RECORD}/close"),
    )
    .await?;

    let all = entries(&log)?;
    let actions: Vec<&str> = all.iter().map(|entry| entry.action.as_str()).collect();
    assert_eq!(
        actions,
        ["classrooms.update", "classrooms.delete", "classrooms.close"]
    );
    for entry in &all {
        assert_eq!(entry.user_id.as_deref(), Some(ACTOR));
        assert_eq!(entry.resource, "classrooms");
        assert_eq!(entry.resource_id.as_deref(), Some(RECORD));
        assert_eq!(entry.user_agent.as_deref(), Some("test-browser"));
        let metadata = entry.metadata.as_ref().ok_or("no metadata")?;
        assert_eq!(metadata["reason"], "moved");
        assert!(
            !serde_json::to_string(&entry.metadata)?.contains("private"),
            "query values stay out of the history"
        );
    }
    Ok(())
}

#[tokio::test]
async fn records_the_id_of_a_new_record_and_keeps_the_answer() -> TestResult {
    let (router, log) = build();
    let (status, body) = send(&router, Method::POST, "/classrooms").await?;
    assert_eq!(status, StatusCode::CREATED);
    let answer: Value = serde_json::from_slice(&body)?;
    assert_eq!(answer["data"]["name"], "VII-A");
    let all = entries(&log)?;
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].action, "classrooms.create");
    assert_eq!(all[0].resource_id.as_deref(), Some(CREATED));
    Ok(())
}

#[tokio::test]
async fn leaves_out_reads_refusals_services_and_skipped_routes() -> TestResult {
    let (router, log) = build();
    send(&router, Method::GET, "/classrooms").await?;
    send(&router, Method::POST, "/classrooms/by-ids").await?;
    send(&router, Method::POST, "/internal/sync").await?;
    send(&router, Method::POST, "/answers").await?;
    let (status, _) = send(&router, Method::POST, "/classrooms/full").await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(entries(&log)?.is_empty());
    Ok(())
}

#[tokio::test]
async fn keeps_only_the_detailed_entry_of_a_handler() -> TestResult {
    let (router, log) = build();
    send(&router, Method::POST, "/payments/void").await?;
    let all = entries(&log)?;
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].action, "payment.voided");
    Ok(())
}
