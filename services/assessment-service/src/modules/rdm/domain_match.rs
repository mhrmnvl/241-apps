use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use uuid::Uuid;

use crate::shared::xlsx::xml_values::normalize_student_id_str;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosterStudent {
    pub enrollment_id: Uuid,
    pub nis: Option<String>,
    pub nisn: Option<String>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudentMatchRow {
    pub row: u32,
    pub nis: String,
    pub nisn: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudentMatchResult {
    pub matched: BTreeMap<u32, Uuid>,
    pub unmatched_rows: Vec<u32>,
    pub ambiguous_rows: Vec<u32>,
    pub missing: Vec<RosterStudent>,
}

enum KeyLookup {
    Matched(Uuid),
    Ambiguous,
    Absent,
}

fn index_roster<'a>(
    roster: &'a [RosterStudent],
    pick: impl Fn(&'a RosterStudent) -> Option<&'a str>,
) -> HashMap<String, Vec<Uuid>> {
    let mut index: HashMap<String, Vec<Uuid>> = HashMap::new();
    for student in roster {
        if let Some(raw) = pick(student) {
            let key = normalize_student_id_str(raw);
            if !key.is_empty() {
                index.entry(key).or_default().push(student.enrollment_id);
            }
        }
    }
    index
}

fn lookup_student(index: &HashMap<String, Vec<Uuid>>, raw_key: &str) -> KeyLookup {
    let key = normalize_student_id_str(raw_key);
    if key.is_empty() {
        return KeyLookup::Absent;
    }
    match index.get(&key).map(Vec::as_slice) {
        None | Some([]) => KeyLookup::Absent,
        Some([only]) => KeyLookup::Matched(*only),
        Some(_) => KeyLookup::Ambiguous,
    }
}

fn resolve_row(by_nis: KeyLookup, by_nisn: KeyLookup) -> KeyLookup {
    match (by_nis, by_nisn) {
        (KeyLookup::Matched(a), KeyLookup::Matched(b)) if a == b => KeyLookup::Matched(a),
        (KeyLookup::Ambiguous, _)
        | (_, KeyLookup::Ambiguous)
        | (KeyLookup::Matched(_), KeyLookup::Matched(_)) => KeyLookup::Ambiguous,
        (KeyLookup::Matched(a), KeyLookup::Absent) => KeyLookup::Matched(a),
        (KeyLookup::Absent, other) => other,
    }
}

pub fn match_students(rows: &[StudentMatchRow], roster: &[RosterStudent]) -> StudentMatchResult {
    let by_nis = index_roster(roster, |s| s.nis.as_deref());
    let by_nisn = index_roster(roster, |s| s.nisn.as_deref());
    let mut matched: BTreeMap<u32, Uuid> = BTreeMap::new();
    let mut unmatched_rows = Vec::new();
    let mut ambiguous = BTreeSet::new();
    let mut first_row_by_enr: HashMap<Uuid, u32> = HashMap::new();

    for entry in rows {
        match resolve_row(
            lookup_student(&by_nis, &entry.nis),
            lookup_student(&by_nisn, &entry.nisn),
        ) {
            KeyLookup::Absent => unmatched_rows.push(entry.row),
            KeyLookup::Ambiguous => {
                ambiguous.insert(entry.row);
            }
            KeyLookup::Matched(enr_id) => {
                if let Some(first) = first_row_by_enr.get(&enr_id).copied() {
                    matched.remove(&first);
                    ambiguous.insert(first);
                    ambiguous.insert(entry.row);
                } else {
                    first_row_by_enr.insert(enr_id, entry.row);
                    matched.insert(entry.row, enr_id);
                }
            }
        }
    }

    let matched_ids: HashSet<Uuid> = matched.values().copied().collect();
    let missing = roster
        .iter()
        .filter(|s| !matched_ids.contains(&s.enrollment_id))
        .cloned()
        .collect();
    StudentMatchResult {
        matched,
        unmatched_rows,
        ambiguous_rows: ambiguous.into_iter().collect(),
        missing,
    }
}
