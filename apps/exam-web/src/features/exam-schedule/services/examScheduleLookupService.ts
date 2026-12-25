import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { toast } from 'vue-sonner'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import { examPackageApi } from '@/features/exam-package/api/examPackageApi'
import type { ExamPackageSummary } from '@/features/exam-package/types'
import { classroomApi, type Classroom } from '@/features/lookup/classroom'
import { semesterApi } from '@/features/lookup/semester'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { examScheduleApi } from '../api/examScheduleApi'
import type { ScheduleSession, SessionAuditEntry } from '../types'

export const examScheduleLookupService = {
  async loadPackages(): Promise<ExamPackageSummary[]> {
    try {
      const responses = await Promise.all(
        (['APPROVED', 'LOCKED'] as const).map((status) =>
          fetchAllPages((page, limit) =>
            examPackageApi.getPackages({ status, page, limit }),
          ),
        ),
      )
      return responses.flat().sort((a, b) => a.title.localeCompare(b.title))
    } catch (err: unknown) {
      notifyError(err, 'Gagal memuat daftar paket.')
      return []
    }
  },

  async loadClassrooms(gradeId: string): Promise<Classroom[]> {
    try {
      const semesters = await semesterApi.getSemesters({
        isActive: true,
        limit: 1,
      })
      const academicYearId = semesters.data[0]?.academicYearId
      if (!academicYearId) return []
      return await fetchAllPages((page, limit) =>
        classroomApi.getClassrooms({
          gradeId,
          academicYearId,
          isActive: true,
          page,
          limit,
        }),
      )
    } catch (err: unknown) {
      notifyError(err, 'Gagal memuat daftar kelas.')
      return []
    }
  },

  async loadEvents(): Promise<ExamEvent[]> {
    try {
      const semesters = await semesterApi.getSemesters({
        isActive: true,
        limit: 1,
      })
      const semesterId = semesters.data[0]?.id
      if (!semesterId) return []
      return await examEventService.loadEventOptions(semesterId)
    } catch {
      return []
    }
  },

  async loadSessions(
    id: string,
  ): Promise<
    | { success: true; data: ScheduleSession[]; total: number }
    | { success: false; error: string }
  > {
    try {
      let total = 0
      const data = await fetchAllPages(async (page, limit) => {
        const result = await examScheduleApi.getSessions(id, { page, limit })
        total = result.meta.total
        return result
      })
      return { success: true, data, total }
    } catch (err: unknown) {
      return {
        success: false,
        error: readServiceError(err, 'Gagal memuat daftar sesi.'),
      }
    }
  },

  async releaseSession(sessionId: string, reason: string): Promise<boolean> {
    try {
      await examScheduleApi.releaseSession(sessionId, reason)
      toast.success('Sesi dilepas. Siswa bisa masuk lagi dengan token.')
      return true
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal melepas sesi.'))
      return false
    }
  },

  async resetSession(sessionId: string, reason: string): Promise<boolean> {
    try {
      await examScheduleApi.resetSession(sessionId, reason)
      toast.success(
        'Sesi diatur ulang. Siswa mulai dari awal dengan token baru.',
      )
      return true
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal mengatur ulang sesi.'))
      return false
    }
  },

  async loadSessionAudit(sessionId: string): Promise<SessionAuditEntry[]> {
    try {
      return await examScheduleApi.getSessionAuditLogs(sessionId)
    } catch (err: unknown) {
      toast.error(readServiceError(err, 'Gagal memuat riwayat sesi.'))
      return []
    }
  },
}
