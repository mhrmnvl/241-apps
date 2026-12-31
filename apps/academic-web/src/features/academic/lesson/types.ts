import type { components } from '@mts241alikhlash/academic-api'
import type { Classroom } from '@/features/academic/classroom'
import type { TeachingAssignment } from '@/features/academic/teaching-assignment'
import type { Day, TimeSlot } from '@/features/academic/time-slot'

export type ScheduleItem = components['schemas']['ScheduleDto']
export type MySchedules = components['schemas']['MySchedulesDto']
export type BatchScheduleLesson =
  components['schemas']['BatchScheduleLessonInput']
export type BatchScheduleResult =
  components['schemas']['BatchScheduleResultDto']

export type LessonClassItem = Classroom
export interface LessonEditorSubject {
  assignmentId: string
  id: string
  name: string
  teacher: string
  assigned: boolean
}

export function lessonSubjects(
  classroomId: string,
  assignments: TeachingAssignment[],
  schedules: ScheduleItem[],
) {
  const choices = new Map<string, LessonEditorSubject>()
  function add(
    item: ScheduleItem['teachingAssignment'] | TeachingAssignment,
    assigned: boolean,
  ) {
    choices.set(item.id, {
      assignmentId: item.id,
      id: item.subjectId,
      name: item.subject.name,
      teacher: item.employee?.user?.profile?.name ?? '-',
      assigned,
    })
  }
  for (const a of assignments)
    if (a.semester.isActive && a.classroomId === classroomId) add(a, true)
  for (const { teachingAssignment: a } of schedules)
    if (!choices.has(a.id)) add(a, false)
  return [...choices.values()].sort((a, b) =>
    a.name.localeCompare(b.name, 'id'),
  )
}

export interface LessonEditorTimeSlot {
  id: string
  name: string
  startTime: string
  endTime: string
  order: number
  typeCode: string
  isLesson: boolean
  days: Day[]
}

export type ScheduleTableRow =
  | { kind: 'locked'; slot: LessonEditorTimeSlot }
  | { kind: 'editable'; rowIndex: number }

export interface LessonColumnActions {
  onManageSchedule?: (classroom: LessonClassItem) => void
}

export function toEditorTimeSlot(slot: TimeSlot): LessonEditorTimeSlot {
  return {
    id: slot.id,
    name: slot.name,
    startTime: slot.startTime,
    endTime: slot.endTime,
    order: slot.order,
    typeCode: slot.type.code,
    isLesson: slot.type.isLesson,
    days: slot.type.days,
  }
}

export function isLessonSlot(slot: LessonEditorTimeSlot): boolean {
  return slot.isLesson
}

export function slotTypeLabel(code: string): string {
  switch (code) {
    case 'BREAK':
      return 'Istirahat'
    case 'CEREMONY':
      return 'Upacara'
    case 'TAHFIDZ':
      return 'Tahfidz'
    default:
      return code
  }
}

export function slotTypeBadgeVariant(
  code: string,
): 'secondary' | 'outline' | 'default' {
  if (code === 'CEREMONY') return 'outline'
  if (code === 'TAHFIDZ') return 'default'
  return 'secondary'
}
