export interface PermissionAppEntry {
  key: string
  label: string
}

export const PERMISSION_APP_LABELS: readonly PermissionAppEntry[] = [
  { key: 'academic', label: 'Akademik' },
  { key: 'exam', label: 'Istiqra' },
  { key: 'presence', label: 'Presensi' },
  { key: 'employee', label: 'Kepegawaian' },
  { key: 'payroll', label: 'Penggajian' },
  { key: 'finance', label: 'Keuangan' },
  { key: 'admission', label: 'PPDB' },
  { key: 'inventory', label: 'Inventaris' },
  { key: 'correspondence', label: 'Persuratan' },
  { key: 'counseling', label: 'BK & Kesantrian' },
  { key: 'portal', label: 'Portal' },
  { key: 'library', label: 'Perpustakaan' },
  { key: 'platform', label: 'Sistem' },
]

const MODULE_LABELS: Record<string, string> = {
  'academic-calendar-types': 'Tipe Kalender Akademik',
  'academic-calendars': 'Kalender Akademik',
  'academic-settings': 'Pengaturan Akademik',
  'academic-years': 'Tahun Ajaran',
  'assessment-items': 'Penilaian & Tugas',
  attendances: 'Kehadiran',
  classrooms: 'Kelas',
  curricula: 'Kurikulum',
  'curriculum-subjects': 'Mata Pelajaran Kurikulum',
  enrollments: 'Pendaftaran Kelas',
  graduations: 'Kelulusan & Alumni',
  'report-cards': 'Rapor',
  schedules: 'Jadwal Pelajaran',
  semesters: 'Semester',
  'student-scores': 'Nilai Siswa',
  subjects: 'Mata Pelajaran',
  'teaching-assignments': 'Penugasan Mengajar',
  'time-slots': 'Jam Pelajaran',
  'time-slot-types': 'Tipe Jam Pelajaran',
  'admission-announcements': 'Pengumuman Penerimaan',
  'admission-waves': 'Gelombang Penerimaan',
  admissions: 'Penerimaan Siswa',
  permissions: 'Hak Akses',
  roles: 'Role & Hak Akses',
  sessions: 'Sesi Login',
  users: 'Pengguna',
  parents: 'Orang Tua',
  students: 'Siswa',
  teachers: 'Guru',
  employees: 'Pegawai',
  'employment-types': 'Status Kepegawaian',
  positions: 'Jabatan',
  'position-categories': 'Kategori Jabatan',
  profiles: 'Profil',
  'blood-types': 'Golongan Darah',
  religions: 'Agama',
  'audit-logs': 'Log Aktivitas',
  dashboards: 'Dasbor',
  files: 'Berkas',
  'school-units': 'Unit Sekolah',
  'leave-requests': 'Pengajuan Cuti',
  'leave-types': 'Jenis Cuti',
  'library-catalog': 'Katalog Perpustakaan',
  'library-loans': 'Peminjaman Perpustakaan',
  'library-fines': 'Denda Perpustakaan',
  'library-clearance': 'Bebas Pustaka',
  'library-policies': 'Kebijakan Perpustakaan',
  'library-dashboards': 'Dasbor Perpustakaan',
  'correspondence-letters': 'Surat Keluar',
  'correspondence-incoming': 'Surat Masuk',
  'correspondence-dispositions': 'Disposisi',
  'correspondence-categories': 'Kategori & Template Surat',
  'correspondence-settings': 'Pengaturan Persuratan',
  'inventory-assets': 'Aset Inventaris',
  'inventory-loans': 'Peminjaman Inventaris',
  'inventory-approvals': 'Persetujuan Inventaris',
  'inventory-reference-data': 'Referensi Inventaris',
  'finance-accounts': 'Bagan Akun Keuangan',
  'finance-bills': 'Tagihan Santri',
  'finance-payments': 'Pembayaran Santri',
  'finance-reports': 'Laporan Keuangan',
  'finance-savings': 'Tabungan Santri',
  'finance-transactions': 'Transaksi Kas',
}

const ACTION_LABELS: Record<string, string> = {
  read: 'Lihat',
  create: 'Tambah',
  update: 'Edit',
  delete: 'Hapus',
  manage: 'Kelola',
  assign: 'Tetapkan',
  import: 'Impor',
  export: 'Ekspor',
  download: 'Unduh',
  upload: 'Unggah',
  print: 'Cetak',
  approve: 'Setujui',
  reject: 'Tolak',
}

export function resolveAppKey(app: string | null | undefined): string {
  if (!app) return 'platform'
  const exists = PERMISSION_APP_LABELS.some((entry) => entry.key === app)
  return exists ? app : 'platform'
}

export function resolveAppLabel(app: string | null | undefined): string {
  const key = resolveAppKey(app)
  return (
    PERMISSION_APP_LABELS.find((entry) => entry.key === key)?.label ?? 'Sistem'
  )
}

export function translateModule(mod: string): string {
  if (Object.hasOwn(MODULE_LABELS, mod)) {
    return MODULE_LABELS[mod] ?? mod
  }
  return mod
    .replace(/[-_]+/g, ' ')
    .replace(/\b\w/g, (char) => char.toUpperCase())
}

export function getPermissionOrder(code: string): number {
  const lower = code.toLowerCase()
  if (lower.endsWith('.read')) return 1
  if (lower.endsWith('.create')) return 2
  if (lower.endsWith('.update')) return 3
  if (lower.endsWith('.delete')) return 4
  if (lower.includes('read')) return 1
  if (lower.includes('create')) return 2
  if (lower.includes('update')) return 3
  if (lower.includes('delete')) return 4
  return 5
}

export function translatePermission(
  code: string,
  description?: string,
): string {
  const lower = code.toLowerCase()
  const parts = lower.split('.')
  const suffix = parts[parts.length - 1] ?? ''
  if (Object.hasOwn(ACTION_LABELS, suffix)) {
    return ACTION_LABELS[suffix] ?? suffix
  }
  return description ?? suffix.charAt(0).toUpperCase() + suffix.slice(1)
}
