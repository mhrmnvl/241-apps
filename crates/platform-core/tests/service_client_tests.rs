use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use platform_core::error::AppError;
use platform_core::service_client::ServiceClient;
use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let mut log = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        log.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Log {
    fn text(&self) -> String {
        let log = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&log).into_owned()
    }
}

fn client() -> Result<ServiceClient, reqwest::Error> {
    Ok(ServiceClient::new(
        ServiceClient::build_http_client()?,
        "token".to_owned(),
        Duration::from_secs(2),
    ))
}

async fn answer(server: &MockServer, at: &str, response: ResponseTemplate) {
    Mock::given(method("GET"))
        .and(path(at))
        .respond_with(response)
        .mount(server)
        .await;
}

#[tokio::test]
async fn only_not_found_means_there_is_nothing() -> TestResult {
    let server = MockServer::start().await;
    answer(&server, "/gone", ResponseTemplate::new(404)).await;
    answer(&server, "/broken", ResponseTemplate::new(500)).await;
    answer(
        &server,
        "/text",
        ResponseTemplate::new(200).set_body_string("no json"),
    )
    .await;
    let slow = ResponseTemplate::new(200).set_delay(Duration::from_secs(5));
    answer(&server, "/slow", slow).await;
    let found = ResponseTemplate::new(200).set_body_json(json!({ "data": 7 }));
    answer(&server, "/found", found).await;

    let client = client()?.with_timeout(Duration::from_millis(200));
    let url = server.uri();
    assert_eq!(client.get_optional::<i32>(&url, "/found").await?, Some(7));
    assert_eq!(client.get_optional::<i32>(&url, "/gone").await?, None);
    for (path, code) in [
        ("/broken", "UPSTREAM_FAILED"),
        ("/text", "UPSTREAM_UNREADABLE"),
        ("/slow", "UPSTREAM_UNREACHABLE"),
    ] {
        let failed = client.get_optional::<i32>(&url, path).await;
        assert!(
            matches!(&failed, Err(AppError::ServiceUnavailable(refusal)) if refusal.code == code),
            "{path}: {failed:?}"
        );
    }
    let gone = client.get_data::<i32>(&url, "/gone").await;
    assert!(matches!(gone, Err(AppError::ServiceUnavailable(_))));
    Ok(())
}

#[tokio::test]
async fn an_answer_without_data_is_unreadable_and_null_is_nothing() -> TestResult {
    let server = MockServer::start().await;
    let without = ResponseTemplate::new(200).set_body_json(json!({ "wrong": 7 }));
    answer(&server, "/without", without).await;
    let null = ResponseTemplate::new(200).set_body_json(json!({ "data": null }));
    answer(&server, "/null", null).await;

    let client = client()?;
    let without = client
        .get_data::<Option<i32>>(&server.uri(), "/without")
        .await;
    assert!(
        matches!(&without, Err(AppError::ServiceUnavailable(refusal)) if refusal.code == "UPSTREAM_UNREADABLE"),
        "{without:?}"
    );
    let null = client
        .get_data::<Option<i32>>(&server.uri(), "/null")
        .await?;
    assert_eq!(null, None);
    Ok(())
}

#[tokio::test]
async fn logs_never_hold_what_somebody_searched() -> TestResult {
    let log = Log::default();
    let writer = log.clone();
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_writer(move || writer.clone())
            .finish(),
    );
    let server = MockServer::start().await;
    answer(&server, "/students/options", ResponseTemplate::new(500)).await;
    let path = "/students/options?search=Budi";
    let client = client()?;
    for url in [server.uri(), "http://127.0.0.1:1".to_owned()] {
        assert!(client.get_data::<i32>(&url, path).await.is_err());
        assert!(
            client
                .post_data::<_, i32>(&url, path, &json!({}))
                .await
                .is_err()
        );
    }
    let text = log.text();
    assert_eq!(text.matches("/students/options").count(), 4, "{text}");
    assert!(!text.contains("Budi"), "{text}");
    Ok(())
}

#[tokio::test]
async fn a_call_for_a_person_carries_only_their_login() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(method("PATCH"))
        .and(path("/service"))
        .and(header("x-provisioning-token", "token"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/person"))
        .and(header("authorization", "Bearer login"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&server)
        .await;
    let (client, url) = (client()?, format!("{}/", server.uri()));
    let service = client.request(reqwest::Method::PATCH, &url, "/service");
    assert_eq!(service.send().await?.status(), 204);
    let person = client.request_as("login", reqwest::Method::PATCH, &url, "/person");
    assert_eq!(person.send().await?.status(), 204);
    let sent = server.received_requests().await.unwrap_or_default();
    assert!(!sent[1].headers.contains_key("x-provisioning-token"));
    Ok(())
}
