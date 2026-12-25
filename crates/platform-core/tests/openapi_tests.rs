use platform_core::openapi::{document, emit_with};
use serde_json::{Value, json};
use utoipa::openapi::path::{HttpMethod, OperationBuilder, Parameter, PathItemBuilder};
use utoipa::openapi::request_body::RequestBody;
use utoipa::openapi::security::SecurityRequirement;
use utoipa::openapi::{InfoBuilder, OpenApi, OpenApiBuilder, PathItem, PathsBuilder, Response};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn doc() -> OpenApi {
    let own = OpenApiBuilder::new().info(InfoBuilder::new().title("t").build());
    document(own.build(), "1.2.3")
}

#[test]
fn every_document_has_the_same_shared_parts() -> TestResult {
    let doc = serde_json::to_value(doc())?;
    assert_eq!(doc.pointer("/info/version"), Some(&json!("1.2.3")));
    assert_eq!(
        doc.pointer("/security"),
        Some(&json!([{ "bearerAuth": [] }]))
    );
    let health = doc.pointer("/paths/~1health/get").ok_or("no /health")?;
    assert_eq!(
        health.pointer("/operationId"),
        Some(&json!("handle_health"))
    );
    assert_eq!(health.pointer("/security"), Some(&json!([{}])));
    let schemes = doc.pointer("/components/securitySchemes");
    let names = |value: Option<&Value>| -> Vec<String> {
        let object = value.and_then(Value::as_object);
        object.map_or_else(Vec::new, |map| map.keys().cloned().collect())
    };
    assert_eq!(names(schemes), ["bearerAuth", "provisioningToken"]);
    assert_eq!(
        names(doc.pointer("/components/schemas")),
        [
            "ErrorEnvelope",
            "HealthInfo",
            "HealthResponse",
            "HealthStatusDetail",
            "PaginationMeta",
            "SortOrder"
        ]
    );
    Ok(())
}

#[test]
fn an_endpoint_answers_the_refusals_its_callers_can_get() -> TestResult {
    fn requirement(name: &str) -> SecurityRequirement {
        SecurityRequirement::new(name, Vec::<String>::new())
    }
    let endpoint = |callers: Option<Vec<SecurityRequirement>>| {
        let operation = OperationBuilder::new().securities(callers).build();
        PathItem::new(HttpMethod::Post, operation)
    };
    let token = requirement("provisioningToken");
    let paths = PathsBuilder::new()
        .path("/person", endpoint(None))
        .path("/service", endpoint(Some(vec![token.clone()])))
        .path(
            "/either",
            endpoint(Some(vec![requirement("bearerAuth"), token])),
        )
        .path(
            "/public",
            endpoint(Some(vec![SecurityRequirement::default()])),
        );
    let own = OpenApiBuilder::new().paths(paths.build()).build();
    let doc = serde_json::to_value(document(own, "1"))?;
    let refusals = |path: &str| doc.pointer(&format!("/paths/~1{path}/post/responses"));
    let unauthorized = json!({ "$ref": "#/components/responses/Unauthorized" });
    let forbidden = json!({ "$ref": "#/components/responses/Forbidden" });
    let person = json!({ "401": unauthorized, "403": forbidden });
    assert_eq!(refusals("person"), Some(&person));
    assert_eq!(refusals("either"), Some(&person));
    assert_eq!(refusals("service"), Some(&json!({ "401": unauthorized })));
    assert_eq!(refusals("public"), Some(&json!({})));
    assert_eq!(
        doc.pointer("/components/responses/Forbidden/content/application~1json/schema"),
        Some(&json!({ "$ref": "#/components/schemas/ErrorEnvelope" }))
    );
    Ok(())
}

#[test]
fn an_endpoint_with_input_answers_that_the_input_is_wrong() -> TestResult {
    let own = Response::new("Google is not configured");
    let post = OperationBuilder::new()
        .request_body(Some(RequestBody::new()))
        .response("404", Response::new(""))
        .response("503", own);
    let get = OperationBuilder::new().parameter(Parameter::new("page"));
    let item = PathItemBuilder::new()
        .operation(HttpMethod::Post, post.build())
        .operation(HttpMethod::Get, get.build());
    let paths = PathsBuilder::new().path("/x", item.build()).build();
    let doc = document(OpenApiBuilder::new().paths(paths).build(), "1");
    let doc = serde_json::to_value(doc)?;
    let answers = |method: &str| {
        let found = doc.pointer(&format!("/paths/~1x/{method}/responses"));
        found
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default()
    };
    let statuses = |method: &str| answers(method).keys().cloned().collect::<Vec<_>>();
    assert_eq!(statuses("get"), ["400", "401", "403"]);
    assert_eq!(
        statuses("post"),
        ["400", "401", "403", "404", "413", "422", "503"]
    );
    let post = answers("post");
    let shared = json!({ "$ref": "#/components/responses/NotFound" });
    assert_eq!(post.get("404"), Some(&shared));
    let schema = json!({ "schema": { "$ref": "#/components/schemas/ErrorEnvelope" } });
    let described = json!({
        "description": "Google is not configured",
        "content": { "application/json": schema }
    });
    assert_eq!(post.get("503"), Some(&described));
    Ok(())
}

#[test]
fn check_fails_on_a_one_character_difference() -> TestResult {
    let path = std::env::temp_dir().join(format!("contract-{}.json", std::process::id()));
    let write = [
        "emit".to_owned(),
        "--write".to_owned(),
        path.display().to_string(),
    ];
    let check = ["emit".to_owned(), "--check".to_owned()];
    emit_with(&write, doc(), &path)?;
    emit_with(&check, doc(), &path)?;
    let written = std::fs::read_to_string(&path)?;
    assert!(written.contains("handle_health"));
    std::fs::write(&path, written.replacen('t', "u", 1))?;
    assert!(emit_with(&check, doc(), &path).is_err());
    std::fs::remove_file(path)?;
    Ok(())
}

#[test]
fn check_compares_the_path_given_after_the_flag() -> TestResult {
    let dir = std::env::temp_dir().join(format!("contract-check-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let contract = dir.join("contract.json");
    let stale = dir.join("stale.json");
    let write = ["emit".to_owned(), "--write".to_owned()];
    emit_with(&write, doc(), &contract)?;
    std::fs::write(&stale, "{}")?;
    let check = |path: &std::path::Path| {
        let args = [
            "emit".to_owned(),
            "--check".to_owned(),
            path.display().to_string(),
        ];
        emit_with(&args, doc(), &contract)
    };
    assert!(check(&stale).is_err_and(|err| err.to_string().contains("stale.json")));
    check(&contract)?;
    std::fs::remove_dir_all(dir)?;
    Ok(())
}
