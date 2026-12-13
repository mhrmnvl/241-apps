import { toast } from 'vue-sonner'
import { messageOf } from '@/features/exam-shared/messageOf'
import { examRoomApi } from '../api/examRoomApi'
import type {
  Letterhead,
  RoomAbsencePayload,
  RoomFieldNote,
  RoomFieldNotePayload,
  RoomReport,
  RoomReportPayload,
  RoomReportSummary,
} from '../types'
import type { Outcome } from './examRoomMonitorService'

const failure = <T>(err: unknown, fallback: string): Outcome<T> => ({
  success: false,
  error: messageOf(err, fallback),
})

export const examRoomReportService = {
  async loadReports(eventId?: string): Promise<Outcome<RoomReportSummary[]>> {
    try {
      const response = await examRoomApi.getReports(
        eventId === undefined ? undefined : { eventId },
      )
      return { success: true, data: response }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat daftar berita acara.')
    }
  },

  async loadFieldNotes(slotIds?: string[]): Promise<Outcome<RoomFieldNote[]>> {
    try {
      const response = await examRoomApi.getFieldNotes(
        slotIds === undefined ? undefined : { slotIds },
      )
      return { success: true, data: response ?? [] }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat catatan lapangan.')
    }
  },

  async loadReport(
    roomId: string,
    slotId: string,
  ): Promise<Outcome<RoomReport>> {
    try {
      return {
        success: true,
        data: await examRoomApi.getReport(roomId, slotId),
      }
    } catch (err: unknown) {
      return failure(err, 'Gagal memuat berita acara.')
    }
  },

  async saveReport(
    roomId: string,
    slotId: string,
    payload: RoomReportPayload,
  ): Promise<Outcome<RoomReport>> {
    try {
      return {
        success: true,
        data: await examRoomApi.saveReport(roomId, slotId, payload),
      }
    } catch (err: unknown) {
      return failure(err, 'Gagal menyimpan berita acara.')
    }
  },

  async recordAbsence(
    roomId: string,
    slotId: string,
    payload: RoomAbsencePayload,
  ): Promise<Outcome<RoomReport>> {
    try {
      return {
        success: true,
        data: await examRoomApi.recordAbsence(roomId, slotId, payload),
      }
    } catch (err: unknown) {
      return failure(err, 'Gagal mencatat ketidakhadiran.')
    }
  },

  async recordFieldNote(
    roomId: string,
    slotId: string,
    payload: RoomFieldNotePayload,
  ): Promise<Outcome<RoomReport>> {
    try {
      return {
        success: true,
        data: await examRoomApi.recordFieldNote(roomId, slotId, payload),
      }
    } catch (err: unknown) {
      return failure(err, 'Gagal mencatat pelanggaran fisik.')
    }
  },

  async submitReport(
    roomId: string,
    slotId: string,
    file: File,
    options: { silent?: boolean } = {},
  ): Promise<Outcome<RoomReport>> {
    try {
      const response = await examRoomApi.submitReport(roomId, slotId, file)
      if (!options.silent) toast.success('Berita acara diserahkan dan dikunci.')
      return { success: true, data: response }
    } catch (err: unknown) {
      return failure(err, 'Gagal menyerahkan berita acara.')
    }
  },

  async replaceReportFile(
    roomId: string,
    slotId: string,
    file: File,
  ): Promise<Outcome<RoomReport>> {
    try {
      const response = await examRoomApi.replaceReportFile(roomId, slotId, file)
      toast.success('Berkas berita acara diganti.')
      return { success: true, data: response }
    } catch (err: unknown) {
      return failure(err, 'Gagal mengganti berkas berita acara.')
    }
  },

  async downloadReportFile(
    roomId: string,
    slotId: string,
    fileName: string | null,
  ): Promise<void> {
    try {
      const blob = await examRoomApi.downloadReportFile(roomId, slotId)
      const url = URL.createObjectURL(blob)
      const link = document.createElement('a')
      link.href = url
      link.download = fileName ?? 'berita-acara'
      link.click()
      URL.revokeObjectURL(url)
    } catch (err: unknown) {
      toast.error(messageOf(err, 'Gagal mengunduh berkas berita acara.'))
    }
  },

  async verifyReport(
    roomId: string,
    slotId: string,
  ): Promise<Outcome<RoomReport>> {
    try {
      const response = await examRoomApi.verifyReport(roomId, slotId)
      toast.success('Berita acara diverifikasi.')
      return { success: true, data: response }
    } catch (err: unknown) {
      return failure(err, 'Gagal memverifikasi berita acara.')
    }
  },

  async loadLetterhead(): Promise<Letterhead> {
    try {
      const response = await examRoomApi.getLetterhead()
      return response ?? { name: '', address: '', nsm: null, npsn: null }
    } catch {
      return { name: '', address: '', nsm: null, npsn: null }
    }
  },
}
