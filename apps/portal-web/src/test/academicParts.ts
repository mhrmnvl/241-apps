import type {
  AcademicCalendarEntry,
  ClassTimetable,
  SchoolAchievement,
} from '@/features/landing'

function lesson(
  order: number,
  startTime: string,
  endTime: string,
  name: string,
) {
  return { order, startTime, endTime, name, isLesson: name !== 'Istirahat' }
}

export const SAMPLE_TIMETABLE: ClassTimetable[] = [
  {
    classroomName: 'VII-A',
    days: [
      {
        day: 'MONDAY',
        slots: [
          lesson(1, '07:15', '08:00', 'Upacara'),
          lesson(2, '08:00', '09:00', 'Matematika'),
          lesson(3, '09:00', '09:20', 'Istirahat'),
          lesson(4, '09:20', '10:00', 'Fikih'),
        ],
      },
      { day: 'TUESDAY', slots: [lesson(1, '07:00', '08:00', 'IPA')] },
    ],
  },
  {
    classroomName: 'VIII, B',
    days: [{ day: 'MONDAY', slots: [lesson(1, '06:45', '08:30', 'IPS')] }],
  },
]

export const SAMPLE_ACHIEVEMENTS: SchoolAchievement[] = [
  {
    name: 'Futsal Cup',
    fieldName: 'Olahraga',
    levelName: 'Kabupaten',
    rank: 'Juara 1',
    achievedOn: '2026-10-02',
  },
  { name: 'Lomba Poster', fieldName: 'Seni' },
  { name: 'Lomba Lain' },
]

export const SAMPLE_CALENDAR_ENTRIES: AcademicCalendarEntry[] = [
  {
    title: 'Pembagian Rapor',
    typeName: 'Kegiatan',
    startDate: '2026-12-19',
    endDate: '2026-12-19',
    startTime: '08:00',
    endTime: '11:00',
  },
  {
    title: 'Libur Akhir Tahun',
    typeName: 'Libur',
    startDate: '2026-12-30',
    endDate: '2027-01-02',
  },
]
