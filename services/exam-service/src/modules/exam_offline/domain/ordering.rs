use std::cmp::Ordering;

use platform_core::text::natural_cmp;

use super::OfflineRosterRow;

pub fn compare_roster_rows(a: &OfflineRosterRow, b: &OfflineRosterRow) -> Ordering {
    match (&a.participant_number, &b.participant_number) {
        (Some(left), Some(right)) if left != right => natural_cmp(left, right),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        _ => {
            let left = a.name.as_deref().unwrap_or("");
            let right = b.name.as_deref().unwrap_or("");
            left.to_lowercase()
                .cmp(&right.to_lowercase())
                .then_with(|| left.cmp(right))
                .then_with(|| a.student_id.cmp(&b.student_id))
        }
    }
}
