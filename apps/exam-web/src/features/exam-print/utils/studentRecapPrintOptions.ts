import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { gradeOfClassroom } from '@/features/exam-shared/classroomName'
import type { RecapDocType } from '../documents/studentScoreRecap'

export function buildRecapSubjectOptions(
  schedules: GradingSchedule[],
  subjectOf: (schedule: GradingSchedule) => string,
): string[] {
  const seen = new Set<string>()
  for (const schedule of schedules) seen.add(subjectOf(schedule))
  return [...seen].sort((left, right) => left.localeCompare(right, 'id'))
}

export function filterRecapBySubject(
  schedules: GradingSchedule[],
  selectedSubject: string,
  subjectOf: (schedule: GradingSchedule) => string,
): GradingSchedule[] {
  const list =
    selectedSubject === 'ALL'
      ? schedules
      : schedules.filter((schedule) => subjectOf(schedule) === selectedSubject)
  return [...list].sort(
    (left, right) =>
      compareGrades(left.classroomName ?? null, right.classroomName ?? null) ||
      subjectOf(left).localeCompare(subjectOf(right), 'id'),
  )
}

export function buildRecapGradeOptions(schedules: GradingSchedule[]): string[] {
  const seen = new Set<string>()
  const list: string[] = []
  for (const schedule of schedules) {
    const grade = gradeOfClassroom(schedule.classroomName ?? null)
    if (grade !== '-' && !seen.has(grade)) {
      seen.add(grade)
      list.push(grade)
    }
  }
  return list
}

export function filterRecapByGrade(
  schedules: GradingSchedule[],
  selectedGrade: string,
): GradingSchedule[] {
  if (selectedGrade === 'ALL') return schedules
  return schedules.filter(
    (schedule) =>
      gradeOfClassroom(schedule.classroomName ?? null) === selectedGrade,
  )
}

export function formatRecapSummary(options: {
  scheduleCount: number
  docType: RecapDocType
  totalSessionCount: number
  canPickStudents: boolean
  studentScope: 'all' | 'selected'
  selectedStudentCount: number
}): string {
  if (options.scheduleCount === 0) {
    return 'Tidak ada jadwal ujian yang sesuai filter.'
  }
  if (options.docType === 'score') {
    return `Akan mencetak ${options.scheduleCount} lembar rekap nilai kelas (${options.totalSessionCount} siswa).`
  }
  if (options.canPickStudents && options.studentScope === 'selected') {
    return `Akan mencetak ${options.selectedStudentCount} lembar detail soal & jawaban siswa.`
  }
  return `Akan mencetak ${options.totalSessionCount} lembar detail soal & jawaban siswa (${options.scheduleCount} kelas).`
}

export function toggleStudentSelection(
  current: string[],
  studentId: string,
  checked: boolean | 'indeterminate',
): string[] {
  const nextChecked = checked === true
  if (nextChecked && !current.includes(studentId))
    return [...current, studentId]
  if (!nextChecked) return current.filter((id) => id !== studentId)
  return current
}
