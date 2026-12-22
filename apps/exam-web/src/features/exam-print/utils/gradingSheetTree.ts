import {
  formatDate,
  toDateInput,
} from '@mts241alikhlash/web-shared/utils/format'
import type { ExamEvent } from '@/features/exam-event/types'
import type { GradingSchedule } from '@/features/exam-grading/types'
import {
  compareClassroom,
  compareGrade,
} from '@/features/exam-shared/classroomName'
import { gradeOf } from '../format'
import { matchesKeyword } from './printViewHelpers'

export const GRADING_ALL = 'ALL'

export interface GradingSubjectNode {
  id: string
  dayKey: string
  subject: string
  startsAt: string
  endsAt: string
  classes: GradingSchedule[]
}

export interface GradingDayNode {
  id: string
  startsAt: string
  subjects: GradingSubjectNode[]
}

const slug = (text: string) => text.toLowerCase().replace(/[^a-z0-9]+/g, '-')

export function schedulesOfEvent(
  list: GradingSchedule[],
  event: ExamEvent,
): GradingSchedule[] {
  return list.filter(
    (item) => item.startsAt >= event.startsAt && item.startsAt <= event.endsAt,
  )
}

export function buildGradingDays(
  schedules: GradingSchedule[],
  subjectName: (schedule: GradingSchedule) => string,
): GradingDayNode[] {
  const groups = new Map<string, GradingSubjectNode>()
  for (const schedule of schedules) {
    if (schedule.kind === 'MAKEUP') continue
    const subject = subjectName(schedule)
    const key = `${schedule.startsAt}-${schedule.endsAt}-${slug(subject)}`
    const node = groups.get(key) ?? {
      id: key,
      dayKey: toDateInput(schedule.startsAt),
      subject,
      startsAt: schedule.startsAt,
      endsAt: schedule.endsAt,
      classes: [],
    }
    node.classes.push(schedule)
    groups.set(key, node)
  }
  const byDay = new Map<string, GradingSubjectNode[]>()
  for (const node of groups.values()) {
    const held = byDay.get(node.dayKey) ?? []
    held.push(node)
    byDay.set(node.dayKey, held)
  }
  return [...byDay.entries()]
    .map(([id, subjects]) => ({
      id,
      startsAt: subjects[0].startsAt,
      subjects: subjects.sort(
        (left, right) =>
          left.startsAt.localeCompare(right.startsAt) ||
          left.subject.localeCompare(right.subject, 'id'),
      ),
    }))
    .sort((left, right) => left.startsAt.localeCompare(right.startsAt))
}

export function buildGradingGradeOptions(classes: GradingSchedule[]): string[] {
  return [
    ...new Set(
      classes
        .map((item) => gradeOf(item.classroomName ?? null))
        .filter((grade): grade is string => grade !== null),
    ),
  ].sort(compareGrade)
}

export function filterGradingClasses(
  classes: GradingSchedule[],
  gradeFilter: string,
  search: string,
): GradingSchedule[] {
  return classes
    .filter(
      (item) =>
        gradeFilter === GRADING_ALL ||
        gradeOf(item.classroomName ?? null) === gradeFilter,
    )
    .filter((item) => matchesKeyword(item.classroomName ?? '', search))
    .sort((left, right) =>
      compareClassroom(left.classroomName ?? null, right.classroomName ?? null),
    )
}

export function resolveGradingTitle(options: {
  activeEvent: ExamEvent | null
  activeDay: GradingDayNode | null
  activeSubject: GradingSubjectNode | null
  activeClass: GradingSchedule | null
}): string {
  if (options.activeClass) {
    return `${options.activeSubject?.subject ?? ''} · Kelas ${options.activeClass.classroomName ?? ''}`
  }
  if (options.activeSubject) return options.activeSubject.subject
  if (options.activeDay)
    return formatDate(options.activeDay.startsAt, 'weekdayLong')
  if (options.activeEvent) return options.activeEvent.name
  return 'Lembar Pemeriksaan Uraian'
}

export function resolveGradingBackLabel(options: {
  activeDay: GradingDayNode | null
  activeSubject: GradingSubjectNode | null
  activeClass: GradingSchedule | null
}): string {
  if (options.activeClass) return 'Kembali ke daftar kelas'
  if (options.activeSubject) return 'Kembali ke daftar mapel'
  if (options.activeDay) return 'Kembali ke semua hari'
  return 'Kembali ke daftar periode'
}

export function resolveGradingTargets(options: {
  atEventList: boolean
  activeDay: GradingDayNode | null
  activeSubject: GradingSubjectNode | null
  activeClass: GradingSchedule | null
  filteredClasses: GradingSchedule[]
  days: GradingDayNode[]
}): GradingSchedule[] {
  if (options.activeClass) return [options.activeClass]
  if (options.activeSubject) return options.filteredClasses
  if (options.activeDay) {
    return options.activeDay.subjects.flatMap((item) => item.classes)
  }
  return options.atEventList
    ? []
    : options.days.flatMap((day) =>
        day.subjects.flatMap((item) => item.classes),
      )
}
