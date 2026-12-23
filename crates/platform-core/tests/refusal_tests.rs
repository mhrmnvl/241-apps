use axum::body::to_bytes;
use axum::response::IntoResponse;
use http::StatusCode;
use platform_core::error::{AppError, Refusal};
use platform_core::multipart::MultipartFailure;
use serde_json::{Value, json};

type TestResult = Result<(), Box<dyn std::error::Error>>;

async fn read(err: AppError) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let response = err.into_response();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX).await?;
    Ok((status, serde_json::from_slice(&bytes)?))
}

#[tokio::test]
async fn a_refusal_sends_its_code_a_message_in_words_and_its_values() -> TestResult {
    let err = AppError::conflict("CLASS_FULL")
        .with("name", "VII-A")
        .with("capacity", 32);
    let (status, body) = read(err).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(
        body,
        json!({
            "statusCode": 409,
            "code": "CLASS_FULL",
            "message": "Class full",
            "data": { "name": "VII-A", "capacity": 32 }
        })
    );
    Ok(())
}

#[tokio::test]
async fn a_refusal_without_values_sends_null_data() -> TestResult {
    let (_, body) = read(AppError::not_found("CLASS_NOT_FOUND")).await?;
    assert_eq!(body["message"], "Class not found");
    assert_eq!(body["data"], Value::Null);
    Ok(())
}

#[tokio::test]
async fn every_refusal_keeps_its_status_code_and_values() -> TestResult {
    let cases = [
        (AppError::bad_request("A"), 400),
        (AppError::unauthorized("A"), 401),
        (AppError::forbidden("A"), 403),
        (AppError::not_found("A"), 404),
        (AppError::conflict("A"), 409),
        (AppError::payload_too_large("A"), 413),
        (AppError::unprocessable("A"), 422),
        (AppError::too_many_requests("A"), 429),
        (AppError::service_unavailable("A"), 503),
    ];
    for (err, expected) in cases {
        let (status, body) = read(err.with("max", 5)).await?;
        assert_eq!(status.as_u16(), expected);
        assert_eq!(body["code"], "A");
        assert_eq!(body["data"], json!({ "max": 5 }));
    }
    Ok(())
}

#[tokio::test]
async fn an_internal_error_never_sends_its_detail_or_values() -> TestResult {
    let (status, body) = read(AppError::internal("secret").with("password", "secret")).await?;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body["message"], "Internal server error");
    assert_eq!(body["data"], Value::Null);
    assert!(!body.to_string().contains("secret"), "{body}");
    Ok(())
}

#[tokio::test]
async fn an_upload_failure_becomes_a_refusal() -> TestResult {
    let limit = 5 * 1024 * 1024;
    let cases = [
        (MultipartFailure::Missing, 400, "EMPTY_FILE", Value::Null),
        (
            MultipartFailure::Duplicate,
            400,
            "MULTIPLE_FILES",
            Value::Null,
        ),
        (
            MultipartFailure::TooLarge,
            413,
            "FILE_TOO_LARGE",
            json!({ "maxMb": 5 }),
        ),
        (
            MultipartFailure::Invalid("secret boundary".to_owned()),
            400,
            "INVALID_MULTIPART",
            Value::Null,
        ),
    ];
    for (failure, expected, code, data) in cases {
        let (status, body) = read(failure.into_error(limit)).await?;
        assert_eq!(status.as_u16(), expected);
        assert_eq!(body["code"], code);
        assert_eq!(body["data"], data);
        assert!(!body.to_string().contains("secret"), "{body}");
    }
    Ok(())
}

#[test]
fn contract_lets_the_values_of_a_refusal_have_any_type() -> Result<(), serde_json::Error> {
    let schema = serde_json::to_value(<Refusal as utoipa::PartialSchema>::schema())?;
    let values = &schema["properties"]["data"];
    assert_eq!(values["type"], "object");
    assert_eq!(values["additionalProperties"], json!({}));
    Ok(())
}
