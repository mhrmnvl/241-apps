import { computed, ref, type ComputedRef } from 'vue'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import {
  buildDayColumns,
  buildRoomReportColumns,
  buildSubjectColumns,
} from '../components/roomReportColumns'
import { examRoomService } from '../services/examRoomService'
import type { RoomReportSummary } from '../types'
import type { ReportSubmission } from './useReportSubmission'

export function useRoomReportActions(options: {
  goTo: (day: string | null, subject?: string | null) => void
  openPreview: (row: RoomReportSummary) => Promise<void>
  openPrint: (scope: 'day' | 'subject' | null, id?: string | null) => void
  printRoomReport: (row: RoomReportSummary) => Promise<void>
  submission: ReportSubmission
  loadReports: () => Promise<void>
}) {
  const { hasPermission } = useAuthSession()
  const canSubmitReport: ComputedRef<boolean> = computed(
    () =>
      hasPermission('exam-rooms.supervise') ||
      hasPermission('exam-rooms.manage-all'),
  )
  const canReplaceFile = computed(() => hasPermission('exam-rooms.manage-all'))

  const replaceTarget = ref<RoomReportSummary | null>(null)
  const replaceBusy = ref(false)
  const replaceError = ref<string | null>(null)

  function openReplace(row: RoomReportSummary) {
    replaceError.value = null
    replaceTarget.value = row
  }

  async function replaceFile(file: File) {
    const row = replaceTarget.value
    if (row === null || replaceBusy.value) return
    replaceBusy.value = true
    const result = await examRoomService.replaceReportFile(
      row.roomId,
      row.slotId,
      file,
    )
    replaceBusy.value = false
    if (!result.success) {
      replaceError.value = result.error
      return
    }
    replaceTarget.value = null
    await options.loadReports()
  }

  const dayColumns = computed(() =>
    buildDayColumns({
      onOpen: (row) => options.goTo(row.id),
      onPrint: (row) => options.openPrint('day', row.id),
      onSubmit: canSubmitReport.value
        ? (row) => options.submission.requestDay(row.subjects)
        : undefined,
    }),
  )

  const subjectColumns = computed(() =>
    buildSubjectColumns({
      onOpen: (row) => options.goTo(row.dayKey, row.id),
      onPrint: (row) => options.openPrint('subject', row.id),
      onSubmit: canSubmitReport.value
        ? (row) => options.submission.request(row.rooms)
        : undefined,
    }),
  )

  const roomColumns = computed(() =>
    buildRoomReportColumns({
      onOpen: (row) => void options.openPreview(row),
      onPrint: (row) => void options.printRoomReport(row),
      onSubmit: canSubmitReport.value
        ? (row) => options.submission.request([row])
        : undefined,
      onDownload: (row) =>
        void examRoomService.downloadReportFile(
          row.roomId,
          row.slotId,
          row.attachmentName ?? null,
        ),
      onReplace: openReplace,
      canReplace: canReplaceFile.value,
    }),
  )

  return {
    dayColumns,
    subjectColumns,
    roomColumns,
    replaceTarget,
    replaceBusy,
    replaceError,
    replaceFile,
  }
}
