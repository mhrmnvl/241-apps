use std::collections::{HashMap, HashSet};

use service_kit::error::AppError;
use uuid::Uuid;

use super::domain::SubjectOrderBlock;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct OrderPlan {
    pub groups: Vec<(Uuid, i32)>,
    pub subjects: Vec<(Uuid, i32)>,
}

fn place_of(index: usize) -> i32 {
    i32::try_from(index).unwrap_or(i32::MAX).saturating_add(1)
}

fn changed() -> AppError {
    AppError::conflict("SUBJECT_ORDER_CHANGED")
}

pub(super) fn plan_order(
    blocks: &[SubjectOrderBlock],
    group_ids: &HashSet<Uuid>,
    group_of_subject: &HashMap<Uuid, Option<Uuid>>,
) -> Result<OrderPlan, AppError> {
    let mut plan = OrderPlan::default();
    for (index, block) in blocks.iter().enumerate() {
        let keeps_its_group = block
            .subject_ids
            .iter()
            .all(|id| group_of_subject.get(id) == Some(&block.group_id));
        if !keeps_its_group {
            return Err(changed());
        }
        match (block.group_id, block.subject_ids.as_slice()) {
            (Some(group_id), subject_ids) => {
                plan.groups.push((group_id, place_of(index)));
                let places = subject_ids.iter().enumerate();
                plan.subjects
                    .extend(places.map(|(place, id)| (*id, place_of(place))));
            }
            (None, [subject_id]) => plan.subjects.push((*subject_id, place_of(index))),
            (None, _) => return Err(changed()),
        }
    }
    let groups: HashSet<Uuid> = plan.groups.iter().map(|(id, _)| *id).collect();
    let subjects: HashSet<Uuid> = plan.subjects.iter().map(|(id, _)| *id).collect();
    let is_complete = groups == *group_ids
        && plan.groups.len() == group_ids.len()
        && subjects.len() == group_of_subject.len()
        && plan.subjects.len() == group_of_subject.len();
    if is_complete {
        Ok(plan)
    } else {
        Err(changed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(group_id: Option<Uuid>, subject_ids: &[Uuid]) -> SubjectOrderBlock {
        SubjectOrderBlock {
            group_id,
            subject_ids: subject_ids.to_vec(),
        }
    }

    #[test]
    fn a_complete_order_is_planned_and_any_other_is_refused() {
        let [group, a, b, alone] = [(); 4].map(|()| Uuid::new_v4());
        let groups = HashSet::from([group]);
        let subjects = HashMap::from([(a, Some(group)), (b, Some(group)), (alone, None)]);
        let plan = |blocks: &[SubjectOrderBlock]| plan_order(blocks, &groups, &subjects).ok();

        assert_eq!(
            plan(&[block(None, &[alone]), block(Some(group), &[b, a])]),
            Some(OrderPlan {
                groups: vec![(group, 2)],
                subjects: vec![(alone, 1), (b, 1), (a, 2)],
            })
        );
        let refused = [
            vec![block(Some(group), &[a, b])],
            vec![block(None, &[alone]), block(Some(group), &[a])],
            vec![block(None, &[alone]), block(Some(group), &[a, a, b])],
            vec![block(None, &[alone]), block(Some(group), &[a, a])],
            vec![block(None, &[alone, a]), block(Some(group), &[b])],
            vec![block(Some(group), &[a, b, alone])],
            vec![
                block(None, &[]),
                block(None, &[alone]),
                block(Some(group), &[a, b]),
            ],
            vec![
                block(None, &[alone]),
                block(Some(group), &[a, b]),
                block(Some(group), &[]),
            ],
            vec![
                block(None, &[alone]),
                block(Some(group), &[a, b]),
                block(Some(Uuid::new_v4()), &[]),
            ],
        ];
        for blocks in refused {
            assert_eq!(plan(&blocks), None, "{blocks:?}");
        }
    }
}
