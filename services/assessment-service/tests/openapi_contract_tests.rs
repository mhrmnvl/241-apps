use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use assessment_service::openapi::build_openapi_document;
use serde_json::{Map, Value};
use utoipa::openapi::PathItem;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const REQUIRED_OPERATIONS: [(&str, &str, &str); 20] = [
    (
        "/empty-teaching-assignments",
        "get",
        "handle_list_empty_assignments",
    ),
    (
        "/empty-teaching-assignments/{id}",
        "delete",
        "handle_delete_empty_assignment",
    ),
    ("/report-cards/averages", "post", "handle_averages"),
    ("/exam-scores", "post", "handle_receive_exam_score"),
    (
        "/report-card-formats/classrooms/{classroomId}/enrollments/{enrollmentId}/data",
        "get",
        "handle_enrollment_data",
    ),
    (
        "/final-scores/classrooms/{classroomId}/subjects/{subjectId}",
        "get",
        "handle_for_subject",
    ),
    ("/health", "get", "handle_health"),
    ("/dashboards/me", "get", "handle_my_dashboard"),
    (
        "/dashboards/institution",
        "get",
        "handle_institution_dashboard",
    ),
    ("/assessment-items/rdm/fill", "post", "handle_fill"),
    (
        "/assessment-items/rdm/account",
        "get",
        "handle_get_rdm_account",
    ),
    (
        "/assessment-items/rdm/account",
        "put",
        "handle_save_rdm_account",
    ),
    (
        "/assessment-items/rdm/push-status",
        "get",
        "handle_list_rdm_push_status",
    ),
    (
        "/assessment-items/rdm/push-all",
        "post",
        "handle_push_rdm_all",
    ),
    (
        "/assessment-items/rdm/push/{teachingAssignmentId}",
        "post",
        "handle_push_rdm",
    ),
    (
        "/student-report-cards/me/learning-summary",
        "get",
        "handle_my_learning_summary",
    ),
    (
        "/cocurricular-scores/activities/{id}/submit",
        "post",
        "handle_submit_activity",
    ),
    (
        "/cocurricular-scores/classrooms/{classroomId}/submit",
        "post",
        "handle_submit_classroom",
    ),
    (
        "/homeroom/classrooms/{classroomId}/lock",
        "post",
        "handle_lock",
    ),
    (
        "/homeroom/classrooms/{classroomId}/unlock",
        "post",
        "handle_unlock",
    ),
];

fn path_operations(item: &PathItem) -> Vec<&utoipa::openapi::path::Operation> {
    [
        item.get.as_ref(),
        item.post.as_ref(),
        item.put.as_ref(),
        item.patch.as_ref(),
        item.delete.as_ref(),
        item.options.as_ref(),
        item.head.as_ref(),
        item.trace.as_ref(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn canonicalize(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<String, Value> =
                map.into_iter().map(|(k, v)| (k, canonicalize(v))).collect();
            let mut out = Map::new();
            for (k, v) in sorted {
                out.insert(k, v);
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(canonicalize).collect()),
        other => other,
    }
}

fn render_canonical_openapi() -> Result<String, Box<dyn std::error::Error>> {
    let doc = build_openapi_document();
    let value = canonicalize(serde_json::to_value(&doc)?);
    Ok(format!("{}\n", serde_json::to_string_pretty(&value)?))
}

fn assert_required_and_forbidden_paths(paths: &Map<String, Value>) -> TestResult {
    for (route_path, verb, operation_id) in REQUIRED_OPERATIONS {
        let item = paths
            .get(route_path)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("missing OpenAPI path {route_path}"))?;
        let operation = item
            .get(verb)
            .and_then(Value::as_object)
            .ok_or_else(|| format!("missing method {verb} on OpenAPI path {route_path}"))?;
        let actual = operation.get("operationId").and_then(Value::as_str);
        assert_eq!(
            actual,
            Some(operation_id),
            "unexpected operationId on {verb} {route_path}"
        );
    }

    for route_path in paths.keys() {
        assert!(
            !route_path.contains("/pdf"),
            "forbidden PDF path present in OpenAPI: {route_path}"
        );
    }
    assert!(
        !paths.contains_key("/student-report-cards/{id}/export"),
        "forbidden legacy export path present in OpenAPI"
    );
    Ok(())
}

#[test]
fn openapi_document_describes_the_assessment_operations_and_valid_schema() -> TestResult {
    let doc = build_openapi_document();
    assert_eq!(doc.info.title, "241 Assessment Service API");
    assert_eq!(doc.info.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(doc.paths.paths.len(), 79);

    let op_count: usize = doc
        .paths
        .paths
        .values()
        .map(|item| path_operations(item).len())
        .sum();
    assert_eq!(op_count, 95);

    let raw = canonicalize(serde_json::to_value(&doc)?);
    let paths = raw
        .get("paths")
        .and_then(Value::as_object)
        .ok_or("missing paths object in OpenAPI document")?;
    assert_required_and_forbidden_paths(paths)?;

    let second = render_canonical_openapi()?;
    assert_eq!(format!("{}\n", serde_json::to_string_pretty(&raw)?), second);
    Ok(())
}

#[test]
fn emitted_openapi_contract_matches_live_document() -> TestResult {
    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("contracts/assessment/openapi.json");
    assert!(
        contract_path.exists(),
        "missing emitted OpenAPI contract at {}",
        contract_path.display()
    );
    let actual = fs::read_to_string(&contract_path)?;
    let expected = render_canonical_openapi()?;
    assert_eq!(
        actual, expected,
        "contracts/assessment/openapi.json is stale"
    );
    Ok(())
}
