use chrono::NaiveDate;
use uuid::Uuid;

use crate::shared::enums::ParentRelation;

pub const LIFE_STATUS_ALIVE: &str = "Masih hidup";

pub trait GuardianCandidate {
    fn relation(&self) -> ParentRelation;
    fn is_primary_flag(&self) -> Option<bool>;
    fn set_primary_flag(&mut self, primary: bool);
}

#[derive(Debug, Clone)]
pub struct ParentFacts<'a> {
    pub relation: ParentRelation,
    pub name: &'a str,
    pub nik: Option<&'a str>,
    pub birth_place: Option<&'a str>,
    pub birth_date: Option<NaiveDate>,
    pub occupation_id: Option<Uuid>,
    pub phone: Option<&'a str>,
    pub life_status_id: Option<Uuid>,
    pub is_primary: bool,
}

const fn who_label(relation: ParentRelation) -> &'static str {
    match relation {
        ParentRelation::Father => "ayah",
        ParentRelation::Mother => "ibu",
        ParentRelation::Guardian => "wali",
    }
}

fn has_text(val: Option<&str>) -> bool {
    val.is_some_and(|s| !s.trim().is_empty())
}

pub fn settle_guardian<T: GuardianCandidate>(parents: Vec<T>) -> Vec<T> {
    let chosen = parents
        .iter()
        .find(|parent| parent.is_primary_flag() == Some(true))
        .map_or_else(
            || {
                if parents
                    .iter()
                    .any(|parent| parent.relation() == ParentRelation::Guardian)
                {
                    ParentRelation::Guardian
                } else {
                    ParentRelation::Father
                }
            },
            GuardianCandidate::relation,
        );
    parents
        .into_iter()
        .filter(|parent| {
            parent.relation() != ParentRelation::Guardian || chosen == ParentRelation::Guardian
        })
        .map(|mut parent| {
            let primary = parent.relation() == chosen;
            parent.set_primary_flag(primary);
            parent
        })
        .collect()
}

fn check_primary_guardian<'a, F>(
    guardian: &ParentFacts<'_>,
    status_name: &F,
    gaps: &mut Vec<String>,
) where
    F: Fn(Option<Uuid>) -> Option<&'a str>,
{
    let required = [
        (!guardian.name.trim().is_empty(), "Nama"),
        (has_text(guardian.nik), "NIK"),
        (has_text(guardian.birth_place), "Tempat lahir"),
        (guardian.birth_date.is_some(), "Tanggal lahir"),
        (guardian.occupation_id.is_some(), "Pekerjaan"),
        (has_text(guardian.phone), "No. HP"),
    ];
    for (present, label) in required {
        if !present {
            gaps.push(format!("{label} wali"));
        }
    }
    if guardian.relation != ParentRelation::Guardian
        && status_name(guardian.life_status_id) != Some(LIFE_STATUS_ALIVE)
    {
        gaps.push("Wali harus ayah/ibu yang masih hidup atau orang lain".to_owned());
    }
}

pub fn parent_gaps<'a, F>(
    parents: &[ParentFacts<'_>],
    student_nik: Option<&str>,
    status_name: F,
) -> Vec<String>
where
    F: Fn(Option<Uuid>) -> Option<&'a str>,
{
    let mut gaps = Vec::new();
    match parents.iter().find(|parent| parent.is_primary) {
        Some(guardian) => check_primary_guardian(guardian, &status_name, &mut gaps),
        None => gaps.push("Wali santri".to_owned()),
    }
    for parent in parents {
        if parent.relation != ParentRelation::Guardian
            && !parent.is_primary
            && !has_text(parent.nik)
            && status_name(parent.life_status_id) == Some(LIFE_STATUS_ALIVE)
        {
            gaps.push(format!("NIK {}", who_label(parent.relation)));
        }
    }
    let mut owners: Vec<(&'static str, &str)> = Vec::new();
    if let Some(nik) = student_nik.map(str::trim).filter(|s| !s.is_empty()) {
        owners.push(("santri", nik));
    }
    for parent in parents {
        if let Some(nik) = parent.nik.map(str::trim).filter(|s| !s.is_empty()) {
            owners.push((who_label(parent.relation), nik));
        }
    }
    for (at, &(who, nik)) in owners.iter().enumerate() {
        for &(other, other_nik) in &owners[at + 1..] {
            if nik == other_nik {
                gaps.push(format!("NIK {who} sama dengan NIK {other}"));
            }
        }
    }
    gaps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct Cand {
        rel: ParentRelation,
        primary: Option<bool>,
    }

    impl GuardianCandidate for Cand {
        fn relation(&self) -> ParentRelation {
            self.rel
        }
        fn is_primary_flag(&self) -> Option<bool> {
            self.primary
        }
        fn set_primary_flag(&mut self, primary: bool) {
            self.primary = Some(primary);
        }
    }

    #[test]
    fn settle_guardian_selects_primary_and_filters_non_primary_guardian() {
        let settled = settle_guardian(vec![
            Cand {
                rel: ParentRelation::Father,
                primary: None,
            },
            Cand {
                rel: ParentRelation::Mother,
                primary: Some(true),
            },
            Cand {
                rel: ParentRelation::Guardian,
                primary: Some(false),
            },
        ]);
        assert_eq!(
            settled,
            vec![
                Cand {
                    rel: ParentRelation::Father,
                    primary: Some(false)
                },
                Cand {
                    rel: ParentRelation::Mother,
                    primary: Some(true)
                },
            ]
        );
    }

    #[test]
    fn settle_guardian_falls_back_to_guardian_then_father() {
        let fallback_guardian = settle_guardian(vec![
            Cand {
                rel: ParentRelation::Father,
                primary: None,
            },
            Cand {
                rel: ParentRelation::Guardian,
                primary: None,
            },
        ]);
        assert_eq!(fallback_guardian[0].primary, Some(false));
        assert_eq!(fallback_guardian[1].primary, Some(true));

        let fallback_father = settle_guardian(vec![
            Cand {
                rel: ParentRelation::Father,
                primary: None,
            },
            Cand {
                rel: ParentRelation::Mother,
                primary: None,
            },
        ]);
        assert_eq!(fallback_father[0].primary, Some(true));
        assert_eq!(fallback_father[1].primary, Some(false));
    }

    #[test]
    fn parent_gaps_checks_missing_guardian_and_alive_parent_nik() {
        let alive = Uuid::new_v4();
        let dead = Uuid::new_v4();
        let status = |id: Option<Uuid>| match id {
            Some(x) if x == alive => Some(LIFE_STATUS_ALIVE),
            Some(x) if x == dead => Some("Sudah meninggal"),
            _ => None,
        };
        assert_eq!(
            parent_gaps(&[], Some("3201000000000001"), status),
            vec!["Wali santri"]
        );

        let gaps = parent_gaps(
            &[
                ParentFacts {
                    relation: ParentRelation::Father,
                    name: "",
                    nik: None,
                    birth_place: None,
                    birth_date: None,
                    occupation_id: None,
                    phone: None,
                    life_status_id: Some(dead),
                    is_primary: true,
                },
                ParentFacts {
                    relation: ParentRelation::Mother,
                    name: "Siti",
                    nik: None,
                    birth_place: None,
                    birth_date: None,
                    occupation_id: None,
                    phone: None,
                    life_status_id: Some(alive),
                    is_primary: false,
                },
            ],
            Some("3201000000000001"),
            status,
        );
        assert!(gaps.contains(&"Nama wali".to_owned()));
        assert!(gaps.contains(&"NIK wali".to_owned()));
        assert!(gaps.contains(&"Wali harus ayah/ibu yang masih hidup atau orang lain".to_owned()));
        assert!(gaps.contains(&"NIK ibu".to_owned()));
    }

    #[test]
    fn parent_gaps_detects_intra_application_duplicate_niks() {
        let alive = Uuid::new_v4();
        let job = Uuid::new_v4();
        let bd = NaiveDate::from_ymd_opt(1980, 1, 1);
        let status = |id: Option<Uuid>| (id == Some(alive)).then_some(LIFE_STATUS_ALIVE);
        let mk = |rel, phone, primary| ParentFacts {
            relation: rel,
            name: "Nama",
            nik: Some("3201000000000001"),
            birth_place: Some("Bandung"),
            birth_date: bd,
            occupation_id: Some(job),
            phone: Some(phone),
            life_status_id: Some(alive),
            is_primary: primary,
        };
        let dup_nik = parent_gaps(
            &[
                mk(ParentRelation::Father, "081234567890", true),
                mk(ParentRelation::Mother, "081234567891", false),
            ],
            Some("3201000000000001"),
            status,
        );
        assert!(dup_nik.contains(&"NIK santri sama dengan NIK ayah".to_owned()));
        assert!(dup_nik.contains(&"NIK santri sama dengan NIK ibu".to_owned()));
        assert!(dup_nik.contains(&"NIK ayah sama dengan NIK ibu".to_owned()));
    }
}
