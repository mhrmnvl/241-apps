import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { examEventApi } from '../api/examEventApi'
import { examRoomOpsService } from './examRoomOpsService'
import {
  examSeatService,
  type CandidateStudent,
  type SeatGenerateOutcome,
  type SeatedStudent,
} from './examSeatService'
import type { Outcome } from './examEventTypes'
import type {
  EventCreatePayload,
  EventQueryParams,
  EventUpdatePayload,
  ExamEvent,
  ExamRoom,
  RoomCreatePayload,
  RoomUpdatePayload,
} from '../types'

export type { CandidateStudent, Outcome, SeatedStudent, SeatGenerateOutcome }

const failure = <T>(err: unknown, fallback: string): Outcome<T> => ({
  success: false,
  error: readServiceError(err, fallback),
})

export const examEventService = {
  async loadEvents(params?: EventQueryParams): Promise<Outcome<ExamEvent[]>> {
    try {
      const response = await examEventApi.getEvents(params)
      return { success: true, data: response.data }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat periode ujian.')
    }
  },

  async loadAllEvents(
    params?: Omit<EventQueryParams, 'page' | 'limit'>,
  ): Promise<Outcome<ExamEvent[]>> {
    try {
      const data = await fetchAllPages((page, limit) =>
        examEventApi.getEvents({ ...params, page, limit }),
      )
      return { success: true, data }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat periode ujian.')
    }
  },

  async loadEventOptions(semesterId: string): Promise<ExamEvent[]> {
    const result = await examEventService.loadAllEvents({
      semesterId,
      status: 'ACTIVE',
    })
    return result.success ? result.data : []
  },

  async loadEvent(id: string): Promise<Outcome<ExamEvent>> {
    try {
      return { success: true, data: await examEventApi.getEvent(id) }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat periode ujian.')
    }
  },

  async saveEvent(
    target: { mode: 'create' } | { mode: 'edit'; id: string },
    payload: EventCreatePayload | EventUpdatePayload,
  ): Promise<Outcome<ExamEvent>> {
    try {
      const data =
        target.mode === 'create'
          ? await examEventApi.createEvent(payload as EventCreatePayload)
          : await examEventApi.updateEvent(target.id, payload)
      return { success: true, data }
    } catch (err: unknown) {
      return failure(err, 'Gagal menyimpan periode ujian.')
    }
  },

  async loadRooms(eventId: string): Promise<Outcome<ExamRoom[]>> {
    try {
      return { success: true, data: await examEventApi.getRooms(eventId) }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat daftar ruangan.')
    }
  },

  async saveRoom(
    target:
      { mode: 'create'; eventId: string } | { mode: 'edit'; roomId: string },
    payload: RoomCreatePayload | RoomUpdatePayload,
  ): Promise<Outcome<ExamRoom>> {
    try {
      const data =
        target.mode === 'create'
          ? await examEventApi.createRoom(
              target.eventId,
              payload as RoomCreatePayload,
            )
          : await examEventApi.updateRoom(target.roomId, payload)
      return { success: true, data }
    } catch (err: unknown) {
      return failure(err, 'Gagal menyimpan ruangan.')
    }
  },

  ...examSeatService,
  ...examRoomOpsService,
}
