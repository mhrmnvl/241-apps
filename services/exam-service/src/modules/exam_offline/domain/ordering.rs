use std::cmp::Ordering;

use super::OfflineRosterRow;

fn next_token(s: &str) -> (&str, &str, bool) {
    let mut end = 0;
    let mut is_num = false;
    for (idx, ch) in s.char_indices() {
        if idx == 0 {
            is_num = ch.is_ascii_digit();
        } else if ch.is_ascii_digit() != is_num {
            end = idx;
            break;
        }
    }
    if end == 0 {
        (s, "", is_num)
    } else {
        (&s[..end], &s[end..], is_num)
    }
}

fn cmp_numeric_tokens(a: &str, b: &str) -> Ordering {
    let a_trim = a.trim_start_matches('0');
    let b_trim = b.trim_start_matches('0');
    a_trim
        .len()
        .cmp(&b_trim.len())
        .then_with(|| a_trim.cmp(b_trim))
        .then_with(|| a.len().cmp(&b.len()))
}

fn cmp_natural_ci(mut a: &str, mut b: &str) -> Ordering {
    while !a.is_empty() && !b.is_empty() {
        let (ta, ra, na) = next_token(a);
        let (tb, rb, nb) = next_token(b);
        let ord = if na && nb {
            cmp_numeric_tokens(ta, tb)
        } else {
            ta.to_lowercase()
                .cmp(&tb.to_lowercase())
                .then_with(|| ta.cmp(tb))
        };
        if ord != Ordering::Equal {
            return ord;
        }
        a = ra;
        b = rb;
    }
    a.len().cmp(&b.len())
}

pub fn compare_roster_rows(a: &OfflineRosterRow, b: &OfflineRosterRow) -> Ordering {
    match (&a.participant_number, &b.participant_number) {
        (Some(left), Some(right)) if left != right => cmp_natural_ci(left, right),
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
