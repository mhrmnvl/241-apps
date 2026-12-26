use std::io::{self, Write};
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::body::Body;
use axum::routing::get;
use http::{Request, StatusCode};
use serde_json::Value;
use service_kit::middleware::with_request_log;
use tower::ServiceExt;
use tracing_subscriber::fmt::MakeWriter;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<u8>>>);

impl Write for Lines {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Lines {
    type Writer = Self;

    fn make_writer(&'a self) -> Self {
        self.clone()
    }
}

#[tokio::test]
async fn a_failed_request_is_logged_with_its_path_and_id() -> TestResult {
    let lines = Lines::default();
    let subscriber = tracing_subscriber::fmt()
        .json()
        .with_max_level(tracing::Level::WARN)
        .with_writer(lines.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);
    let app = with_request_log(Router::new().route(
        "/items/{id}",
        get(|| async { StatusCode::INTERNAL_SERVER_ERROR }),
    ));

    let response = app
        .oneshot(
            Request::get("/items/7?token=secret")
                .header("x-request-id", "abc")
                .body(Body::empty())?,
        )
        .await?;

    assert_eq!(response.headers()["x-request-id"], "abc");
    let logged = String::from_utf8(
        lines
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone(),
    )?;
    let line: Value = serde_json::from_str(logged.trim())?;
    assert_eq!(line["level"], "ERROR");
    assert_eq!(line["span"]["method"], "GET");
    assert_eq!(line["span"]["path"], "/items/{id}");
    assert_eq!(line["span"]["request_id"], "abc");
    assert!(!logged.contains("secret"));
    Ok(())
}
