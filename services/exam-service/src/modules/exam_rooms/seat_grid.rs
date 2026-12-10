use std::collections::HashMap;

use uuid::Uuid;

use super::seat_layout::{SeatLayout, SeatSide, desk_of, position_of};
use super::seat_types::{PlanStudent, SeatRules};

const NEIGHBOURS: [(isize, isize, bool); 4] =
    [(0, 1, true), (1, 0, true), (1, 1, false), (1, -1, false)];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SeatGroup {
    Female,
    Male,
    All,
}

pub(crate) struct Pair {
    pub(crate) a: usize,
    pub(crate) b: usize,
    pub(crate) orthogonal: bool,
}

pub(crate) struct Grid {
    pub(crate) pairs: Vec<Pair>,
    pub(crate) neighbours: Vec<Vec<usize>>,
    pub(crate) adj: Vec<Vec<(usize, bool)>>,
}

pub(crate) fn grid_of(capacity: usize, layout: SeatLayout) -> Grid {
    let mut pairs = Vec::new();
    let mut neighbours = vec![Vec::new(); capacity];
    let mut adj = vec![Vec::new(); capacity];
    for desk in 1..=capacity {
        let Some(pos) = position_of(desk, layout) else {
            continue;
        };
        for (dr, dl, orthogonal) in NEIGHBOURS {
            let Some(nr) = pos.row.checked_add_signed(dr) else {
                continue;
            };
            let Some(nl) = pos.lane.checked_add_signed(dl) else {
                continue;
            };
            let Some(other) = desk_of(nr, nl, layout) else {
                continue;
            };
            let a = desk - 1;
            let b = other - 1;
            pairs.push(Pair { a, b, orthogonal });
            neighbours[a].push(b);
            neighbours[b].push(a);
            adj[a].push((b, orthogonal));
            adj[b].push((a, orthogonal));
        }
    }
    Grid {
        pairs,
        neighbours,
        adj,
    }
}

pub(crate) fn zones_of(
    capacity: usize,
    layout: SeatLayout,
    groups: &[SeatGroup],
    pools: &HashMap<SeatGroup, Vec<PlanStudent>>,
) -> Vec<Option<SeatGroup>> {
    let mut zones = vec![None; capacity];
    for &group in groups {
        let Some(list) = pools.get(&group) else {
            continue;
        };
        let side = match group {
            SeatGroup::Female => Some(SeatSide::Left),
            SeatGroup::Male => Some(SeatSide::Right),
            SeatGroup::All => None,
        };
        let mut desks: Vec<usize> = (1..=capacity)
            .filter(|&d| side.is_none() || position_of(d, layout).map(|p| p.side) == side)
            .collect();
        if side.is_some() {
            desks.sort_by_key(|&d| position_of(d, layout).map_or((0, 0), |p| (p.row, p.lane)));
        }
        for (k, _) in list.iter().enumerate() {
            if let Some(&desk) = desks.get(k) {
                zones[desk - 1] = Some(group);
            }
        }
    }
    zones
}

fn best_candidate(pool: &[PlanStudent], avoid: &[&PlanStudent], rules: &SeatRules) -> usize {
    let mut sizes: HashMap<Uuid, usize> = HashMap::new();
    for student in pool {
        *sizes.entry(student.classroom_id).or_insert(0) += 1;
    }
    let mut best = 0;
    let mut best_score = (0_u8, 0_u8, 0_usize);
    for (k, student) in pool.iter().enumerate() {
        let grade_ok = u8::from(
            !(rules.spread_grades && avoid.iter().any(|a| a.grade_level == student.grade_level)),
        );
        let class_ok = u8::from(
            !(rules.spread_classrooms
                && avoid.iter().any(|a| a.classroom_id == student.classroom_id)),
        );
        let score = (
            grade_ok,
            class_ok,
            sizes.get(&student.classroom_id).copied().unwrap_or(0),
        );
        if k == 0 || score > best_score {
            best = k;
            best_score = score;
        }
    }
    best
}

pub(crate) fn greedy_fill(
    zones: &[Option<SeatGroup>],
    pools: &HashMap<SeatGroup, Vec<PlanStudent>>,
    neighbours: &[Vec<usize>],
    rules: &SeatRules,
) -> Vec<Option<PlanStudent>> {
    let mut remaining = pools.clone();
    let mut cells: Vec<Option<PlanStudent>> = Vec::with_capacity(zones.len());
    for (i, &zone) in zones.iter().enumerate() {
        let Some(group) = zone else {
            cells.push(None);
            continue;
        };
        let avoid: Vec<&PlanStudent> = neighbours[i]
            .iter()
            .copied()
            .filter(|&j| j < i)
            .filter_map(|j| cells[j].as_ref())
            .collect();
        let picked = remaining
            .get_mut(&group)
            .filter(|list| !list.is_empty())
            .map(|list| {
                let idx = best_candidate(list, &avoid, rules);
                list.remove(idx)
            });
        cells.push(picked);
    }
    cells
}

pub(crate) fn count_adjacency(cells: &[Option<PlanStudent>], pairs: &[Pair]) -> (usize, usize) {
    let mut same_grade = 0;
    let mut same_classroom = 0;
    for pair in pairs {
        if !pair.orthogonal {
            continue;
        }
        let (Some(a), Some(b)) = (&cells[pair.a], &cells[pair.b]) else {
            continue;
        };
        if a.grade_level == b.grade_level {
            same_grade += 1;
        }
        if a.classroom_id == b.classroom_id {
            same_classroom += 1;
        }
    }
    (same_grade, same_classroom)
}
