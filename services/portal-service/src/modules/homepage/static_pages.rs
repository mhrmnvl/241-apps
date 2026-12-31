use super::domain::DEFAULT_SITE_NAME;

pub(super) const STATIC_PAGES: [(&str, &str); 20] = [
    ("/", DEFAULT_SITE_NAME),
    ("/berita", DEFAULT_SITE_NAME),
    ("/artikel", DEFAULT_SITE_NAME),
    ("/pengumuman", DEFAULT_SITE_NAME),
    ("/agenda", DEFAULT_SITE_NAME),
    ("/galeri", DEFAULT_SITE_NAME),
    ("/about", "Profil"),
    ("/students", "Siswa"),
    ("/services", "Layanan"),
    ("/activities", "Kegiatan"),
    ("/admission", "Info PPDB"),
    ("/prayer-times", "Jadwal salat"),
    ("/explore", "Ruang jelajah"),
    ("/explore/daily", "Untuk setiap hari"),
    ("/explore/learn", "Meja belajar"),
    ("/explore/games", "Main sebentar"),
    ("/explore/read", "Baca pelan-pelan"),
    ("/explore/class", "Bareng di kelas"),
    ("/explore/make", "Buat, lalu simpan"),
    ("/explore/play", "Pojok bermain"),
];

pub(super) fn static_page_title(path: &str) -> Option<&'static str> {
    STATIC_PAGES
        .iter()
        .find(|(page, _)| *page == path)
        .map(|(_, title)| *title)
}
