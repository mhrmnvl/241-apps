import {
  BookOpen,
  CalendarDays,
  CalendarRange,
  ClipboardList,
  ListChecks,
} from '@lucide/vue'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'
import { REFERENCE_LISTS } from '@/features/academic/reference-list/lists'

export type {
  MenuItem,
  MenuSection,
  SubMenuItem,
} from '@mts241alikhlash/web-shared/types/menu.types'

export const academicMenuSections: MenuSection[] = [
  {
    key: 'academic',
    label: 'Akademik',
    items: [
      {
        key: 'academic-calendar-semester',
        title: 'Periode Akademik',
        url: '#',
        icon: CalendarDays,
        items: [
          {
            title: 'Tahun Ajaran',
            url: '/academic/academic-year',
            requiredPermission: 'academic-years.update',
          },
          {
            title: 'Semester',
            url: '/academic/semester',
            requiredPermission: 'semesters.update',
          },
          {
            title: 'Kenaikan Kelas',
            url: '/academic/semester/promotion',
            requiredPermission: 'semesters.create',
          },
        ],
      },
      {
        key: 'academic-calendars',
        title: 'Kalender Pendidikan',
        url: '#',
        icon: CalendarRange,
        items: [
          {
            title: 'Kalender',
            url: '/academic/education-calendar',
            requiredPermission: 'academic-calendars.read',
          },
          {
            title: 'Manajemen Kalender',
            url: '/academic/education-calendar/manage',
            requiredPermission: 'academic-calendars.create',
          },
        ],
      },
      {
        key: 'academic-classroom',
        title: 'Kelas',
        url: '#',
        icon: ClipboardList,
        items: [
          {
            title: 'Tingkat Kelas',
            url: '/academic/grade',
            requiredPermission: 'classrooms.update',
          },
        ],
      },
      {
        key: 'academic-teaching',
        title: 'Pengajaran',
        url: '#',
        icon: BookOpen,
        items: [
          {
            title: 'Kurikulum',
            url: '/academic/curriculum',
            requiredPermission: 'curricula.read',
          },
        ],
      },
    ],
  },
  {
    key: 'settings',
    label: 'Pengaturan',
    items: [
      {
        key: 'settings-reference-lists',
        title: 'Data Referensi Santri',
        url: '#',
        icon: ClipboardList,
        items: REFERENCE_LISTS.map((list) => ({
          title: list.menuLabel,
          url: `/setting/${list.path}`,
          requiredPermission: `${list.path}.read`,
        })),
      },
      {
        key: 'settings-academic-ref',
        title: 'Data Akademik',
        url: '#',
        icon: ListChecks,
        items: [
          {
            title: 'Tipe Semester',
            url: '/setting/semester-type',
            requiredPermission: 'academic-calendar-types.read',
          },
          {
            title: 'Hari Libur Mingguan',
            url: '/setting/weekly-holiday',
            requiredPermission: 'academic-settings.read',
          },
          {
            title: 'Identitas Madrasah',
            url: '/setting/school-identity',
            requiredPermission: 'academic-settings.read',
          },
          {
            title: 'Nilai KKM',
            url: '/setting/passing-score',
            requiredPermission: 'academic-settings.read',
          },
          {
            title: 'Tipe Kalender',
            url: '/setting/academic-calendar-type',
            requiredPermission: 'academic-calendar-types.read',
          },
        ],
      },
    ],
  },
]

export const menuSections = academicMenuSections
