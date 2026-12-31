import {
  BookOpenCheck,
  CalendarCheck,
  ClipboardList,
  ClipboardX,
  CloudUpload,
  Compass,
  FileArchive,
  FileText,
  HeartHandshake,
  LayoutDashboard,
  Settings,
  Sparkles,
  Trophy,
} from '@lucide/vue'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'

export type {
  SubMenuItem,
  MenuItem,
  MenuSection,
} from '@mts241alikhlash/web-shared/types/menu.types'

export const menuSections: MenuSection[] = [
  {
    key: 'overview',
    label: 'Ringkasan',
    items: [
      {
        key: 'dashboard',
        title: 'Dasbor',
        url: '/dashboard',
        icon: LayoutDashboard,
      },
    ],
  },
  {
    key: 'assessment',
    label: 'Penilaian',
    items: [
      {
        key: 'teaching-all',
        title: 'Daftar Kelas Mengajar',
        url: '/teaching',
        icon: BookOpenCheck,
        requiredPermission: 'teaching-assignments.read',
      },
      {
        key: 'empty-teaching-assignments',
        title: 'Penugasan Kosong',
        url: '/assessment/empty-teaching-assignments',
        icon: ClipboardX,
        requiredPermission: 'teaching-assignments.delete',
      },
      {
        key: 'rdm-push',
        title: 'Kirim ke RDM',
        url: '/assessment/rdm-push',
        icon: CloudUpload,
        requiredPermission: 'assessment-items.rdm-push-all',
      },
      {
        key: 'persis-report',
        title: 'Rapor Digital PERSIS',
        url: '/assessment/persis-report',
        icon: FileArchive,
        requiredPermission: 'persis-reports.manage',
      },
      {
        key: 'report-card-settings',
        title: 'Pengaturan Rapor',
        url: '/settings/report-card',
        icon: Settings,
        requiredPermission: 'report-cards.update',
      },
      {
        key: 'persis-report-settings',
        title: 'Pengaturan Rapor Digital',
        url: '/settings/persis-report',
        icon: Settings,
        requiredPermission: 'persis-reports.manage',
      },
    ],
  },
  {
    key: 'mine',
    label: 'Hasil Belajar',
    items: [
      {
        key: 'my-scores',
        title: 'Nilai',
        url: '/my/scores',
        icon: ClipboardList,
        requiredPermission: 'student-scores.read-own',
      },
      {
        key: 'my-absence',
        title: 'Kehadiran',
        url: '/my/absence',
        icon: CalendarCheck,
        requiredPermission: 'student-scores.read-own',
      },
      {
        key: 'my-conduct',
        title: 'Sikap',
        url: '/my/conduct',
        icon: HeartHandshake,
        requiredPermission: 'student-scores.read-own',
      },
      {
        key: 'my-extracurricular',
        title: 'Ekstrakurikuler',
        url: '/my/extracurricular',
        icon: Sparkles,
        requiredPermission: 'student-scores.read-own',
      },
      {
        key: 'my-cocurricular',
        title: 'Kokurikuler',
        url: '/my/cocurricular',
        icon: Compass,
        requiredPermission: 'student-scores.read-own',
      },
      {
        key: 'my-achievements',
        title: 'Prestasi',
        url: '/my/achievements',
        icon: Trophy,
        requiredPermission: 'student-scores.read-own',
      },
      {
        key: 'my-report-card',
        title: 'Rapor',
        url: '/my/report-card',
        icon: FileText,
        requiredPermission: 'report-cards.read-own',
      },
    ],
  },
]
