use std::collections::HashMap;

use platform_core::error::Refusal;

use super::super::domain::{BulkImportEmployeeRowDto, normalize_optional};

#[derive(Default)]
pub(super) struct SeenKeys {
    username: HashMap<String, usize>,
    nip: HashMap<String, usize>,
    nuptk: HashMap<String, usize>,
    nik: HashMap<String, usize>,
}

fn find_key(map: &HashMap<String, usize>, raw: Option<&str>) -> Option<(String, usize)> {
    let key = normalize_optional(raw)?;
    let &first_row = map.get(&key)?;
    Some((key, first_row))
}

fn insert_if_absent(map: &mut HashMap<String, usize>, raw: Option<&str>, row_num: usize) {
    if let Some(key) = normalize_optional(raw) {
        map.entry(key).or_insert(row_num);
    }
}

impl SeenKeys {
    pub(super) fn find_username(&self, raw: &str) -> Option<usize> {
        find_key(&self.username, Some(&raw.to_lowercase())).map(|(_, row)| row)
    }

    pub(super) fn find_conflict(
        &self,
        dto: &BulkImportEmployeeRowDto,
    ) -> Option<(&'static str, String, usize)> {
        [
            ("nip", dto.nip.as_deref(), &self.nip),
            ("nuptk", dto.nuptk.as_deref(), &self.nuptk),
            ("nik", Some(dto.nik.as_str()), &self.nik),
        ]
        .into_iter()
        .find_map(|(field, raw, map)| {
            let (val, first_row) = find_key(map, raw)?;
            Some((field, val, first_row))
        })
    }

    pub(super) fn record(&mut self, dto: &BulkImportEmployeeRowDto, row_num: usize) {
        insert_if_absent(
            &mut self.username,
            Some(&dto.username.to_lowercase()),
            row_num,
        );
        insert_if_absent(&mut self.nip, dto.nip.as_deref(), row_num);
        insert_if_absent(&mut self.nuptk, dto.nuptk.as_deref(), row_num);
        insert_if_absent(&mut self.nik, Some(&dto.nik), row_num);
    }
}

pub(super) fn duplicate_in_file(field: &str, value: &str, first_row: usize) -> Refusal {
    Refusal::new("DUPLICATE_IN_FILE")
        .with("field", field)
        .with("value", value)
        .with("row", first_row)
}
