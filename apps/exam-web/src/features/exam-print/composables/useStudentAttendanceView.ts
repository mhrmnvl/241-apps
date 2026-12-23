import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, nextTick, ref } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import type { ExamEvent } from '@/features/exam-event/types'
import { closePrintTab, openPrintTab, printStack } from '../printDocument'
import { waitForPrintImages } from '../printImages'
import {
  buildAttendanceDays,
  type AttendanceRoom,
} from '../utils/attendanceUnits'
import {
  fetchAttendanceBundle,
  useStudentAttendanceData,
} from './useStudentAttendanceData'
import { useStudentAttendanceNav } from './useStudentAttendanceNav'

export function useStudentAttendanceView() {
  const router = useRouter()
  const data = useStudentAttendanceData()

  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const previewOpen = ref(false)
  const previewRoom = ref<AttendanceRoom | null>(null)
  const batch = ref<AttendanceRoom[]>([])
  const printing = ref(false)

  const pageTitle = computed(() => {
    if (data.activeSubject.value) return data.activeSubject.value.subject
    if (data.activeDay.value)
      return formatDate(data.activeDay.value.startsAt, 'long')
    if (data.activeEvent.value) return data.activeEvent.value.name
    return 'Daftar Hadir Peserta'
  })

  const backLabel = computed(() => {
    if (data.activeSubject.value) return 'Kembali ke daftar mapel'
    if (data.activeDay.value) return 'Kembali ke semua hari'
    return 'Kembali ke daftar periode'
  })

  const sheetDate = computed(() =>
    previewRoom.value === null
      ? '-'
      : formatDate(previewRoom.value.startsAt, 'weekdayLong'),
  )

  function goTo(
    nextEventId: string | null,
    nextDayId: string | null = null,
    nextSubjectId: string | null = null,
  ) {
    const params: Record<string, string> = {}
    if (nextEventId !== null) params.eventId = nextEventId
    if (nextEventId !== null && nextDayId !== null) params.dayId = nextDayId
    if (nextEventId !== null && nextDayId !== null && nextSubjectId !== null) {
      params.subjectId = nextSubjectId
    }
    void router.push({ name: 'ExamPrintStudentAttendance', params })
  }

  function goBack() {
    if (data.activeSubject.value && data.activeEvent.value) {
      goTo(data.activeEvent.value.id, data.dayId.value)
      return
    }
    if (data.activeDay.value && data.activeEvent.value) {
      goTo(data.activeEvent.value.id)
      return
    }
    goTo(null)
  }

  function reloadCurrent() {
    if (!data.eventsLoaded.value) void data.loadEvents()
    if (data.eventId.value !== null) void data.loadEventData(data.eventId.value)
  }

  function openPreview(room: AttendanceRoom) {
    previewRoom.value = room
    previewOpen.value = true
  }

  async function printRooms(rooms: AttendanceRoom[]) {
    if (printing.value || rooms.length === 0) return
    printing.value = true
    openPrintTab()
    try {
      batch.value = [...rooms].sort(
        (left, right) =>
          left.startsAt.localeCompare(right.startsAt) ||
          left.roomName.localeCompare(right.roomName, 'id'),
      )
      await nextTick()
      await waitForPrintImages()
      await printStack()
    } finally {
      closePrintTab()
      batch.value = []
      printing.value = false
    }
  }

  async function printEvent(event: ExamEvent) {
    if (printing.value) return
    openPrintTab()
    const result =
      data.dataForEvent.value === event.id && data.pack.value !== null
        ? {
            success: true as const,
            pack: data.pack.value,
            schedules: data.schedules.value,
            gradeClassrooms: data.gradeClassrooms.value,
          }
        : await fetchAttendanceBundle(event.id)
    if (!result.success) {
      toast.error(result.error)
      closePrintTab()
      return
    }
    const rooms = buildAttendanceDays(
      result.pack,
      result.schedules,
      (item) => data.subjectOf(item.packageId ?? '', item.packageTitle ?? ''),
      result.gradeClassrooms,
    ).flatMap((day) => day.subjects.flatMap((subject) => subject.rooms))
    if (rooms.length === 0) {
      toast.info('Belum ada daftar hadir pada periode ini.')
      closePrintTab()
      return
    }
    await printRooms(rooms)
  }

  function printSheet() {
    openPrintTab()
    void printStack()
  }

  useStudentAttendanceNav({
    ...data,
    page,
    previewOpen,
    goTo,
  })
  void data.loadEvents()

  return {
    ...data,
    page,
    pageSize,
    previewOpen,
    previewRoom,
    batch,
    printing,
    pageTitle,
    backLabel,
    sheetDate,
    goTo,
    goBack,
    reloadCurrent,
    openPreview,
    printRooms,
    printEvent,
    printSheet,
  }
}
