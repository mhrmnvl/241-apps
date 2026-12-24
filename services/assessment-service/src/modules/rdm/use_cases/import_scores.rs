use std::collections::{BTreeMap, HashMap};

use uuid::Uuid;

use super::super::domain::{from_rdm_value, is_rdm_no_op};
use super::super::dtos::RdmImportRowIssueDto;
use super::super::workbook_reader::{RdmParsedCellValue, RdmWorkbookRow};
use crate::modules::assessment::score_writer::ScoreRow;

pub(super) struct SheetScoreSummary {
    pub has_valid_score: bool,
    pub unchanged: usize,
    pub scores: Vec<ScoreRow>,
    pub score_rows: Vec<u32>,
}

pub(super) fn collect_sheet_scores(
    sheet_name: &str,
    rows: &[RdmWorkbookRow],
    matched: &BTreeMap<u32, Uuid>,
    existing_scores: Option<&HashMap<Uuid, f64>>,
    max_score: f64,
    invalid_values: &mut Vec<RdmImportRowIssueDto>,
) -> SheetScoreSummary {
    let mut has_valid_score = false;
    let mut unchanged = 0_usize;
    let mut scores = Vec::new();
    let mut score_rows = Vec::new();
    for row in rows {
        match row.score {
            RdmParsedCellValue::Empty => {}
            RdmParsedCellValue::Invalid => {
                invalid_values.push(RdmImportRowIssueDto {
                    sheet_name: sheet_name.to_owned(),
                    row: row.row,
                });
            }
            RdmParsedCellValue::Valid(value) => {
                has_valid_score = true;
                if let Some(&enr_id) = matched.get(&row.row) {
                    let stored = existing_scores.and_then(|m| m.get(&enr_id).copied());
                    if is_rdm_no_op(stored, value, max_score) {
                        unchanged += 1;
                    } else {
                        scores.push(ScoreRow::score(enr_id, from_rdm_value(value, max_score)));
                        score_rows.push(row.row);
                    }
                }
            }
        }
    }
    SheetScoreSummary {
        has_valid_score,
        unchanged,
        scores,
        score_rows,
    }
}
