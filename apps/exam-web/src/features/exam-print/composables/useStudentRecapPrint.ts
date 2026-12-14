import { nextTick, ref, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { compareClassroom } from '@/features/exam-shared/classroomName'
import type { RecapPrintConfirmPayload } from '../documents/studentScoreRecap'
import { closePrintTab, openPrintTab, printStack } from '../printDocument'
import { waitForPrintImages } from '../printImages'
import {
  gradingSheetService,
  type LoadedSheet,
  type SessionPerson,
} from '../services/gradingSheetService'

export function useStudentRecapPrint(options: {
  activeClass: Ref<GradingSchedule | null>
  subjectName: (schedule: GradingSchedule) => string
}) {
  const printing = ref(false)
  const previewOpen = ref(false)
  const preview = ref<LoadedSheet | null>(null)
  const scorePreviewOpen = ref(false)
  const scorePreview = ref<LoadedSheet | null>(null)
  const printList = ref<LoadedSheet[]>([])
  const scorePrintList = ref<LoadedSheet[]>([])
  const printDialogOpen = ref(false)
  const printDialogSchedules = ref<GradingSchedule[]>([])
  const printDialogInitialGrade = ref('ALL')

  async function loadRecapSheets(
    targets: GradingSchedule[],
    onlyStudentIds?: string | string[],
  ): Promise<LoadedSheet[]> {
    if (Array.isArray(onlyStudentIds) && onlyStudentIds.length === 0) return []
    const singleStudentId =
      typeof onlyStudentIds === 'string'
        ? onlyStudentIds
        : Array.isArray(onlyStudentIds) && onlyStudentIds.length === 1
          ? onlyStudentIds[0]
          : undefined
    const allowedIds =
      Array.isArray(onlyStudentIds) && onlyStudentIds.length > 1
        ? new Set(onlyStudentIds)
        : null
    const sorted = [...targets].sort(
      (left, right) =>
        left.startsAt.localeCompare(right.startsAt) ||
        compareClassroom(
          left.classroomName ?? null,
          right.classroomName ?? null,
        ),
    )
    const loaded: LoadedSheet[] = []
    for (const schedule of sorted) {
      const sheet = await gradingSheetService.loadSheet(
        schedule,
        options.subjectName(schedule),
        singleStudentId,
        { manualOnly: false, includeTeacher: true },
      )
      const students =
        allowedIds === null
          ? sheet.students
          : sheet.students.filter((student) =>
              allowedIds.has(student.studentId),
            )
      if (students.length > 0) loaded.push({ ...sheet, students })
    }
    return loaded
  }

  async function printSchedules(
    targets: GradingSchedule[],
    onlyStudentIds?: string | string[],
  ) {
    if (printing.value || targets.length === 0) return
    printing.value = true
    openPrintTab()
    try {
      const loaded = await loadRecapSheets(targets, onlyStudentIds)
      if (loaded.length === 0) {
        toast.info('Tidak ada sesi siswa untuk dicetak.')
        return
      }
      printList.value = loaded
      await nextTick()
      await waitForPrintImages()
      await printStack()
    } catch {
      toast.error('Gagal memuat rekap soal siswa.')
    } finally {
      closePrintTab()
      printList.value = []
      printing.value = false
    }
  }

  async function printScoreSheets(targets: GradingSchedule[]) {
    if (printing.value || targets.length === 0) return
    printing.value = true
    openPrintTab()
    try {
      const loaded = await loadRecapSheets(targets)
      if (loaded.length === 0) {
        toast.info('Tidak ada sesi siswa untuk dicetak.')
        return
      }
      scorePrintList.value = loaded
      await nextTick()
      await waitForPrintImages()
      await printStack()
    } catch {
      toast.error('Gagal memuat rekap nilai siswa.')
    } finally {
      closePrintTab()
      scorePrintList.value = []
      printing.value = false
    }
  }

  function openPrintDialog(targets: GradingSchedule[], initialGrade = 'ALL') {
    if (printing.value || targets.length === 0) return
    printDialogSchedules.value = targets
    printDialogInitialGrade.value = initialGrade
    printDialogOpen.value = true
  }

  async function handlePrintConfirm(payload: RecapPrintConfirmPayload) {
    printDialogOpen.value = false
    if (payload.docType === 'score') {
      await printScoreSheets(payload.schedules)
      return
    }
    await printSchedules(payload.schedules, payload.studentIds)
  }

  async function openScorePreview(klass: GradingSchedule) {
    if (printing.value) return
    printing.value = true
    try {
      const [sheet] = await loadRecapSheets([klass])
      if (sheet === undefined) {
        toast.info('Data nilai siswa tidak ditemukan.')
        return
      }
      scorePreview.value = sheet
      scorePreviewOpen.value = true
    } catch {
      toast.error('Gagal memuat rekap nilai siswa.')
    } finally {
      printing.value = false
    }
  }

  async function openPreview(person: SessionPerson) {
    const klass = options.activeClass.value
    if (klass === null || printing.value) return
    printing.value = true
    try {
      const [sheet] = await loadRecapSheets([klass], person.studentId)
      if (sheet === undefined) {
        toast.info('Data jawaban siswa tidak ditemukan.')
        return
      }
      preview.value = sheet
      previewOpen.value = true
    } catch {
      toast.error('Gagal memuat rekap soal siswa.')
    } finally {
      printing.value = false
    }
  }

  return {
    printing,
    previewOpen,
    preview,
    scorePreviewOpen,
    scorePreview,
    printList,
    scorePrintList,
    printDialogOpen,
    printDialogSchedules,
    printDialogInitialGrade,
    printSchedules,
    printScoreSheets,
    openPrintDialog,
    handlePrintConfirm,
    openScorePreview,
    openPreview,
  }
}
