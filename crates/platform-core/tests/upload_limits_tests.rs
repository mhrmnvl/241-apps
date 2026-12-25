use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::routing::post;
use platform_core::middleware::{MAX_PARALLEL_UPLOADS, with_upload_limits};
use tokio::task::JoinSet;
use tower::ServiceExt;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Clone, Default)]
struct Gauge {
    running: Arc<AtomicUsize>,
    highest: Arc<AtomicUsize>,
}

async fn slow_upload(State(gauge): State<Gauge>, _body: axum::body::Bytes) -> StatusCode {
    let running = gauge.running.fetch_add(1, Ordering::SeqCst) + 1;
    gauge.highest.fetch_max(running, Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(20)).await;
    gauge.running.fetch_sub(1, Ordering::SeqCst);
    StatusCode::CREATED
}

#[tokio::test]
async fn only_a_few_uploads_are_held_in_memory_at_once_and_all_finish() -> TestResult {
    let gauge = Gauge::default();
    let routes = Router::new()
        .route("/first", post(slow_upload))
        .route("/second", post(slow_upload));
    let app = with_upload_limits(routes, 1024).with_state(gauge.clone());
    let mut uploads = JoinSet::new();
    for number in 0..MAX_PARALLEL_UPLOADS * 5 {
        let path = if number % 2 == 0 { "/first" } else { "/second" };
        let request = Request::post(path).body(Body::from("file"))?;
        uploads.spawn(app.clone().oneshot(request));
    }
    while let Some(done) = uploads.join_next().await {
        assert_eq!(done??.status(), StatusCode::CREATED);
    }
    assert_eq!(gauge.highest.load(Ordering::SeqCst), MAX_PARALLEL_UPLOADS);
    Ok(())
}
