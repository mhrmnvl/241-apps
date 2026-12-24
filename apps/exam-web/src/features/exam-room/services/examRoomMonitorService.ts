import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { toast } from 'vue-sonner'
import { examRoomApi } from '../api/examRoomApi'
import type {
  RoomMonitorMeta,
  RoomMonitorParticipant,
  RoomMonitorQuery,
  RoomOverview,
  SessionTimelineEntry,
  SupervisorSlotRow,
} from '../types'

export type Outcome<T> =
  { success: true; data: T } | { success: false; error: string }

export interface MonitorPage {
  data: RoomMonitorParticipant[]
  meta: RoomMonitorMeta | null
}

export interface RosterPage {
  data: RoomMonitorParticipant[]
  meta: RoomMonitorMeta | null
  total: number
}

const failure = <T>(err: unknown, fallback: string): Outcome<T> => ({
  success: false,
  error: readServiceError(err, fallback),
})

export const examRoomMonitorService = {
  async loadOverview(eventId?: string): Promise<Outcome<RoomOverview[]>> {
    try {
      const response = await examRoomApi.getOverview(
        eventId === undefined ? undefined : { eventId },
      )
      return { success: true, data: response ?? [] }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat daftar ruangan.')
    }
  },

  async loadMonitor(
    roomId: string,
    query: RoomMonitorQuery,
  ): Promise<MonitorPage> {
    try {
      const response = await examRoomApi.getMonitor(roomId, query)
      return {
        data: response.data,
        meta: response.meta.room ? response.meta : null,
      }
    } catch {
      throw new Error('monitor-failed')
    }
  },

  async loadRoster(roomId: string, slotId: string): Promise<RosterPage> {
    const metas: (RoomMonitorMeta | null)[] = []
    const rows = await fetchAllPages(async (page, limit) => {
      const result = await examRoomMonitorService.loadMonitor(roomId, {
        page,
        limit,
        ...(slotId === '' ? {} : { slotId }),
      })
      metas.push(result.meta)
      return { data: result.data, meta: { total: result.meta?.total ?? 0 } }
    })
    const data = [...new Map(rows.map((row) => [row.studentId, row])).values()]
    const meta = metas[0] ?? null
    return { data, meta, total: meta?.total ?? data.length }
  },

  async loadSupervisors(roomId: string): Promise<SupervisorSlotRow[]> {
    try {
      return (await examRoomApi.getSupervisors(roomId)) ?? []
    } catch {
      return []
    }
  },

  async loadTimeline(
    sessionId: string,
  ): Promise<Outcome<SessionTimelineEntry[]>> {
    try {
      return {
        success: true,
        data: (await examRoomApi.getTimeline(sessionId)) ?? [],
      }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat riwayat kejadian.')
    }
  },

  async releaseSession(sessionId: string, reason: string): Promise<boolean> {
    try {
      await examRoomApi.releaseSession(sessionId, reason)
      toast.success('Perangkat siswa dilepas.')
      return true
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal melepas perangkat.'))
      return false
    }
  },

  async reopenSession(sessionId: string, reason: string): Promise<boolean> {
    try {
      await examRoomApi.reopenSession(sessionId, reason)
      toast.success('Sesi dibuka kembali dengan jawaban tersimpan.')
      return true
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal membuka kembali sesi.'))
      return false
    }
  },

  async resetSession(sessionId: string, reason: string): Promise<boolean> {
    try {
      await examRoomApi.resetSession(sessionId, reason)
      toast.success('Sesi diatur ulang. Siswa mulai dari awal.')
      return true
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal mengatur ulang sesi.'))
      return false
    }
  },

  async extendTime(
    sessionId: string,
    minutes: number,
    reason: string,
  ): Promise<boolean> {
    try {
      await examRoomApi.extendSessionTime(sessionId, minutes, reason)
      toast.success(`Waktu ditambah ${minutes} menit.`)
      return true
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal menambah waktu.'))
      return false
    }
  },

  async allowLate(
    roomId: string,
    studentId: string,
    reason: string,
  ): Promise<boolean> {
    try {
      await examRoomApi.allowLate(roomId, studentId, reason)
      toast.success('Siswa diizinkan masuk terlambat.')
      return true
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal mengizinkan masuk terlambat.'))
      return false
    }
  },
}
