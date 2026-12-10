use std::cmp::Ordering;

use platform_core::pagination::SortOrder;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::models::StudentDto;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum StudentSortKey {
    Nis,
    Nisn,
    Name,
    Identifier,
    Gender,
    Grade,
    Classroom,
    Status,
}

impl StudentSortKey {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Nis => "nis",
            Self::Nisn => "nisn",
            Self::Name => "name",
            Self::Identifier => "identifier",
            Self::Gender => "gender",
            Self::Grade => "grade",
            Self::Classroom => "classroom",
            Self::Status => "status",
        }
    }
}

pub(crate) fn sort_students(
    items: &mut [StudentDto],
    sort_by: Option<StudentSortKey>,
    sort_order: SortOrder,
) {
    match sort_by {
        Some(key) => items.sort_by(|left, right| compare_by_key(left, right, key, sort_order)),
        None => items.sort_by(compare_default),
    }
}

fn compare_default(left: &StudentDto, right: &StudentDto) -> Ordering {
    let left_level = left.grade.as_ref().map_or(0, |g| g.level);
    let right_level = right.grade.as_ref().map_or(0, |g| g.level);
    left_level
        .cmp(&right_level)
        .then_with(|| natural_cmp(student_name(left), student_name(right)))
        .then_with(|| left.id.cmp(&right.id))
}

fn compare_by_key(
    left: &StudentDto,
    right: &StudentDto,
    key: StudentSortKey,
    order: SortOrder,
) -> Ordering {
    let primary = if key == StudentSortKey::Grade {
        let left_level = left.grade.as_ref().map_or(0, |g| g.level);
        let right_level = right.grade.as_ref().map_or(0, |g| g.level);
        left_level.cmp(&right_level)
    } else {
        natural_cmp(text_of(left, key), text_of(right, key))
    };
    let directed = match order {
        SortOrder::Asc => primary,
        SortOrder::Desc => primary.reverse(),
    };
    directed.then_with(|| left.id.cmp(&right.id))
}

fn student_name(row: &StudentDto) -> &str {
    row.user
        .profile
        .as_ref()
        .and_then(|p| p.name.as_deref())
        .unwrap_or("")
}

fn text_of(row: &StudentDto, key: StudentSortKey) -> &str {
    match key {
        StudentSortKey::Nis => row.nis.as_str(),
        StudentSortKey::Nisn => row.nisn.as_str(),
        StudentSortKey::Name => student_name(row),
        StudentSortKey::Identifier => row.user.identifier.as_str(),
        StudentSortKey::Gender => row
            .user
            .profile
            .as_ref()
            .and_then(|p| p.gender.as_deref())
            .unwrap_or(""),
        StudentSortKey::Classroom => row
            .enrollments
            .first()
            .map_or("", |item| item.classroom.code.as_str()),
        StudentSortKey::Status => {
            if row.user.is_active {
                "active"
            } else {
                "inactive"
            }
        }
        StudentSortKey::Grade => "",
    }
}

pub(crate) fn natural_cmp(left: &str, right: &str) -> Ordering {
    let mut a = left.as_bytes();
    let mut b = right.as_bytes();
    while !a.is_empty() && !b.is_empty() {
        if a[0].is_ascii_digit() && b[0].is_ascii_digit() {
            let (a_num, a_rest) = take_digits(a);
            let (b_num, b_rest) = take_digits(b);
            let ord = cmp_numeric_slice(a_num, b_num);
            if ord != Ordering::Equal {
                return ord;
            }
            a = a_rest;
            b = b_rest;
        } else {
            let ord = a[0].to_ascii_lowercase().cmp(&b[0].to_ascii_lowercase());
            if ord != Ordering::Equal {
                return ord;
            }
            a = &a[1..];
            b = &b[1..];
        }
    }
    a.len().cmp(&b.len()).then_with(|| left.cmp(right))
}

fn take_digits(bytes: &[u8]) -> (&[u8], &[u8]) {
    let end = bytes
        .iter()
        .position(|byte| !byte.is_ascii_digit())
        .unwrap_or(bytes.len());
    bytes.split_at(end)
}

fn cmp_numeric_slice(left: &[u8], right: &[u8]) -> Ordering {
    let a = strip_leading_zeros(left);
    let b = strip_leading_zeros(right);
    a.len()
        .cmp(&b.len())
        .then_with(|| a.cmp(b))
        .then_with(|| left.len().cmp(&right.len()))
}

fn strip_leading_zeros(digits: &[u8]) -> &[u8] {
    let first_non_zero = digits
        .iter()
        .position(|byte| *byte != b'0')
        .unwrap_or(digits.len());
    &digits[first_non_zero..]
}
