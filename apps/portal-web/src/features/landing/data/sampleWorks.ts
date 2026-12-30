export interface StudentWork {
  id: string
  kind: string
  title: string
  text: string
}

export const SAMPLE_WORKS: StudentWork[] = [
  {
    id: 'poem',
    kind: 'Puisi',
    title: 'Judul puisi',
    text: 'Bait-bait puisi siswa akan ditempel di sini.',
  },
  {
    id: 'calligraphy',
    kind: 'Kaligrafi',
    title: 'Judul kaligrafi',
    text: 'Foto kaligrafi siswa akan ditempel di sini.',
  },
  {
    id: 'story',
    kind: 'Cerpen',
    title: 'Judul cerpen',
    text: 'Pembuka cerita pendek siswa akan ditempel di sini.',
  },
  {
    id: 'experiment',
    kind: 'Proyek IPA',
    title: 'Judul percobaan',
    text: 'Pertanyaan, langkah, dan hasil percobaan siswa akan ditempel di sini.',
  },
  {
    id: 'drawing',
    kind: 'Gambar',
    title: 'Judul gambar',
    text: 'Gambar karya siswa akan ditempel di sini.',
  },
  {
    id: 'review',
    kind: 'Resensi',
    title: 'Judul buku',
    text: 'Pendapat siswa tentang buku yang baru dibaca akan ditempel di sini.',
  },
]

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
