import type { LibraryTitle, PublicAdmission } from '@/features/landing'

export const EMPTY_ADMISSION: PublicAdmission = {
  steps: [],
  questions: [],
  waves: null,
  documents: [],
  downloads: [],
}

export const SAMPLE_ADMISSION: PublicAdmission = {
  steps: [
    { title: 'Buat akun', description: 'Dengan email aktif.' },
    { title: 'Isi formulir', description: 'Data diri.' },
    { title: 'Kirim', description: 'Lalu pantau.' },
  ],
  questions: [
    { question: 'Bisakah data diubah?', answer: 'Hanya bila diminta.' },
  ],
  waves: [
    {
      name: 'Gelombang 1',
      academicYear: '2027/2028',
      startDate: '2026-12-01T00:00:00Z',
      endDate: '2027-01-31T00:00:00Z',
      remainingQuota: 40,
      registrationFee: 150000,
    },
  ],
  documents: [
    { name: 'Akta, asli', requirement: 'REQUIRED' },
    { name: 'Pasfoto', requirement: 'REQUIRED' },
    { name: 'Ijazah', requirement: 'LATER' },
    { name: 'Piagam', requirement: 'OPTIONAL' },
  ],
  downloads: [
    {
      id: 'd1',
      title: 'Brosur PPDB',
      description: 'Dua halaman.',
      sizeBytes: 102400,
    },
  ],
}

export const SAMPLE_TITLES: LibraryTitle[] = [
  { title: 'Sains', author: 'Ani', category: 'Umum', available: true },
  { title: 'Sains', author: 'Budi', category: 'Rujukan', available: false },
]
