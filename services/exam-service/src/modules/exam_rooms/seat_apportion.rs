use std::cmp::Ordering;

use super::seat_grid::SeatGroup;
use super::seat_layout::{SeatLayout, layout_of};
use super::seat_types::{PlanRoom, PlanStudent};
use platform_core::gender::UserGender;

pub(crate) fn fill_in_order(total: usize, caps: &[usize]) -> Vec<usize> {
    let mut left = total;
    caps.iter()
        .map(|&cap| {
            let take = cap.min(left);
            left -= take;
            take
        })
        .collect()
}

#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "largest-remainder apportionment over bounded student counts"
)]
pub(crate) fn apportion(total: usize, sizes: &[usize]) -> Vec<usize> {
    let sum: usize = sizes.iter().sum();
    if sum == 0 {
        return vec![0; sizes.len()];
    }
    let exact: Vec<f64> = sizes
        .iter()
        .map(|&size| (size as f64 * total as f64) / sum as f64)
        .collect();
    let mut result: Vec<usize> = exact.iter().map(|v| v.floor() as usize).collect();
    let left = total.saturating_sub(result.iter().sum());
    let mut order: Vec<usize> = (0..exact.len()).collect();
    order.sort_by(|&a, &b| {
        let ra = exact[a] - result[a] as f64;
        let rb = exact[b] - result[b] as f64;
        rb.partial_cmp(&ra)
            .unwrap_or(Ordering::Equal)
            .then_with(|| a.cmp(&b))
    });
    for idx in order.into_iter().take(left) {
        result[idx] += 1;
    }
    result
}

#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "marginal rounding over bounded room and classroom counts"
)]
pub(crate) fn round_to_marginals(
    ideal: &[Vec<f64>],
    rows: &[usize],
    cols: &[usize],
) -> Vec<Vec<usize>> {
    let mut base: Vec<Vec<usize>> = ideal
        .iter()
        .map(|row| row.iter().map(|v| v.floor() as usize).collect())
        .collect();
    let row_need: Vec<usize> = rows
        .iter()
        .enumerate()
        .map(|(i, &target)| target.saturating_sub(base[i].iter().sum()))
        .collect();
    let mut col_need: Vec<usize> = cols
        .iter()
        .enumerate()
        .map(|(j, &target)| target.saturating_sub(base.iter().map(|row| row[j]).sum()))
        .collect();
    for (i, row) in ideal.iter().enumerate() {
        let mut order: Vec<usize> = (0..row.len()).collect();
        order.sort_by(|&a, &b| {
            col_need[b]
                .cmp(&col_need[a])
                .then_with(|| {
                    let ra = row[a] - base[i][a] as f64;
                    let rb = row[b] - base[i][b] as f64;
                    rb.partial_cmp(&ra).unwrap_or(Ordering::Equal)
                })
                .then_with(|| a.cmp(&b))
        });
        for &j in order.iter().take(row_need[i]) {
            if col_need[j] > 0 {
                base[i][j] += 1;
                col_need[j] -= 1;
            }
        }
    }
    base
}

fn matches_group(student: &PlanStudent, group: SeatGroup) -> bool {
    match group {
        SeatGroup::All => true,
        SeatGroup::Female => student.gender == Some(UserGender::Female),
        SeatGroup::Male => student.gender == Some(UserGender::Male),
    }
}

const fn capacity_of(layout: SeatLayout, group: SeatGroup) -> usize {
    match group {
        SeatGroup::Female => layout.left,
        SeatGroup::Male => layout.right,
        SeatGroup::All => layout.left + layout.right,
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "ideal quota proportions over bounded student counts"
)]
pub(crate) fn build_group_plan(
    group: SeatGroup,
    queues: &[Vec<PlanStudent>],
    layouts: &[SeatLayout],
) -> (Vec<Vec<PlanStudent>>, Vec<Vec<usize>>) {
    let lists: Vec<Vec<PlanStudent>> = queues
        .iter()
        .map(|q| {
            q.iter()
                .filter(|s| matches_group(s, group))
                .cloned()
                .collect()
        })
        .collect();
    let sizes: Vec<usize> = lists.iter().map(Vec::len).collect();
    let caps: Vec<usize> = layouts.iter().map(|&l| capacity_of(l, group)).collect();
    let placed = sizes.iter().sum::<usize>().min(caps.iter().sum());
    let quota = fill_in_order(placed, &caps);
    let row_target = apportion(placed, &sizes);
    let ideal: Vec<Vec<f64>> = row_target
        .iter()
        .map(|&target| {
            quota
                .iter()
                .map(|&seats| {
                    if placed == 0 {
                        0.0
                    } else {
                        (target as f64 * seats as f64) / placed as f64
                    }
                })
                .collect()
        })
        .collect();
    (lists, round_to_marginals(&ideal, &row_target, &quota))
}

pub(crate) fn compact_layouts(
    rooms: &[PlanRoom],
    groups: &[SeatGroup],
    balanced: &[Vec<Vec<usize>>],
    has_unknown_gender: bool,
    lanes: usize,
    layouts: &mut [SeatLayout],
) {
    if has_unknown_gender {
        return;
    }
    for (r, room) in rooms.iter().enumerate() {
        let group_counts: Vec<usize> = (0..groups.len())
            .map(|g| balanced[g].iter().map(|row| row[r]).sum())
            .collect();
        let total: usize = group_counts.iter().sum();
        if total == 0 || total >= room.capacity {
            continue;
        }
        let compact = layout_of(total, lanes);
        let fits = groups
            .iter()
            .enumerate()
            .all(|(g, &grp)| grp == SeatGroup::All || group_counts[g] <= capacity_of(compact, grp));
        if fits {
            layouts[r] = compact;
        }
    }
}

pub(crate) fn slice_room_pools(
    group_lists: &[Vec<Vec<PlanStudent>>],
    balanced: &[Vec<Vec<usize>>],
    num_rooms: usize,
) -> Vec<Vec<Vec<PlanStudent>>> {
    group_lists
        .iter()
        .enumerate()
        .map(|(g, lists)| {
            let mut offsets = vec![0_usize; lists.len()];
            (0..num_rooms)
                .map(|r| {
                    let mut pool = Vec::new();
                    for (c, list) in lists.iter().enumerate() {
                        let end = offsets[c] + balanced[g][c][r];
                        pool.extend_from_slice(&list[offsets[c]..end]);
                        offsets[c] = end;
                    }
                    pool
                })
                .collect()
        })
        .collect()
}
