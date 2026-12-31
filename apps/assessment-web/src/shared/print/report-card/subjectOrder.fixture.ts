import type { components } from '@mts241alikhlash/assessment-api'

type ReportCardPrintDataDto = components['schemas']['ReportCardPrintDataDto']
type PrintedStudentDto = components['schemas']['PrintedStudentDto']

const PAI = 'Pendidikan Agama Islam'
const LOCAL = 'Muatan Lokal'
const BOARDING = 'Mapel Kepesantrenan'

export const PLACED_SUBJECTS: readonly [string, string, string | null][] = [
  ['QH', "Al-Qur'an Hadits", PAI],
  ['AKH', 'Akidah Akhlak', PAI],
  ['FQH', 'Fikih', PAI],
  ['SKI', 'Sejarah Kebudayaan Islam', PAI],
  ['BAR', 'Bahasa Arab', null],
  ['PKN', 'Pendidikan Pancasila dan Kewarganegaraan', null],
  ['BIN', 'Bahasa Indonesia', null],
  ['MAT', 'Matematika', null],
  ['IPA', 'Ilmu Pengetahuan Alam', null],
  ['IPS', 'Ilmu Pengetahuan Sosial', null],
  ['BIG', 'Bahasa Inggris', null],
  ['PJOK', 'Pendidikan Jasmani, Olahraga, dan Kesehatan', null],
  ['INF', 'Informatika', null],
  ['PRK', 'Prakarya', null],
  ['SND', 'Bahasa Sunda', LOCAL],
  ['TFZ', 'Tahfidz', LOCAL],
  ['BLG', 'Balaghoh', BOARDING],
  ['BK', 'Bimbingan Konseling', BOARDING],
  ['HDS', 'Hadits', BOARDING],
  ['KJM', "Kejam'iyyahan", BOARDING],
  ['UMUM8', 'Muatan Umum (Tingkat 8)', BOARDING],
  ['UMUM', 'Muatan Umum (Tingkat 9)', BOARDING],
  ['MSH', 'Mustholah Hadits', BOARDING],
  ['MTL', "Muthola'ah", BOARDING],
  ['NHW', 'Nahwu', BOARDING],
  ['SBK', 'Seni Budaya', BOARDING],
  ['SHF', 'Shorof', BOARDING],
  ['SYR', 'Syariah / Faroidh', BOARDING],
  ['TAF', "Tafsir Al-Qur'an", BOARDING],
  ['TJW', 'Tajwid / Tahsin', BOARDING],
  ['TWH', 'Tauhid', BOARDING],
  ['UFQ', 'Ushul Fiqih', BOARDING],
]

const DELETED = ['BK', 'UMUM8', 'UMUM', 'SBK']
const NOT_TAUGHT: Record<number, string[]> = {
  7: ['BLG', 'MSH', 'UFQ'],
  8: ['BLG', 'MSH', 'UFQ'],
  9: ['KJM', 'MTL', 'TJW'],
}

interface Fixture {
  subjectId: string
  name: string
}

export function subjectsOfGrade(grade: number): Fixture[] {
  return PLACED_SUBJECTS.filter(
    ([code]) => !DELETED.includes(code) && !NOT_TAUGHT[grade].includes(code),
  )
    .map(([code, name]) => ({ subjectId: code, name }))
    .reverse()
}

export function subjectsOfOldCard(): Fixture[] {
  return PLACED_SUBJECTS.map(([code, name]) => ({
    subjectId: code,
    name: code === 'FQH' ? 'Fiqih' : name,
  })).reverse()
}

function printedSubject(subject: Fixture, position: number) {
  const score = 70 + (position % 30)
  return {
    number: position + 1,
    parentLabel: position % 2 === 0 ? 'Al-Quran' : null,
    letter: position % 2 === 0 ? 'a' : null,
    subject: {
      ...subject,
      code: subject.subjectId,
      score,
      letter: 'B' as const,
      predicateLabel: `Menguasai materi ${position + 1}.`,
      words: `nilai ${score}`,
      classAverage: 80,
    },
  }
}

export function printData(
  subjects: Fixture[],
  isMissing: (position: number) => boolean,
): ReportCardPrintDataDto {
  const student: PrintedStudentDto = {
    enrollmentId: 'e1',
    isDraft: false,
    studentName: 'Fulan bin Fulan',
    studentNis: '2026001',
    studentNisn: '0011223344',
    className: 'VII-A',
    classCode: 'VII-A',
    semesterLabel: '1 (Ganjil)',
    semesterName: 'Ganjil',
    academicYearName: '2026/2027',
    phase: 'D',
    total: 2000,
    average: 82.5,
    rank: 3,
    classSize: 30,
    homeroomNote: 'Tetap semangat.',
    cocurricularNote: null,
    promotion: null,
    absence: { sickDays: 1, excusedDays: 0, absentDays: 0 },
    subjects: subjects.flatMap((subject, position) =>
      isMissing(position) ? [] : [printedSubject(subject, position)],
    ),
    unscoredSubjects: subjects.filter((_, position) => isMissing(position)),
    extracurriculars: [],
    cocurriculars: [],
    personality: [],
    achievements: [],
    recap: Object.fromEntries(
      subjects.map(({ subjectId }, position) => [
        subjectId,
        { '7-odd': 70 + position, '7-even': 72 + position },
      ]),
    ),
  }
  return {
    classroomId: 'c1',
    semesterId: 's1',
    isEvenSemester: false,
    school: { name: 'MTs Persis 241 Al-Ikhlash', addressLines: ['Bandung'] },
    settings: {
      printPlace: 'Bandung',
      printDate: '2026-12-19',
      conductScale: [],
    },
    signers: {
      principal: { name: 'Kepala', number: '12345', numberLabel: 'NIY' },
      homeroom: { name: 'Wali', number: '67890', numberLabel: 'NIY' },
    },
    subjectPlacements: PLACED_SUBJECTS.map(
      ([subjectId, , parentLabel], index) => ({
        subjectId,
        parentLabel,
        sortOrder: index + 1,
      }),
    ),
    students: [student],
  }
}
