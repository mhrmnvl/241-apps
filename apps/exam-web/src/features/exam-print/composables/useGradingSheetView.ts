import { nextTick, ref } from 'vue'
import { toast } from 'vue-sonner'
import type { ExamEvent } from '@/features/exam-event/types'
import type { GradingSchedule } from '@/features/exam-grading/types'
import { closePrintTab, openPrintTab, printStack } from '../printDocument'
import { waitForPrintImages } from '../printImages'
import {
  gradingSheetService,
  type LoadedSheet,
  type SessionPerson,
} from '../services/gradingSheetService'
import { schedulesOfEvent, useGradingSheetData } from './useGradingSheetData'

export function useGradingSheetView() {
  const data = useGradingSheetData()
  const printing = ref(false)
  const previewOpen = ref(false)
  const preview = ref<LoadedSheet | null>(null)
  const printList = ref<LoadedSheet[]>([])

  async function loadSheets(
    targets: GradingSchedule[],
    onlyStudentId?: string,
  ): Promise<LoadedSheet[]> {
    const loaded: LoadedSheet[] = []
    for (const schedule of targets) {
      const sheet = await gradingSheetService.loadSheet(
        schedule,
        data.subjectName(schedule),
        onlyStudentId,
      )
      if (sheet.students.length > 0) loaded.push(sheet)
    }
    return loaded
  }

  async function printSchedules(
    targets: GradingSchedule[],
    onlyStudentId?: string,
  ) {
    if (printing.value || targets.length === 0) return
    printing.value = true
    openPrintTab()
    try {
      const sorted = [...targets].sort(
        (left, right) =>
          left.startsAt.localeCompare(right.startsAt) ||
          data.subjectName(left).localeCompare(data.subjectName(right), 'id') ||
          (left.classroomName ?? '').localeCompare(
            right.classroomName ?? '',
            'id',
            { numeric: true },
          ),
      )
      const loaded = await loadSheets(sorted, onlyStudentId)
      if (loaded.length === 0) {
        toast.info('Tidak ada jawaban uraian untuk diperiksa.')
        return
      }
      printList.value = loaded
      await nextTick()
      await waitForPrintImages()
      await printStack()
    } catch {
      toast.error('Gagal memuat jawaban siswa.')
    } finally {
      closePrintTab()
      printList.value = []
      printing.value = false
    }
  }

  async function printEvent(event: ExamEvent) {
    if (printing.value) return
    openPrintTab()
    const all = data.schedulesLoaded.value
      ? data.loadedSchedules.value
      : await data.loadSchedules()
    if (!data.schedulesLoaded.value) {
      closePrintTab()
      return
    }
    const targets = schedulesOfEvent(all, event).filter(
      (schedule) => schedule.kind !== 'MAKEUP',
    )
    if (targets.length === 0) {
      toast.info('Belum ada ujian yang dikerjakan siswa pada periode ini.')
      closePrintTab()
      return
    }
    await printSchedules(targets)
  }

  async function openPreview(person: SessionPerson) {
    const klass = data.activeClass.value
    if (klass === null || printing.value) return
    printing.value = true
    try {
      const [sheet] = await loadSheets([klass], person.studentId)
      if (sheet === undefined) {
        toast.info('Siswa ini tidak punya jawaban uraian untuk diperiksa.')
        return
      }
      preview.value = sheet
      previewOpen.value = true
    } catch {
      toast.error('Gagal memuat jawaban siswa.')
    } finally {
      printing.value = false
    }
  }

  return {
    ...data,
    printing,
    previewOpen,
    preview,
    printList,
    printSchedules,
    printEvent,
    openPreview,
  }
}
