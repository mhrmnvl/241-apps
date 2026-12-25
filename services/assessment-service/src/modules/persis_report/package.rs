use std::collections::{BTreeMap, HashMap};
use std::io::Cursor;

use platform_core::error::AppError;
use serde::Deserialize;
use zip::ZipArchive;

use super::domain::{MAX_UNPACKED_BYTES, not_a_package, package_error};
use crate::shared::xlsx::xml_sheet::{find_rows, parse_cells};
use crate::shared::xlsx::xml_values::read_cell_text;
use crate::shared::xlsx::zip_archive::{
    DecompressionBudget, load_shared_strings, open_workbook_zip, read_zip_bytes, read_zip_text,
    resolve_workbook_sheets,
};

pub(super) const ABOUT_SHEET: &str = "Deskripsi Mapel";
pub(super) const SCORES_SHEET: &str = "Nilai Mapel";
pub(super) const STUDENT_NUMBER_COLUMN: u32 = 3;
pub(super) const FIRST_STUDENT_ROW: u32 = 2;

const TEMPLATE_VERSION: i64 = 3;
const MAX_CODE_LENGTH: usize = 32;
const SUBJECT_CODE_CELL: (u32, u32) = (7, 6);

type SheetCells = BTreeMap<(u32, u32), String>;

pub(super) struct PackageFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

pub(super) struct PackageSubject {
    pub name: String,
    pub file: PackageFile,
}

#[derive(Deserialize)]
pub(super) struct PackageProgram {
    pub code: String,
    pub name: String,
    #[serde(default = "applies_by_default")]
    pub applicable: bool,
}

pub(super) struct PersisPackage {
    pub code: String,
    pub class_name: String,
    pub academic_year: String,
    pub semester: String,
    pub subjects: Vec<PackageSubject>,
    pub programs: Vec<PackageProgram>,
    pub program_file: PackageFile,
    pub student_numbers: Vec<String>,
}

const fn applies_by_default() -> bool {
    true
}

#[derive(Deserialize)]
struct ManifestFile {
    manifest: Manifest,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    package_code: String,
    class_name: String,
    academic_year: String,
    semester: String,
    template_version: i64,
    subjects: Vec<ManifestSubject>,
    programs: Vec<PackageProgram>,
}

#[derive(Deserialize)]
struct ManifestSubject {
    code: String,
    name: String,
}

fn parse_manifest(text: &str) -> Result<Manifest, AppError> {
    let manifest = serde_json::from_str::<ManifestFile>(text)
        .map_err(|_| not_a_package())?
        .manifest;
    let code_length = manifest.package_code.chars().count();
    if manifest.template_version != TEMPLATE_VERSION
        || !(1..=MAX_CODE_LENGTH).contains(&code_length)
    {
        return Err(not_a_package());
    }
    Ok(manifest)
}

fn read_sheet(
    workbook: &[u8],
    sheet_name: &str,
    budget: &mut DecompressionBudget,
) -> Result<SheetCells, AppError> {
    let mut archive = open_workbook_zip(workbook).map_err(package_error)?;
    let sheets = resolve_workbook_sheets(&mut archive, budget).map_err(package_error)?;
    let sheet = sheets
        .iter()
        .find(|part| part.name == sheet_name)
        .ok_or_else(not_a_package)?;
    let strings = load_shared_strings(&mut archive, budget).map_err(package_error)?;
    let xml = read_zip_text(&mut archive, &sheet.part_path, budget).map_err(package_error)?;
    let mut cells = SheetCells::new();
    for row in find_rows(&xml) {
        for cell in parse_cells(row.span.inner_xml) {
            if let Some(text) = read_cell_text(cell.span.attrs, cell.span.inner_xml, &strings) {
                cells.insert((row.row_number, cell.col_num), text);
            }
        }
    }
    Ok(cells)
}

fn workbook_names(
    archive: &ZipArchive<Cursor<&[u8]>>,
    folder: &str,
) -> Result<Vec<String>, AppError> {
    let mut names = Vec::new();
    for name in archive.file_names() {
        let name = name.map_err(|_| not_a_package())?;
        let inside = name
            .strip_prefix(folder)
            .and_then(|rest| rest.strip_prefix('/'));
        if inside.is_some_and(|file| {
            !file.contains('/')
                && file
                    .strip_suffix(".xlsx")
                    .is_some_and(|base| !base.is_empty())
        }) {
            names.push(name.into_owned());
        }
    }
    Ok(names)
}

fn read_file(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    path: String,
    budget: &mut DecompressionBudget,
) -> Result<PackageFile, AppError> {
    let bytes = read_zip_bytes(archive, &path, budget).map_err(package_error)?;
    Ok(PackageFile { path, bytes })
}

fn read_subjects(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    listed: Vec<ManifestSubject>,
    budget: &mut DecompressionBudget,
) -> Result<Vec<PackageSubject>, AppError> {
    let mut by_code = HashMap::new();
    for path in workbook_names(archive, "Mapel")? {
        let file = read_file(archive, path, budget)?;
        let mut cells = read_sheet(&file.bytes, ABOUT_SHEET, budget)?;
        if let Some(code) = cells.remove(&SUBJECT_CODE_CELL) {
            by_code.insert(code, file);
        }
    }
    listed
        .into_iter()
        .map(|subject| {
            let file = by_code.remove(&subject.code).ok_or_else(not_a_package)?;
            Ok(PackageSubject {
                name: subject.name,
                file,
            })
        })
        .collect()
}

fn read_with_budget(bytes: &[u8], max_unpacked: usize) -> Result<PersisPackage, AppError> {
    let mut budget = DecompressionBudget::new(max_unpacked);
    let mut archive = open_workbook_zip(bytes).map_err(package_error)?;
    let text = read_zip_text(&mut archive, "manifest.json", &mut budget).map_err(package_error)?;
    let manifest = parse_manifest(&text)?;
    let subjects = read_subjects(&mut archive, manifest.subjects, &mut budget)?;
    let program_path = workbook_names(&archive, "Program Unggulan")?
        .into_iter()
        .next()
        .ok_or_else(not_a_package)?;
    let program_file = read_file(&mut archive, program_path, &mut budget)?;
    let first = subjects.first().ok_or_else(not_a_package)?;
    let student_numbers = read_sheet(&first.file.bytes, SCORES_SHEET, &mut budget)?
        .into_iter()
        .filter(|((row, column), _)| *row >= FIRST_STUDENT_ROW && *column == STUDENT_NUMBER_COLUMN)
        .map(|(_, number)| number)
        .collect();
    Ok(PersisPackage {
        code: manifest.package_code,
        class_name: manifest.class_name,
        academic_year: manifest.academic_year,
        semester: manifest.semester,
        subjects,
        programs: manifest.programs,
        program_file,
        student_numbers,
    })
}

pub(super) fn read_package(bytes: &[u8]) -> Result<PersisPackage, AppError> {
    read_with_budget(bytes, MAX_UNPACKED_BYTES)
}

#[cfg(test)]
mod tests {
    use super::super::workbook::write_zip;
    use super::*;

    #[test]
    fn a_package_that_grows_too_large_is_refused() -> Result<(), AppError> {
        let files = vec![PackageFile {
            path: "manifest.json".to_owned(),
            bytes: vec![b' '; 2_000],
        }];
        let zip = write_zip(&files)?;
        let too_large = read_with_budget(&zip, 1_000).map(|_| ());
        assert!(matches!(
            too_large,
            Err(AppError::BadRequest(refusal)) if refusal.code == "UNCOMPRESSED_FILE_TOO_LARGE"
        ));
        let empty = read_with_budget(&zip, 4_000).map(|_| ());
        assert!(matches!(
            empty,
            Err(AppError::BadRequest(refusal)) if refusal.code == "NOT_PERSIS_PACKAGE"
        ));
        Ok(())
    }

    #[test]
    fn a_program_applies_unless_the_manifest_says_no() -> Result<(), serde_json::Error> {
        let program: PackageProgram = serde_json::from_str(r#"{"code":"PU01","name":"x"}"#)?;
        assert!(program.applicable);
        Ok(())
    }
}
