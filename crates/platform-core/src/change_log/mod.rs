mod describe;

use std::cell::Cell;
use std::sync::{Arc, OnceLock};

use axum::Router;
use axum::body::{Body, HttpBody, to_bytes};
use axum::extract::{Request, State};
use axum::http::header::{CONTENT_TYPE, USER_AGENT};
use axum::http::{HeaderMap, Method};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use self::describe::describe;
use crate::audit_log::{AuditLogClient, AuditLogEntry, safe_write_audit};

const MAX_READ_BODY_BYTES: u64 = 256 * 1024;
const MAX_USER_AGENT_LEN: usize = 512;

tokio::task_local! {
    static HAS_ENTRY: Cell<bool>;
}

#[derive(Clone, Default)]
pub(crate) struct ChangeActor(Arc<OnceLock<String>>);

impl ChangeActor {
    pub(crate) fn set(&self, user_id: &str) {
        self.0.get_or_init(|| user_id.to_owned());
    }
}

#[derive(Deserialize)]
struct Created {
    data: CreatedRecord,
}

#[derive(Deserialize)]
struct CreatedRecord {
    id: Uuid,
}

pub fn with_change_log(router: Router, audit_log: Arc<dyn AuditLogClient>) -> Router {
    router.layer(from_fn_with_state(audit_log, record_changes))
}

pub async fn skip_change_log(request: Request, next: Next) -> Response {
    mark_change_recorded();
    next.run(request).await
}

pub fn mark_change_recorded() {
    HAS_ENTRY.try_with(|has_entry| has_entry.set(true)).ok();
}

async fn record_changes(
    State(client): State<Arc<dyn AuditLogClient>>,
    mut request: Request,
    next: Next,
) -> Response {
    let Some(mut change) = describe(&request) else {
        return next.run(request).await;
    };
    let method = request.method().clone();
    let user_agent = user_agent(request.headers());
    let actor = ChangeActor::default();
    request.extensions_mut().insert(actor.clone());

    let (response, has_entry) = HAS_ENTRY
        .scope(Cell::new(false), async {
            let response = next.run(request).await;
            (response, HAS_ENTRY.with(Cell::get))
        })
        .await;
    let Some(user_id) = actor.0.get().cloned() else {
        return response;
    };
    if has_entry || !response.status().is_success() {
        return response;
    }

    let response = if change.resource_id.is_none() && method == Method::POST {
        let (response, id) = read_created_id(response).await;
        change.resource_id = id;
        response
    } else {
        response
    };
    safe_write_audit(
        client.as_ref(),
        AuditLogEntry {
            user_id: Some(user_id),
            action: change.action,
            resource: change.resource,
            resource_id: change.resource_id,
            metadata: Some(json!({ "method": method.as_str(), "path": change.path })),
            ip_address: None,
            user_agent,
        },
    )
    .await;
    response
}

fn user_agent(headers: &HeaderMap) -> Option<String> {
    let value = headers.get(USER_AGENT)?.to_str().ok()?;
    Some(value.chars().take(MAX_USER_AGENT_LEN).collect())
}

async fn read_created_id(response: Response) -> (Response, Option<String>) {
    let is_json = response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("application/json"));
    let is_small = response
        .body()
        .size_hint()
        .exact()
        .is_some_and(|size| size <= MAX_READ_BODY_BYTES);
    if !is_json || !is_small {
        return (response, None);
    }
    let (parts, body) = response.into_parts();
    let Ok(bytes) = to_bytes(body, usize::MAX).await else {
        return (Response::from_parts(parts, Body::empty()), None);
    };
    let id = serde_json::from_slice::<Created>(&bytes)
        .ok()
        .map(|created| created.data.id.to_string());
    (Response::from_parts(parts, Body::from(bytes)), id)
}
