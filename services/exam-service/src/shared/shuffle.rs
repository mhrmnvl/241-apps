use sha2::{Digest, Sha256};

fn next_unit(state: &mut u32) -> f64 {
    *state = state.wrapping_add(0x6d2b_79f5);
    let mut value = *state;
    value = (value ^ (value >> 15)).wrapping_mul(value | 1);
    value ^= value.wrapping_add((value ^ (value >> 7)).wrapping_mul(value | 0x3d));
    f64::from(value ^ (value >> 14)) / 4_294_967_296.0
}

#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "matches legacy JavaScript Mulberry32 Fisher-Yates Math.floor(next() * (index + 1))"
)]
pub(crate) fn seeded_shuffle<T: Clone>(items: &[T], seed: &str) -> Vec<T> {
    let mut result = items.to_vec();
    if result.len() <= 1 {
        return result;
    }
    let digest = Sha256::digest(seed.as_bytes());
    let mut state = u32::from_le_bytes([digest[0], digest[1], digest[2], digest[3]]);
    for index in (1..result.len()).rev() {
        let other = ((next_unit(&mut state) * (index + 1) as f64).floor() as usize).min(index);
        result.swap(index, other);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_legacy_node_mulberry32_vectors() {
        let twenty: Vec<usize> = (0..20).collect();
        assert_eq!(
            seeded_shuffle(&twenty, "seed-a"),
            vec![
                17, 15, 16, 9, 7, 2, 14, 3, 5, 4, 8, 0, 12, 19, 18, 1, 13, 10, 11, 6
            ]
        );

        let ten: Vec<usize> = (0..10).collect();
        assert_eq!(
            seeded_shuffle(&ten, "session-12345"),
            vec![7, 8, 5, 3, 9, 0, 1, 6, 4, 2]
        );
    }

    #[test]
    fn handles_empty_singleton_and_determinism() {
        assert_eq!(seeded_shuffle::<i32>(&[], "x"), Vec::<i32>::new());
        assert_eq!(seeded_shuffle(&["a"], "x"), vec!["a"]);
        let items: Vec<i32> = (0..15).collect();
        assert_eq!(seeded_shuffle(&items, "s1"), seeded_shuffle(&items, "s1"));
        assert_ne!(seeded_shuffle(&items, "s1"), seeded_shuffle(&items, "s2"));
    }
}
