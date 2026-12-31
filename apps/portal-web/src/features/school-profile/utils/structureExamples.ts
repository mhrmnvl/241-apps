export interface SchoolRole {
  id: string
  name: string
  duty: string
  level: number
}

export const SAMPLE_ROLES: SchoolRole[] = [
  {
    id: 'principal',
    name: 'Kepala madrasah',
    duty: 'Memimpin madrasah dan mengambil keputusan akhir.',
    level: 1,
  },
  {
    id: 'curriculum',
    name: 'Wakil bidang kurikulum',
    duty: 'Mengatur jadwal, ujian, dan rapor.',
    level: 2,
  },
  {
    id: 'student-affairs',
    name: 'Wakil bidang kesiswaan',
    duty: 'Mengurus tata tertib, kegiatan, dan ekskul.',
    level: 2,
  },
  {
    id: 'facilities',
    name: 'Wakil bidang sarana',
    duty: 'Merawat gedung, ruang, dan peralatan.',
    level: 2,
  },
  {
    id: 'homeroom',
    name: 'Wali kelas',
    duty: 'Pintu pertama untuk segala hal tentang anak di kelas.',
    level: 3,
  },
  {
    id: 'counselor',
    name: 'Guru BK',
    duty: 'Mendengarkan masalah pribadi, pertemanan, dan pilihan sekolah lanjutan.',
    level: 3,
  },
  {
    id: 'administration',
    name: 'Tata usaha',
    duty: 'Melayani surat, data siswa, ijazah, dan pembayaran.',
    level: 3,
  },
]

export const SAMPLE_NEEDS = [
  { label: 'Anak sakit atau izin', roleId: 'homeroom' },
  { label: 'Nilai dan rapor', roleId: 'homeroom' },
  { label: 'Masalah pertemanan', roleId: 'counselor' },
  { label: 'Surat dan ijazah', roleId: 'administration' },
  { label: 'Pembayaran', roleId: 'administration' },
  { label: 'Jadwal ujian', roleId: 'curriculum' },
  { label: 'Ekskul dan kegiatan', roleId: 'student-affairs' },
  { label: 'Pinjam ruang atau alat', roleId: 'facilities' },
]
