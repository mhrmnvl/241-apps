mod rels;
mod xml;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use regex::Regex;

use crate::error::ExamError;
use crate::modules::question_imports::xlsx_guard::xml::{
    SheetTally, assert_well_formed, strip_layout, tally_sheet_open,
};
use crate::shared::archive_guard::{TOO_BIG, XmlBudget, inflate_archive, rebuild_archive};

const MB: u64 = 1024 * 1024;
const MAX_WORKSHEETS: usize = 8;
const MAX_WORKSHEET_BYTES: usize = 2 * 1024 * 1024;
const MAX_STRING_ELEMENTS: usize = 150_000;
const MAX_STYLE_ELEMENTS: usize = 20_000;

pub const UNREADABLE_XLSX: &str = "Berkas Excel tidak bisa dibaca";
pub const TOO_MANY_SHEETS: &str = "Berkas berisi terlalu banyak lembar";
pub const WIDE_MERGE: &str =
    "Sel gabungan di berkas Excel terlalu luas. Pisahkan sel gabungan lalu unggah lagi";
pub const TOO_MANY_CELLS: &str = "Berkas Excel berisi terlalu banyak sel atau baris";
pub const TOO_MANY_STRINGS: &str = "Berkas Excel berisi terlalu banyak teks";
pub const TOO_MANY_STYLES: &str = "Berkas Excel berisi terlalu banyak gaya sel";

const SHEET_LAYOUT: &[&str] = &[
    "cols",
    "rowBreaks",
    "colBreaks",
    "sheetViews",
    "customSheetViews",
    "autoFilter",
    "sortState",
    "protectedRanges",
    "scenarios",
    "ignoredErrors",
    "headerFooter",
    "dataValidations",
    "conditionalFormatting",
    "hyperlinks",
    "drawing",
    "legacyDrawing",
    "legacyDrawingHF",
    "picture",
    "tableParts",
    "extLst",
];
const BOOK_LAYOUT: &[&str] = &["definedNames"];

static READ_AS_WS_RE: OnceLock<Option<Regex>> = OnceLock::new();
static WS_RE: OnceLock<Option<Regex>> = OnceLock::new();
static FLAT_MEDIA_RE: OnceLock<Option<Regex>> = OnceLock::new();
static KEPT_RE: OnceLock<Option<Regex>> = OnceLock::new();

pub(super) fn strip_leading_slash(name: &str) -> &str {
    name.strip_prefix('/').unwrap_or(name)
}

fn is_read_as_worksheet(name: &str) -> bool {
    READ_AS_WS_RE
        .get_or_init(|| Regex::new(r"(?i)xl/worksheets/sheet\d+\.xml").ok())
        .as_ref()
        .is_some_and(|re| re.is_match(name))
}

pub(super) fn is_worksheet(name: &str) -> bool {
    WS_RE
        .get_or_init(|| Regex::new(r"^/?xl/worksheets/sheet\d+\.xml$").ok())
        .as_ref()
        .is_some_and(|re| re.is_match(name))
}

fn is_flat_media(name: &str) -> bool {
    FLAT_MEDIA_RE
        .get_or_init(|| Regex::new(r"^/?xl/media/[^/]+$").ok())
        .as_ref()
        .is_some_and(|re| re.is_match(name))
}

fn is_kept_part(name: &str) -> bool {
    is_read_as_worksheet(name)
        || KEPT_RE
            .get_or_init(|| {
                Regex::new(concat!(
                    r"^/?(\[Content_Types\]\.xml|_rels/\.rels|docProps/(?:app|core)\.xml|",
                    r"xl/_rels/workbook\.xml\.rels|xl/styles\.xml|xl/theme/theme\d+\.xml|",
                    r"xl/workbook\.xml|xl/sharedStrings\.xml|xl/worksheets/sheet\d+\.xml)$"
                ))
                .ok()
            })
            .as_ref()
            .is_some_and(|re| re.is_match(name))
}

fn is_xlsx_xml(name: &str) -> bool {
    !is_flat_media(name)
}

fn xlsx_part_limit(name: &str) -> u64 {
    if strip_leading_slash(name) == "xl/sharedStrings.xml" {
        4 * MB
    } else {
        MB
    }
}

const XLSX_XML_BUDGET: XmlBudget = XmlBudget {
    is_xml: is_xlsx_xml,
    part_limit: xlsx_part_limit,
    total: 8 * MB,
};

fn check_counted_part(
    files: &BTreeMap<String, Vec<u8>>,
    target: &str,
    limit: usize,
    message: &str,
) -> Result<(), ExamError> {
    let mut count = 0_usize;
    for (name, bytes) in files {
        if strip_leading_slash(name) == target {
            assert_well_formed(bytes, |_, _| {
                count += 1;
                if count > limit {
                    return Err(ExamError::bad_request(message));
                }
                Ok(())
            })?;
        }
    }
    Ok(())
}

fn strip_parts(
    files: &mut BTreeMap<String, Vec<u8>>,
    names: &[String],
    drop_names: &[&str],
) -> Result<(), ExamError> {
    for name in names {
        if let Some(data) = files.get(name) {
            let cleaned = strip_layout(data, drop_names)?;
            files.insert(name.clone(), cleaned);
        }
    }
    Ok(())
}

pub fn prepare_xlsx(bytes: &[u8]) -> Result<Vec<u8>, ExamError> {
    let mut files = inflate_archive(bytes, &XLSX_XML_BUDGET, is_kept_part, None)?;
    if files
        .keys()
        .any(|name| is_read_as_worksheet(name) && !is_worksheet(name))
    {
        return Err(ExamError::bad_request(UNREADABLE_XLSX));
    }
    let sheets: Vec<String> = files.keys().filter(|n| is_worksheet(n)).cloned().collect();
    if sheets.len() > MAX_WORKSHEETS {
        return Err(ExamError::bad_request(TOO_MANY_SHEETS));
    }
    let sheet_bytes: usize = sheets
        .iter()
        .filter_map(|n| files.get(n))
        .map(Vec::len)
        .sum();
    if sheet_bytes > MAX_WORKSHEET_BYTES {
        return Err(ExamError::bad_request(TOO_BIG));
    }
    let books: Vec<String> = files
        .keys()
        .filter(|n| strip_leading_slash(n) == "xl/workbook.xml")
        .cloned()
        .collect();
    for name in &books {
        if let Some(data) = files.get(name) {
            assert_well_formed(data, |_, _| Ok(()))?;
        }
    }
    rels::validate_package_rels(&files)?;
    check_counted_part(
        &files,
        "xl/sharedStrings.xml",
        MAX_STRING_ELEMENTS,
        TOO_MANY_STRINGS,
    )?;
    check_counted_part(&files, "xl/styles.xml", MAX_STYLE_ELEMENTS, TOO_MANY_STYLES)?;
    let mut tally = SheetTally::default();
    for name in &sheets {
        if let Some(data) = files.get(name) {
            assert_well_formed(data, |local, mref| {
                tally_sheet_open(local, mref, &mut tally)
            })?;
        }
    }
    strip_parts(&mut files, &sheets, SHEET_LAYOUT)?;
    strip_parts(&mut files, &books, BOOK_LAYOUT)?;
    rebuild_archive(&files)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::io::{Cursor, Read, Write};

    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipArchive, ZipWriter};

    use super::*;
    use crate::modules::question_imports::templates::xlsx::build_xlsx_template;
    use crate::shared::archive_guard::TOO_BIG;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const SHEET2: &str = "xl/worksheets/sheet2.xml";
    const BOOK: &str = "xl/workbook.xml";

    fn read_parts(bytes: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, Box<dyn std::error::Error>> {
        let mut archive = ZipArchive::new(Cursor::new(bytes))?;
        let mut out = BTreeMap::new();
        for idx in 0..archive.len() {
            let mut file = archive.by_index(idx)?;
            if file.is_dir() {
                continue;
            }
            let name = file.name()?.into_owned();
            let mut buf = Vec::new();
            file.read_to_end(&mut buf)?;
            out.insert(name, buf);
        }
        Ok(out)
    }

    fn write_parts(
        parts: &BTreeMap<String, Vec<u8>>,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut cursor = Cursor::new(Vec::new());
        {
            let mut writer = ZipWriter::new(&mut cursor);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            for (name, data) in parts {
                writer.start_file(name, opts)?;
                writer.write_all(data)?;
            }
            writer.finish()?;
        }
        Ok(cursor.into_inner())
    }

    fn with_parts(
        base: &[u8],
        extra: &[(&str, Vec<u8>)],
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut parts = read_parts(base)?;
        for (name, data) in extra {
            parts.insert((*name).to_owned(), data.clone());
        }
        write_parts(&parts)
    }

    fn edit_part(
        base: &[u8],
        name: &str,
        f: impl FnOnce(&str) -> String,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut parts = read_parts(base)?;
        let current = String::from_utf8(parts.get(name).ok_or("missing part")?.clone())?;
        parts.insert(name.to_owned(), f(&current).into_bytes());
        write_parts(&parts)
    }

    fn part_string(bytes: &[u8], name: &str) -> Result<String, Box<dyn std::error::Error>> {
        let parts = read_parts(bytes)?;
        Ok(String::from_utf8(
            parts.get(name).ok_or("missing part")?.clone(),
        )?)
    }

    fn after_sheet_data(xml: &str, inserted: &str) -> String {
        xml.replacen("</sheetData>", &format!("</sheetData>{inserted}"), 1)
    }

    #[test]
    fn keeps_cells_and_strips_layout_bombs_and_unused_parts() -> TestResult {
        let template = build_xlsx_template()?;
        let prepared = prepare_xlsx(&template)?;
        assert!(part_string(&prepared, SHEET2)?.contains("<row"));

        let with_bombs = edit_part(&template, SHEET2, |xml| {
            let xml = xml.replacen(
                "<sheetData>",
                "<cols><col min=\"1\" max=\"3000000\" width=\"9\"/></cols><sheetData>",
                1,
            );
            after_sheet_data(
                &xml,
                concat!(
                    "<dataValidations count=\"1\"><dataValidation type=\"list\" sqref=\"A1:XFD1048576\"/></dataValidations>",
                    "<conditionalFormatting sqref=\"A1:XFD1048576\"><cfRule type=\"expression\" priority=\"1\"/></conditionalFormatting>",
                    "<hyperlinks><hyperlink ref=\"A1\"/></hyperlinks>",
                    "<extLst><ext uri=\"x\"><mergeCells/></ext></extLst>"
                ),
            )
        })?;
        let with_bombs = edit_part(&with_bombs, BOOK, |xml| {
            xml.replacen(
                "</sheets>",
                "</sheets><definedNames><definedName name=\"x\">Soal!$A$1</definedName></definedNames>",
                1,
            )
        })?;
        let with_extras = with_parts(
            &with_bombs,
            &[
                ("xl/comments1.xml", b"<comments/>".to_vec()),
                ("xl/drawings/drawing1.xml", b"<wsDr/>".to_vec()),
                ("xl/media/image1.png", b"png".to_vec()),
                ("customXml/item1.xml", b"<a/>".to_vec()),
            ],
        )?;
        let cleaned = prepare_xlsx(&with_extras)?;
        let sheet_xml = part_string(&cleaned, SHEET2)?;
        assert!(!sheet_xml.contains("<col"));
        assert!(!sheet_xml.contains("dataValidation"));
        assert!(!sheet_xml.contains("cfRule"));
        assert!(!sheet_xml.contains("hyperlink"));
        assert!(!part_string(&cleaned, BOOK)?.contains("definedName"));
        let kept_names: Vec<String> = read_parts(&cleaned)?.into_keys().collect();
        assert!(!kept_names.iter().any(|n| n.contains("comments")));
        assert!(!kept_names.iter().any(|n| n.contains("media")));
        assert!(!kept_names.iter().any(|n| n.contains("customXml")));
        Ok(())
    }

    #[test]
    fn rejects_malformed_xml_non_sheet_paths_and_too_many_sheets() -> TestResult {
        let template = build_xlsx_template()?;
        for broken in [
            "<merge<cols></cols>Cells><mergeCell ref=\"C2:Z50000\"/>",
            "<mergeCells<cols/>><mergeCell ref=\"C2:Z50000\"/>",
            "<mergeCells>",
        ] {
            let bad = edit_part(&template, SHEET2, |xml| after_sheet_data(xml, broken))?;
            assert_eq!(
                prepare_xlsx(&bad).err().map(|e| e.to_string()),
                Some(UNREADABLE_XLSX.to_owned())
            );
        }

        let truncated = edit_part(&template, BOOK, |xml| xml[..xml.len() - 20].to_owned())?;
        assert_eq!(
            prepare_xlsx(&truncated).err().map(|e| e.to_string()),
            Some(UNREADABLE_XLSX.to_owned())
        );

        for weird_name in [
            "xl/worksheets/sheet9.xml.bak",
            "xl/media/xl/worksheets/sheet9.xml.png",
            "other/xl/worksheets/sheet9.xml",
        ] {
            let bad = with_parts(
                &template,
                &[(weird_name, b"<worksheet><sheetData/></worksheet>".to_vec())],
            )?;
            assert_eq!(
                prepare_xlsx(&bad).err().map(|e| e.to_string()),
                Some(UNREADABLE_XLSX.to_owned())
            );
        }

        let extra_sheets: Vec<(String, Vec<u8>)> = (4..=10)
            .map(|i| {
                (
                    format!("xl/worksheets/sheet{i}.xml"),
                    b"<worksheet><sheetData/></worksheet>".to_vec(),
                )
            })
            .collect();
        let refs: Vec<(&str, Vec<u8>)> = extra_sheets
            .iter()
            .map(|(k, v)| (k.as_str(), v.clone()))
            .collect();
        let too_many = with_parts(&template, &refs)?;
        assert_eq!(
            prepare_xlsx(&too_many).err().map(|e| e.to_string()),
            Some(TOO_MANY_SHEETS.to_owned())
        );
        Ok(())
    }

    #[test]
    fn enforces_worksheet_byte_budgets() -> TestResult {
        let template = build_xlsx_template()?;
        let big_sheet = edit_part(&template, SHEET2, |xml| {
            xml.replacen(
                "<sheetData>",
                &format!("{}<sheetData>", " ".repeat(1024 * 1024)),
                1,
            )
        })?;
        assert_eq!(
            prepare_xlsx(&big_sheet).err().map(|e| e.to_string()),
            Some(TOO_BIG.to_owned())
        );

        let padded_sheet = format!(
            "<worksheet><sheetData>{}</sheetData></worksheet>",
            " ".repeat(700 * 1024)
        )
        .into_bytes();
        let over_2mb = with_parts(
            &template,
            &[
                ("xl/worksheets/sheet4.xml", padded_sheet.clone()),
                ("xl/worksheets/sheet5.xml", padded_sheet.clone()),
                ("xl/worksheets/sheet6.xml", padded_sheet),
            ],
        )?;
        assert_eq!(
            prepare_xlsx(&over_2mb).err().map(|e| e.to_string()),
            Some(TOO_BIG.to_owned())
        );
        Ok(())
    }

    #[test]
    fn enforces_shared_strings_and_media_xml_budgets() -> TestResult {
        let template = build_xlsx_template()?;
        let strings = format!("<sst>{}</sst>", " ".repeat(2 * 1024 * 1024)).into_bytes();
        let ok_shared = with_parts(&template, &[("xl/sharedStrings.xml", strings.clone())])?;
        assert!(prepare_xlsx(&ok_shared).is_ok());
        let bad_shared = with_parts(&template, &[("other/xl/sharedStrings.xml", strings)])?;
        assert_eq!(
            prepare_xlsx(&bad_shared).err().map(|e| e.to_string()),
            Some(TOO_BIG.to_owned())
        );

        let ok_media = with_parts(
            &template,
            &[("xl/media/image1.png", vec![0_u8; 2 * 1024 * 1024])],
        )?;
        assert!(prepare_xlsx(&ok_media).is_ok());
        let bad_bin = with_parts(
            &template,
            &[(
                "xl/printerSettings/settings.bin",
                vec![0_u8; 1024 * 1024 + 1],
            )],
        )?;
        assert_eq!(
            prepare_xlsx(&bad_bin).err().map(|e| e.to_string()),
            Some(TOO_BIG.to_owned())
        );

        let chunk = format!("<a>{}</a>", " ".repeat(1_000_000)).into_bytes();
        let extras: Vec<(String, Vec<u8>)> = (0..9)
            .map(|i| (format!("xl/extra{i}.xml"), chunk.clone()))
            .collect();
        let extra_refs: Vec<(&str, Vec<u8>)> = extras
            .iter()
            .map(|(k, v)| (k.as_str(), v.clone()))
            .collect();
        let over_8mb = with_parts(&template, &extra_refs)?;
        assert_eq!(
            prepare_xlsx(&over_8mb).err().map(|e| e.to_string()),
            Some(TOO_BIG.to_owned())
        );
        Ok(())
    }

    #[test]
    fn enforces_merge_range_and_total_merge_cell_budgets() -> TestResult {
        use std::fmt::Write as _;

        let template = build_xlsx_template()?;
        let small_merge = edit_part(&template, SHEET2, |xml| {
            after_sheet_data(
                xml,
                "<mergeCells count=\"1\"><mergeCell ref=\"B2:B3\"/></mergeCells>",
            )
        })?;
        let prepared_small = prepare_xlsx(&small_merge)?;
        assert!(part_string(&prepared_small, SHEET2)?.contains("B2:B3"));

        let mut many_merges = String::new();
        for i in 0..26_u8 {
            let col = char::from(b'A' + i);
            let _ = write!(many_merges, "<mergeCell ref=\"{col}1:{col}200\"/>");
        }
        for bomb in [
            "<mergeCells><mergeCell ref=\"C2:Z50000\"/></mergeCells>".to_owned(),
            "<mergeCells><mergeCell ref=\"A2:AA3\"/></mergeCells>".to_owned(),
            "<mergeCells><mergeCell ref=\"B1999:B2001\"/></mergeCells>".to_owned(),
            format!("<mergeCells>{many_merges}</mergeCells>"),
            "<mergeCells><mergeCell ref=\"B$2:B3\"/></mergeCells>".to_owned(),
            "<x:mergeCells xmlns:x=\"urn:x\"><x:mergeCell ref=\"C2:Z50000\"/></x:mergeCells>"
                .to_owned(),
            "<mergeCells><!-- </mergeCells> --><mergeCell ref=\"C2:Z50000\"/></mergeCells>"
                .to_owned(),
        ] {
            let bad = edit_part(&template, SHEET2, |xml| after_sheet_data(xml, &bomb))?;
            assert_eq!(
                prepare_xlsx(&bad).err().map(|e| e.to_string()),
                Some(WIDE_MERGE.to_owned())
            );
        }
        Ok(())
    }

    #[test]
    fn enforces_cell_row_element_string_and_style_budgets() -> TestResult {
        let template = build_xlsx_template()?;
        for (part, xml, expected) in [
            (
                "xl/worksheets/sheet4.xml",
                format!(
                    "<worksheet><sheetData><row r=\"1\">{}</row></sheetData></worksheet>",
                    "<c/>".repeat(20_001)
                ),
                TOO_MANY_CELLS,
            ),
            (
                "xl/worksheets/sheet4.xml",
                format!(
                    "<worksheet><sheetData>{}</sheetData></worksheet>",
                    "<row/>".repeat(2_001)
                ),
                TOO_MANY_CELLS,
            ),
            (
                "xl/worksheets/sheet4.xml",
                format!(
                    "<worksheet><sheetData><row r=\"1\"><c r=\"A1\">{}</c></row></sheetData></worksheet>",
                    "<x/>".repeat(60_001)
                ),
                TOO_MANY_CELLS,
            ),
            (
                "xl/sharedStrings.xml",
                format!("<sst>{}</sst>", "<si/>".repeat(150_001)),
                TOO_MANY_STRINGS,
            ),
        ] {
            let bad = with_parts(&template, &[(part, xml.into_bytes())])?;
            assert_eq!(
                prepare_xlsx(&bad).err().map(|e| e.to_string()),
                Some(expected.to_owned())
            );
        }

        let too_many_styles = edit_part(&template, "xl/styles.xml", |xml| {
            xml.replacen(
                "</cellXfs>",
                &format!("{}</cellXfs>", "<xf/>".repeat(20_001)),
                1,
            )
        })?;
        assert_eq!(
            prepare_xlsx(&too_many_styles).err().map(|e| e.to_string()),
            Some(TOO_MANY_STYLES.to_owned())
        );
        Ok(())
    }

    #[test]
    fn rejects_rels_redirect_to_non_worksheet_and_external_targets() -> TestResult {
        let template = build_xlsx_template()?;
        let merge_bomb = concat!(
            "<worksheet><sheetData><row r=\"1\"><c r=\"A1\" t=\"inlineStr\">",
            "<is><t>x</t></is></c></row></sheetData>",
            "<mergeCells><mergeCell ref=\"A1:XFD1048576\"/></mergeCells></worksheet>"
        )
        .as_bytes()
        .to_vec();
        let redirected = with_parts(&template, &[("xl/theme/theme1.xml", merge_bomb)])?;
        let redirected = edit_part(&redirected, "xl/_rels/workbook.xml.rels", |xml| {
            xml.replacen("worksheets/sheet2.xml", "theme/theme1.xml", 1)
        })?;
        assert_eq!(
            prepare_xlsx(&redirected).err().map(|e| e.to_string()),
            Some(UNREADABLE_XLSX.to_owned())
        );

        let external = edit_part(&template, "xl/_rels/workbook.xml.rels", |xml| {
            xml.replacen(
                "Target=\"worksheets/sheet2.xml\"",
                "Target=\"worksheets/sheet2.xml\" TargetMode=\"External\"",
                1,
            )
        })?;
        assert_eq!(
            prepare_xlsx(&external).err().map(|e| e.to_string()),
            Some(UNREADABLE_XLSX.to_owned())
        );

        let bad_root = edit_part(&template, "_rels/.rels", |xml| {
            xml.replacen("xl/workbook.xml", "docProps/core.xml", 1)
        })?;
        assert_eq!(
            prepare_xlsx(&bad_root).err().map(|e| e.to_string()),
            Some(UNREADABLE_XLSX.to_owned())
        );

        let type_spoof = edit_part(&redirected, "xl/_rels/workbook.xml.rels", |xml| {
            xml.replacen(
                "/worksheet\" Target=\"theme/theme1.xml\"",
                "/theme\" Target=\"theme/theme1.xml\"",
                1,
            )
        })?;
        assert_eq!(
            prepare_xlsx(&type_spoof).err().map(|e| e.to_string()),
            Some(UNREADABLE_XLSX.to_owned())
        );
        Ok(())
    }
}
