import type { components } from '@mts241alikhlash/academic-api'
import type { Classroom } from '@/features/academic/classroom'
import type { Subject } from '@/features/academic/subject'
import type { Day, TimeSlot } from '@/features/academic/time-slot'

export type ScheduleItem = components['schemas']['ScheduleDto']
export type MySchedules = components['schemas']['MySchedulesDto']
export type BatchScheduleLesson =
  components['schemas']['BatchScheduleLessonInput']
export type BatchScheduleResult =
  components['schemas']['BatchScheduleResultDto']

export type LessonClassItem = Classroom
export type LessonEditorSubject = Subject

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
