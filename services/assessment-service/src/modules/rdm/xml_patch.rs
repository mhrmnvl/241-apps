use std::collections::{BTreeMap, HashMap, HashSet};

use platform_core::error::AppError;

use super::xml_sheet::{find_rows, parse_cells};
use super::xml_text::{escape_xml, read_attr};

#[derive(Debug, Clone)]
pub(super) enum CellWriteValue {
    Text(String),
    Number(i32),
}

#[derive(Debug, Clone)]
pub(super) struct CellWriteTarget {
    pub cell_ref: String,
    pub col_num: u32,
    pub payload: CellWriteValue,
}

#[derive(Debug, Clone)]
pub(super) struct RdmSheetPatch {
    pub sheet_name: String,
    pub name: String,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub scores: BTreeMap<u32, i32>,
}

fn format_cell_xml(cell_ref: &str, style_value: Option<&str>, payload: &CellWriteValue) -> String {
    let style_attr = style_value.map_or_else(String::new, |s| format!(" s=\"{s}\""));
    match payload {
        CellWriteValue::Text(value) => format!(
            "<c r=\"{cell_ref}\"{style_attr} t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
            escape_xml(value)
        ),
        CellWriteValue::Number(value) => {
            format!("<c r=\"{cell_ref}\"{style_attr}><v>{value}</v></c>")
        }
    }
}

pub(super) fn patch_row_body(row_body: &str, targets: &[CellWriteTarget]) -> String {
    let existing = parse_cells(row_body);
    let existing_refs: HashSet<&str> = existing.iter().map(|c| c.cell_ref).collect();
    let target_by_ref: HashMap<&str, &CellWriteTarget> =
        targets.iter().map(|t| (t.cell_ref.as_str(), t)).collect();
    let mut inserts: Vec<&CellWriteTarget> = targets
        .iter()
        .filter(|t| !existing_refs.contains(t.cell_ref.as_str()))
        .collect();
    inserts.sort_by_key(|t| t.col_num);

    let mut out = String::with_capacity(row_body.len() + 64);
    let mut insert_idx = 0;
    let mut cursor = 0;

    for cell in &existing {
        out.push_str(&row_body[cursor..cell.span.start]);
        while let Some(next_ins) = inserts.get(insert_idx) {
            if next_ins.col_num >= cell.col_num {
                break;
            }
            out.push_str(&format_cell_xml(
                &next_ins.cell_ref,
                None,
                &next_ins.payload,
            ));
            insert_idx += 1;
        }
        if let Some(replacement) = target_by_ref.get(cell.cell_ref) {
            out.push_str(&format_cell_xml(
                cell.cell_ref,
                read_attr(cell.span.attrs, "s"),
                &replacement.payload,
            ));
        } else {
            out.push_str(cell.span.raw);
        }
        cursor = cell.span.end;
    }

    out.push_str(&row_body[cursor..]);
    for item in &inserts[insert_idx..] {
        out.push_str(&format_cell_xml(&item.cell_ref, None, &item.payload));
    }
    out
}

fn build_row_targets(patch: &RdmSheetPatch) -> BTreeMap<u32, Vec<CellWriteTarget>> {
    let mut by_row: BTreeMap<u32, Vec<CellWriteTarget>> = BTreeMap::new();
    by_row.entry(2).or_default().push(CellWriteTarget {
        cell_ref: "B2".to_owned(),
        col_num: 2,
        payload: CellWriteValue::Text(patch.name.clone()),
    });
    if let Some(material) = &patch.material {
        by_row.entry(3).or_default().push(CellWriteTarget {
            cell_ref: "B3".to_owned(),
            col_num: 2,
            payload: CellWriteValue::Text(material.clone()),
        });
    }
    if let Some(kktp) = patch.kktp {
        by_row.entry(5).or_default().push(CellWriteTarget {
            cell_ref: "C5".to_owned(),
            col_num: 3,
            payload: CellWriteValue::Number(kktp),
        });
    }
    for (&row_num, &value) in &patch.scores {
        by_row.entry(row_num).or_default().push(CellWriteTarget {
            cell_ref: format!("F{row_num}"),
            col_num: 6,
            payload: CellWriteValue::Number(value),
        });
    }
    by_row
}

pub(super) fn patch_sheet_xml(sheet_xml: &str, patch: &RdmSheetPatch) -> Result<String, AppError> {
    let row_targets = build_row_targets(patch);
    let parsed_rows = find_rows(sheet_xml);
    let existing_rows: HashSet<u32> = parsed_rows.iter().map(|r| r.row_number).collect();

    for row_num in row_targets.keys() {
        if !existing_rows.contains(row_num) {
            return Err(AppError::bad_request(format!(
                "Baris {row_num} tidak ditemukan pada sheet \"{}\"",
                patch.sheet_name
            )));
        }
    }

    let mut out = String::with_capacity(sheet_xml.len() + 256);
    let mut cursor = 0;
    for row in &parsed_rows {
        let Some(targets) = row_targets.get(&row.row_number) else {
            continue;
        };
        out.push_str(&sheet_xml[cursor..row.span.start]);
        out.push_str(&row.span.open_tag_prefix);
        out.push_str(&patch_row_body(row.span.inner_xml, targets));
        out.push_str("</row>");
        cursor = row.span.end;
    }
    out.push_str(&sheet_xml[cursor..]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patch_row_body_preserves_style_and_inserts_in_column_order() {
        let row = "<c r=\"A7\"><v>1</v></c><c r=\"E7\" s=\"5\" t=\"inlineStr\"><is><t>Ahmad</t></is></c><c r=\"G7\"><v>0</v></c>";
        let patched = patch_row_body(
            row,
            &[
                CellWriteTarget {
                    cell_ref: "F7".to_owned(),
                    col_num: 6,
                    payload: CellWriteValue::Number(88),
                },
                CellWriteTarget {
                    cell_ref: "E7".to_owned(),
                    col_num: 5,
                    payload: CellWriteValue::Text("A & <B>".to_owned()),
                },
            ],
        );
        assert!(patched.contains("<c r=\"E7\" s=\"5\" t=\"inlineStr\"><is><t xml:space=\"preserve\">A &amp; &lt;B&gt;</t></is></c>"));
        let f7_pos = patched.find("r=\"F7\"");
        let g7_pos = patched.find("r=\"G7\"");
        assert!(f7_pos.is_some() && g7_pos.is_some() && f7_pos < g7_pos);
    }
}
