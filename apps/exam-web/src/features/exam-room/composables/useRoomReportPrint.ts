import { computed, nextTick, ref, type ComputedRef, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import {
  closePrintTab,
  openPrintTab,
  printDocument,
} from '@/features/exam-shared/printDocument'
import type { RoomReportSummary } from '../types'
import {
  fetchReportDoc,
  formatReportDayLabel,
  selectPrintTargets,
  waitForReportImages,
  type PrintableReportDoc,
  type ReportPrintScope,
} from './roomReportPrintHelpers'
import type { DayGroup, SubjectGroup } from './useReportHierarchy'

export type { PrintableReportDoc, ReportPrintScope }

export function useRoomReportPrint(options: {
  reports: Ref<RoomReportSummary[]>
  days: ComputedRef<DayGroup[]>
  activeDay: ComputedRef<DayGroup | null>
  activeSubject: ComputedRef<SubjectGroup | null>
}) {
  const previewOpen = ref(false)
  const previewDoc = ref<Omit<PrintableReportDoc, 'key'> | null>(null)
  const previewLoading = ref(false)

  const printOpen = ref(false)
  const printScope = ref<ReportPrintScope>('all')
  const printRoomId = ref('')
  const printDayId = ref('')
  const printSubjectId = ref('')
  const printLoading = ref(false)
  const printError = ref<string | null>(null)
  const printDocs = ref<PrintableReportDoc[]>([])

  const roomChoices = computed(() => {
    const seen = new Map<string, string>()
    for (const row of options.reports.value) seen.set(row.roomId, row.roomName)
    return [...seen].map(([id, label]) => ({ id, label }))
  })

  const dayChoices = computed(() =>
    options.days.value.map((day) => ({
      id: day.id,
      label: formatReportDayLabel(day),
    })),
  )

  const subjectChoices = computed(() =>
    options.days.value.flatMap((day) =>
      day.subjects.map((subject) => ({
        id: subject.id,
        label: `${formatReportDayLabel(day)} - ${subject.subjectName}`,
      })),
    ),
  )

  const canPrint = computed(
    () =>
      !printLoading.value &&
      options.reports.value.length > 0 &&
      (printScope.value === 'all' ||
        (printScope.value === 'day' && printDayId.value !== '') ||
        (printScope.value === 'subject' && printSubjectId.value !== '') ||
        (printScope.value === 'room' && printRoomId.value !== '')),
  )

  async function openPreview(row: RoomReportSummary) {
    previewDoc.value = null
    previewLoading.value = true
    previewOpen.value = true
    try {
      const doc = await fetchReportDoc(row)
      if (doc) previewDoc.value = { report: doc.report, room: doc.room }
    } finally {
      previewLoading.value = false
    }
  }

  function openPrint(
    scope: 'day' | 'subject' | null = null,
    id: string | null = null,
  ) {
    printScope.value =
      scope ??
      (options.activeSubject.value
        ? 'subject'
        : options.activeDay.value
          ? 'day'
          : 'all')
    printSubjectId.value =
      scope === 'subject' ? (id ?? '') : (options.activeSubject.value?.id ?? '')
    printDayId.value =
      scope === 'day' ? (id ?? '') : (options.activeDay.value?.id ?? '')
    printRoomId.value = ''
    printError.value = null
    printDocs.value = []
    printOpen.value = true
  }

  async function loadPrintDocs(rows?: RoomReportSummary[]) {
    const source =
      rows ??
      selectPrintTargets({
        scope: printScope.value,
        reports: options.reports.value,
        days: options.days.value,
        roomId: printRoomId.value,
        dayId: printDayId.value,
        subjectId: printSubjectId.value,
      })
    printLoading.value = true
    printError.value = null
    printDocs.value = []
    const targets = [
      ...new Map(
        source.map((row) => [`${row.roomId}-${row.slotId}`, row]),
      ).values(),
    ]
    try {
      const loaded = await Promise.all(targets.map(fetchReportDoc))
      printDocs.value = loaded.filter(
        (doc): doc is PrintableReportDoc => doc !== null,
      )
      if (printDocs.value.length === 0) {
        printError.value = 'Tidak ada berita acara yang dapat dimuat.'
      }
    } catch {
      printError.value =
        'Dokumen tidak dapat dimuat. Periksa koneksi lalu coba lagi.'
    } finally {
      printLoading.value = false
    }
  }

  async function runPrint(): Promise<void> {
    await nextTick()
    await waitForReportImages()
    await printDocument(
      document.querySelector('.report-print-root'),
      'printing-report',
    )
  }

  async function printPreview() {
    if (previewDoc.value === null) return
    openPrintTab()
    printDocs.value = [{ key: 'preview', ...previewDoc.value }]
    previewOpen.value = false
    await runPrint()
    printDocs.value = []
  }

  async function printRoomReport(row: RoomReportSummary) {
    openPrintTab()
    await loadPrintDocs([row])
    if (printDocs.value.length === 0) {
      closePrintTab()
      toast.error(printError.value ?? 'Dokumen tidak dapat dimuat.')
      return
    }
    await runPrint()
    printDocs.value = []
  }

  async function confirmPrint() {
    openPrintTab()
    await loadPrintDocs()
    if (printDocs.value.length === 0) {
      closePrintTab()
      return
    }
    await runPrint()
    printOpen.value = false
  }

  return {
    previewOpen,
    previewDoc,
    previewLoading,
    openPreview,
    printOpen,
    printScope,
    printRoomId,
    printDayId,
    printSubjectId,
    printLoading,
    printError,
    printDocs,
    roomChoices,
    dayChoices,
    subjectChoices,
    canPrint,
    openPrint,
    printPreview,
    printRoomReport,
    confirmPrint,
  }
}
