import {
  CalendarCheck,
  ClipboardList,
  FileText,
  LayoutDashboard,
  ListChecks,
  Medal,
  Settings,
  Trophy,
  UserRound,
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
        key: 'assessment-classwork',
        title: 'Penilaian Harian',
        url: '#',
        icon: ListChecks,
        items: [
          {
            title: 'Daftar Tugas',
            url: '/assessment/tasks',
            requiredPermission: 'assessment-items.read',
          },
          {
            title: 'Butir Penilaian',
            url: '/assessment/items',
            requiredPermission: 'student-scores.read',
          },
          {
            title: 'Impor/Ekspor Nilai',
            url: '/assessment/score-exchange',
            requiredPermission: 'assessment-items.rdm',
          },
          {
            title: 'Kirim ke RDM',
            url: '/assessment/rdm-push',
            requiredPermission: 'assessment-items.rdm-push-all',
          },
        ],
      },
      {
        key: 'exam',
        title: 'Ujian',
        url: '#',
        icon: Medal,
        items: [
          {
            title: 'Nilai Ujian',
            url: '/exam-score',
            requiredPermission: 'exam-scores.read',
          },
          {
            title: 'Ekspor Nilai',
            url: '/exam-score/export',
            requiredPermission: 'assessment-items.rdm',
          },
        ],
      },
      {
        key: 'extracurricular',
        title: 'Ekstrakurikuler',
        url: '#',
        icon: Trophy,
        items: [
          {
            title: 'Nilai',
            url: '/extracurricular/scores',
            requiredPermission: 'extracurricular-scores.read',
          },
        ],
      },
      {
        key: 'cocurricular',
        title: 'Kokurikuler',
        url: '/cocurricular',
        icon: Trophy,
        requiredPermission: 'cocurricular-scores.read',
      },
      {
        key: 'homeroom',
        title: 'Wali Kelas',
        url: '#',
        icon: UserRound,
        items: [
          {
            title: 'Data Rapor',
            url: '/class-teacher/report-data',
            requiredPermission: 'homeroom-records.read',
          },
          {
            title: 'Legger',
            url: '/class-teacher/ledger',
            requiredPermission: 'homeroom-records.read',
          },
        ],
      },
      {
        key: 'rapor',
        title: 'Rapor',
        url: '#',
        icon: FileText,
        items: [
          {
            title: 'Bobot Penilaian',
            url: '/assessment/weights',
            requiredPermission: 'assessment-items.read',
          },
          {
            title: 'Nilai Akhir',
            url: '/report-card/final-scores',
            requiredPermission: 'student-scores.read',
          },
          {
            title: 'Rapor Siswa',
            url: '/report-card',
            requiredPermission: 'report-cards.read',
          },
          {
            title: 'Cetak Rapor',
            url: '/report-card/print',
            requiredPermission: 'homeroom-records.read',
          },
        ],
      },
      {
        key: 'settings',
        title: 'Pengaturan',
        url: '#',
        icon: Settings,
        items: [
          {
            title: 'Pengaturan Rapor',
            url: '/settings/report-card',
            requiredPermission: 'report-cards.update',
          },
          {
            title: 'Ekspor Nilai',
            url: '/settings/rdm',
            requiredPermission: 'assessment-settings.read',
          },
        ],
      },
    ],
  },
  {
    key: 'attendance',
    label: 'Presensi Kelas',
    items: [
      {
        key: 'attendance',
        title: 'Presensi',
        url: '#',
        icon: CalendarCheck,
        items: [
          {
            title: 'Input Presensi',
            url: '/attendance/input',
            requiredPermission: 'attendances.manage',
          },
          {
            title: 'Rekapitulasi',
            url: '/attendance/recap',
            requiredPermission: 'attendances.read',
          },
        ],
      },
    ],
  },
  {
    key: 'mine',
    label: 'Milik Saya',
    items: [
      {
        key: 'my-scores',
        title: 'Nilai Saya',
        url: '/my/scores',
        icon: ClipboardList,
        requiredPermission: 'student-scores.read-own',
      },
      {
        key: 'my-report-card',
        title: 'Rapor Saya',
        url: '/my/report-card',
        icon: FileText,
        requiredPermission: 'report-cards.read-own',
      },
      {
        key: 'my-attendance',
        title: 'Presensi Saya',
        url: '/my/attendance',
        icon: CalendarCheck,
        requiredPermission: 'attendances.read-own',
      },
    ],
  },
]
