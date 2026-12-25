use std::collections::HashMap;

use uuid::Uuid;

use super::seat_balance::MulberryRng;
use super::seat_grid::{Grid, Pair, SeatGroup};
use super::seat_types::{PlanStudent, SeatRules, by_name};
use platform_core::gender::UserGender;

const SWAP_ITERATIONS: usize = 30_000;
const SAME_GRADE_ORTHOGONAL: i32 = 10;
const SAME_GRADE_DIAGONAL: i32 = 3;
const SAME_CLASSROOM_ORTHOGONAL: i32 = 10;

fn pair_cost(
    a: Option<&PlanStudent>,
    b: Option<&PlanStudent>,
    orthogonal: bool,
    rules: &SeatRules,
) -> i32 {
    let (Some(a), Some(b)) = (a, b) else {
        return 0;
    };
    let mut cost = 0;
    if rules.spread_grades && a.grade_level == b.grade_level {
        cost += if orthogonal {
            SAME_GRADE_ORTHOGONAL
        } else {
            SAME_GRADE_DIAGONAL
        };
    }
    if rules.spread_classrooms && orthogonal && a.classroom_id == b.classroom_id {
        cost += SAME_CLASSROOM_ORTHOGONAL;
    }
    cost
}

fn incident_cost(
    cells: &[Option<PlanStudent>],
    adj: &[Vec<(usize, bool)>],
    slot: usize,
    skip: usize,
    candidate: Option<&PlanStudent>,
    rules: &SeatRules,
) -> i32 {
    adj[slot]
        .iter()
        .filter(|&&(other, _)| other != skip)
        .map(|&(other, orth)| pair_cost(candidate, cells[other].as_ref(), orth, rules))
        .sum()
}

fn full_cost(cells: &[Option<PlanStudent>], pairs: &[Pair], rules: &SeatRules) -> i32 {
    pairs
        .iter()
        .map(|p| {
            pair_cost(
                cells[p.a].as_ref(),
                cells[p.b].as_ref(),
                p.orthogonal,
                rules,
            )
        })
        .sum()
}

#[expect(
    clippy::cast_precision_loss,
    reason = "simulated annealing cooling schedule over fixed iteration count"
)]
fn swap_step(
    cells: &mut [Option<PlanStudent>],
    adj: &[Vec<(usize, bool)>],
    pair: (usize, usize),
    rules: &SeatRules,
    rng: &mut MulberryRng,
    current: &mut i32,
    it: usize,
) -> bool {
    let (i, j) = pair;
    let old_cost = incident_cost(cells, adj, i, j, cells[i].as_ref(), rules)
        + incident_cost(cells, adj, j, i, cells[j].as_ref(), rules);
    let new_cost = incident_cost(cells, adj, i, j, cells[j].as_ref(), rules)
        + incident_cost(cells, adj, j, i, cells[i].as_ref(), rules);
    let delta = new_cost - old_cost;
    let temperature = (6.0 * (1.0 - it as f64 / SWAP_ITERATIONS as f64)).max(0.05);
    if delta <= 0 || rng.next_f64() < (-f64::from(delta) / temperature).exp() {
        cells.swap(i, j);
        *current += delta;
        return true;
    }
    false
}

pub(crate) fn improve(
    mut cells: Vec<Option<PlanStudent>>,
    zones: &[Option<SeatGroup>],
    grid: &Grid,
    rules: &SeatRules,
    rng: &mut MulberryRng,
) -> Vec<Option<PlanStudent>> {
    let movable: Vec<usize> = zones
        .iter()
        .enumerate()
        .filter_map(|(i, z)| z.map(|_| i))
        .collect();
    if movable.len() < 2 {
        return cells;
    }
    let mut by_zone: HashMap<SeatGroup, Vec<usize>> = HashMap::new();
    for &i in &movable {
        if let Some(z) = zones[i] {
            by_zone.entry(z).or_default().push(i);
        }
    }
    let mut current = full_cost(&cells, &grid.pairs, rules);
    let mut best = current;
    let mut best_cells = cells.clone();

    for it in 0..SWAP_ITERATIONS {
        if best <= 0 {
            break;
        }
        let i = movable[rng.next_index(movable.len())];
        let Some(same_zone) = zones[i].and_then(|z| by_zone.get(&z)) else {
            continue;
        };
        let j = same_zone[rng.next_index(same_zone.len())];
        if i == j {
            continue;
        }
        if swap_step(&mut cells, &grid.adj, (i, j), rules, rng, &mut current, it) && current < best
        {
            best = current;
            best_cells.clone_from(&cells);
        }
    }
    best_cells
}

pub(crate) fn sort_within_classroom_gender(cells: &mut [Option<PlanStudent>]) {
    let mut groups: HashMap<(Uuid, Option<UserGender>), Vec<usize>> = HashMap::new();
    for (i, cell) in cells.iter().enumerate() {
        if let Some(student) = cell {
            groups
                .entry((student.classroom_id, student.gender))
                .or_default()
                .push(i);
        }
    }
    for indices in groups.values() {
        let mut sorted: Vec<PlanStudent> =
            indices.iter().filter_map(|&i| cells[i].take()).collect();
        sorted.sort_by(by_name);
        for (&i, student) in indices.iter().zip(sorted) {
            cells[i] = Some(student);
        }
    }
}
