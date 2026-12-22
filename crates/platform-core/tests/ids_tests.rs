use platform_core::ids::dedup_uuids;
use uuid::Uuid;

#[test]
fn keeps_first_seen_order() {
    let (a, b) = (Uuid::from_u128(2), Uuid::from_u128(1));
    assert_eq!(dedup_uuids([a, b, a, b]), vec![a, b]);
}
