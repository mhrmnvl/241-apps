import type { components } from '@mts241alikhlash/exam-api'

type Schemas = components['schemas']

export const EVENT_STATUSES = ['DRAFT', 'ACTIVE', 'COMPLETED'] as const

export type ExamEventStatus = Schemas['ExamEventDto']['status']

export type ExamEvent = Schemas['ExamEventDto']

export type EventCreatePayload = Schemas['CreateExamEventRequest']

export type EventUpdatePayload = Schemas['UpdateExamEventRequest']

export interface EventQueryParams {
  page?: number
  limit?: number
  semesterId?: string
  status?: ExamEventStatus
}

export type ExamRoom = Schemas['ExamRoomDto']

export type RoomCreatePayload = Schemas['CreateExamRoomRequest']

export type RoomUpdatePayload = Schemas['UpdateExamRoomRequest']

export type RoomSeat = Schemas['ExamRoomSeatResponseDto']

export type SeatAssignPayload = Schemas['ExamRoomSeatInput']

export type SupervisorSlot = Schemas['SupervisorSlotDto']

export type RoomAccessCode = Schemas['RoomAccessCodeDto']

export type SeatFlag = Schemas['SeatFlagDto']

export interface UserOption {
  id: string
  identifier: string
}

export type AuditLogEntry = Schemas['AuditLogDto']

export type SeatGenerateBody = Schemas['GenerateSeatsRequest']

export type SeatGenerateRules = Schemas['GenerateSeatRulesInput']

export type SeatGenerateResult = Schemas['GenerateSeatsResponseDto']

export type SupervisorGenerateResult = Schemas['GenerateRoomSlotsResponseDto']

export type SeatGenerateRoom = Schemas['GenerateSeatsRoomDto']

export type PlannedSeat = Schemas['SeatPlanSeatDto']

export interface SeatCandidate {
  studentId: string
  classroomId: string
  name?: string | null
}
