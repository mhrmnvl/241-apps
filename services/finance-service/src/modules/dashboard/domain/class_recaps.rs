use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use uuid::Uuid;

use super::{DashboardBillItemRecapRow, DashboardClassActivityRecap, PayerGroup};
use crate::platform::academic_lookup::ClassroomRef;
use crate::platform::student_lookup::{StudentLookupRef, StudentStatusFilter};
use crate::shared::enums::PayerKind;
use crate::shared::money::ratio_percent_2dp;

#[must_use]
pub fn parse_grade_level_from_name(name: &str) -> Option<i32> {
    for token in name.split(|c: char| !c.is_ascii_alphanumeric()) {
        if (1..=2).contains(&token.len())
            && token.bytes().all(|b| b.is_ascii_digit())
            && let Ok(level) = token.parse::<i32>()
        {
            return Some(level);
        }
    }
    for token in name.split(|c: char| !c.is_ascii_alphanumeric()) {
        if let Some(level) = match token.to_ascii_uppercase().as_str() {
            "VII" => Some(7),
            "VIII" => Some(8),
            "IX" => Some(9),
            "X" => Some(10),
            "XI" => Some(11),
            "XII" => Some(12),
            _ => None,
        } {
            return Some(level);
        }
    }
    None
}

struct ClassBucket {
    payer_group: PayerGroup,
    class_label: Option<String>,
    grade_level: Option<i32>,
    sort_order: i32,
}

fn resolve_class_bucket<S1: BuildHasher, S2: BuildHasher>(
    payer_user_id: Uuid,
    payer_kind: PayerKind,
    students_by_user_id: &HashMap<Uuid, StudentLookupRef, S1>,
    classroom_by_user_id: &HashMap<Uuid, ClassroomRef, S2>,
) -> ClassBucket {
    let student = students_by_user_id.get(&payer_user_id);
    if student.is_some_and(|s| s.status == StudentStatusFilter::Graduated) {
        return ClassBucket {
            payer_group: PayerGroup::Alumni,
            class_label: None,
            grade_level: None,
            sort_order: 999,
        };
    }
    if let Some(classroom) = classroom_by_user_id.get(&payer_user_id) {
        let label = classroom
            .name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(classroom.code.as_str())
            .to_owned();
        let grade_level = classroom
            .grade_level
            .or_else(|| parse_grade_level_from_name(&label));
        return ClassBucket {
            payer_group: PayerGroup::Class,
            class_label: Some(label),
            grade_level,
            sort_order: grade_level.unwrap_or(500),
        };
    }
    if let Some(grade_name) = student
        .and_then(|s| s.grade_name.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let grade_level = parse_grade_level_from_name(grade_name);
        return ClassBucket {
            payer_group: PayerGroup::Class,
            class_label: Some(grade_name.to_owned()),
            grade_level,
            sort_order: grade_level.unwrap_or(500),
        };
    }
    if payer_kind == PayerKind::Applicant {
        return ClassBucket {
            payer_group: PayerGroup::Applicant,
            class_label: None,
            grade_level: None,
            sort_order: 900,
        };
    }
    ClassBucket {
        payer_group: PayerGroup::Other,
        class_label: None,
        grade_level: None,
        sort_order: 950,
    }
}

struct MutableGroup {
    payer_group: PayerGroup,
    class_label: Option<String>,
    grade_level: Option<i32>,
    sort_order: i32,
    fee_type_id: Uuid,
    fee_type_code: String,
    fee_type_name: String,
    fund_code: String,
    billed_amount: i64,
    paid_amount: i64,
    payers: HashSet<Uuid>,
}

#[must_use]
pub fn build_activity_recaps_by_class<S1: BuildHasher, S2: BuildHasher>(
    rows: &[DashboardBillItemRecapRow],
    students_by_user_id: &HashMap<Uuid, StudentLookupRef, S1>,
    classroom_by_user_id: &HashMap<Uuid, ClassroomRef, S2>,
) -> Vec<DashboardClassActivityRecap> {
    let mut groups: HashMap<(PayerGroup, Option<String>, Uuid), MutableGroup> = HashMap::new();
    for row in rows {
        let bucket = resolve_class_bucket(
            row.payer_user_id,
            row.payer_kind,
            students_by_user_id,
            classroom_by_user_id,
        );
        let key = (
            bucket.payer_group,
            bucket.class_label.clone(),
            row.fee_type_id,
        );
        let group = groups.entry(key).or_insert_with(|| MutableGroup {
            payer_group: bucket.payer_group,
            class_label: bucket.class_label,
            grade_level: bucket.grade_level,
            sort_order: bucket.sort_order,
            fee_type_id: row.fee_type_id,
            fee_type_code: row.fee_type_code.clone(),
            fee_type_name: row.fee_type_name.clone(),
            fund_code: row.fund_code.clone(),
            billed_amount: 0,
            paid_amount: 0,
            payers: HashSet::new(),
        });
        group.billed_amount = group.billed_amount.saturating_add(row.billed_amount);
        group.paid_amount = group.paid_amount.saturating_add(row.paid_amount);
        group.payers.insert(row.payer_user_id);
    }

    let mut ordered: Vec<MutableGroup> = groups.into_values().collect();
    ordered.sort_by(|a, b| {
        a.sort_order
            .cmp(&b.sort_order)
            .then_with(|| a.class_label.cmp(&b.class_label))
            .then_with(|| a.fee_type_name.cmp(&b.fee_type_name))
    });
    ordered.into_iter().map(finalize_group).collect()
}

fn finalize_group(group: MutableGroup) -> DashboardClassActivityRecap {
    let remaining_amount = if group.billed_amount > group.paid_amount {
        group.billed_amount - group.paid_amount
    } else {
        0
    };
    let progress_percent = if group.billed_amount > 0 {
        ratio_percent_2dp(group.paid_amount, group.billed_amount).unwrap_or(0.0)
    } else {
        0.0
    };
    DashboardClassActivityRecap {
        payer_group: group.payer_group,
        class_label: group.class_label,
        grade_level: group.grade_level,
        fee_type_id: group.fee_type_id,
        fee_type_code: group.fee_type_code,
        fee_type_name: group.fee_type_name,
        fund_code: group.fund_code,
        billed_amount: group.billed_amount,
        paid_amount: group.paid_amount,
        remaining_amount,
        progress_percent,
        payer_count: group.payers.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numeric_and_roman_grade_levels() {
        assert_eq!(parse_grade_level_from_name("Kelas 7A"), None);
        assert_eq!(parse_grade_level_from_name("Kelas 7"), Some(7));
        assert_eq!(parse_grade_level_from_name("VII-A"), Some(7));
        assert_eq!(parse_grade_level_from_name("VIII B"), Some(8));
        assert_eq!(parse_grade_level_from_name("Kelas IX"), Some(9));
        assert_eq!(parse_grade_level_from_name("Umum"), None);
    }
}
