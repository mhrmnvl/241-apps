import type { components } from '@mts241alikhlash/assessment-api'

export type AttendanceStatus = components['schemas']['AttendanceStatus']
export type Attendance = components['schemas']['AttendanceDto']
export type AttendanceClassroom =
  components['schemas']['AttendanceClassroomDto']
export type AttendanceRecapItem = components['schemas']['AttendanceRecapDto']
export type ClassAttendanceRecap =
  components['schemas']['ClassAttendanceRecapDto']
export type AttendanceTrendPoint = components['schemas']['AttendanceTrendDto']
export type AttendanceSuggestionResult =
  components['schemas']['AttendanceSuggestionsDto']
export type AttendanceSuggestion =
  components['schemas']['AttendanceSuggestionItemDto']
export type BulkAttendanceRecord =
  components['schemas']['BulkAttendanceRecordRequest']
export type BulkUpsertAttendancePayload =
  components['schemas']['BulkUpsertAttendanceRequest']
export type BulkUpsertAttendanceResult =
  components['schemas']['AttendanceBulkResultDto']

export interface AttendanceQueryParams {
  enrollmentId?: string
  scheduleId?: string
  classroomId?: string
  semesterId?: string
  status?: AttendanceStatus
  date?: string
}

export interface AttendanceRecapQueryParams {
  classroomIds: string
  semesterId: string
  month?: number
  year?: number
}

export interface AttendanceTrendQueryParams {
  classroomIds: string
  semesterId: string
}

export interface AttendanceInputRow {
  enrollmentId: string
  studentName: string
  nis: string
  status: AttendanceStatus
  note: string
  existingId?: string
  fromGate?: boolean
  gateCheckInAt?: string | null
  needsDecision?: boolean
}

export interface GradeDrillRow {
  id: string
  name: string
  level: number
  classroomCount: number
}

export interface ClassroomDrillRow {
  id: string
  name: string
}
