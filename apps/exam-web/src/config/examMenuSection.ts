import {
  CalendarClock,
  ClipboardPen,
  NotebookPen,
  Printer,
  Users,
} from '@lucide/vue'
import type { MenuSection } from '@mts241alikhlash/web-shared/types/menu.types'

export const examMenuSection: MenuSection = {
  key: 'exam',
  label: 'Ujian',
  items: [
    {
      key: 'exam-prepare',
      title: 'Persiapan',
      url: '#',
      icon: Users,
      items: [
        {
          title: 'Periode Ujian',
          url: '/exam/events',
          requiredAnyPermission: ['exam-events.read', 'exam-events.manage'],
        },
        {
          title: 'Ruangan',
          url: '/exam/room-setup',
          requiredAnyPermission: ['exam-events.read', 'exam-events.manage'],
        },
        {
          title: 'Nomor Peserta',
          url: '/exam/participant-numbers',
          requiredPermission: 'exam-events.manage',
        },
        {
          title: 'Pembagian Kursi',
          url: '/exam/seat-assignment',
          requiredAnyPermission: ['exam-events.read', 'exam-events.manage'],
        },
        {
          title: 'Kegiatan',
          url: '/exam/activities',
          requiredAnyPermission: [
            'exam-schedules.manage-all',
            'exam-events.read',
          ],
        },
        {
          title: 'Jadwal',
          url: '/exam/schedules',
          requiredAnyPermission: [
            'exam-schedules.manage-all',
            'exam-events.read',
          ],
        },
        {
          title: 'Jadwal Pengawas',
          url: '/exam/supervisor-schedule',
          requiredAnyPermission: ['exam-events.read', 'exam-events.manage'],
        },
      ],
    },
    {
      key: 'exam-run',
      title: 'Pelaksanaan',
      url: '#',
      icon: CalendarClock,
      items: [
        {
          title: 'Monitoring',
          url: '/exam/rooms',
          requiredAnyPermission: [
            'exam-rooms.supervise',
            'exam-rooms.technician',
            'exam-rooms.read-all',
            'exam-rooms.manage-all',
          ],
        },
        {
          title: 'Monitoring Semua Ruang',
          url: '/exam/monitoring',
          requiredAnyPermission: [
            'exam-rooms.technician',
            'exam-rooms.read-all',
            'exam-rooms.manage-all',
          ],
        },
        {
          title: 'Berita Acara',
          url: '/exam/reports',
          requiredAnyPermission: [
            'exam-rooms.supervise',
            'exam-rooms.technician',
            'exam-rooms.read-all',
            'exam-rooms.manage-all',
          ],
        },
      ],
    },
    {
      key: 'exam-grading',
      title: 'Penilaian',
      url: '/exam/grading',
      icon: ClipboardPen,
      requiredAnyPermission: [
        'exam-grading.read',
        'exam-grading.read-all',
        'exam-grading.manage-all',
      ],
    },
    {
      key: 'exam-offline-scores',
      title: 'Nilai Offline',
      url: '/exam/offline-scores',
      icon: NotebookPen,
      requiredAnyPermission: [
        'exam-grading.read',
        'exam-grading.read-all',
        'exam-grading.manage-all',
      ],
    },
    {
      key: 'exam-print',
      title: 'Cetak Dokumen',
      url: '#',
      icon: Printer,
      items: [
        {
          title: 'Jadwal Ujian',
          url: '/exam/print/schedule',
          requiredAnyPermission: ['exam-events.manage', 'exam-events.read'],
        },
        {
          title: 'Kartu Peserta',
          url: '/exam/print/cards',
          requiredAnyPermission: ['exam-events.manage', 'exam-events.read'],
        },
        {
          title: 'Nomor Meja',
          url: '/exam/print/desks',
          requiredAnyPermission: ['exam-events.manage', 'exam-events.read'],
        },
        {
          title: 'Daftar Hadir Peserta',
          url: '/exam/print/student-attendance',
          requiredAnyPermission: ['exam-events.manage', 'exam-events.read'],
        },
        {
          title: 'Daftar Hadir Pengawas',
          url: '/exam/print/staff-attendance',
          requiredAnyPermission: ['exam-events.manage', 'exam-events.read'],
        },
        {
          title: 'Lembar Pemeriksaan Uraian',
          url: '/exam/print/grading-sheet',
          requiredAnyPermission: [
            'exam-grading.read',
            'exam-grading.read-all',
            'exam-grading.manage-all',
          ],
        },
        {
          title: 'Score Sheet',
          url: '/exam/print/score-sheet',
          requiredAnyPermission: [
            'exam-grading.read',
            'exam-grading.read-all',
            'exam-grading.manage-all',
          ],
        },
        {
          title: 'Daftar Soal dan Kunci',
          url: '/exam/print/question-keys',
          requiredAnyPermission: ['exam-events.manage', 'exam-events.read'],
        },
        {
          title: 'Rekap Soal Siswa',
          url: '/exam/print/student-recap',
          requiredAnyPermission: [
            'exam-grading.read',
            'exam-grading.read-all',
            'exam-grading.manage-all',
          ],
        },
      ],
    },
  ],
}
