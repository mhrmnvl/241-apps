pub mod parser;
pub mod writer;

pub const MAX_IMPORT_FILE_BYTES: usize = 5 * 1024 * 1024;
pub const MAX_IMPORT_ROWS: usize = 1_000;

pub(crate) const EXPORT_HEADERS: [&str; 14] = [
    "NIS",
    "NISN",
    "Nama",
    "NIK",
    "Jenis Kelamin",
    "Tempat Lahir",
    "Tanggal Lahir",
    "Email",
    "Telepon",
    "Tingkat",
    "Kelas",
    "Status",
    "Username",
    "Akun Aktif",
];

pub(crate) const TEMPLATE_HEADERS: [&str; 13] = [
    "NIS",
    "NISN",
    "Nama",
    "NIK",
    "Jenis Kelamin",
    "Tempat Lahir",
    "Tanggal Lahir",
    "Email",
    "Telepon",
    "Tingkat",
    "Kelas",
    "Username",
    "Password",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedStudentRow {
    pub username: String,
    pub password: String,
    pub name: String,
    pub nik: String,
    pub gender: Option<String>,
    pub birth_place: String,
    pub birth_date: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub grade: Option<i32>,
    pub classroom_code: Option<String>,
    pub nis: String,
    pub nisn: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportStudentRow {
    pub nis: String,
    pub nisn: String,
    pub name: String,
    pub nik: String,
    pub gender: Option<String>,
    pub birth_place: String,
    pub birth_date: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub grade_level: Option<i32>,
    pub classroom_code: Option<String>,
    pub status: String,
    pub username: String,
    pub is_active: bool,
}
