import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { toDateInput } from '@mts241alikhlash/web-shared/utils/format'
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import { provideCardHeader } from '@/features/exam-room/components/cardHeader'
import { usePackageSubjects } from '@/features/exam-shared/usePackageSubjects'
import type { ScheduleDayEntry } from '../components/examScheduleColumns'
import { closePrintTab, openPrintTab, printStack } from '../printDocument'
import { waitForPrintImages } from '../printImages'
import { examPrintService } from '../services/examPrintService'
import type { PrintSchedule } from '../types'
import { readRouteParam } from '../utils/printViewHelpers'

const printable = (items: PrintSchedule[]): PrintSchedule[] =>
  items.filter((item) => item.status !== 'CANCELLED' && item.kind !== 'MAKEUP')

export function useExamScheduleView() {
  const route = useRoute()
  const router = useRouter()
  const { subjectOf } = usePackageSubjects()

  const events = ref<ExamEvent[]>([])
  const schedules = ref<PrintSchedule[]>([])
  const loading = ref(false)
  const error = ref<string | null>(null)
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const previewOpen = ref(false)
  const previewDay = ref<ScheduleDayEntry | null>(null)
  const printList = ref<PrintSchedule[]>([])
  const printEvent = ref<ExamEvent | null>(null)
  const printing = ref(false)

  const eventId = computed(() => readRouteParam(route, 'eventId'))
  const activeEvent = computed(
    () => events.value.find((item) => item.id === eventId.value) ?? null,
  )
  const activePrintEvent = computed(() => printEvent.value ?? activeEvent.value)

  const days = computed<ScheduleDayEntry[]>(() => {
    const byDay = new Map<string, PrintSchedule[]>()
    for (const item of schedules.value) {
      if (item.status === 'CANCELLED' || item.kind === 'MAKEUP') continue
      const key = toDateInput(item.startsAt)
      byDay.set(key, [...(byDay.get(key) ?? []), item])
    }
    return [...byDay]
      .sort(([left], [right]) => left.localeCompare(right))
      .map(([id, items]) => ({
        id,
        startsAt: items.reduce(
          (first, item) => (item.startsAt < first ? item.startsAt : first),
          items[0].startsAt,
        ),
        schedules: items,
        endsAt: items.reduce(
          (last, item) => (item.endsAt > last ? item.endsAt : last),
          items[0].endsAt,
        ),
        subjectCount: new Set(
          items.map((item) =>
            subjectOf(item.packageId ?? '', item.packageTitle ?? ''),
          ),
        ).size,
        classCount: new Set(items.map((item) => item.classroomName)).size,
      }))
  })

  const allSchedules = computed(() =>
    days.value.flatMap((day) => day.schedules),
  )
  const levelTotal = computed(() =>
    activeEvent.value === null ? events.value.length : days.value.length,
  )

  function openPreview(day: ScheduleDayEntry) {
    previewDay.value = day
    previewOpen.value = true
  }

  async function printSchedules(items: PrintSchedule[]) {
    if (printing.value || items.length === 0) return
    printing.value = true
    openPrintTab()
    try {
      printList.value = items
      await nextTick()
      await waitForPrintImages()
      await printStack()
    } finally {
      closePrintTab()
      printList.value = []
      printEvent.value = null
      printing.value = false
    }
  }

  async function printEventSchedules(event: ExamEvent) {
    if (printing.value) return
    openPrintTab()
    const notice = toast.loading('Menyiapkan jadwal...')
    const result = await examPrintService.loadActivitySchedules(event)
    toast.dismiss(notice)
    if (!result.success) {
      toast.error(result.error)
      closePrintTab()
      return
    }
    const items = printable(result.data)
    if (items.length === 0) {
      toast.info('Belum ada jadwal pada periode ini.')
      closePrintTab()
      return
    }
    printEvent.value = event
    await printSchedules(items)
  }

  function openEvent(event: ExamEvent) {
    page.value = 1
    void router.push({
      name: 'ExamPrint-schedule',
      params: { eventId: event.id },
    })
  }

  function goBack() {
    previewOpen.value = false
    page.value = 1
    void router.push({ name: 'ExamPrint-schedule' })
  }

  async function loadEvents() {
    loading.value = true
    error.value = null
    const result = await examEventService.loadAllEvents()
    loading.value = false
    if (result.success) events.value = result.data
    else error.value = result.error
  }

  async function loadSchedules() {
    const event = activeEvent.value
    schedules.value = []
    if (event === null) return
    loading.value = true
    error.value = null
    const result = await examPrintService.loadActivitySchedules(event)
    loading.value = false
    if (result.success) schedules.value = result.data
    else error.value = result.error
  }

  async function load() {
    await loadEvents()
    await loadSchedules()
  }

  onMounted(load)
  watch(eventId, () => void loadSchedules())
  watch(levelTotal, () => {
    const lastPage = Math.max(1, Math.ceil(levelTotal.value / pageSize.value))
    if (page.value > lastPage) page.value = lastPage
  })

  useBreadcrumbs(() => [
    { title: 'Ujian', href: '#' },
    { title: 'Cetak Dokumen', href: '#' },
    { title: 'Jadwal Ujian', href: '/exam/print/schedule' },
    ...(activeEvent.value
      ? [{ title: activeEvent.value.name, href: '#' }]
      : []),
  ])

  provideCardHeader(activeEvent)

  return {
    events,
    days,
    allSchedules,
    activeEvent,
    activePrintEvent,
    loading,
    error,
    page,
    pageSize,
    previewOpen,
    previewDay,
    printList,
    printing,
    load,
    openEvent,
    goBack,
    openPreview,
    printSchedules,
    printEventSchedules,
  }
}
