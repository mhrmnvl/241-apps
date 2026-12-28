use std::collections::HashSet;

const REGIONS: &str = include_str!("../data/regions.tsv");

#[test]
fn the_shipped_file_names_every_parent_before_its_children() {
    let mut known = HashSet::new();
    let mut orphans = Vec::new();
    for line in REGIONS.lines() {
        let mut fields = line.split('\t');
        let code = fields.next().unwrap_or_default();
        let parent = fields.nth(2).unwrap_or_default();
        if !parent.is_empty() && !known.contains(parent) {
            orphans.push(code);
        }
        known.insert(code);
    }
    assert!(known.len() > 90_000, "{} regions", known.len());
    assert_eq!(orphans, Vec::<&str>::new());
}
