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
  semesterId?: string,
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
    if (
      a.classroomId === classroomId &&
      (semesterId ? a.semesterId === semesterId : a.semester.isActive)
    )
      add(a, true)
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

export function weeklySchedule(
  schedules: ScheduleItem[] = [],
  slots: LessonEditorTimeSlot[] = [],
) {
  const week: Record<Day, BatchScheduleLesson[]> = {
    MONDAY: [],
    TUESDAY: [],
    WEDNESDAY: [],
    THURSDAY: [],
    FRIDAY: [],
    SATURDAY: [],
  }
  for (const { day, timeSlotId, teachingAssignment } of schedules) {
    const { subjectId, id } = teachingAssignment
    if (timeSlotId && subjectId)
      week[day].push({ timeSlotId, teachingAssignmentId: id, subjectId })
  }
  if (schedules.length) {
    const order = new Map(slots.map((slot) => [slot.id, slot.order]))
    for (const rows of Object.values(week))
      rows.sort(
        (a, b) =>
          (order.get(a.timeSlotId) ?? 0) - (order.get(b.timeSlotId) ?? 0),
      )
  }
  return week
}

export function dayRows(
  day: Day,
  slots: LessonEditorTimeSlot[],
  lessons: BatchScheduleLesson[],
): ScheduleTableRow[] {
  const rows: ScheduleTableRow[] = []
  for (const slot of slots) {
    if (isLessonSlot(slot)) continue
    if (slot.days.length > 0 && !slot.days.includes(day)) continue
    if (slot.typeCode === 'CEREMONY' && day !== 'MONDAY') continue
    rows.push({ kind: 'locked', slot })
  }
  lessons.forEach((_, rowIndex) => rows.push({ kind: 'editable', rowIndex }))
  function start(row: ScheduleTableRow) {
    const slot =
      row.kind === 'locked'
        ? row.slot
        : slots.find((s) => s.id === lessons[row.rowIndex]?.timeSlotId)
    return toMinutes(slot?.startTime)
  }
  return rows.sort((a, b) => start(a) - start(b))
}

function toMinutes(isoOrTime?: string): number {
  if (!isoOrTime) return 9999
  const parsed = new Date(isoOrTime)
  if (!Number.isNaN(parsed.getTime())) {
    return parsed.getUTCHours() * 60 + parsed.getUTCMinutes()
  }
  const parts = isoOrTime.slice(0, 5).split(':').map(Number)
  return (parts[0] ?? 0) * 60 + (parts[1] ?? 0)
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
