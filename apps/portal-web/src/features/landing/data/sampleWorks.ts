import type { WorkItem } from '../types'

const SAMPLES: Pick<WorkItem, 'kind' | 'title' | 'body'>[] = [
  {
    kind: 'POEM',
    title: 'Judul puisi',
    body: 'Bait-bait puisi siswa akan ditempel di sini.',
  },
  {
    kind: 'CALLIGRAPHY',
    title: 'Judul kaligrafi',
    body: 'Foto kaligrafi siswa akan ditempel di sini.',
  },
  {
    kind: 'SHORT_STORY',
    title: 'Judul cerpen',
    body: 'Pembuka cerita pendek siswa akan ditempel di sini.',
  },
  {
    kind: 'SCIENCE_PROJECT',
    title: 'Judul percobaan',
    body: 'Pertanyaan, langkah, dan hasil percobaan siswa akan ditempel di sini.',
  },
  {
    kind: 'DRAWING',
    title: 'Judul gambar',
    body: 'Gambar karya siswa akan ditempel di sini.',
  },
  {
    kind: 'BOOK_REVIEW',
    title: 'Judul buku',
    body: 'Pendapat siswa tentang buku yang baru dibaca akan ditempel di sini.',
  },
]

export const SAMPLE_WORKS = SAMPLES.map((work): WorkItem => ({
  ...work,
  id: work.kind,
  studentName: 'Nama siswa',
  className: 'kelas',
  publishedAt: '',
}))

export const NEXT_SCHOOLS = [
  {
    id: 'aliyah',
    name: 'Madrasah Aliyah',
    interest: 'Mendalami ilmu agama',
    text: 'Pelajaran umum setara SMA, dengan ilmu agama yang lebih dalam.',
  },
  {
    id: 'senior',
    name: 'SMA',
    interest: 'Kuliah di jurusan umum',
    text: 'Fokus pada pelajaran umum untuk bekal kuliah.',
  },
  {
    id: 'vocational',
    name: 'SMK',
    interest: 'Belajar satu keahlian',
    text: 'Banyak praktik dan magang, bisa langsung bekerja atau kuliah.',
  },
  {
    id: 'boarding',
    name: 'Pesantren',
    interest: 'Tinggal di asrama',
    text: 'Belajar sepanjang hari bersama guru dan teman seasrama.',
  },
]
