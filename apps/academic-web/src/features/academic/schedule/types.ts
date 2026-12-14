import type { Classroom } from '@/features/academic/classroom'
import type { Day } from '@/features/academic/time-slot'

export interface ScheduleDay {
  value: Day
  label: string
}

export const DAYS: ScheduleDay[] = [
  { value: 'MONDAY', label: 'Senin' },
  { value: 'TUESDAY', label: 'Selasa' },
  { value: 'WEDNESDAY', label: 'Rabu' },
  { value: 'THURSDAY', label: 'Kamis' },
  { value: 'FRIDAY', label: 'Jumat' },
  { value: 'SATURDAY', label: 'Sabtu' },
]

export type ScheduleClassroom = Classroom

export interface ScheduleTimeSlot {
  id: string
  name: string
  startTime: string
  endTime: string
  order?: number
  type?: string
  typeName?: string
  isLesson?: boolean
  days?: string[]
}

export interface ScheduleLesson {
  day: string
  timeSlotId?: string
  subject?: { name?: string }
  classroom?: { name?: string | null; code?: string; displayName?: string }
  employee?: { user?: { profile?: { name?: string } | null } | null } | null
}

export type ScheduleLessonMap = Record<string, Record<string, ScheduleLesson>>
