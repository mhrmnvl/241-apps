import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { toast } from 'vue-sonner'
import type { Outcome } from '@/features/exam-room/services/examRoomService'
import { attendanceFileApi } from '../api/attendanceFileApi'
import type {
  AttendanceFile,
  AttendanceKind,
  AttendanceTarget,
} from '../attendanceFileTypes'

const KIND_LABEL: Record<AttendanceKind, string> = {
  STUDENT: 'daftar hadir peserta',
  SUPERVISOR: 'daftar hadir pengawas',
  TECHNICIAN: 'daftar hadir teknisi',
}

export const attendanceFileService = {
  async uploadAttendanceFile(
    eventId: string,
    kind: AttendanceKind,
    target: AttendanceTarget,
    file: File,
  ): Promise<Outcome<AttendanceFile>> {
    try {
      const data = await attendanceFileApi.upload(eventId, kind, target, file)
      return { success: true, data }
    } catch (err: unknown) {
      return {
        success: false,
        error: readServiceError(err, `Gagal mengunggah ${KIND_LABEL[kind]}.`),
      }
    }
  },

  async listAttendanceFiles(
    eventId: string,
    query?: { kind?: AttendanceKind; day?: string },
  ): Promise<Outcome<AttendanceFile[]>> {
    try {
      return {
        success: true,
        data: (await attendanceFileApi.list(eventId, query)) ?? [],
      }
    } catch (err: unknown) {
      return {
        success: false,
        error: readServiceError(err, 'Gagal memuat berkas daftar hadir.'),
      }
    }
  },

  async downloadAttendanceFile(
    eventId: string,
    file: Pick<AttendanceFile, 'id' | 'originalName'>,
  ): Promise<void> {
    try {
      const blob = await attendanceFileApi.download(eventId, file.id)
      downloadBlob(blob, file.originalName)
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal mengunduh berkas daftar hadir.'))
    }
  },
}
