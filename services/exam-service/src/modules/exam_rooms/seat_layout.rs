use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SeatSide {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SeatLayout {
    pub lanes: usize,
    pub rows: usize,
    pub left: usize,
    pub right: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeatPosition {
    pub side: SeatSide,
    pub row: usize,
    pub lane: usize,
}

const fn row_width(lanes: usize) -> usize {
    2 * lanes
}

const fn row_of(desk: usize, lanes: usize) -> usize {
    (desk - 1) / row_width(lanes) + 1
}

fn lane_of(desk: usize, lanes: usize, capacity: usize) -> usize {
    let row = row_of(desk, lanes);
    let width = row_width(lanes);
    let base = (row - 1) * width;
    if row % 2 == 1 {
        desk - base
    } else {
        (row * width).min(capacity) - desk + 1
    }
}

pub fn layout_of(capacity: usize, lanes: usize) -> SeatLayout {
    if lanes == 0 || capacity == 0 {
        return SeatLayout {
            lanes,
            rows: 0,
            left: 0,
            right: 0,
        };
    }
    let rows = capacity.div_ceil(row_width(lanes));
    let left = (1..=capacity)
        .filter(|&desk| lane_of(desk, lanes, capacity) <= lanes)
        .count();
    SeatLayout {
        lanes,
        rows,
        left,
        right: capacity - left,
    }
}

pub fn position_of(desk: usize, layout: SeatLayout) -> Option<SeatPosition> {
    let capacity = layout.left + layout.right;
    if layout.lanes == 0 || desk == 0 || desk > capacity {
        return None;
    }
    let lane = lane_of(desk, layout.lanes, capacity);
    let side = if lane <= layout.lanes {
        SeatSide::Left
    } else {
        SeatSide::Right
    };
    Some(SeatPosition {
        side,
        row: row_of(desk, layout.lanes),
        lane,
    })
}

pub fn desk_of(row: usize, lane: usize, layout: SeatLayout) -> Option<usize> {
    let width = row_width(layout.lanes);
    let capacity = layout.left + layout.right;
    if row == 0 || row > layout.rows || lane == 0 || lane > width {
        return None;
    }
    let base = (row - 1) * width;
    let row_end = (row * width).min(capacity);
    let desk = if row % 2 == 1 {
        base + lane
    } else {
        (row_end + 1).checked_sub(lane)?
    };
    (desk > base && desk <= row_end).then_some(desk)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_of_computes_rows_and_left_right_splits() {
        assert_eq!(
            layout_of(32, 4),
            SeatLayout {
                lanes: 4,
                rows: 4,
                left: 16,
                right: 16
            }
        );
        assert_eq!(
            layout_of(28, 4),
            SeatLayout {
                lanes: 4,
                rows: 4,
                left: 16,
                right: 12
            }
        );
        assert_eq!(
            layout_of(10, 4),
            SeatLayout {
                lanes: 4,
                rows: 2,
                left: 6,
                right: 4
            }
        );
        assert_eq!(
            layout_of(0, 4),
            SeatLayout {
                lanes: 4,
                rows: 0,
                left: 0,
                right: 0
            }
        );
    }

    #[test]
    fn position_of_snakes_rows_for_32_seat_room() {
        let l32 = layout_of(32, 4);
        let cases = [
            (1, SeatSide::Left, 1, 1),
            (4, SeatSide::Left, 1, 4),
            (5, SeatSide::Right, 1, 5),
            (8, SeatSide::Right, 1, 8),
            (9, SeatSide::Right, 2, 8),
            (12, SeatSide::Right, 2, 5),
            (16, SeatSide::Left, 2, 1),
            (17, SeatSide::Left, 3, 1),
            (24, SeatSide::Right, 3, 8),
            (25, SeatSide::Right, 4, 8),
            (28, SeatSide::Right, 4, 5),
            (32, SeatSide::Left, 4, 1),
        ];
        for (desk, side, row, lane) in cases {
            assert_eq!(
                position_of(desk, l32),
                Some(SeatPosition { side, row, lane }),
                "desk {desk}"
            );
        }
        let row2_lanes: Vec<usize> = (9..=16)
            .filter_map(|d| position_of(d, l32).map(|p| p.lane))
            .collect();
        assert_eq!(row2_lanes, vec![8, 7, 6, 5, 4, 3, 2, 1]);
        assert_eq!(position_of(0, l32), None);
        assert_eq!(position_of(33, l32), None);
    }

    #[test]
    fn position_of_snakes_rows_for_28_seat_room() {
        let l28 = layout_of(28, 4);
        let row4_28: Vec<Option<SeatPosition>> = [28, 27, 26, 25]
            .into_iter()
            .map(|d| position_of(d, l28))
            .collect();
        assert_eq!(
            row4_28,
            vec![
                Some(SeatPosition {
                    side: SeatSide::Left,
                    row: 4,
                    lane: 1
                }),
                Some(SeatPosition {
                    side: SeatSide::Left,
                    row: 4,
                    lane: 2
                }),
                Some(SeatPosition {
                    side: SeatSide::Left,
                    row: 4,
                    lane: 3
                }),
                Some(SeatPosition {
                    side: SeatSide::Left,
                    row: 4,
                    lane: 4
                }),
            ]
        );
        assert_eq!(
            position_of(17, l28),
            Some(SeatPosition {
                side: SeatSide::Left,
                row: 3,
                lane: 1
            })
        );
        assert_eq!(
            position_of(24, l28),
            Some(SeatPosition {
                side: SeatSide::Right,
                row: 3,
                lane: 8
            })
        );
        assert_eq!(position_of(29, l28), None);
    }

    #[test]
    fn desk_of_inverts_position_of_and_rejects_empty_cells() {
        for capacity in [32, 28, 10] {
            let layout = layout_of(capacity, 4);
            for desk in 1..=capacity {
                let Some(pos) = position_of(desk, layout) else {
                    assert!(position_of(desk, layout).is_some());
                    return;
                };
                assert_eq!(desk_of(pos.row, pos.lane, layout), Some(desk));
            }
        }
        let l28 = layout_of(28, 4);
        assert_eq!(desk_of(4, 1, l28), Some(28));
        assert_eq!(desk_of(4, 4, l28), Some(25));
        assert_eq!(desk_of(4, 5, l28), None);
        assert_eq!(desk_of(4, 8, l28), None);
        assert_eq!(desk_of(1, 9, l28), None);
        assert_eq!(desk_of(0, 1, l28), None);
    }
}
