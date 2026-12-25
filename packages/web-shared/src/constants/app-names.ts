export const APP_NAMES = {
  account: 'Akun',
  academic: 'Akademik',
  admin: 'Administrasi',
  admission: 'PPDB',
  assessment: 'Penilaian',
  correspondence: 'Persuratan',
  counseling: 'BK & Kesantrian',
  exam: 'Istiqra',
  finance: 'Keuangan',
  employee: 'Kepegawaian',
  inventory: 'Inventaris',
  library: 'Perpustakaan',
  portal: 'Website Sekolah',
} as const

export type AppKey = keyof typeof APP_NAMES
