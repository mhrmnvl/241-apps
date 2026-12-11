pub mod docx;
pub mod xlsx;

use crate::error::ExamError;
use crate::modules::question_imports::domain::TypeCounts;

pub const DOCX_CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
pub const XLSX_CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

pub const TEMPLATE_IDENTITY: [(&str, &str); 5] = [
    ("Versi Template", "2"),
    ("Nama Guru", "Nama guru"),
    ("NIK", "NIK 16 digit"),
    ("Mapel", "Nama mapel"),
    ("Tingkat", "7"),
];

pub const QUESTION_HEADERS: [&str; 11] = [
    "No",
    "Jenis",
    "Soal",
    "A",
    "B",
    "C",
    "D",
    "E",
    "Kunci",
    "Abaikan harakat",
    "Poin",
];

pub struct TemplateQuestion {
    pub no: u32,
    pub jenis: &'static str,
    pub soal: &'static str,
    pub choices: [Option<&'static str>; 5],
    pub kunci: &'static str,
    pub abaikan_harakat: Option<&'static str>,
    pub poin: f64,
}

pub const TEMPLATE_QUESTIONS: [TemplateQuestion; 5] = [
    TemplateQuestion {
        no: 1,
        jenis: "PG",
        soal: "Berapa hasil $2+3$?",
        choices: [Some("4"), Some("5"), Some("6"), Some("7"), None],
        kunci: "B",
        abaikan_harakat: None,
        poin: 1.0,
    },
    TemplateQuestion {
        no: 2,
        jenis: "PG Kompleks",
        soal: "Pilih bilangan genap.",
        choices: [Some("2"), Some("3"), Some("4"), Some("5"), None],
        kunci: "A,C",
        abaikan_harakat: None,
        poin: 2.0,
    },
    TemplateQuestion {
        no: 3,
        jenis: "Benar/Salah",
        soal: "Bumi berbentuk bulat.",
        choices: [None, None, None, None, None],
        kunci: "Benar",
        abaikan_harakat: None,
        poin: 1.0,
    },
    TemplateQuestion {
        no: 4,
        jenis: "Isian",
        soal: "Ibu kota Indonesia adalah ...",
        choices: [None, None, None, None, None],
        kunci: "Jakarta|DKI Jakarta",
        abaikan_harakat: Some("Tidak"),
        poin: 1.0,
    },
    TemplateQuestion {
        no: 5,
        jenis: "Uraian",
        soal: "Jelaskan arti gotong royong.",
        choices: [None, None, None, None, None],
        kunci: "Kerja sama dan saling membantu",
        abaikan_harakat: None,
        poin: 5.0,
    },
];

pub const TEMPLATE_NOTES: [&str; 12] = [
    "Tulis Mapel persis seperti tertulis pada halaman paket.",
    "Tingkat diisi 7, 8, atau 9.",
    "NIK diisi 16 digit NIK yang dipakai untuk masuk ke aplikasi.",
    "Versi Template harus tetap 2.",
    "Satu baris satu soal. Jangan ubah judul kolom pada lembar Soal.",
    "Jenis: PG, PG Kompleks, Benar/Salah, Isian, atau Uraian.",
    "Kunci PG: satu huruf (B). PG Kompleks: beberapa huruf (A,C). Benar/Salah: Benar atau Salah.",
    "Kunci Isian: jawaban benar dipisah tanda | (Jakarta|DKI Jakarta). Kunci Uraian: pedoman penilaian (boleh kosong).",
    "Rumus matematika ditulis di antara tanda dolar, misalnya $x^2$.",
    "Abaikan harakat: Ya jika harakat Arab tidak dihitung saat menilai Isian.",
    "Gambar tidak bisa dimasukkan lewat Excel. Tambahkan gambar lewat editor soal atau berkas Word.",
    "Semua soal masuk sebagai draf dan perlu diajukan serta disetujui.",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateFormat {
    Xlsx,
    Docx,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateLayout {
    Table,
    Vertical,
}

#[derive(Debug, Clone)]
pub struct ImportTemplate {
    pub bytes: Vec<u8>,
    pub file_name: &'static str,
    pub content_type: &'static str,
}

pub fn build_template(
    format: TemplateFormat,
    layout: Option<TemplateLayout>,
    counts: TypeCounts,
) -> Result<ImportTemplate, ExamError> {
    if layout == Some(TemplateLayout::Vertical) {
        if format != TemplateFormat::Docx {
            return Err(ExamError::bad_request("Susunan vertikal hanya untuk Word"));
        }
        return Ok(ImportTemplate {
            bytes: docx::build_vertical_docx_template(counts)?,
            file_name: "template-soal-vertikal.docx",
            content_type: DOCX_CONTENT_TYPE,
        });
    }
    match format {
        TemplateFormat::Xlsx => Ok(ImportTemplate {
            bytes: xlsx::build_xlsx_template()?,
            file_name: "template-soal.xlsx",
            content_type: XLSX_CONTENT_TYPE,
        }),
        TemplateFormat::Docx => Ok(ImportTemplate {
            bytes: docx::build_docx_template()?,
            file_name: "template-soal.docx",
            content_type: DOCX_CONTENT_TYPE,
        }),
    }
}
