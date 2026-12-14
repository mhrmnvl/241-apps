import { toast } from 'vue-sonner'
import { notifyError } from '@mts241alikhlash/web-shared/utils/notify-error'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import { examPackageApi } from '@/features/exam-package/api/examPackageApi'
import type { ExamPackageSummary } from '@/features/exam-package/types'
import { messageOf } from '@/features/exam-shared/messageOf'
import { classroomApi, type Classroom } from '@/features/lookup/classroom'
import { semesterApi } from '@/features/lookup/semester'
import { fetchAllPages } from '@/shared/api/fetchAllPages'
import { examScheduleApi } from '../api/examScheduleApi'
import type { ScheduleSession, SessionAuditEntry } from '../types'

const SESSION_PAGE_SIZE = 100
const SESSION_MAX_PAGES = 50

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
      const first = await examScheduleApi.getSessions(id, {
        page: 1,
        limit: SESSION_PAGE_SIZE,
      })
      const total = first.meta.total || first.data.length
      if (first.data.length < SESSION_PAGE_SIZE || first.data.length >= total) {
        return { success: true, data: first.data, total }
      }
      const totalPages = Math.min(
        Math.ceil(total / SESSION_PAGE_SIZE),
        SESSION_MAX_PAGES,
      )
      const rest = await Promise.all(
        Array.from({ length: totalPages - 1 }, (_, index) =>
          examScheduleApi.getSessions(id, {
            page: index + 2,
            limit: SESSION_PAGE_SIZE,
          }),
        ),
      )
      return {
        success: true,
        data: [first.data, ...rest.map((page) => page.data)].flat(),
        total,
      }
    } catch (err: unknown) {
      return {
        success: false,
        error: messageOf(err, 'Gagal memuat daftar sesi.'),
      }
    }
  },

  async releaseSession(sessionId: string, reason: string): Promise<boolean> {
    try {
      await examScheduleApi.releaseSession(sessionId, reason)
      toast.success('Sesi dilepas. Siswa bisa masuk lagi dengan token.')
      return true
    } catch (err: unknown) {
      toast.error(messageOf(err, 'Gagal melepas sesi.'))
      return false
    }
  },

  async resetSession(sessionId: string, reason: string): Promise<boolean> {
    try {
      await examScheduleApi.resetSession(sessionId, reason)
      toast.success('Sesi direset. Siswa mulai dari awal dengan token baru.')
      return true
    } catch (err: unknown) {
      toast.error(messageOf(err, 'Gagal mereset sesi.'))
      return false
    }
  },

  async loadSessionAudit(sessionId: string): Promise<SessionAuditEntry[]> {
    try {
      return await examScheduleApi.getSessionAuditLogs(sessionId)
    } catch (err: unknown) {
      toast.error(messageOf(err, 'Gagal memuat riwayat sesi.'))
      return []
    }
  },
}
