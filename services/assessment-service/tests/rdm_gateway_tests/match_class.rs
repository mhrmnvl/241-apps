use assessment_service::modules::rdm::gateway::RdmClassEntry;
use assessment_service::modules::rdm::match_class::{RdmClassMatch, match_rdm_class};

#[test]
fn match_rdm_class_normalizes_names_and_refuses_a_subject_it_cannot_match() {
    let entry = |id: &str, cls: &str, sub: &str| RdmClassEntry {
        rdm_class_id: id.to_owned(),
        class_name: cls.to_owned(),
        subject_name: sub.to_owned(),
    };
    let entries = vec![
        entry("a", "VIII.A", "Seni dan Budaya"),
        entry("b", "IX.A", "Informatika"),
    ];
    assert_eq!(
        match_rdm_class(&entries, "ix-a", " informatika "),
        RdmClassMatch::Matched(entries[1].clone())
    );
    assert_eq!(
        match_rdm_class(&entries, "VIII-A", "Prakarya"),
        RdmClassMatch::None {
            offered: entries.clone()
        }
    );
    let single = vec![entry("a", "VIII.A", "Seni dan Budaya")];
    assert_eq!(
        match_rdm_class(&single, "VIII-A", "seni dan budaya"),
        RdmClassMatch::Matched(single[0].clone())
    );
    assert_eq!(
        match_rdm_class(&entries, "IX.B", "Informatika"),
        RdmClassMatch::None {
            offered: entries.clone()
        }
    );
    let dup = vec![
        entry("a", "VIII.A", "Seni"),
        entry("b", "VIII.A", "Informatika"),
    ];
    assert_eq!(
        match_rdm_class(&dup, "VIII-A", "Prakarya"),
        RdmClassMatch::Ambiguous { offered: dup }
    );
}
