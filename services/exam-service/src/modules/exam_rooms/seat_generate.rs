use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use super::seat_apportion::{build_group_plan, compact_layouts, slice_room_pools};
use super::seat_balance::{MulberryRng, balance};
use super::seat_grid::{SeatGroup, count_adjacency, greedy_fill, grid_of, zones_of};
use super::seat_improve::{improve, sort_within_classroom_gender};
use super::seat_layout::{SeatLayout, layout_of};
pub use super::seat_types::{
    PlanRoom, PlanStudent, PlannedSeat, SeatGender, SeatOrder, SeatPlan, SeatRules,
    assert_can_replace_seats,
};
use super::seat_types::{classroom_queues, seat_of, sorted_by_name};

fn solve_room(
    room: &PlanRoom,
    layout: SeatLayout,
    groups: &[SeatGroup],
    pool_map: &HashMap<SeatGroup, Vec<PlanStudent>>,
    rules: &SeatRules,
) -> (Vec<PlannedSeat>, HashSet<usize>, usize, usize) {
    let size = layout.left + layout.right;
    let zones = zones_of(size, layout, groups, pool_map);
    let grid = grid_of(size, layout);
    let initial = greedy_fill(&zones, pool_map, &grid.neighbours, rules);
    let mut rng = MulberryRng::from_seed(&format!("{}|{}", rules.seed, room.room_id));
    let mut cells = improve(initial, &zones, &grid, rules, &mut rng);
    sort_within_classroom_gender(&mut cells);
    let (same_grade, same_classroom) = count_adjacency(&cells, &grid.pairs);
    let mut seats = Vec::new();
    let mut occupied = HashSet::new();
    for (i, cell) in cells.into_iter().enumerate() {
        let Some(student) = cell else {
            continue;
        };
        let desk = i + 1;
        occupied.insert(desk);
        if let Some(seat) = seat_of(room, desk, &student, layout) {
            seats.push(seat);
        }
    }
    (seats, occupied, same_grade, same_classroom)
}

fn place_unknown_tail(
    rooms: &[PlanRoom],
    layouts: &[SeatLayout],
    queues: &[Vec<PlanStudent>],
    occupied: &[HashSet<usize>],
    room_seats: &mut [Vec<PlannedSeat>],
    seated: &mut HashSet<Uuid>,
) {
    let leftovers: Vec<&PlanStudent> = queues
        .iter()
        .flat_map(|q| q.iter())
        .filter(|s| s.gender.is_none())
        .collect();
    let mut next = 0;
    for r in (0..rooms.len()).rev() {
        for desk in (1..=rooms[r].capacity).rev() {
            if next >= leftovers.len() {
                return;
            }
            if occupied[r].contains(&desk) {
                continue;
            }
            let student = leftovers[next];
            next += 1;
            if let Some(seat) = seat_of(&rooms[r], desk, student, layouts[r]) {
                room_seats[r].push(seat);
                seated.insert(student.student_id);
            }
        }
    }
}

fn solve_all_rooms(
    rooms: &[PlanRoom],
    layouts: &[SeatLayout],
    groups: &[SeatGroup],
    pools: &[Vec<Vec<PlanStudent>>],
    rules: &SeatRules,
) -> (Vec<Vec<PlannedSeat>>, Vec<HashSet<usize>>, usize, usize) {
    let mut room_seats = Vec::with_capacity(rooms.len());
    let mut occupied = Vec::with_capacity(rooms.len());
    let (mut same_grade, mut same_classroom) = (0_usize, 0_usize);
    for (r, room) in rooms.iter().enumerate() {
        let pool_map: HashMap<SeatGroup, Vec<PlanStudent>> = groups
            .iter()
            .enumerate()
            .map(|(g, &grp)| (grp, pools[g][r].clone()))
            .collect();
        let (seats, occ, sg, sc) = solve_room(room, layouts[r], groups, &pool_map, rules);
        room_seats.push(seats);
        occupied.push(occ);
        same_grade += sg;
        same_classroom += sc;
    }
    (room_seats, occupied, same_grade, same_classroom)
}

fn finalize_plan(
    students: &[PlanStudent],
    rooms: &[PlanRoom],
    layouts: &[SeatLayout],
    queues: &[Vec<PlanStudent>],
    solved: (Vec<Vec<PlannedSeat>>, Vec<HashSet<usize>>, usize, usize),
    separate_gender: bool,
) -> SeatPlan {
    let (mut room_seats, occupied, same_grade, same_classroom) = solved;
    let mut seated: HashSet<Uuid> = room_seats
        .iter()
        .flat_map(|list| list.iter().map(|s| s.student_id))
        .collect();
    let unknown_gender = sorted_by_name(
        &students
            .iter()
            .filter(|s| s.gender.is_none())
            .cloned()
            .collect::<Vec<_>>(),
    );
    if separate_gender {
        place_unknown_tail(
            rooms,
            layouts,
            queues,
            &occupied,
            &mut room_seats,
            &mut seated,
        );
    }
    let seats: Vec<PlannedSeat> = room_seats
        .into_iter()
        .flat_map(|mut list| {
            list.sort_by_key(|s| s.desk);
            list
        })
        .collect();
    let unseated = sorted_by_name(
        &students
            .iter()
            .filter(|s| !seated.contains(&s.student_id))
            .cloned()
            .collect::<Vec<_>>(),
    );
    SeatPlan {
        seats,
        unseated,
        unknown_gender,
        adjacent_same_grade: same_grade,
        adjacent_same_classroom: same_classroom,
    }
}

pub fn generate_seat_plan(
    students: &[PlanStudent],
    rooms: &[PlanRoom],
    rules: &SeatRules,
) -> SeatPlan {
    generate_seat_plan_with_layouts(students, rooms, rules).0
}

pub fn generate_seat_plan_with_layouts(
    students: &[PlanStudent],
    rooms: &[PlanRoom],
    rules: &SeatRules,
) -> (SeatPlan, Vec<SeatLayout>) {
    let queues = classroom_queues(students, rules);
    let mut layouts: Vec<SeatLayout> = rooms
        .iter()
        .map(|r| layout_of(r.capacity, rules.lanes_per_side))
        .collect();
    let groups: Vec<SeatGroup> = if rules.separate_gender {
        vec![SeatGroup::Female, SeatGroup::Male]
    } else {
        vec![SeatGroup::All]
    };
    let (group_lists, raw_counts): (Vec<_>, Vec<_>) = groups
        .iter()
        .map(|&g| build_group_plan(g, &queues, &layouts))
        .unzip();
    let balanced = balance(raw_counts, &rules.seed);
    let has_unknown = students.iter().any(|s| s.gender.is_none());
    compact_layouts(
        rooms,
        &groups,
        &balanced,
        has_unknown,
        rules.lanes_per_side,
        &mut layouts,
    );
    let pools = slice_room_pools(&group_lists, &balanced, rooms.len());
    let solved = solve_all_rooms(rooms, &layouts, &groups, &pools, rules);
    let plan = finalize_plan(
        students,
        rooms,
        &layouts,
        &queues,
        solved,
        rules.separate_gender,
    );
    (plan, layouts)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use platform_core::error::AppError;
    use axum::http::StatusCode;

    use super::*;
    use crate::modules::exam_rooms::seat_layout::{SeatSide, desk_of, layout_of};

    fn uid(tag: u128) -> Uuid {
        Uuid::from_u128(0x1000_0000_0000_4000_8000_0000_0000_0000 | tag)
    }

    fn rules() -> SeatRules {
        SeatRules::defaults_with_seed("uts-1".to_owned())
    }

    fn student(
        class_idx: u128,
        grade_level: i32,
        gender: Option<SeatGender>,
        index: usize,
    ) -> PlanStudent {
        let gcode = match gender {
            Some(SeatGender::Female) => 1_u128,
            Some(SeatGender::Male) => 2_u128,
            None => 3_u128,
        };
        let label = match gender {
            Some(SeatGender::Female) => "FEMALE",
            Some(SeatGender::Male) => "MALE",
            None => "X",
        };
        PlanStudent {
            student_id: uid((class_idx << 24) | (gcode << 16) | (index as u128)),
            classroom_id: uid(0x9000 + class_idx),
            grade_level,
            gender,
            name: format!("C{class_idx} {label} {index:03}"),
        }
    }

    const SCHOOL_CLASSROOMS: [(u128, i32, usize, usize); 6] = [
        (1, 7, 35, 17),
        (2, 7, 35, 17),
        (3, 8, 32, 16),
        (4, 8, 31, 16),
        (5, 9, 27, 15),
        (6, 9, 28, 15),
    ];

    fn school_students() -> Vec<PlanStudent> {
        let mut list = Vec::new();
        for (class_idx, grade, total, female) in SCHOOL_CLASSROOMS {
            for i in 0..total {
                let gender = if i < female {
                    Some(SeatGender::Female)
                } else {
                    Some(SeatGender::Male)
                };
                list.push(student(class_idx, grade, gender, i));
            }
        }
        list.reverse();
        list
    }

    fn make_rooms(caps: &[usize]) -> Vec<PlanRoom> {
        caps.iter()
            .enumerate()
            .map(|(i, &capacity)| PlanRoom {
                room_id: uid(0xA000 + (i as u128) + 1),
                code: format!("R{}", i + 1),
                capacity,
            })
            .collect()
    }

    #[test]
    fn fills_every_room_to_capacity_without_gaps_or_repeats() {
        let rooms = make_rooms(&[32, 28]);
        let mut students = Vec::new();
        for i in 0..30 {
            let g = if i % 2 == 1 {
                Some(SeatGender::Male)
            } else {
                Some(SeatGender::Female)
            };
            students.push(student(1, 7, g, i));
            students.push(student(2, 8, g, 100 + i));
        }
        let mut r = rules();
        r.separate_gender = false;
        let plan = generate_seat_plan(&students, &rooms, &r);
        for room in &rooms {
            let mut desks: Vec<usize> = plan
                .seats
                .iter()
                .filter(|s| s.room_id == room.room_id)
                .map(|s| s.desk)
                .collect();
            desks.sort_unstable();
            assert_eq!(desks, (1..=room.capacity).collect::<Vec<_>>());
        }
        assert_eq!(plan.unseated.len(), 0);
    }

    fn assert_gender_zones_and_counts(plan: &SeatPlan, rooms: &[PlanRoom]) {
        for seat in &plan.seats {
            let expected_side = if seat.lane <= 4 {
                SeatSide::Left
            } else {
                SeatSide::Right
            };
            assert_eq!(seat.side, expected_side);
            match seat.gender {
                Some(SeatGender::Female) => assert!(seat.lane <= 4),
                Some(SeatGender::Male) => assert!(seat.lane >= 5),
                None => {}
            }
        }
        let per_room: Vec<usize> = rooms
            .iter()
            .map(|r| plan.seats.iter().filter(|s| s.room_id == r.room_id).count())
            .collect();
        assert_eq!(per_room, vec![32, 32, 32, 32, 32, 28]);
        let female_per_room: Vec<usize> = rooms
            .iter()
            .map(|r| {
                plan.seats
                    .iter()
                    .filter(|s| s.room_id == r.room_id && s.gender == Some(SeatGender::Female))
                    .count()
            })
            .collect();
        let male_per_room: Vec<usize> = rooms
            .iter()
            .map(|r| {
                plan.seats
                    .iter()
                    .filter(|s| s.room_id == r.room_id && s.gender == Some(SeatGender::Male))
                    .count()
            })
            .collect();
        assert_eq!(female_per_room, vec![16, 16, 16, 16, 16, 16]);
        assert_eq!(male_per_room, vec![16, 16, 16, 16, 16, 12]);
    }

    fn assert_alphabetical_per_classroom_gender(
        plan: &SeatPlan,
        rooms: &[PlanRoom],
        by_id: &HashMap<Uuid, String>,
        cid: Uuid,
        gender: SeatGender,
    ) {
        let mut ordered_names = Vec::new();
        for room in rooms {
            let mut in_room: Vec<&PlannedSeat> = plan
                .seats
                .iter()
                .filter(|s| {
                    s.room_id == room.room_id && s.classroom_id == cid && s.gender == Some(gender)
                })
                .collect();
            in_room.sort_by_key(|s| s.desk);
            for s in in_room {
                if let Some(name) = by_id.get(&s.student_id) {
                    ordered_names.push(name.clone());
                }
            }
        }
        let mut sorted = ordered_names.clone();
        sorted.sort_by_key(|n| n.to_lowercase());
        assert_eq!(ordered_names, sorted);
    }

    #[test]
    fn seats_school_data_by_gender_zones_and_zero_adjacency() {
        let students = school_students();
        let rooms = make_rooms(&[32, 32, 32, 32, 32, 28]);
        let plan = generate_seat_plan(&students, &rooms, &rules());

        assert_eq!(plan.unseated.len(), 0);
        assert_eq!(plan.unknown_gender.len(), 0);
        assert_eq!(plan.adjacent_same_grade, 0);
        assert_eq!(plan.adjacent_same_classroom, 0);
        assert_gender_zones_and_counts(&plan, &rooms);

        let by_id: HashMap<Uuid, String> = students
            .iter()
            .map(|s| (s.student_id, s.name.clone()))
            .collect();
        for (class_idx, _, total, _) in SCHOOL_CLASSROOMS {
            let cid = uid(0x9000 + class_idx);
            for room in &rooms {
                let count = plan
                    .seats
                    .iter()
                    .filter(|s| s.room_id == room.room_id && s.classroom_id == cid)
                    .count();
                assert!((count * 188).abs_diff(total * room.capacity) <= 188);
            }
            for gender in [SeatGender::Female, SeatGender::Male] {
                assert_alphabetical_per_classroom_gender(&plan, &rooms, &by_id, cid, gender);
            }
        }
    }

    #[test]
    fn compact_layout_for_partly_filled_last_room_and_28_seat_geometry() {
        let rooms = make_rooms(&[32, 32, 32, 32, 32, 32]);
        let (plan, layouts) = generate_seat_plan_with_layouts(&school_students(), &rooms, &rules());
        let last_id = rooms[5].room_id;
        let mut last_desks: Vec<usize> = plan
            .seats
            .iter()
            .filter(|s| s.room_id == last_id)
            .map(|s| s.desk)
            .collect();
        last_desks.sort_unstable();
        assert_eq!(last_desks, (1..=28).collect::<Vec<_>>());
        assert_eq!(layouts[5].left + layouts[5].right, 28);
        let row4: Vec<&PlannedSeat> = plan
            .seats
            .iter()
            .filter(|s| s.room_id == last_id && s.row == 4)
            .collect();
        assert_eq!(row4.len(), 4);
        assert!(row4.iter().all(|s| s.side == SeatSide::Left));
        assert!(row4.iter().all(|s| s.gender == Some(SeatGender::Female)));

        let l28 = layout_of(28, 4);
        for seat in plan.seats.iter().filter(|s| s.room_id == last_id) {
            assert_eq!(desk_of(seat.row, seat.lane, l28), Some(seat.desk));
        }
    }

    #[test]
    fn deterministic_and_seed_sensitive_for_random_order() {
        let students = school_students();
        let rooms = make_rooms(&[32, 32, 32, 32, 32, 28]);

        let first = generate_seat_plan(&students, &rooms, &rules());
        let second = generate_seat_plan(&students, &rooms, &rules());
        assert_eq!(first, second);

        let mut r_one = SeatRules::defaults_with_seed("one".to_owned());
        r_one.order = SeatOrder::Random;
        let mut r_two = SeatRules::defaults_with_seed("two".to_owned());
        r_two.order = SeatOrder::Random;

        let a = generate_seat_plan(&students, &rooms, &r_one);
        let b = generate_seat_plan(&students, &rooms, &r_two);
        let again = generate_seat_plan(&students, &rooms, &r_one);
        assert_ne!(a.seats, b.seats);
        assert_eq!(a, again);
    }

    #[test]
    fn places_unknown_gender_at_tail_and_overflow_in_unseated() {
        let unknown = student(2, 8, None, 3);
        let students = vec![
            student(1, 7, Some(SeatGender::Female), 1),
            student(1, 7, Some(SeatGender::Male), 2),
            unknown.clone(),
        ];
        let rooms = make_rooms(&[8]);
        let plan = generate_seat_plan(&students, &rooms, &rules());
        assert_eq!(plan.unknown_gender.len(), 1);
        assert_eq!(plan.unknown_gender[0].student_id, unknown.student_id);
        let placed = plan
            .seats
            .iter()
            .find(|s| s.student_id == unknown.student_id);
        assert_eq!(placed.map(|s| s.desk), Some(8));
        assert_eq!(plan.unseated.len(), 0);

        let crowd: Vec<PlanStudent> = (0..10)
            .map(|i| student(1, 7, Some(SeatGender::Male), i))
            .collect();
        let small = make_rooms(&[6]);
        let mut r = rules();
        r.separate_gender = false;
        let overflow = generate_seat_plan(&crowd, &small, &r);
        assert_eq!(overflow.seats.len(), 6);
        assert_eq!(overflow.unseated.len(), 4);
    }

    #[test]
    fn seats_exist_rule_blocks_overwrite_without_confirmation() {
        assert!(assert_can_replace_seats(0, false).is_ok());
        assert!(assert_can_replace_seats(5, true).is_ok());
        let err = assert_can_replace_seats(5, false).err();
        assert_eq!(
            err.as_ref().map(AppError::status_code),
            Some(StatusCode::CONFLICT)
        );
        assert!(matches!(err, Some(AppError::Platform(_))));
    }
}
