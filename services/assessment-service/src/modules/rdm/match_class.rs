use super::gateway::RdmClassEntry;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RdmClassMatch {
    Matched(RdmClassEntry),
    None { offered: Vec<RdmClassEntry> },
    Ambiguous { offered: Vec<RdmClassEntry> },
}

fn class_key(name: &str) -> String {
    name.chars()
        .filter(|ch| !ch.is_whitespace() && *ch != '.' && *ch != '-')
        .flat_map(char::to_lowercase)
        .collect()
}

fn subject_key(name: &str) -> String {
    name.trim().to_lowercase()
}

pub fn match_rdm_class(
    entries: &[RdmClassEntry],
    class_name: &str,
    subject_name: &str,
) -> RdmClassMatch {
    let target_class = class_key(class_name);
    let target_subject = subject_key(subject_name);
    let in_class: Vec<&RdmClassEntry> = entries
        .iter()
        .filter(|entry| class_key(&entry.class_name) == target_class)
        .collect();
    let found: Vec<&RdmClassEntry> = in_class
        .iter()
        .copied()
        .filter(|entry| subject_key(&entry.subject_name) == target_subject)
        .collect();
    if found.len() == 1 {
        return RdmClassMatch::Matched(found[0].clone());
    }
    if found.is_empty() && in_class.len() == 1 {
        return RdmClassMatch::Matched(in_class[0].clone());
    }
    if found.len() > 1 || in_class.len() > 1 {
        RdmClassMatch::Ambiguous {
            offered: entries.to_vec(),
        }
    } else {
        RdmClassMatch::None {
            offered: entries.to_vec(),
        }
    }
}
