use std::sync::Mutex;

use platform_core::error::AppError;
use service_clients::academic::SemesterContext;
use service_clients::{MAX_BATCH_IDS, fetch_in_batches};
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

async fn sent_batches(ids: &[usize]) -> Result<(Vec<usize>, Vec<usize>), AppError> {
    let sizes = Mutex::new(Vec::new());
    let rows = fetch_in_batches(ids, MAX_BATCH_IDS, |chunk| {
        if let Ok(mut sizes) = sizes.lock() {
            sizes.push(chunk.len());
        }
        async move { Ok(chunk) }
    })
    .await?;
    let sizes = sizes.into_inner().unwrap_or_default();
    Ok((sizes, rows))
}

#[tokio::test]
async fn ids_are_split_into_full_batches() -> TestResult {
    for (count, expected) in [(0, vec![]), (500, vec![500]), (501, vec![500, 1])] {
        let ids: Vec<usize> = (0..count).collect();
        let (sizes, rows) = sent_batches(&ids).await?;
        assert_eq!(sizes, expected, "{count} ids");
        assert_eq!(rows, ids);
    }
    Ok(())
}

#[tokio::test]
async fn a_repeated_id_is_sent_once() -> TestResult {
    let (sizes, rows) = sent_batches(&[7, 3, 7, 3, 9]).await?;
    assert_eq!(sizes, [3]);
    assert_eq!(rows, [7, 3, 9]);
    Ok(())
}

#[tokio::test]
async fn a_failed_batch_stops_the_rest() {
    let calls = Mutex::new(0);
    let ids: Vec<usize> = (0..1_200).collect();
    let found: Result<Vec<usize>, AppError> = fetch_in_batches(&ids, MAX_BATCH_IDS, |_| {
        if let Ok(mut calls) = calls.lock() {
            *calls += 1;
        }
        async { Err(AppError::service_unavailable("UPSTREAM_FAILED")) }
    })
    .await;
    assert!(matches!(found, Err(AppError::ServiceUnavailable(_))));
    assert_eq!(calls.into_inner().unwrap_or_default(), 1);
}

#[test]
fn a_semester_type_has_one_name() -> Result<(), serde_json::Error> {
    for (stored, label, even) in [
        ("ODD", "Ganjil", false),
        ("odd", "Ganjil", false),
        ("Ganjil", "Ganjil", false),
        ("EVEN", "Genap", true),
        ("Genap", "Genap", true),
        ("Pendek", "Pendek", false),
    ] {
        let semester: SemesterContext = serde_json::from_value(serde_json::json!({
            "id": Uuid::nil(),
            "academicYearId": Uuid::nil(),
            "academicYearName": "2026/2027",
            "typeName": stored,
        }))?;
        assert_eq!(semester.display_name(), format!("{label} 2026/2027"));
        assert_eq!(semester.is_even(), even, "{stored}");
    }
    Ok(())
}
