import { computed, nextTick, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import type { ExamEvent } from '@/features/exam-event/types'
import { provideCardHeader } from '@/features/exam-room/components/cardHeader'
import {
  buildStaffSheet,
  daysOfStaffRooms,
  type BuiltStaffSheet,
  type StaffDayEntry,
} from '../components/staffAttendanceColumns'
import { closePrintTab, openPrintTab, printStack } from '../printDocument'
import { waitForPrintImages } from '../printImages'
import { examPrintService } from '../services/examPrintService'
import { useStaffAttendanceData } from './useStaffAttendanceData'

export function useStaffAttendanceView() {
  const router = useRouter()
  const data = useStaffAttendanceData()

  const previewOpen = ref(false)
  const previewDay = ref<StaffDayEntry | null>(null)
  const stackSheets = ref<BuiltStaffSheet[]>([])
  const printingAll = ref(false)

  const daySheet = computed(() =>
    previewDay.value === null
      ? null
      : buildStaffSheet(previewDay.value, data.reports.value),
  )
  const printList = computed(() =>
    stackSheets.value.length > 0
      ? stackSheets.value
      : daySheet.value === null
        ? []
        : [daySheet.value],
  )

  function goTo(nextEventId: string | null) {
    void router.push({
      name: 'ExamPrintStaffAttendance',
      params: nextEventId === null ? {} : { eventId: nextEventId },
    })
  }

  function reloadCurrent() {
    if (!data.eventsLoaded.value) void data.loadEvents()
    if (data.eventId.value !== null) void data.loadEventData(data.eventId.value)
  }

  async function printAll() {
    if (printingAll.value || data.filteredDays.value.length === 0) return
    printingAll.value = true
    openPrintTab()
    try {
      const loaded = await data.loadReports()
      stackSheets.value = data.filteredDays.value.map((day) =>
        buildStaffSheet(day, loaded),
      )
      await nextTick()
      await waitForPrintImages()
      await printStack()
    } finally {
      closePrintTab()
      stackSheets.value = []
      printingAll.value = false
    }
  }

  async function printEvent(event: ExamEvent) {
    if (printingAll.value) return
    printingAll.value = true
    openPrintTab()
    try {
      const packResult =
        data.dataForEvent.value === event.id && data.pack.value !== null
          ? { success: true as const, data: data.pack.value }
          : await examPrintService.loadPack(event.id)
      if (!packResult.success) {
        toast.error(packResult.error)
        return
      }
      const eventDays = daysOfStaffRooms(packResult.data.rooms)
      if (eventDays.length === 0) {
        toast.info('Belum ada jadwal pengawas pada periode ini.')
        return
      }
      const loaded = await data.loadReports(event.id)
      stackSheets.value = eventDays.map((day) => buildStaffSheet(day, loaded))
      await nextTick()
      await waitForPrintImages()
      await printStack()
    } finally {
      closePrintTab()
      stackSheets.value = []
      printingAll.value = false
    }
  }

  function openPreview(day: StaffDayEntry) {
    previewDay.value = day
    previewOpen.value = true
    void data.loadReports()
  }

  async function printDay(day: StaffDayEntry) {
    openPrintTab()
    previewDay.value = day
    try {
      await data.loadReports()
      await nextTick()
      await waitForPrintImages()
      await printStack()
    } finally {
      closePrintTab()
    }
  }

  function printSheets() {
    openPrintTab()
    void printStack()
  }

  watch(data.eventId, (next) => void data.loadEventData(next), {
    immediate: true,
  })
  watch(
    [data.search, data.semesterId, data.status],
    () => {
      data.page.value = 1
    },
    { flush: 'sync' },
  )
  watch(data.eventId, () => {
    data.search.value = ''
    data.page.value = 1
    previewOpen.value = false
    previewDay.value = null
  })
  watch([data.loading, data.eventsLoaded, data.activeEvent], () => {
    if (data.loading.value) return
    if (
      data.eventId.value !== null &&
      data.eventsLoaded.value &&
      data.activeEvent.value === null
    ) {
      goTo(null)
    }
  })

  useBreadcrumbs(() => [
    { title: 'Ujian', href: '#' },
    { title: 'Cetak Dokumen', href: '#' },
    {
      title: 'Daftar Hadir Pengawas dan Teknisi',
      href: data.activeEvent.value ? '/exam/print/staff-attendance' : '#',
    },
    ...(data.activeEvent.value
      ? [{ title: data.activeEvent.value.name, href: '#' }]
      : []),
  ])

  void data.loadEvents()
  provideCardHeader(data.activeEvent)

  return {
    ...data,
    previewOpen,
    daySheet,
    printList,
    printingAll,
    goTo,
    reloadCurrent,
    printAll,
    printEvent,
    openPreview,
    printDay,
    printSheets,
  }
}
