import {
  CalendarClock,
  ClipboardPen,
  Layers,
  ListChecks,
  Package,
  Printer,
  ShieldCheck,
  SlidersHorizontal,
  SquareCheckBig,
} from '@lucide/vue'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'
import { examMenuSection } from './examMenuSection'

export type {
  SubMenuItem,
  MenuItem,
  MenuSection,
} from '@mts241alikhlash/web-shared/types/menu.types'

export const menuSections: MenuSection[] = [
  {
    key: 'bank',
    label: 'Bank Soal',
    items: [
      {
        key: 'exam-packages',
        title: 'Paket Soal',
        url: '/exam/packages',
        icon: Package,
        requiredPermission: 'exam-packages.read',
      },
      {
        key: 'exam-package-review',
        title: 'Persetujuan Paket',
        url: '/exam/package-approvals',
        icon: SquareCheckBig,
        requiredPermission: 'exam-questions.approve',
      },
    ],
  },
  examMenuSection,
  {
    key: 'classwork',
    label: 'Non-ujian',
    items: [
      {
        key: 'classwork-activities',
        title: 'Kegiatan',
        url: '/classwork/activities',
        icon: Layers,
        requiredAnyPermission: [
          'exam-schedules.manage',
          'exam-schedules.manage-all',
          'exam-events.read',
        ],
      },
      {
        key: 'classwork-schedules',
        title: 'Jadwal',
        url: '/classwork/schedules',
        icon: CalendarClock,
        requiredAnyPermission: [
          'exam-schedules.manage',
          'exam-schedules.manage-all',
          'exam-events.read',
        ],
      },
      {
        key: 'classwork-grading',
        title: 'Penilaian',
        url: '/classwork/grading',
        icon: ClipboardPen,
        requiredAnyPermission: [
          'exam-grading.read',
          'exam-grading.read-all',
          'exam-grading.manage-all',
        ],
      },
      {
        key: 'classwork-grading-sheet',
        title: 'Lembar Pemeriksaan',
        url: '/classwork/print/grading-sheet',
        icon: Printer,
        requiredAnyPermission: [
          'exam-grading.read',
          'exam-grading.read-all',
          'exam-grading.manage-all',
        ],
      },
    ],
  },
  {
    key: 'mine',
    label: 'Saya',
    items: [
      {
        key: 'my-exams',
        title: 'Ujian Saya',
        url: '/my-exams',
        icon: ListChecks,
        requiredPermission: 'exam-sessions.take',
      },
    ],
  },
  {
    key: 'settings',
    label: 'Pengaturan',
    items: [
      {
        key: 'exam-presets',
        title: 'Preset',
        url: '/settings/presets',
        icon: SlidersHorizontal,
        requiredPermission: 'exam-settings.manage',
      },
      {
        key: 'exam-seb',
        title: 'Safe Exam Browser',
        url: '/settings/seb',
        icon: ShieldCheck,
        requiredPermission: 'exam-settings.manage',
      },
    ],
  },
]
