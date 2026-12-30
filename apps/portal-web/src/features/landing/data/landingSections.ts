export interface LandingSectionLink {
  id: string
  label: string
  path: string
}

export const HOME_SECTIONS: LandingSectionLink[] = [
  { id: 'sehari', label: 'Sehari di madrasah', path: '/' },
  { id: 'kenal-mts', label: 'Kenal MTs', path: '/' },
  { id: 'ekskul', label: 'Ekskul', path: '/' },
  { id: 'fasilitas', label: 'Fasilitas', path: '/' },
  { id: 'prestasi', label: 'Prestasi', path: '/' },
  { id: 'kabar', label: 'Kabar', path: '/' },
  { id: 'kalender', label: 'Kalender', path: '/' },
  { id: 'cerita', label: 'Cerita', path: '/' },
  { id: 'aman', label: 'Aman di madrasah', path: '/' },
  { id: 'ppdb', label: 'PPDB', path: '/' },
  { id: 'kunjungan', label: 'Kunjungan', path: '/' },
  { id: 'tanya-jawab', label: 'Tanya jawab', path: '/' },
  { id: 'kontak', label: 'Kontak', path: '/' },
]

export const ABOUT_SECTIONS: LandingSectionLink[] = [
  { id: 'profil', label: 'Profil', path: '/about' },
  { id: 'visi-misi', label: 'Visi dan misi', path: '/about' },
  { id: 'perjalanan', label: 'Perjalanan', path: '/about' },
  { id: 'guru', label: 'Guru', path: '/about' },
  { id: 'struktur', label: 'Siapa mengurus apa', path: '/about' },
]

export const STUDENTS_SECTIONS: LandingSectionLink[] = [
  { id: 'jadwal', label: 'Jadwal', path: '/students' },
  { id: 'besok', label: 'Siap besok', path: '/students' },
  { id: 'seragam', label: 'Seragam', path: '/students' },
  { id: 'kurikulum', label: 'Kurikulum', path: '/students' },
  { id: 'karya', label: 'Mading', path: '/students' },
  { id: 'perpustakaan', label: 'Perpustakaan', path: '/students' },
  { id: 'lulusan', label: 'Setelah lulus', path: '/students' },
]

export const SERVICES_SECTIONS: LandingSectionLink[] = [
  { id: 'surat', label: 'Surat', path: '/services' },
  { id: 'dukung', label: 'Ikut membantu', path: '/services' },
  { id: 'unduhan', label: 'Unduhan', path: '/services' },
]

export const EXPLORE_SECTIONS: LandingSectionLink[] = [
  { id: 'passport', label: 'Paspor jelajah', path: '/explore' },
  { id: 'daily', label: 'Untuk setiap hari', path: '/explore' },
  { id: 'learn', label: 'Meja belajar', path: '/explore' },
  { id: 'games', label: 'Main sebentar', path: '/explore' },
  { id: 'read', label: 'Baca pelan-pelan', path: '/explore' },
  { id: 'class', label: 'Bareng di kelas', path: '/explore' },
  { id: 'make', label: 'Buat, lalu simpan', path: '/explore' },
  { id: 'bermain', label: 'Pojok bermain', path: '/explore' },
  { id: 'facts', label: 'Fakta singkat', path: '/explore' },
]

export const LANDING_SECTIONS = [
  ...HOME_SECTIONS,
  ...ABOUT_SECTIONS,
  ...STUDENTS_SECTIONS,
  ...SERVICES_SECTIONS,
  ...EXPLORE_SECTIONS,
]

export function sectionHref(id: string): string {
  const path =
    LANDING_SECTIONS.find((section) => section.id === id)?.path ?? '/'
  return `${path}#${id}`
}
