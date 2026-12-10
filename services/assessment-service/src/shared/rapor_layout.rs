use std::collections::HashMap;
use std::hash::BuildHasher;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

pub use super::rapor_layout_words::{
    class_name_with_words, number_to_indonesian_words, phase_of_grade_level,
};
use crate::shared::types::{PredicateLetter, ScaleBand};

const PAI: &str = "Pendidikan Agama Islam";
const MUATAN_LOKAL: &str = "Muatan Lokal";
const KEPESANTRENAN: &str = "Mapel Kepesantrenan";

const NILAI_STRUCTURE: [(&str, Option<&str>); 17] = [
    ("al-qur'an hadits", Some(PAI)),
    ("akidah akhlak", Some(PAI)),
    ("fikih", Some(PAI)),
    ("sejarah kebudayaan islam", Some(PAI)),
    ("bahasa arab", None),
    ("pendidikan pancasila dan kewarganegaraan", None),
    ("bahasa indonesia", None),
    ("matematika", None),
    ("ilmu pengetahuan alam", None),
    ("ilmu pengetahuan sosial", None),
    ("bahasa inggris", None),
    ("pendidikan jasmani, olahraga, dan kesehatan", None),
    ("informatika", None),
    ("seni dan budaya", None),
    ("prakarya", None),
    ("bahasa sunda", Some(MUATAN_LOKAL)),
    ("tahfidz", Some(MUATAN_LOKAL)),
];

pub static DEFAULT_CONDUCT_SCALE: LazyLock<[ScaleBand; 4]> = LazyLock::new(|| {
    [
        ScaleBand {
            min_score: 90.0,
            letter: PredicateLetter::A,
            label: "Sangat Baik".to_owned(),
        },
        ScaleBand {
            min_score: 80.0,
            letter: PredicateLetter::B,
            label: "Baik".to_owned(),
        },
        ScaleBand {
            min_score: 70.0,
            letter: PredicateLetter::C,
            label: "Cukup".to_owned(),
        },
        ScaleBand {
            min_score: 0.0,
            letter: PredicateLetter::D,
            label: "Kurang".to_owned(),
        },
    ]
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubjectPlacement {
    pub parent_label: Option<String>,
    pub sort_order: i32,
}

pub trait ArrangeableSubject {
    fn subject_id(&self) -> Uuid;
    fn subject_name(&self) -> &str;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ArrangedEntry<T> {
    pub number: usize,
    pub parent_label: Option<String>,
    pub letter: Option<String>,
    pub subject: T,
}

#[derive(Hash, PartialEq, Eq)]
enum BlockKey {
    Parent(String),
    Single(Uuid),
}

struct PlacedSubject<T> {
    parent_label: Option<String>,
    sort_order: i32,
    subject: T,
}

fn group_letter(index: usize) -> String {
    match u8::try_from(index) {
        Ok(offset) if offset < 26 => String::from(char::from(b'a' + offset)),
        _ => format!("z{}", index + 1),
    }
}

fn sort_placed<T: ArrangeableSubject>(items: &mut [PlacedSubject<T>]) {
    items.sort_by(|a, b| {
        a.sort_order
            .cmp(&b.sort_order)
            .then_with(|| {
                a.subject
                    .subject_name()
                    .to_lowercase()
                    .cmp(&b.subject.subject_name().to_lowercase())
            })
            .then_with(|| a.subject.subject_name().cmp(b.subject.subject_name()))
    });
}

pub fn arrange_subjects<T: ArrangeableSubject, S: BuildHasher>(
    subjects: Vec<T>,
    placements: &HashMap<Uuid, SubjectPlacement, S>,
) -> Vec<ArrangedEntry<T>> {
    let mut sorted: Vec<PlacedSubject<T>> = subjects
        .into_iter()
        .map(|subject| {
            let placement = placements.get(&subject.subject_id());
            PlacedSubject {
                parent_label: placement.and_then(|item| item.parent_label.clone()),
                sort_order: placement.map_or(i32::MAX, |item| item.sort_order),
                subject,
            }
        })
        .collect();
    sort_placed(&mut sorted);
    let mut blocks: Vec<Vec<PlacedSubject<T>>> = Vec::new();
    let mut block_idx: HashMap<BlockKey, usize> = HashMap::new();
    for item in sorted {
        let key = match &item.parent_label {
            Some(label) => BlockKey::Parent(label.clone()),
            None => BlockKey::Single(item.subject.subject_id()),
        };
        if let Some(&pos) = block_idx.get(&key) {
            blocks[pos].push(item);
        } else {
            block_idx.insert(key, blocks.len());
            blocks.push(vec![item]);
        }
    }
    blocks
        .into_iter()
        .enumerate()
        .flat_map(|(pos, block)| {
            block.into_iter().enumerate().map(move |(idx, item)| {
                let letter = item.parent_label.as_ref().map(|_| group_letter(idx));
                ArrangedEntry {
                    number: pos + 1,
                    parent_label: item.parent_label,
                    letter,
                    subject: item.subject,
                }
            })
        })
        .collect()
}

pub fn arrange_nilai_subjects<T: ArrangeableSubject>(subjects: Vec<T>) -> Vec<ArrangedEntry<T>> {
    let mut placements = HashMap::new();
    let unlisted_order = i32::try_from(NILAI_STRUCTURE.len()).unwrap_or(17);
    for subject in &subjects {
        let normalized = subject
            .subject_name()
            .trim()
            .to_lowercase()
            .replace("fiqih", "fikih");
        let placement = match NILAI_STRUCTURE
            .iter()
            .position(|(name, _)| *name == normalized)
        {
            Some(pos) => SubjectPlacement {
                parent_label: NILAI_STRUCTURE[pos].1.map(str::to_owned),
                sort_order: i32::try_from(pos).unwrap_or(unlisted_order),
            },
            None => SubjectPlacement {
                parent_label: Some(KEPESANTRENAN.to_owned()),
                sort_order: unlisted_order,
            },
        };
        placements.insert(subject.subject_id(), placement);
    }
    arrange_subjects(subjects, &placements)
}

pub fn band_for_score(score: f64, bands: &[ScaleBand]) -> ScaleBand {
    let mut sorted = bands.to_vec();
    sorted.sort_by(|a, b| b.min_score.total_cmp(&a.min_score));
    sorted
        .iter()
        .find(|band| score >= band.min_score)
        .or_else(|| sorted.last())
        .cloned()
        .unwrap_or_else(|| DEFAULT_CONDUCT_SCALE[3].clone())
}
