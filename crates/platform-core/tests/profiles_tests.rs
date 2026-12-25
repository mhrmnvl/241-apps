use std::sync::Arc;
use std::time::{Duration, Instant};

use platform_core::actor_names;
use platform_core::actor_names::with_actor_names;
use platform_core::auth::HasIdentityPort;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig, IdentityPort};
use platform_core::profiles::{Profile, ProfileBatchClient, ProfileView};
use platform_core::response::ApiResponse;
use platform_core::service_client::ServiceClient;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const MINUTE: Duration = Duration::from_secs(60);

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct NameRow {
    user_id: Uuid,
}

impl Profile for NameRow {
    const VIEW: ProfileView = ProfileView::Names;

    fn user_id(&self) -> Uuid {
        self.user_id
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(transparent)]
struct FullRow(NameRow);

impl Profile for FullRow {
    const VIEW: ProfileView = ProfileView::Full;

    fn user_id(&self) -> Uuid {
        self.0.user_id
    }
}

fn echo(skip: Uuid) -> impl Fn(&Request) -> ResponseTemplate {
    move |request: &Request| {
        let body: Value = request.body_json().unwrap_or_default();
        let rows: Vec<Value> = body["userIds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|id| id.as_str() != Some(skip.to_string().as_str()))
            .map(|id| json!({ "userId": id }))
            .collect();
        ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
    }
}

fn client() -> Result<ServiceClient, reqwest::Error> {
    let http = ServiceClient::build_http_client()?;
    Ok(ServiceClient::new(
        http,
        "token".to_owned(),
        Duration::from_secs(3),
    ))
}

async fn sizes(server: &MockServer) -> Vec<usize> {
    server
        .received_requests()
        .await
        .unwrap_or_default()
        .iter()
        .filter_map(|request| request.body_json::<Value>().ok())
        .filter_map(|body| body["userIds"].as_array().map(Vec::len))
        .collect()
}

#[tokio::test]
async fn chunks_deduplicates_and_caches_found_and_missing() -> TestResult {
    let server = MockServer::start().await;
    let unknown = Uuid::from_u128(7);
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .and(header("x-provisioning-token", "token"))
        .respond_with(echo(unknown))
        .mount(&server)
        .await;
    let profiles = ProfileBatchClient::<NameRow>::new(client()?, server.uri(), MINUTE);
    let mut ids: Vec<Uuid> = (1..=401).map(Uuid::from_u128).collect();
    ids.push(Uuid::from_u128(1));

    let found = profiles.find_by_user_ids(&ids).await?;
    assert_eq!(found.len(), 400);
    assert!(!found.contains_key(&unknown));
    assert_eq!(sizes(&server).await, vec![200, 200, 1]);

    assert_eq!(profiles.find_by_user_ids(&ids).await?.len(), 400);
    assert_eq!(sizes(&server).await.len(), 3);

    profiles.invalidate(Uuid::from_u128(1)).await;
    assert_eq!(profiles.find_by_user_ids(&ids).await?.len(), 400);
    assert_eq!(sizes(&server).await, vec![200, 200, 1, 1]);
    Ok(())
}

#[tokio::test]
async fn upstream_failure_returns_the_error_and_caches_nothing() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(echo(Uuid::nil()))
        .mount(&server)
        .await;
    let profiles = ProfileBatchClient::<FullRow>::new(client()?, server.uri(), MINUTE);
    let id = Uuid::from_u128(1);

    assert!(profiles.find_by_user_ids(&[id]).await.is_err());
    assert!(profiles.cached_by_user_ids(&[id]).await.is_empty());
    assert_eq!(profiles.find_by_user_ids(&[id]).await?.len(), 1);
    assert_eq!(profiles.cached_by_user_ids(&[id]).await.len(), 1);
    assert_eq!(sizes(&server).await.len(), 2);
    Ok(())
}

struct Payment {
    received_by_id: Uuid,
    received_by_name: Option<String>,
    voided_by_id: Option<Uuid>,
    voided_by_name: Option<String>,
}

actor_names!(Payment { received_by_id => received_by_name, voided_by_id => voided_by_name });

fn payment(received_by: u128, voided_by: Option<u128>) -> Payment {
    Payment {
        received_by_id: Uuid::from_u128(received_by),
        received_by_name: None,
        voided_by_id: voided_by.map(Uuid::from_u128),
        voided_by_name: None,
    }
}

struct Service(Arc<dyn IdentityPort>);

impl HasIdentityPort for Service {
    fn identity_port(&self) -> Arc<dyn IdentityPort> {
        Arc::clone(&self.0)
    }
}

fn service(server: &MockServer) -> Result<Service, reqwest::Error> {
    Ok(Service(Arc::new(HttpIdentityClient::new(
        ServiceClient::build_http_client()?,
        &server.uri(),
        "token".to_owned(),
        IdentityCacheConfig::default(),
    ))))
}

fn named(request: &Request) -> ResponseTemplate {
    let body: Value = request.body_json().unwrap_or_default();
    let rows: Vec<Value> = body["userIds"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|id| **id != json!(Uuid::from_u128(9)))
        .map(|id| json!({ "userId": id, "username": "user", "isActive": true, "name": format!("Name {}", id.as_str().unwrap_or_default()) }))
        .collect();
    ResponseTemplate::new(200).set_body_json(json!({ "data": rows }))
}

#[tokio::test]
async fn one_request_names_the_people_of_a_whole_page() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .and(header("x-provisioning-token", "token"))
        .respond_with(named)
        .mount(&server)
        .await;
    let service = service(&server)?;
    let mut page: Vec<Payment> = (0..50).map(|_| payment(1, Some(2))).collect();
    page.push(payment(9, None));

    let page = with_actor_names(&service, ApiResponse::ok(page)).await.data;
    let name = |id: u128| Some(format!("Name {}", Uuid::from_u128(id)));
    assert_eq!(page[0].received_by_name, name(1));
    assert_eq!(page[49].voided_by_name, name(2));
    assert_eq!(page[50].received_by_name, None);
    assert_eq!(page[50].voided_by_name, None);
    assert_eq!(sizes(&server).await, vec![3]);

    with_actor_names(&service, page).await;
    with_actor_names(&service, Vec::<Payment>::new()).await;
    assert_eq!(sizes(&server).await.len(), 1);
    Ok(())
}

#[tokio::test]
async fn a_page_stays_readable_when_names_cannot_be_loaded() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(named)
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/names"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(30)))
        .mount(&server)
        .await;
    let service = service(&server)?;
    with_actor_names(&service, payment(1, None)).await;

    let started = Instant::now();
    let shown = with_actor_names(&service, payment(1, Some(2))).await;
    assert!(shown.received_by_name.is_some());
    assert_eq!(shown.voided_by_name, None);
    assert!(started.elapsed() < Duration::from_secs(2));
    Ok(())
}
