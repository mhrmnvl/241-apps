import {
  readFailure,
  readServiceError,
} from '@mts241alikhlash/web-shared/utils/error-reader'
import { toast } from 'vue-sonner'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'
import type { RoomReportSummary } from '@/features/exam-shared/reportHierarchy'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { examEventApi } from '../api/examEventApi'
import { staffApi } from './staffApi'
import type {
  AuditLogEntry,
  RoomAccessCode,
  SeatFlag,
  SupervisorGenerateResult,
  SupervisorSlot,
  UserOption,
} from '../types'
import type { Outcome } from './examEventTypes'

const failure = <T>(err: unknown, fallback: string): Outcome<T> => ({
  success: false,
  error: readServiceError(err, fallback),
})

export const examRoomOpsService = {
  async generateSupervisorSlots(
    eventId: string,
  ): Promise<Outcome<SupervisorGenerateResult>> {
    try {
      return {
        success: true,
        data: await examEventApi.generateSupervisorSlots(eventId),
      }
    } catch (err: unknown) {
      return failure(err, 'Gagal membuat slot ruangan.')
    }
  },

  async loadSupervisors(roomId: string): Promise<Outcome<SupervisorSlot[]>> {
    try {
      return { success: true, data: await examEventApi.getSupervisors(roomId) }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat jadwal pengawas.')
    }
  },

  async substituteSupervisor(
    roomId: string,
    slotId: string,
    actualUserId: string,
    reason: string,
  ): Promise<Outcome<SupervisorSlot>> {
    try {
      const data = await examEventApi.substituteSupervisor(roomId, slotId, {
        actualUserId,
        reason,
      })
      return { success: true, data }
    } catch (err: unknown) {
      return failure(err, 'Gagal mengganti pengawas.')
    }
  },

  async loadAccessCode(roomId: string): Promise<Outcome<RoomAccessCode>> {
    try {
      return { success: true, data: await examEventApi.getAccessCode(roomId) }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat token ruangan.')
    }
  },

  async rotateToken(
    roomId: string,
    reason: string,
  ): Promise<Outcome<RoomAccessCode>> {
    try {
      const data = await examEventApi.rotateToken(roomId, { reason })
      return { success: true, data }
    } catch (err: unknown) {
      return failure(err, 'Gagal memutar token ruangan.')
    }
  },

  async extendRoomTime(
    roomId: string,
    minutes: number,
    reason: string,
  ): Promise<boolean> {
    try {
      await examEventApi.extendRoomTime(roomId, { minutes, reason })
      toast.success(`Waktu ruangan ditambah ${minutes} menit.`)
      return true
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal menambah waktu ruangan.'))
      return false
    }
  },

  async allowLate(
    roomId: string,
    studentId: string,
    reason: string,
  ): Promise<Outcome<SeatFlag>> {
    try {
      const data = await examEventApi.allowLate(roomId, studentId, { reason })
      return { success: true, data }
    } catch (err: unknown) {
      return failure(err, 'Gagal mengizinkan masuk terlambat.')
    }
  },

  async loadAuditLogs(roomId: string): Promise<AuditLogEntry[]> {
    try {
      return await examEventApi.getAuditLogs(roomId)
    } catch (err: unknown) {
      notifyError(err, 'Gagal memuat riwayat.')
      return []
    }
  },

  async loadEventReports(
    eventId: string,
  ): Promise<Outcome<RoomReportSummary[]>> {
    try {
      return {
        success: true,
        data: await examEventApi.getEventReports(eventId),
      }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat daftar Berita Acara.')
    }
  },

  async assignSupervisor(
    roomId: string,
    payload: {
      scheduledUserId: string
      startsAt: string
      endsAt: string
      reason: string
    },
  ): Promise<Outcome<SupervisorSlot>> {
    try {
      const data = await examEventApi.assignSupervisor(roomId, payload)
      return { success: true, data }
    } catch (err: unknown) {
      return failure(err, 'Gagal menyimpan jadwal pengawas.')
    }
  },

  async loadStaff(roleCode: string, quiet = false): Promise<UserOption[]> {
    try {
      const users = await fetchAllPages((page, limit) =>
        staffApi.getUsers({ roleCode, page, limit }),
      )
      return users
        .map((row) => ({ id: row.id, username: row.username }))
        .sort((a, b) => a.username.localeCompare(b.username))
    } catch (err: unknown) {
      if (!quiet && readFailure(err).status !== 403) {
        notifyError(err, 'Gagal memuat daftar petugas.')
      }
      return []
    }
  },
}
