use std::collections::BTreeMap;

use platform_core::error::AppError;

use crate::shared::xlsx::cell_patch::{CellWriteTarget, CellWriteValue, RowTargets, patch_rows};

#[derive(Debug, Clone)]
pub(super) struct RdmSheetPatch {
    pub sheet_name: String,
    pub name: String,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub scores: BTreeMap<u32, i32>,
}

fn build_row_targets(patch: &RdmSheetPatch) -> RowTargets {
    let mut by_row = RowTargets::new();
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
    patch_rows(sheet_xml, &build_row_targets(patch)).map_err(|row| {
        AppError::bad_request("RDM_TEMPLATE_ROW_MISSING")
            .with("row", row)
            .with("sheet", &patch.sheet_name)
    })
}
