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
          {
            title: 'Daftar Kelas',
            url: '/academic/classroom',
            requiredPermission: 'classrooms.read',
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
          {
            title: 'Mata Pelajaran',
            url: '/learning/subject',
            requiredPermission: 'subjects.read',
          },
          {
            title: 'Urutan Mapel',
            url: '/learning/subject-order',
            requiredPermission: 'subjects.read',
          },
          {
            title: 'Penugasan Mengajar',
            url: '/learning/teaching-assignment',
            requiredAnyPermission: [
              'teaching-assignments.read',
              'teaching-assignments.read-own',
            ],
          },
          {
            title: 'Jam Pelajaran',
            url: '/learning/time-slot',
            requiredPermission: 'time-slots.update',
          },
          {
            title: 'Jadwal Pelajaran',
            url: '/learning/lesson',
            requiredPermission: 'schedules.read',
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
            title: 'Tipe Jam',
            url: '/setting/time-slot-type',
            requiredPermission: 'time-slots.read',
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
  {
    key: 'student-view',
    label: 'Milik Saya',
    items: [
      {
        key: 'student-view-academic',
        title: 'Akademik Saya',
        url: '#',
        icon: BookOpen,
        items: [
          {
            title: 'Jadwal Pelajaran',
            url: '/academic/my/schedule',
            requiredPermission: 'schedules.read-own',
          },
          {
            title: 'Kelas Saya',
            url: '/academic/my/classroom',
            requiredPermission: 'classrooms.read-own',
          },
          {
            title: 'Mata Pelajaran Saya',
            url: '/learning/my-subject',
            requiredPermission: 'classrooms.read-own',
          },
        ],
      },
    ],
  },
]

export const menuSections = academicMenuSections
