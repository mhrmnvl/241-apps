import {
  Award,
  BookOpen,
  CalendarDays,
  CalendarRange,
  ClipboardList,
  GraduationCap,
  ListChecks,
  Sparkles,
  Users,
} from '@lucide/vue'
import type {
  MenuSection,
  SubMenuItem,
} from '@mts241alikhlash/web-shared/types/menu.types'
import { REFERENCE_LISTS } from '@/features/academic/reference-list/lists'

export type {
  MenuItem,
  MenuSection,
  SubMenuItem,
} from '@mts241alikhlash/web-shared/types/menu.types'

function sub(
  title: string,
  url: string,
  requiredPermission: string,
): SubMenuItem {
  return { title, url, requiredPermission }
}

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
          sub(
            'Tahun Ajaran',
            '/academic/academic-year',
            'academic-years.update',
          ),
          sub('Semester', '/academic/semester', 'semesters.update'),
          sub(
            'Kenaikan Kelas',
            '/academic/semester/promotion',
            'semesters.create',
          ),
        ],
      },
      {
        key: 'academic-calendars',
        title: 'Kalender Pendidikan',
        url: '#',
        icon: CalendarRange,
        items: [
          sub(
            'Kalender',
            '/academic/education-calendar',
            'academic-calendars.read',
          ),
          sub(
            'Manajemen Kalender',
            '/academic/education-calendar/manage',
            'academic-calendars.create',
          ),
        ],
      },
      {
        key: 'academic-classroom',
        title: 'Kelas',
        url: '#',
        icon: ClipboardList,
        items: [
          sub('Tingkat Kelas', '/academic/grade', 'classrooms.update'),
          sub('Daftar Kelas', '/academic/classroom', 'classrooms.read'),
        ],
      },
      {
        key: 'academic-teaching',
        title: 'Pengajaran',
        url: '#',
        icon: BookOpen,
        items: [
          sub('Kurikulum', '/academic/curriculum', 'curricula.read'),
          sub('Mata Pelajaran', '/learning/subject', 'subjects.read'),
          sub('Urutan Mapel', '/learning/subject-order', 'subjects.read'),
          {
            title: 'Penugasan Mengajar',
            url: '/learning/teaching-assignment',
            requiredAnyPermission: [
              'teaching-assignments.read',
              'teaching-assignments.read-own',
            ],
          },
          sub('Jam Pelajaran', '/learning/time-slot', 'time-slots.update'),
          sub('Jadwal Pelajaran', '/learning/lesson', 'schedules.read'),
        ],
      },
    ],
  },
  {
    key: 'student-affairs',
    label: 'Kesiswaan',
    items: [
      {
        key: 'student-affairs-students',
        title: 'Kesiswaan',
        url: '#',
        icon: Users,
        items: [
          sub('Daftar Siswa', '/student', 'students.read'),
          sub('Akun Siswa', '/student/account', 'students.read'),
          sub('Data Orang Tua', '/data/parent', 'parents.read'),
          sub('Relasi Orang Tua', '/data/parent-relation', 'students.update'),
        ],
      },
      {
        key: 'student-affairs-extracurricular',
        title: 'Ekstrakurikuler',
        url: '/student/extracurricular',
        icon: Sparkles,
        requiredPermission: 'extracurriculars.read',
      },
      {
        key: 'student-affairs-achievement',
        title: 'Prestasi',
        url: '/student/achievement',
        icon: Award,
        requiredPermission: 'achievements.read',
      },
      {
        key: 'student-affairs-graduation',
        title: 'Kelulusan',
        url: '#',
        icon: GraduationCap,
        items: [
          sub('Luluskan Siswa', '/academic/graduation', 'graduations.read'),
          sub('Alumni', '/student/alumni', 'graduations.read'),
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
        items: REFERENCE_LISTS.map((list) =>
          sub(list.menuLabel, `/setting/${list.path}`, `${list.path}.read`),
        ),
      },
      {
        key: 'settings-academic-ref',
        title: 'Data Akademik',
        url: '#',
        icon: ListChecks,
        items: [
          sub(
            'Tipe Semester',
            '/setting/semester-type',
            'academic-calendar-types.read',
          ),
          sub(
            'Hari Libur Mingguan',
            '/setting/weekly-holiday',
            'academic-settings.read',
          ),
          sub(
            'Identitas Madrasah',
            '/setting/school-identity',
            'academic-settings.read',
          ),
          sub('Nilai KKM', '/setting/passing-score', 'academic-settings.read'),
          sub('Tipe Jam', '/setting/time-slot-type', 'time-slots.read'),
          sub(
            'Tipe Kalender',
            '/setting/academic-calendar-type',
            'academic-calendar-types.read',
          ),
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
          sub(
            'Jadwal Pelajaran',
            '/academic/my/schedule',
            'schedules.read-own',
          ),
          sub('Kelas Saya', '/academic/my/classroom', 'classrooms.read-own'),
          sub(
            'Mata Pelajaran Saya',
            '/learning/my-subject',
            'classrooms.read-own',
          ),
        ],
      },
    ],
  },
]

export const menuSections = academicMenuSections
