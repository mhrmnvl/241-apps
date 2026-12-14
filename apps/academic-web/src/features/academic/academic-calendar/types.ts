import type { components } from '@mts241alikhlash/academic-api'
import type { DeleteActionCallbacks } from '@/shared/table'

export type CalendarEventData = components['schemas']['AcademicCalendarDto']
export type CalendarCreatePayload =
  components['schemas']['CreateAcademicCalendarInput']
export type CalendarUpdatePayload =
  components['schemas']['UpdateAcademicCalendarInput']
export type CalendarTypeRef = components['schemas']['CalendarTypeRefDto']

export interface CalendarQueryParams {
  page?: number
  limit?: number
  academicYearId?: string
  semesterId?: string
  typeId?: string
}

export interface CalendarRange {
  start: string
  end: string
}

export interface DateClickInfo {
  dateStr: string
}

export interface CalendarColumnActions {
  showActions: boolean
  canUpdate: boolean
  canDelete: boolean
  onEdit: (eventObj: CalendarEventData) => void
  onDelete: (
    eventObj: CalendarEventData,
    callbacks: DeleteActionCallbacks,
  ) => void | Promise<void>
}
