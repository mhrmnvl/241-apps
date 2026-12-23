import { gradeLevel } from '@mts241alikhlash/web-shared/utils/grade'
import { gradeOfClassroom } from '@/features/exam-shared/classroomName'
import type { GradingSchedule } from '../types'

export interface SubjectNode {
  id: string
  subject: string
  startsAt: string
  endsAt: string
  classes: GradingSchedule[]
}

export interface GradeNode {
  id: string
  grade: string
  startsAt: string
  endsAt: string
  classes: GradingSchedule[]
}

export type GradingLevel = 'period' | 'subject' | 'grade' | 'class' | 'flat'

const slug = (text: string) => text.toLowerCase().replace(/[^a-z0-9]+/g, '-')

export function buildSubjectNodes(
  schedules: GradingSchedule[],
  subjectName: (schedule: GradingSchedule) => string,
): SubjectNode[] {
  const groups = new Map<string, SubjectNode>()
  for (const schedule of schedules) {
    const subject = subjectName(schedule)
    const key = `${schedule.startsAt}-${slug(subject)}`
    const node = groups.get(key) ?? {
      id: key,
      subject,
      startsAt: schedule.startsAt,
      endsAt: schedule.endsAt,
      classes: [],
    }
    if (schedule.endsAt > node.endsAt) node.endsAt = schedule.endsAt
    node.classes.push(schedule)
    groups.set(key, node)
  }
  return [...groups.values()].sort(
    (left, right) =>
      right.startsAt.localeCompare(left.startsAt) ||
      left.subject.localeCompare(right.subject, 'id'),
  )
}

export function buildGradeNodes(classes: GradingSchedule[]): GradeNode[] {
  const groups = new Map<string, GradeNode>()
  for (const schedule of classes) {
    const key = String(gradeLevel(schedule.classroomName ?? null) ?? 0)
    const node = groups.get(key) ?? {
      id: key,
      grade: gradeOfClassroom(schedule.classroomName ?? null),
      startsAt: schedule.startsAt,
      endsAt: schedule.endsAt,
      classes: [],
    }
    node.classes.push(schedule)
    groups.set(key, node)
  }
  return [...groups.values()].sort((left, right) =>
    left.id.localeCompare(right.id, 'id', { numeric: true }),
  )
}
