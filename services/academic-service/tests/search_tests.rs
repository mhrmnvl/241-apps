mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult};
use serde_json::json;
use sqlx::PgPool;

#[sqlx::test(migrations = "./migrations")]
async fn search_matches_wildcard_characters_literally(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool);
    app.identity
        .grant("edu", &["educations.read", "educations.create"])
        .await;
    for name in ["Paket_A", "Paket-B", "50% Beasiswa", "500 Beasiswa"] {
        let body = json!({ "name": name });
        let (st, _) = app
            .bearer(Method::POST, "/educations", "edu", Some(body))
            .await?;
        assert_eq!(st, StatusCode::CREATED);
    }
    for (query, expected) in [("_", "Paket_A"), ("50%25", "50% Beasiswa")] {
        let uri = format!("/educations?search={query}");
        let (st, body) = app.bearer(Method::GET, &uri, "edu", None).await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["meta"]["total"], 1, "{query}");
        assert_eq!(body["data"][0]["name"], expected);
    }
    Ok(())
}
