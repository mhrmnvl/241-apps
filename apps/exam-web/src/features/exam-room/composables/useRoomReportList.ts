import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import type { AcceptableValue } from '@mts241alikhlash/ui/select'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import { provideCardHeader } from '../components/cardHeader'
import { examRoomService } from '../services/examRoomService'
import type { RoomReportSummary } from '../types'
import { formatReportDayLabel } from './roomReportPrintHelpers'
import { groupReports, newestFirst } from './useReportHierarchy'
import { useReportSubmission } from './useReportSubmission'
import { useRoomReportActions } from './useRoomReportActions'
import { useRoomReportPrint } from './useRoomReportPrint'

export interface ReportEventOption {
  id: string
  name: string
  status: string
  type: ExamEvent['type']
  semesterId: string
}

export function useRoomReportList() {
  const route = useRoute()
  const router = useRouter()

  const reports = ref<RoomReportSummary[]>([])
  const events = ref<ReportEventOption[]>([])
  const eventId = ref('')
  const filterOpen = ref(false)
  const search = ref('')
  const loading = ref(false)
  const error = ref<string | null>(null)
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

  const filteredReports = computed(() => {
    const keyword = search.value.trim().toLocaleLowerCase('id')
    if (!keyword) return reports.value
    return reports.value.filter((row) =>
      [row.roomCode, row.roomName, ...row.subjectNames].some((value) =>
        value.toLocaleLowerCase('id').includes(keyword),
      ),
    )
  })

  const days = computed(() => groupReports(filteredReports.value))
  const orderedDays = computed(() => newestFirst(days.value))

  const paramValue = (name: string): string | null => {
    const value = route.params[name]
    const raw = Array.isArray(value) ? value[0] : value
    return typeof raw === 'string' && raw !== '' ? raw : null
  }

  const dayId = computed(() => paramValue('dayId'))
  const subjectId = computed(() => paramValue('subjectId'))
  const activeDay = computed(
    () => days.value.find((day) => day.id === dayId.value) ?? null,
  )
  const activeSubject = computed(
    () =>
      activeDay.value?.subjects.find((item) => item.id === subjectId.value) ??
      null,
  )
  const level = computed<'day' | 'subject' | 'room'>(() =>
    activeSubject.value ? 'room' : activeDay.value ? 'subject' : 'day',
  )

  function goTo(day: string | null, subject: string | null = null) {
    void router.push(
      day === null
        ? { name: 'ExamRoomReports' }
        : subject === null
          ? { name: 'ExamRoomReports', params: { dayId: day } }
          : {
              name: 'ExamRoomReports',
              params: { dayId: day, subjectId: subject },
            },
    )
  }

  function goBack() {
    if (activeSubject.value) goTo(activeDay.value?.id ?? null)
    else goTo(null)
  }

  const activeEventName = computed(
    () => events.value.find((event) => event.id === eventId.value)?.name ?? '',
  )

  async function loadReports() {
    loading.value = true
    const result = await examRoomService.loadReports(eventId.value || undefined)
    loading.value = false
    reports.value = result.success ? result.data : []
    error.value = result.success ? null : result.error
  }

  const submission = useReportSubmission({
    submit: (roomId, slotId, file) =>
      examRoomService.submitReport(roomId, slotId, file, { silent: true }),
    refresh: loadReports,
  })

  const printState = useRoomReportPrint({
    reports,
    days,
    activeDay,
    activeSubject,
  })

  const actions = useRoomReportActions({
    goTo,
    openPreview: printState.openPreview,
    openPrint: printState.openPrint,
    printRoomReport: printState.printRoomReport,
    submission,
    loadReports,
  })

  const backLabel = computed(() =>
    activeSubject.value ? 'Kembali ke daftar mapel' : 'Kembali ke semua hari',
  )
  const pageTitle = computed(() =>
    activeSubject.value
      ? activeSubject.value.subjectName
      : activeDay.value
        ? formatReportDayLabel(activeDay.value)
        : 'Berita Acara',
  )

  useBreadcrumbs(() => [
    { title: 'Ujian', href: '#' },
    { title: 'Berita Acara', href: '/exam/reports' },
    ...(activeDay.value
      ? [
          {
            title: formatReportDayLabel(activeDay.value),
            href: `/exam/reports/${activeDay.value.id}`,
          },
        ]
      : []),
    ...(activeSubject.value
      ? [{ title: activeSubject.value.subjectName, href: '#' }]
      : []),
  ])

  watch(
    search,
    () => {
      page.value = 1
    },
    { flush: 'sync' },
  )
  watch(
    () => [route.params.dayId, route.params.subjectId],
    () => {
      page.value = 1
    },
  )
  watch([days, () => route.params.dayId], () => {
    if (loading.value) return
    if (dayId.value !== null && activeDay.value === null) goTo(null)
    else if (
      dayId.value !== null &&
      subjectId.value !== null &&
      activeSubject.value === null
    ) {
      goTo(dayId.value)
    }
  })

  async function changeEvent(value: AcceptableValue) {
    eventId.value = typeof value === 'string' ? value : ''
    goTo(null)
    await loadReports()
  }

  onMounted(async () => {
    loading.value = true
    try {
      const result = await examEventService.loadAllEvents()
      if (result.success) {
        events.value = result.data.map((event) => ({
          id: event.id,
          name: event.name,
          status: event.status,
          type: event.type,
          semesterId: event.semesterId,
        }))
        const active = result.data.find((event) => event.status === 'ACTIVE')
        eventId.value = active?.id ?? result.data[0]?.id ?? ''
      }
    } catch {
      error.value = 'Periode ujian tidak dapat dimuat.'
    }
    await loadReports()
  })

  provideCardHeader(
    () => events.value.find((event) => event.id === eventId.value) ?? null,
  )

  return {
    reports,
    events,
    eventId,
    activeEventName,
    filterOpen,
    search,
    loading,
    error,
    page,
    pageSize,
    orderedDays,
    activeDay,
    activeSubject,
    level,
    backLabel,
    pageTitle,
    goTo,
    goBack,
    loadReports,
    changeEvent,
    submission,
    printState,
    ...actions,
  }
}
