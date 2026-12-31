import { EXPLORE_CATEGORIES } from '@/features/explore/data/categories'
import { STAMPS } from '@/features/explore/data/stamps'

export interface LandingSectionLink {
  id: string
  label: string
  path: string
  isPage?: boolean
  words?: string
}

export const SCHOOL_PAGES = [
  { id: 'about', label: 'Profil', href: '/about' },
  { id: 'students', label: 'Siswa', href: '/students' },
  { id: 'activities', label: 'Kegiatan', href: '/activities' },
  { id: 'services', label: 'Layanan', href: '/services' },
  { id: 'admission', label: 'Info PPDB', href: '/admission' },
] as const

const PRAYER_PAGE = {
  id: 'prayer-times',
  label: 'Jadwal salat',
  href: '/prayer-times',
}

export const SITE_PAGES = [...SCHOOL_PAGES, PRAYER_PAGE]

export type SchoolPageId = (typeof SCHOOL_PAGES)[number]['id']

function partsOf(
  path: string,
  parts: [id: string, label: string][],
): LandingSectionLink[] {
  return parts.map(([id, label]) => ({ id, label, path }))
}

export const HOME_SECTIONS = partsOf('/', [
  ['pengunjung', 'Informasi'],
  ['pilar', 'Tiga gerbang'],
  ['keseharian', 'Keseharian'],
  ['lanjut', 'Kenali madrasah'],
  ['kabar', 'Kabar'],
  ['kalender', 'Kalender'],
  ['kontak', 'Kontak'],
])

export const SCHOOL_SECTIONS: Record<SchoolPageId, LandingSectionLink[]> = {
  about: partsOf('/about', [
    ['profil', 'Profil'],
    ['visi-misi', 'Visi dan misi'],
    ['arti-logo', 'Arti logo'],
    ['perjalanan', 'Perjalanan'],
    ['guru', 'Guru'],
    ['struktur', 'Siapa mengurus apa'],
    ['fasilitas', 'Fasilitas'],
    ['video', 'Video'],
  ]),
  students: partsOf('/students', [
    ['jadwal', 'Jadwal'],
    ['besok', 'Persiapan besok'],
    ['seragam', 'Seragam'],
    ['kurikulum', 'Kurikulum'],
    ['perpustakaan', 'Perpustakaan'],
    ['lulusan', 'Setelah lulus'],
  ]),
  activities: partsOf('/activities', [
    ['sehari', 'Sehari di madrasah'],
    ['foto', 'Foto'],
    ['ekskul', 'Ekskul'],
    ['prestasi', 'Prestasi'],
    ['cerita', 'Cerita'],
    ['karya', 'Mading'],
  ]),
  services: partsOf('/services', [
    ['surat', 'Surat'],
    ['dukung', 'Dukung madrasah'],
    ['unduhan', 'Unduhan'],
    ['aman', 'Aman di madrasah'],
  ]),
  admission: partsOf('/admission', [
    ['kenal-mts', 'Kenal MTs'],
    ['ppdb', 'PPDB'],
    ['kunjungan', 'Kunjungan'],
    ['tanya-jawab', 'Tanya jawab'],
  ]),
}

export const PRAYER_SECTIONS: LandingSectionLink[] = [
  {
    id: PRAYER_PAGE.id,
    label: PRAYER_PAGE.label,
    path: PRAYER_PAGE.href,
    isPage: true,
    words:
      'waktu salat, waktu sholat, waktu shalat, jadwal sholat, jadwal shalat, solat, subuh, shubuh, terbit, zuhur, dzuhur, asar, ashar, magrib, maghrib, isya, imsak, imsakiyah, azan, adzan',
  },
  ...partsOf(PRAYER_PAGE.href, [
    ['hari-ini', 'Hari ini'],
    ['sebulan', 'Sebulan'],
    ['kiblat', 'Arah kiblat'],
  ]),
]

export const EXPLORE_PAGES: LandingSectionLink[] = EXPLORE_CATEGORIES.map(
  ({ id, label }) => ({ id, label, path: `/explore/${id}`, isPage: true }),
)

export const LANDING_SECTIONS: LandingSectionLink[] = [
  ...HOME_SECTIONS,
  ...Object.values(SCHOOL_SECTIONS).flat(),
  ...PRAYER_SECTIONS,
  ...partsOf('/explore', [
    ['passport', 'Paspor jelajah'],
    ['kategori', 'Semua kategori'],
  ]),
  ...EXPLORE_PAGES,
  ...partsOf('/explore/play', [
    ['bermain', 'Kuis dan kartu'],
    ['facts', 'Fakta singkat'],
  ]),
]

const PLACES: LandingSectionLink[] = [
  ...LANDING_SECTIONS,
  {
    id: 'prayer-title',
    label: PRAYER_PAGE.label,
    path: PRAYER_PAGE.href,
    isPage: true,
  },
  ...STAMPS.map(({ id, category, task }) => ({
    id,
    label: task,
    path: `/explore/${category}`,
  })),
]

export function findSection(id: string): LandingSectionLink | undefined {
  return PLACES.find((section) => section.id === id)
}

export function sectionHref(id: string): string {
  const section = findSection(id)
  if (!section) return `/#${id}`
  return section.isPage ? section.path : `${section.path}#${id}`
}

export function stampHref(id: string): string {
  return sectionHref(id === 'lantern' ? 'bermain' : id)
}
