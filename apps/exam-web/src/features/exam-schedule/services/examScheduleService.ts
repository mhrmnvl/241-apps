import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { toast } from 'vue-sonner'
import { examScheduleApi } from '../api/examScheduleApi'
import type {
  Absentee,
  AccessCode,
  ExamSchedule,
  MakeupCreatePayload,
  MakeupParticipant,
  MakeupParticipantInput,
  ScheduleCreatePayload,
  SchedulePayload,
} from '../types'
import { examScheduleLookupService } from './examScheduleLookupService'

export type SaveResult =
  { success: true; data: ExamSchedule } | { success: false; error: string }

export type AccessCodeResult =
  { success: true; data: AccessCode } | { success: false; error: string }

export type Outcome<T> =
  { success: true; data: T } | { success: false; error: string }

export type SaveTarget = { mode: 'create' } | { mode: 'edit'; id: string }

export const examScheduleService = {
  ...examScheduleLookupService,

  async saveSchedule(
    target: SaveTarget,
    payload: ScheduleCreatePayload | SchedulePayload,
  ): Promise<SaveResult> {
    try {
      const response =
        target.mode === 'create'
          ? await examScheduleApi.createSchedule(
              payload as ScheduleCreatePayload,
            )
          : await examScheduleApi.updateSchedule(target.id, payload)
      return { success: true, data: response }
    } catch (err: unknown) {
      return {
        success: false,
        error: readServiceError(err, 'Gagal menyimpan jadwal.'),
      }
    }
  },

  async loadAbsentees(id: string): Promise<Outcome<Absentee[]>> {
    try {
      return { success: true, data: await examScheduleApi.getAbsentees(id) }
    } catch (err: unknown) {
      return {
        success: false,
        error: readServiceError(
          err,
          'Gagal memuat siswa yang belum mengerjakan.',
        ),
      }
    }
  },

  async createMakeup(
    id: string,
    payload: MakeupCreatePayload,
  ): Promise<Outcome<ExamSchedule>> {
    try {
      return {
        success: true,
        data: await examScheduleApi.createMakeup(id, payload),
      }
    } catch (err: unknown) {
      return {
        success: false,
        error: readServiceError(err, 'Gagal membuat ujian susulan.'),
      }
    }
  },

  async loadParticipants(id: string): Promise<Outcome<MakeupParticipant[]>> {
    try {
      return { success: true, data: await examScheduleApi.getParticipants(id) }
    } catch (err: unknown) {
      return {
        success: false,
        error: readServiceError(err, 'Gagal memuat peserta susulan.'),
      }
    }
  },

  async addParticipants(
    id: string,
    participants: MakeupParticipantInput[],
  ): Promise<Outcome<null>> {
    try {
      await examScheduleApi.addParticipants(id, participants)
      return { success: true, data: null }
    } catch (err: unknown) {
      return {
        success: false,
        error: readServiceError(err, 'Gagal menambah peserta susulan.'),
      }
    }
  },

  async removeParticipant(
    id: string,
    studentId: string,
  ): Promise<Outcome<null>> {
    try {
      await examScheduleApi.removeParticipant(id, studentId)
      return { success: true, data: null }
    } catch (err: unknown) {
      return {
        success: false,
        error: readServiceError(err, 'Gagal menghapus peserta susulan.'),
      }
    }
  },

  async cancelSchedule(id: string): Promise<boolean> {
    try {
      await examScheduleApi.cancelSchedule(id)
      toast.success('Jadwal dibatalkan.')
      return true
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal membatalkan jadwal.'))
      return false
    }
  },

  async loadAccessCode(id: string): Promise<AccessCodeResult> {
    try {
      return { success: true, data: await examScheduleApi.getAccessCode(id) }
    } catch (err: unknown) {
      return {
        success: false,
        error: readServiceError(err, 'Gagal memuat token ujian.'),
      }
    }
  },

  async rotateAccessCode(id: string): Promise<AccessCodeResult> {
    try {
      return { success: true, data: await examScheduleApi.rotateAccessCode(id) }
    } catch (err: unknown) {
      return {
        success: false,
        error: readServiceError(err, 'Gagal mengganti token ujian.'),
      }
    }
  },
}
