import {
  BookOpen,
  BookOpenCheck,
  ClipboardList,
  GraduationCap,
  HeartHandshake,
  Mail,
  Newspaper,
  Package,
  ShieldCheck,
  UserPlus,
  Users,
  Wallet,
} from '@lucide/vue'
import type { LauncherAppDetail, LauncherGroup } from '../types'

export const LAUNCHER_LABELS: Record<string, string> = {
  academic: 'Akademik',
  admin: 'Administrasi',
  admission: 'PPDB',
  assessment: 'Penilaian',
  correspondence: 'Persuratan',
  counseling: 'BK & Kesantrian',
  exam: 'Ujian',
  finance: 'Keuangan',
  employee: 'Kepegawaian',
  inventory: 'Inventaris',
  library: 'Perpustakaan',
  portal: 'Website Sekolah',
}

export const LAUNCHER_DETAILS: Record<string, LauncherAppDetail> = {
  academic: {
    icon: GraduationCap,
    tile: 'bg-primary',
    wash: 'from-primary/8',
    mark: 'text-primary',
    description:
      'Data siswa, kelas, kurikulum, jadwal pelajaran, dan kalender akademik',
  },
  admin: {
    icon: ShieldCheck,
    tile: 'bg-muted-foreground',
    wash: 'from-muted-foreground/8',
    mark: 'text-muted-foreground',
    description: 'Pengguna, peran, hak akses, dan data kelembagaan',
  },
  admission: {
    icon: UserPlus,
    tile: 'bg-success',
    wash: 'from-success/8',
    mark: 'text-success',
    description: 'Pendaftaran santri baru',
  },
  assessment: {
    icon: BookOpenCheck,
    tile: 'bg-chart-2',
    wash: 'from-chart-2/8',
    mark: 'text-chart-2',
    description: 'Nilai, rapor, dan presensi kelas',
  },
  correspondence: {
    icon: Mail,
    tile: 'bg-chart-4',
    wash: 'from-chart-4/8',
    mark: 'text-chart-4',
    description: 'Surat keluar, surat masuk, template, dan disposisi',
  },
  counseling: {
    icon: HeartHandshake,
    tile: 'bg-chart-2',
    wash: 'from-chart-2/8',
    mark: 'text-chart-2',
    description:
      'Layanan bimbingan konseling, catatan pelanggaran, dan pembinaan santri',
  },
  exam: {
    icon: ClipboardList,
    tile: 'bg-info',
    wash: 'from-info/8',
    mark: 'text-info',
    description: 'Paket soal, jadwal, dan pelaksanaan ujian berbasis komputer',
  },
  finance: {
    icon: Wallet,
    tile: 'bg-success',
    wash: 'from-success/8',
    mark: 'text-success',
    description:
      'Kas harian, akuntansi, periode pembukuan, dan laporan keuangan',
  },
  employee: {
    icon: Users,
    tile: 'bg-chart-1',
    wash: 'from-chart-1/8',
    mark: 'text-chart-1',
    description: 'Data pegawai, presensi, izin dan cuti, serta slip gaji',
  },
  inventory: {
    icon: Package,
    tile: 'bg-warning',
    wash: 'from-warning/8',
    mark: 'text-warning',
    description: 'Aset, unit barang, dan peminjaman',
  },
  library: {
    icon: BookOpen,
    tile: 'bg-chart-5',
    wash: 'from-chart-5/8',
    mark: 'text-chart-5',
    description: 'Katalog buku, sirkulasi peminjaman, denda, dan bebas pustaka',
  },
  portal: {
    icon: Newspaper,
    tile: 'bg-chart-3',
    wash: 'from-chart-3/8',
    mark: 'text-chart-3',
    description: 'Berita, agenda, galeri, dan halaman situs madrasah',
  },
}

export const LAUNCHER_GROUPS: readonly LauncherGroup[] = [
  {
    title: 'Pembelajaran',
    keys: ['academic', 'assessment', 'exam', 'library', 'counseling'],
  },
  {
    title: 'Administrasi dan Keuangan',
    keys: ['employee', 'finance', 'inventory', 'correspondence'],
  },
  {
    title: 'Penerimaan dan Publikasi',
    keys: ['admission', 'portal'],
  },
  {
    title: 'Pengaturan',
    keys: ['admin'],
  },
]
