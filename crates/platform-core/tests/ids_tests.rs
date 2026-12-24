use axum::http::StatusCode;
use platform_core::ids::{MAX_BATCH_IDS, check_batch, dedup_uuids, unique_batch};
use uuid::Uuid;

#[test]
fn keeps_first_seen_order() {
    let (a, b) = (Uuid::from_u128(2), Uuid::from_u128(1));
    assert_eq!(dedup_uuids([a, b, a, b]), vec![a, b]);
}

#[test]
fn a_batch_holds_five_hundred_ids_at_most() {
    assert_eq!(MAX_BATCH_IDS, 500);
    assert!(check_batch(0).is_ok());
    assert!(check_batch(500).is_ok());
    let refused = check_batch(501).err();
    assert_eq!(
        refused.map(|err| err.status_code()),
        Some(StatusCode::BAD_REQUEST)
    );
}

#[test]
fn a_unique_batch_counts_repeated_ids_against_the_limit() {
    let (a, b) = (Uuid::from_u128(2), Uuid::from_u128(1));
    assert!(unique_batch(&[a, b, a]).is_ok_and(|ids| ids == [a, b]));
    assert!(unique_batch(&vec![a; 501]).is_err());
}
