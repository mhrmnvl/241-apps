use sha2::{Digest, Sha256};

const COUNT_ITERATIONS: usize = 300_000;

pub(crate) struct MulberryRng {
    state: u32,
}

impl MulberryRng {
    pub(crate) fn from_seed(seed: &str) -> Self {
        let digest = Sha256::digest(seed.as_bytes());
        let state = u32::from_le_bytes([digest[0], digest[1], digest[2], digest[3]]);
        Self { state }
    }

    pub(crate) fn next_f64(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let mut value = self.state;
        value = (value ^ (value >> 15)).wrapping_mul(value | 1);
        value ^= value.wrapping_add((value ^ (value >> 7)).wrapping_mul(value | 0x3d));
        f64::from(value ^ (value >> 14)) / 4_294_967_296.0
    }

    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "matches JavaScript Math.floor(next() * bound) bounded by bound - 1"
    )]
    pub(crate) fn next_index(&mut self, bound: usize) -> usize {
        if bound <= 1 {
            return 0;
        }
        ((self.next_f64() * bound as f64).floor() as usize).min(bound - 1)
    }
}

fn distinct_pair(n: usize, rng: &mut MulberryRng) -> (usize, usize) {
    let a = rng.next_index(n);
    let mut b = rng.next_index(n - 1);
    if b >= a {
        b += 1;
    }
    (a, b)
}

#[expect(
    clippy::cast_precision_loss,
    reason = "bounded classroom and room student counts"
)]
fn build_ideal(matrices: &[Vec<Vec<usize>>], classes: usize, rooms: usize) -> Vec<Vec<f64>> {
    let placed: Vec<usize> = (0..classes)
        .map(|c| matrices.iter().map(|m| m[c].iter().sum::<usize>()).sum())
        .collect();
    let occupied: Vec<usize> = (0..rooms)
        .map(|r| {
            matrices
                .iter()
                .map(|m| m.iter().map(|row| row[r]).sum::<usize>())
                .sum()
        })
        .collect();
    let total: usize = placed.iter().sum();
    (0..classes)
        .map(|c| {
            (0..rooms)
                .map(|r| {
                    if total == 0 {
                        0.0
                    } else {
                        (placed[c] as f64 * occupied[r] as f64) / total as f64
                    }
                })
                .collect()
        })
        .collect()
}

#[expect(
    clippy::cast_precision_loss,
    reason = "bounded counts converted to f64 for squared error cost"
)]
fn matrix_cost(matrices: &[Vec<Vec<usize>>], ideal: &[Vec<f64>]) -> f64 {
    ideal
        .iter()
        .enumerate()
        .flat_map(|(c, row)| {
            row.iter().enumerate().map(move |(r, &target)| {
                let combined: usize = matrices.iter().map(|m| m[c][r]).sum();
                let diff = combined as f64 - target;
                diff * diff
            })
        })
        .sum()
}

#[expect(
    clippy::cast_precision_loss,
    reason = "simulated annealing cooling schedule over fixed iteration count"
)]
fn annealing_step(
    matrices: &mut [Vec<Vec<usize>>],
    ideal: &[Vec<f64>],
    rng: &mut MulberryRng,
    current: &mut f64,
    it: usize,
) -> bool {
    let classes = matrices[0].len();
    let rooms = matrices[0][0].len();
    let g = rng.next_index(matrices.len());
    let (a, b) = distinct_pair(classes, rng);
    let (r1, r2) = distinct_pair(rooms, rng);
    if matrices[g][a][r1] < 1 || matrices[g][b][r2] < 1 {
        return false;
    }
    matrices[g][a][r1] -= 1;
    matrices[g][a][r2] += 1;
    matrices[g][b][r2] -= 1;
    matrices[g][b][r1] += 1;
    let candidate = matrix_cost(matrices, ideal);
    let temperature = (0.5 * (1.0 - it as f64 / COUNT_ITERATIONS as f64)).max(0.001);
    if candidate <= *current || rng.next_f64() < ((*current - candidate) / temperature).exp() {
        *current = candidate;
        return true;
    }
    matrices[g][a][r1] += 1;
    matrices[g][a][r2] -= 1;
    matrices[g][b][r2] += 1;
    matrices[g][b][r1] -= 1;
    false
}

pub(crate) fn balance(mut matrices: Vec<Vec<Vec<usize>>>, seed: &str) -> Vec<Vec<Vec<usize>>> {
    let classes = matrices.first().map_or(0, Vec::len);
    let rooms = if classes > 0 { matrices[0][0].len() } else { 0 };
    if classes < 2 || rooms < 2 {
        return matrices;
    }
    let ideal = build_ideal(&matrices, classes, rooms);
    let mut rng = MulberryRng::from_seed(&format!("{seed}|counts"));
    let mut current = matrix_cost(&matrices, &ideal);
    let mut best = current;
    let mut best_matrices = matrices.clone();
    for it in 0..COUNT_ITERATIONS {
        if annealing_step(&mut matrices, &ideal, &mut rng, &mut current, it)
            && current < best - 1e-9
        {
            best = current;
            best_matrices.clone_from(&matrices);
        }
    }
    best_matrices
}
