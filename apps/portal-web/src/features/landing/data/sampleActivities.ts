export interface Club {
  id: string
  name: string
  description: string
}

export const SAMPLE_CLUBS: Club[] = [
  { id: 'pramuka', name: 'Pramuka', description: 'Berkemah dan kerja regu.' },
  { id: 'tahfidz', name: 'Tahfidz', description: 'Menambah hafalan bertahap.' },
  { id: 'futsal', name: 'Futsal', description: 'Latihan tim di lapangan.' },
  { id: 'silat', name: 'Pencak silat', description: 'Jurus dan ketahanan.' },
  { id: 'panahan', name: 'Panahan', description: 'Fokus dan ketenangan.' },
  { id: 'hadroh', name: 'Hadroh', description: 'Musik rebana dan selawat.' },
  {
    id: 'kaligrafi',
    name: 'Kaligrafi',
    description: 'Seni menggores huruf Arab.',
  },
  { id: 'robotik', name: 'Robotik', description: 'Merakit dan memprogram.' },
  {
    id: 'english',
    name: 'English Club',
    description: 'Bercakap dan berdebat.',
  },
  {
    id: 'jurnalistik',
    name: 'Jurnalistik',
    description: 'Menulis dan memotret.',
  },
]

export interface Facility {
  id: string
  name: string
  text: string
  left: number
  top: number
}

export const SAMPLE_FACILITIES: Facility[] = [
  {
    id: 'mosque',
    name: 'Masjid',
    text: 'Tempat salat berjamaah, tadarus, dan mabit.',
    left: 17,
    top: 17,
  },
  {
    id: 'classrooms',
    name: 'Ruang kelas',
    text: 'Dua lantai ruang belajar untuk kelas VII, VIII, dan IX.',
    left: 50,
    top: 30,
  },
  {
    id: 'laboratory',
    name: 'Laboratorium IPA',
    text: 'Ruang praktik untuk pengamatan dan percobaan.',
    left: 84,
    top: 27,
  },
  {
    id: 'clinic',
    name: 'UKS',
    text: 'Tempat beristirahat dan pertolongan pertama.',
    left: 91,
    top: 45,
  },
  {
    id: 'office',
    name: 'Ruang guru',
    text: 'Tempat bertemu guru dan mengurus surat.',
    left: 36.5,
    top: 56,
  },
  {
    id: 'library',
    name: 'Perpustakaan',
    text: 'Buku pelajaran, bacaan umum, dan ruang baca.',
    left: 18.5,
    top: 58,
  },
  {
    id: 'canteen',
    name: 'Kantin',
    text: 'Jajanan dan makan siang siswa.',
    left: 82.5,
    top: 62,
  },
  {
    id: 'field',
    name: 'Lapangan',
    text: 'Upacara, olahraga, dan latihan pramuka.',
    left: 23,
    top: 91,
  },
]

export type AchievementField = 'Akademik' | 'Keagamaan' | 'Olahraga' | 'Seni'

export interface Achievement {
  id: number
  title: string
  detail: string
  field: AchievementField
  kind: 'cup' | 'medal' | 'certificate'
}

export const ACHIEVEMENT_FIELDS: AchievementField[] = [
  'Akademik',
  'Keagamaan',
  'Olahraga',
  'Seni',
]

const TROPHIES: Omit<Achievement, 'id' | 'detail'>[] = [
  { field: 'Keagamaan', kind: 'cup', title: 'Nama lomba tahfidz' },
  { field: 'Akademik', kind: 'medal', title: 'Nama olimpiade IPA' },
  { field: 'Olahraga', kind: 'cup', title: 'Nama kejuaraan futsal' },
  { field: 'Seni', kind: 'certificate', title: 'Nama lomba kaligrafi' },
  { field: 'Akademik', kind: 'certificate', title: 'Nama lomba matematika' },
  { field: 'Keagamaan', kind: 'medal', title: 'Nama lomba pidato' },
  { field: 'Olahraga', kind: 'medal', title: 'Nama kejuaraan silat' },
  { field: 'Seni', kind: 'cup', title: 'Nama festival hadroh' },
]

export const SAMPLE_ACHIEVEMENTS = TROPHIES.map((item, index): Achievement => ({
  ...item,
  id: index,
  detail: 'Peringkat, tingkat, dan tahun',
}))
