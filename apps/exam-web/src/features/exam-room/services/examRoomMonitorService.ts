import { toast } from 'vue-sonner'
import { messageOf } from '@/features/exam-shared/messageOf'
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

const ROSTER_PAGE_LIMIT = 100

const failure = <T>(err: unknown, fallback: string): Outcome<T> => ({
  success: false,
  error: messageOf(err, fallback),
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
    const collected: RoomMonitorParticipant[] = []
    const seen = new Set<string>()
    let page = 1
    for (;;) {
      const result = await examRoomMonitorService.loadMonitor(roomId, {
        page,
        limit: ROSTER_PAGE_LIMIT,
        ...(slotId === '' ? {} : { slotId }),
      })
      const added = result.data.filter((row) => !seen.has(row.studentId))
      for (const row of added) {
        seen.add(row.studentId)
        collected.push(row)
      }
      const total = result.meta?.total ?? collected.length
      if (
        result.data.length === 0 ||
        added.length === 0 ||
        collected.length >= total
      ) {
        return { data: collected, meta: result.meta, total }
      }
      page += 1
    }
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
      toast.error(messageOf(err, 'Gagal melepas perangkat.'))
      return false
    }
  },

  async reopenSession(sessionId: string, reason: string): Promise<boolean> {
    try {
      await examRoomApi.reopenSession(sessionId, reason)
      toast.success('Sesi dibuka kembali dengan jawaban tersimpan.')
      return true
    } catch (err: unknown) {
      toast.error(messageOf(err, 'Gagal membuka kembali sesi.'))
      return false
    }
  },

  async resetSession(sessionId: string, reason: string): Promise<boolean> {
    try {
      await examRoomApi.resetSession(sessionId, reason)
      toast.success('Sesi direset. Siswa mulai dari awal.')
      return true
    } catch (err: unknown) {
      toast.error(messageOf(err, 'Gagal mereset sesi.'))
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
      toast.error(messageOf(err, 'Gagal menambah waktu.'))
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
      toast.error(messageOf(err, 'Gagal mengizinkan masuk terlambat.'))
      return false
    }
  },
}
