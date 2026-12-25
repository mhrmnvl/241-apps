use std::io::{Cursor, Write as _};

use calamine::{Data, Reader as _, Xlsx};
use rust_xlsxwriter::{Formula, Workbook, Worksheet, XlsxError};
use serde_json::json;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

type Error = Box<dyn std::error::Error>;

pub(crate) const PROGRAMS: [(&str, &str, bool); 4] = [
    ("PU01", "Daurah Santri", true),
    ("PU02", "Daurah Ramadhan", true),
    (
        "PU03",
        "Pembiasaan Membersihkan Lingkungan Satuan Pendidikan",
        true,
    ),
    ("PU06", "Program Latihan Khidmat Jamiyyah", false),
];

pub(crate) const SUBJECTS: [(&str, &str); 3] = [
    ("MTS-TAFSIR", "Tafsir"),
    ("MTS-TAHSIN", "Tahsin dan Tahfiz"),
    ("MTS-HADISADAB", "Hadis Adab"),
];

pub(crate) struct PackageOptions<'a> {
    pub class_name: &'a str,
    pub semester: &'a str,
    pub student_numbers: &'a [&'a str],
    pub template_version: i32,
}

impl Default for PackageOptions<'_> {
    fn default() -> Self {
        Self {
            class_name: "7 A",
            semester: "Ganjil",
            student_numbers: &["0012", "0045", "0078"],
            template_version: 3,
        }
    }
}

fn write_row(sheet: &mut Worksheet, row: u32, values: &[&str]) -> Result<(), XlsxError> {
    for (col, value) in (0_u16..).zip(values) {
        sheet.write_string(row, col, *value)?;
    }
    Ok(())
}

fn subject_workbook(
    code: &str,
    name: &str,
    options: &PackageOptions<'_>,
) -> Result<Vec<u8>, XlsxError> {
    let mut book = Workbook::new();
    let about = book.add_worksheet().set_name("Deskripsi Mapel")?;
    write_row(
        about,
        6,
        &["Mata Pelajaran", name, "", "", "Kode Mapel", code],
    )?;
    write_row(about, 9, &["Nama Guru"])?;
    about.protect();
    let bands = book.add_worksheet().set_name("Acuan Nilai")?;
    for (row, min) in (5_u32..).zip([0, 60, 70, 80, 91]) {
        bands.write_number(row, 0, min)?;
    }
    bands.protect();
    let scores = book.add_worksheet().set_name("Nilai Mapel")?;
    write_row(
        scores,
        0,
        &["No.", "Kode Santri", "NIS", "Nama Santri", "Nilai Akhir"],
    )?;
    for (row, nis) in (1_u32..).zip(options.student_numbers) {
        write_row(scores, row, &["", "S-FIX", nis, "Santri"])?;
        scores.write_formula(row, 5, Formula::new(format!("E{}", row + 1)))?;
    }
    scores.protect();
    book.save_to_buffer()
}

fn program_workbook(options: &PackageOptions<'_>) -> Result<Vec<u8>, XlsxError> {
    let mut book = Workbook::new();
    book.add_worksheet().set_name("Acuan Kategori")?;
    for (code, name, applicable) in PROGRAMS {
        let title: String = format!("{code} {name}").chars().take(31).collect();
        let sheet = book.add_worksheet().set_name(title)?;
        write_row(sheet, 0, &["No.", "Kode Santri", "NIS", "Nama Santri"])?;
        for (row, nis) in (1_u32..).zip(options.student_numbers) {
            write_row(sheet, row, &["", "S-FIX", nis, "Santri", code, name])?;
            if !applicable {
                sheet.write_string(row, 6, "TB")?;
            }
        }
        sheet.protect();
    }
    book.save_to_buffer()
}

pub(crate) fn build_package(options: &PackageOptions<'_>) -> Result<Vec<u8>, Error> {
    let manifest = json!({ "manifest": {
        "packageCode": "PKT-FIXTURE1",
        "className": options.class_name,
        "academicYear": "2026/2027",
        "semester": options.semester,
        "templateVersion": options.template_version,
        "studentCount": options.student_numbers.len(),
        "subjects": SUBJECTS.map(|(code, name)| json!({ "code": code, "name": name, "version": 1 })),
        "programs": PROGRAMS
            .map(|(code, name, applicable)| json!({ "code": code, "name": name, "applicable": applicable })),
    }, "signature": "fixture" });
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let plain = SimpleFileOptions::default();
    zip.start_file("manifest.json", plain)?;
    zip.write_all(manifest.to_string().as_bytes())?;
    for (index, (code, name)) in SUBJECTS.iter().enumerate() {
        let file = format!("Mapel/{:02}_{}.xlsx", index + 1, code.replace('-', "_"));
        zip.start_file(file, plain)?;
        zip.write_all(&subject_workbook(code, name, options)?)?;
    }
    zip.start_file("Program Unggulan/Program_Unggulan_7_A.xlsx", plain)?;
    zip.write_all(&program_workbook(options)?)?;
    Ok(zip.finish()?.into_inner())
}

pub(crate) fn zip_names(bytes: &[u8]) -> Result<Vec<String>, Error> {
    let archive = ZipArchive::new(Cursor::new(bytes))?;
    let mut names = Vec::new();
    for name in archive.file_names() {
        names.push(name?.into_owned());
    }
    names.sort();
    Ok(names)
}

pub(crate) fn zip_entry(bytes: &[u8], name: &str) -> Result<Vec<u8>, Error> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let mut out = Vec::new();
    std::io::copy(&mut archive.by_name(name)?, &mut out)?;
    Ok(out)
}

pub(crate) fn column(
    book: &[u8],
    sheet: &str,
    col: u32,
    rows: &[u32],
) -> Result<Vec<String>, Error> {
    let mut workbook: Xlsx<_> = Xlsx::new(Cursor::new(book))?;
    let name = workbook
        .sheet_names()
        .into_iter()
        .find(|name| name.starts_with(sheet))
        .ok_or("sheet not found")?;
    let range = workbook.worksheet_range(&name)?;
    Ok(rows
        .iter()
        .map(|row| {
            range
                .get_value((row - 1, col - 1))
                .unwrap_or(&Data::Empty)
                .to_string()
        })
        .collect())
}
