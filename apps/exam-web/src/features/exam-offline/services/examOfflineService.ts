import {
  readFailure,
  readServiceError,
} from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { toast } from 'vue-sonner'
import type { Outcome } from '@/features/exam-room/services/examRoomService'
import { examOfflineApi } from '../api/examOfflineApi'
import {
  SCORES_MISSING_CODE,
  type OfflineImportResult,
  type OfflinePublicationCounts,
  type OfflineRosterRow,
  type OfflineSchedule,
  type SaveOfflineScorePayload,
} from '../types'

export type SaveOutcome =
  | { success: true; data: OfflineRosterRow }
  | { success: false; error: string; code?: string }

export type PublishOutcome =
  | { success: true; data: OfflinePublicationCounts }
  | { success: false; error: string; missing: boolean }

async function attempt<T>(
  call: () => Promise<T>,
  fallback: string,
): Promise<Outcome<T>> {
  try {
    return { success: true, data: await call() }
  } catch (err: unknown) {
    return { success: false, error: readServiceError(err, fallback) }
  }
}

export const examOfflineService = {
  loadSchedules: (): Promise<Outcome<OfflineSchedule[]>> =>
    attempt(
      async () => (await examOfflineApi.schedules()) ?? [],
      'Gagal memuat ujian offline.',
    ),

  loadRoster: (scheduleId: string): Promise<Outcome<OfflineRosterRow[]>> =>
    attempt(
      async () => (await examOfflineApi.roster(scheduleId)) ?? [],
      'Gagal memuat daftar siswa.',
    ),

  async save(
    scheduleId: string,
    studentId: string,
    body: SaveOfflineScorePayload,
  ): Promise<SaveOutcome> {
    try {
      return {
        success: true,
        data: await examOfflineApi.save(scheduleId, studentId, body),
      }
    } catch (err: unknown) {
      const { code } = readFailure(err)
      return {
        success: false,
        error: readServiceError(err, 'Gagal menyimpan nilai.'),
        ...(code ? { code } : {}),
      }
    }
  },

  importScores: (
    scheduleId: string,
    file: File,
  ): Promise<Outcome<OfflineImportResult>> =>
    attempt(
      () => examOfflineApi.importScores(scheduleId, file),
      'Gagal mengimpor nilai.',
    ),

  async downloadSheet(scheduleId: string): Promise<boolean> {
    try {
      const { blob, fileName } = await examOfflineApi.sheet(scheduleId)
      downloadBlob(blob, fileName)
      return true
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal mengunduh lembar nilai.'))
      return false
    }
  },

  async publish(
    scheduleId: string,
    confirmMissing: boolean,
  ): Promise<PublishOutcome> {
    try {
      return {
        success: true,
        data: await examOfflineApi.publish(
          scheduleId,
          confirmMissing ? { confirmMissing: true } : {},
        ),
      }
    } catch (err: unknown) {
      return {
        success: false,
        error: readServiceError(err, 'Gagal mengirim nilai ke penilaian.'),
        missing: readFailure(err).code === SCORES_MISSING_CODE,
      }
    }
  },
}
