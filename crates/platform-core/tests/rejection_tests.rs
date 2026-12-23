use axum::Json;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::{Path, Query};
use axum::middleware::map_response;
use axum::routing::{get, post};
use http::header::{ALLOW, CONTENT_TYPE};
use http::{Request, StatusCode};
use platform_core::middleware::{body_limit_layer, envelope_rejection};
use serde::Deserialize;
use tower::ServiceExt;
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct Input {
    amount: i64,
}

fn app() -> Router {
    Router::new()
        .route(
            "/items",
            post(|Json(input): Json<Input>| async move { input.amount.to_string() })
                .get(|Query(input): Query<Input>| async move { input.amount.to_string() }),
        )
        .route(
            "/items/{id}",
            get(|Path(id): Path<Uuid>| async move { id.to_string() }),
        )
        .route(
            "/refused",
            get(|| async {
                (
                    StatusCode::CONFLICT,
                    [(CONTENT_TYPE, "application/json")],
                    r#"{"message":"Code taken"}"#,
                )
            }),
        )
        .layer(body_limit_layer(64))
        .layer(map_response(envelope_rejection))
}

async fn send(
    method: &str,
    uri: &str,
    body: &str,
) -> Result<(StatusCode, String), Box<dyn std::error::Error>> {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))?;
    let response = app().oneshot(request).await?;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await?;
    Ok((status, String::from_utf8(bytes.to_vec())?))
}

async fn assert_enveloped(
    method: &str,
    uri: &str,
    body: &str,
    status: StatusCode,
    code: &str,
) -> TestResult {
    let (got, text) = send(method, uri, body).await?;
    assert_eq!(got, status, "{uri} {text}");
    let json: serde_json::Value = serde_json::from_str(&text)?;
    assert_eq!(json["statusCode"], status.as_u16());
    assert_eq!(json["code"], code);
    assert!(!text.contains("secret"), "{text}");
    Ok(())
}

#[tokio::test]
async fn framework_rejections_become_coded_envelopes() -> TestResult {
    assert_enveloped(
        "POST",
        "/items",
        "{secret",
        StatusCode::BAD_REQUEST,
        "INVALID_REQUEST",
    )
    .await?;
    assert_enveloped(
        "POST",
        "/items",
        r#"{"amount":"secret"}"#,
        StatusCode::UNPROCESSABLE_ENTITY,
        "INVALID_BODY",
    )
    .await?;
    assert_enveloped(
        "GET",
        "/items/secret",
        "",
        StatusCode::BAD_REQUEST,
        "INVALID_REQUEST",
    )
    .await?;
    assert_enveloped(
        "GET",
        "/items?amount=secret",
        "",
        StatusCode::BAD_REQUEST,
        "INVALID_REQUEST",
    )
    .await?;
    assert_enveloped(
        "POST",
        "/items",
        &"secret".repeat(20),
        StatusCode::PAYLOAD_TOO_LARGE,
        "PAYLOAD_TOO_LARGE",
    )
    .await
}

#[tokio::test]
async fn answers_of_the_service_stay_as_they_are() -> TestResult {
    assert_eq!(
        send("GET", "/refused", "").await?,
        (
            StatusCode::CONFLICT,
            r#"{"message":"Code taken"}"#.to_owned()
        )
    );
    assert_eq!(
        send("GET", "/items?amount=5", "").await?,
        (StatusCode::OK, "5".to_owned())
    );
    let request = Request::builder()
        .method("DELETE")
        .uri("/items")
        .body(Body::empty())?;
    let response = app().oneshot(request).await?;
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert!(response.headers().contains_key(ALLOW));
    Ok(())
}
