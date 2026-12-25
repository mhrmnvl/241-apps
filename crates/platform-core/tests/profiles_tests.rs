use std::time::Duration;

use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::profiles::{
    ActorName, HasActorNames, HasUserId, ProfileBatchClient, ProfileView, add_actor_names,
};
use platform_core::service_client::ServiceClient;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    user_id: Uuid,
}

impl HasUserId for Row {
    fn user_id(&self) -> Uuid {
        self.user_id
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

fn client(
    server: &MockServer,
    view: ProfileView,
) -> Result<ProfileBatchClient<Row>, reqwest::Error> {
    let http = ServiceClient::build_http_client()?;
    let service = ServiceClient::new(http, "token".to_owned(), Duration::from_secs(3));
    Ok(ProfileBatchClient::new(
        service,
        server.uri(),
        view,
        Duration::from_secs(60),
        1_000,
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
    let profiles = client(&server, ProfileView::Names)?;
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
        .and(path("/profiles/batch"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/batch"))
        .respond_with(echo(Uuid::nil()))
        .mount(&server)
        .await;
    let profiles = client(&server, ProfileView::Full)?;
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

impl HasActorNames for Payment {
    fn actor_names(&mut self) -> Vec<ActorName<'_>> {
        vec![
            (Some(self.received_by_id), &mut self.received_by_name),
            (self.voided_by_id, &mut self.voided_by_name),
        ]
    }
}

fn payment(received_by: u128, voided_by: Option<u128>) -> Payment {
    Payment {
        received_by_id: Uuid::from_u128(received_by),
        received_by_name: None,
        voided_by_id: voided_by.map(Uuid::from_u128),
        voided_by_name: None,
    }
}

fn identity(server: &MockServer) -> Result<HttpIdentityClient, reqwest::Error> {
    Ok(HttpIdentityClient::new(
        ServiceClient::build_http_client()?,
        &server.uri(),
        "token".to_owned(),
        IdentityCacheConfig::default(),
    ))
}

fn named(request: &Request) -> ResponseTemplate {
    let body: Value = request.body_json().unwrap_or_default();
    let rows: Vec<Value> = body["userIds"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|id| **id != json!(Uuid::from_u128(9)))
        .map(|id| json!({ "userId": id, "name": format!("Name {}", id.as_str().unwrap_or_default()) }))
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
    let identity = identity(&server)?;
    let mut page: Vec<Payment> = (0..50).map(|_| payment(1, Some(2))).collect();
    page.push(payment(9, None));

    add_actor_names(&identity, &mut page).await;
    let name = |id: u128| Some(format!("Name {}", Uuid::from_u128(id)));
    assert_eq!(page[0].received_by_name, name(1));
    assert_eq!(page[49].voided_by_name, name(2));
    assert_eq!(page[50].received_by_name, None);
    assert_eq!(page[50].voided_by_name, None);
    assert_eq!(sizes(&server).await, vec![3]);

    add_actor_names(&identity, &mut page).await;
    add_actor_names::<Payment>(&identity, &mut []).await;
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
    let identity = identity(&server)?;
    add_actor_names(&identity, &mut [payment(1, None)]).await;

    let mut page = [payment(1, Some(2))];
    let started = std::time::Instant::now();
    add_actor_names(&identity, &mut page).await;
    assert!(page[0].received_by_name.is_some());
    assert_eq!(page[0].voided_by_name, None);
    assert!(started.elapsed() < Duration::from_secs(2));
    Ok(())
}
