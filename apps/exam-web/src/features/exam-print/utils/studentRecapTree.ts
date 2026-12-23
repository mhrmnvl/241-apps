import { compareGrades } from '@mts241alikhlash/web-shared/utils/grade'
import type { ExamEvent } from '@/features/exam-event/types'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { gradeOfClassroom } from '@/features/exam-shared/classroomName'
import type { RecapSubjectNode } from '../components/studentRecapColumns'

const slug = (text: string) => text.toLowerCase().replace(/[^a-z0-9]+/g, '-')

export function buildRecapSubjects(
  schedules: GradingSchedule[],
  subjectName: (schedule: GradingSchedule) => string,
): RecapSubjectNode[] {
  const groups = new Map<string, RecapSubjectNode>()
  for (const schedule of schedules) {
    const subject = subjectName(schedule)
    const id = slug(subject)
    const node = groups.get(id) ?? { id, subject, classes: [] }
    node.classes.push(schedule)
    groups.set(id, node)
  }
  return [...groups.values()]
    .map((group) => ({
      ...group,
      classes: [...group.classes].sort((left, right) =>
        compareGrades(left.classroomName ?? null, right.classroomName ?? null),
      ),
    }))
    .sort((left, right) => left.subject.localeCompare(right.subject, 'id'))
}

export function buildRecapGradeList(classes: GradingSchedule[]): string[] {
  const seen = new Set<string>()
  const list: string[] = []
  for (const item of classes) {
    const label = gradeOfClassroom(item.classroomName ?? null)
    if (label !== '-' && !seen.has(label)) {
      seen.add(label)
      list.push(label)
    }
  }
  return list
}

export function resolveRecapTitle(options: {
  activeEvent: ExamEvent | null
  activeSubject: RecapSubjectNode | null
  activeClass: GradingSchedule | null
}): string {
  if (options.activeClass) {
    return `${options.activeSubject?.subject ?? ''} · Kelas ${options.activeClass.classroomName ?? '-'}`
  }
  if (options.activeSubject) return options.activeSubject.subject
  if (options.activeEvent) return options.activeEvent.name
  return 'Rekap Soal Siswa'
}

export function resolveRecapBackTarget(options: {
  activeEvent: ExamEvent | null
  activeSubject: RecapSubjectNode | null
  activeClass: GradingSchedule | null
}): {
  label: string
  eventId: string | null
  subjectId?: string | null
} | null {
  if (!options.activeEvent) return null
  if (options.activeClass && options.activeSubject) {
    return {
      label: 'Kembali ke daftar kelas',
      eventId: options.activeEvent.id,
      subjectId: options.activeSubject.id,
    }
  }
  if (options.activeSubject) {
    return {
      label: 'Kembali ke daftar mata pelajaran',
      eventId: options.activeEvent.id,
    }
  }
  return { label: 'Kembali ke daftar periode', eventId: null }
}
