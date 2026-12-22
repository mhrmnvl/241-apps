import {
  formatTime,
  toDateInput,
} from '@mts241alikhlash/web-shared/utils/format'
import { gradeNumberOf } from '@/features/exam-shared/classroomName'

export const formatPrintRange = (startsAt: string, endsAt: string) =>
  `${formatTime(startsAt)} - ${formatTime(endsAt)}`

export const formatEventPeriod = (startsAt: string) => {
  const [year = 0, month = 0] = toDateInput(startsAt).split('-').map(Number)
  const odd = month >= 7
  const start = odd ? year : year - 1
  return `Semester ${odd ? 'Ganjil' : 'Genap'} Tahun Ajaran ${start}/${start + 1}`
}

export const gradeOf = (classroomName: string | null): string | null => {
  const grade = gradeNumberOf(classroomName)
  return grade === null ? null : String(grade)
}
