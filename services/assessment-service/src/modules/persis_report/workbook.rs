use std::collections::HashMap;
use std::io::{Cursor, Write as _};

use platform_core::error::AppError;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use super::domain::{MAX_UNPACKED_BYTES, not_a_package, package_error};
use super::package::{
    ABOUT_SHEET, FIRST_STUDENT_ROW, PackageFile, SCORES_SHEET, STUDENT_NUMBER_COLUMN,
};
use crate::shared::xlsx::cell_patch::{CellWriteTarget, CellWriteValue, RowTargets, patch_rows};
use crate::shared::xlsx::xml_sheet::{find_rows, parse_cells};
use crate::shared::xlsx::xml_text::{find_tag_start, read_attr};
use crate::shared::xlsx::xml_values::read_cell_text;
use crate::shared::xlsx::zip_archive::{
    DecompressionBudget, SheetPart, load_shared_strings, open_workbook_zip, read_zip_text,
    resolve_workbook_sheets, rewrite_zip_archive,
};

const BANDS_SHEET: &str = "Acuan Nilai";
const WORKBOOK_PART: &str = "xl/workbook.xml";
const TEACHER_ROW: u32 = 10;
const FIRST_BAND_ROW: u32 = 6;

pub(super) struct SubjectContent<'a> {
    pub teacher: &'a str,
    pub descriptions: &'a [String],
    pub scores: &'a HashMap<&'a str, i32>,
}

pub(super) type CategoriesByProgram<'a> = HashMap<&'a str, HashMap<&'a str, &'static str>>;

struct OpenWorkbook<'a> {
    archive: ZipArchive<Cursor<&'a [u8]>>,
    budget: DecompressionBudget,
    sheets: Vec<SheetPart>,
    strings: Vec<String>,
    patched: HashMap<String, String>,
}

impl<'a> OpenWorkbook<'a> {
    fn open(bytes: &'a [u8]) -> Result<Self, AppError> {
        let mut budget = DecompressionBudget::new(MAX_UNPACKED_BYTES);
        let mut archive = open_workbook_zip(bytes).map_err(package_error)?;
        let sheets = resolve_workbook_sheets(&mut archive, &mut budget).map_err(package_error)?;
        let strings = load_shared_strings(&mut archive, &mut budget).map_err(package_error)?;
        Ok(Self {
            archive,
            budget,
            sheets,
            strings,
            patched: HashMap::new(),
        })
    }

    fn part_of(&self, sheet_name: &str) -> Result<String, AppError> {
        self.sheets
            .iter()
            .find(|sheet| sheet.name == sheet_name)
            .map(|sheet| sheet.part_path.clone())
            .ok_or_else(not_a_package)
    }

    fn read(&mut self, part: &str) -> Result<String, AppError> {
        read_zip_text(&mut self.archive, part, &mut self.budget).map_err(package_error)
    }

    fn write_rows(&mut self, part: String, rows: &RowTargets) -> Result<(), AppError> {
        let xml = self.read(&part)?;
        let patched = patch_rows(&xml, rows).map_err(|_| not_a_package())?;
        self.patched.insert(part, patched);
        Ok(())
    }

    fn write_per_student(
        &mut self,
        part: String,
        (letter, col_num): (char, u32),
        value_of: impl Fn(&str) -> Option<CellWriteValue>,
    ) -> Result<(), AppError> {
        let xml = self.read(&part)?;
        let mut rows = RowTargets::new();
        for row in find_rows(&xml) {
            if row.row_number < FIRST_STUDENT_ROW {
                continue;
            }
            let number = parse_cells(row.span.inner_xml)
                .into_iter()
                .find(|cell| cell.col_num == STUDENT_NUMBER_COLUMN)
                .and_then(|cell| {
                    read_cell_text(cell.span.attrs, cell.span.inner_xml, &self.strings)
                });
            if let Some(payload) = number.and_then(|number| value_of(&number)) {
                rows.insert(
                    row.row_number,
                    vec![CellWriteTarget {
                        cell_ref: format!("{letter}{}", row.row_number),
                        col_num,
                        payload,
                    }],
                );
            }
        }
        let patched = patch_rows(&xml, &rows).map_err(|_| not_a_package())?;
        self.patched.insert(part, patched);
        Ok(())
    }

    fn finish(mut self) -> Result<Vec<u8>, AppError> {
        let xml = request_recalculation(&self.read(WORKBOOK_PART)?);
        self.patched.insert(WORKBOOK_PART.to_owned(), xml);
        rewrite_zip_archive(&mut self.archive, &self.patched).map_err(package_error)
    }
}

fn request_recalculation(xml: &str) -> String {
    const FLAG: &str = " fullCalcOnLoad=\"1\"";
    if let Some(start) = find_tag_start(xml, "calcPr", 0) {
        let name_end = start + "<calcPr".len();
        let tag_end = xml[start..].find('>').map_or(xml.len(), |at| start + at);
        let mut attrs = xml[name_end..tag_end].to_owned();
        if let Some(value) = read_attr(&attrs, "fullCalcOnLoad").map(str::to_owned) {
            attrs = attrs.replace(&format!(" fullCalcOnLoad=\"{value}\""), "");
        }
        return format!("{}{FLAG}{attrs}{}", &xml[..name_end], &xml[tag_end..]);
    }
    let Some(end) = find_tag_start(xml, "extLst", 0).or_else(|| xml.rfind("</")) else {
        return xml.to_owned();
    };
    format!("{}<calcPr{FLAG}/>{}", &xml[..end], &xml[end..])
}

fn text_row(row: u32, letter: char, col_num: u32, text: &str) -> (u32, Vec<CellWriteTarget>) {
    let target = CellWriteTarget {
        cell_ref: format!("{letter}{row}"),
        col_num,
        payload: CellWriteValue::Text(text.to_owned()),
    };
    (row, vec![target])
}

pub(super) fn fill_subject(
    bytes: &[u8],
    content: &SubjectContent<'_>,
) -> Result<Vec<u8>, AppError> {
    let mut book = OpenWorkbook::open(bytes)?;
    let teacher = RowTargets::from([text_row(TEACHER_ROW, 'B', 2, content.teacher)]);
    let about = book.part_of(ABOUT_SHEET)?;
    book.write_rows(about, &teacher)?;
    let sentences = (FIRST_BAND_ROW..)
        .zip(content.descriptions)
        .map(|(row, text)| text_row(row, 'D', 4, text))
        .collect();
    let bands = book.part_of(BANDS_SHEET)?;
    book.write_rows(bands, &sentences)?;
    let scores = book.part_of(SCORES_SHEET)?;
    book.write_per_student(scores, ('E', 5), |number| {
        content
            .scores
            .get(number)
            .copied()
            .map(CellWriteValue::Number)
    })?;
    book.finish()
}

pub(super) fn fill_programs(
    bytes: &[u8],
    categories: &CategoriesByProgram<'_>,
) -> Result<Vec<u8>, AppError> {
    let mut book = OpenWorkbook::open(bytes)?;
    for sheet in book.sheets.clone() {
        let code = sheet.name.split_whitespace().next().unwrap_or_default();
        let Some(by_number) = categories.get(code) else {
            continue;
        };
        book.write_per_student(sheet.part_path, ('G', 7), |number| {
            by_number
                .get(number)
                .map(|category| CellWriteValue::Text((*category).to_owned()))
        })?;
    }
    book.finish()
}

pub(super) fn write_zip(files: &[PackageFile]) -> Result<Vec<u8>, AppError> {
    let failed = |err: String| AppError::internal(format!("zip write error: {err}"));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    for file in files {
        writer
            .start_file(&file.path, options)
            .map_err(|err| failed(err.to_string()))?;
        writer
            .write_all(&file.bytes)
            .map_err(|err| failed(err.to_string()))?;
    }
    let out = writer.finish().map_err(|err| failed(err.to_string()))?;
    Ok(out.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excel_is_asked_to_recalculate_whatever_the_workbook_says() {
        for (before, after) in [
            (
                r#"<workbook><calcPr calcId="1"/></workbook>"#,
                r#"<workbook><calcPr fullCalcOnLoad="1" calcId="1"/></workbook>"#,
            ),
            (
                r#"<workbook><calcPr calcId="1" fullCalcOnLoad="0"/></workbook>"#,
                r#"<workbook><calcPr fullCalcOnLoad="1" calcId="1"/></workbook>"#,
            ),
            (
                "<workbook><sheets/><extLst/></workbook>",
                r#"<workbook><sheets/><calcPr fullCalcOnLoad="1"/><extLst/></workbook>"#,
            ),
            (
                "<workbook><sheets/></workbook>",
                r#"<workbook><sheets/><calcPr fullCalcOnLoad="1"/></workbook>"#,
            ),
        ] {
            assert_eq!(request_recalculation(before), after);
        }
    }
}
