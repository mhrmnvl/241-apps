use std::time::Duration;

use platform_core::error::AppError;
use platform_core::pagination::PaginationParams;
use platform_core::service_client::ServiceClient;
use serde_json::json;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn params(page: Option<i64>, limit: Option<i64>) -> PaginationParams {
    PaginationParams { page, limit }
}

#[test]
fn a_page_outside_the_limit_is_refused_and_never_cut() -> TestResult {
    let page = params(None, None).validated()?;
    assert_eq!((page.page, page.limit, page.offset), (1, 20, 0));
    let page = params(Some(3), Some(100)).validated()?;
    assert_eq!((page.page, page.limit, page.offset), (3, 100, 200));
    for (page, limit) in [
        (Some(0), None),
        (Some(-1), Some(10)),
        (None, Some(0)),
        (None, Some(101)),
    ] {
        let refused = params(page, limit).validated();
        assert!(
            matches!(&refused, Err(AppError::BadRequest(refusal)) if refusal.code == "INVALID_PAGINATION"),
            "{page:?} {limit:?}"
        );
    }
    Ok(())
}

#[test]
fn a_slice_holds_one_page_and_the_whole_total() -> TestResult {
    for (page, expected) in [
        (1, vec![0, 1]),
        (3, vec![4]),
        (4, vec![]),
        (i64::MAX, vec![]),
    ] {
        let page = params(Some(page), Some(2)).validated()?;
        assert_eq!(page.slice((0..5).collect()), (expected, 5));
    }
    Ok(())
}

#[tokio::test]
async fn a_service_follows_every_page_or_fails() -> TestResult {
    let server = MockServer::start().await;
    for (page, status, rows) in [(1, 200, 0..100), (2, 200, 100..200), (3, 200, 200..230)] {
        let rows: Vec<i32> = rows.collect();
        let body = json!({ "data": rows, "meta": { "total": 230, "page": page, "limit": 100 } });
        Mock::given(method("GET"))
            .and(path("/rows"))
            .and(query_param("kind", "a b"))
            .and(query_param("page", page.to_string()))
            .and(query_param("limit", "100"))
            .respond_with(ResponseTemplate::new(status).set_body_json(body))
            .expect(1)
            .mount(&server)
            .await;
    }
    let client = ServiceClient::new(
        ServiceClient::build_http_client()?,
        "token".to_owned(),
        Duration::from_secs(2),
    );
    let rows: Vec<i32> = client.get_all(&server.uri(), "/rows?kind=a%20b").await?;
    assert_eq!(rows, (0..230).collect::<Vec<_>>());
    let missing: Result<Vec<i32>, _> = client.get_all(&server.uri(), "/other").await;
    assert!(matches!(missing, Err(AppError::ServiceUnavailable(_))));
    Ok(())
}
