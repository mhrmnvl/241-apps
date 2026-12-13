import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import { compareClassroom } from '@/features/exam-shared/classroomName'
import { usePackageSubjects } from '@/features/exam-shared/usePackageSubjects'
import { useRouteCategory } from '@/features/exam-shared/useRouteCategory'
import {
  buildDayColumns,
  buildPeriodColumns,
} from '../components/scheduleGroupColumns'
import type { ExamSchedule } from '../types'
import {
  NO_PERIOD,
  dayKeyOf,
  groupDays,
  groupPeriods,
  periodKeyOf,
} from '../utils/groupSchedules'
import { useScheduleList } from './useScheduleList'
import { useScheduleListActions } from './useScheduleListActions'

const dateText = new Intl.DateTimeFormat('id-ID', {
  timeZone: 'Asia/Jakarta',
  dateStyle: 'long',
})

const byClassroom = (left: ExamSchedule, right: ExamSchedule): number =>
  compareClassroom(left.classroomName ?? null, right.classroomName ?? null) ||
  left.startsAt.localeCompare(right.startsAt) ||
  (left.packageTitle ?? '').localeCompare(right.packageTitle ?? '', 'id')

export function useScheduleListView() {
  const router = useRouter()
  const route = useRoute()
  const { category, sectionPrefix } = useRouteCategory()
  const { subjectOf } = usePackageSubjects()

  const subjectName = (schedule: ExamSchedule) =>
    subjectOf(
      schedule.packageId ?? null,
      schedule.packageTitle ?? null,
      schedule.subjectId ?? null,
    )

  const status = ref('ALL')
  const page = ref(1)
  const pageSize = ref(1000)

  const { schedules, loading, listError, filtersPending, refresh } =
    useScheduleList({ status, category }, page, pageSize)

  const periodNames = ref(new Map<string, string>())
  const periodEvents = ref(new Map<string, ExamEvent>())

  const queryValue = (name: string): string | null => {
    const raw = route.query[name]
    const value = Array.isArray(raw) ? raw[0] : raw
    return typeof value === 'string' && value !== '' ? value : null
  }

  const periodId = computed(() => queryValue('periode'))
  const dayId = computed(() => queryValue('hari'))
  const hasPeriods = computed(() =>
    schedules.value.some((item) => item.eventId != null),
  )

  const level = computed<'period' | 'day' | 'schedule'>(() => {
    if (hasPeriods.value && periodId.value === null) return 'period'
    if (dayId.value === null) return 'day'
    return 'schedule'
  })

  const inPeriod = computed(() =>
    hasPeriods.value && periodId.value !== null
      ? schedules.value.filter((item) => periodKeyOf(item) === periodId.value)
      : schedules.value,
  )

  const periodName = (id: string): string =>
    id === NO_PERIOD
      ? 'Tanpa periode'
      : (periodNames.value.get(id) ?? 'Periode ujian')

  const levelTitle = computed(() => {
    if (level.value === 'period') return 'Jadwal Ujian'
    if (level.value === 'day') {
      return periodId.value !== null
        ? periodName(periodId.value)
        : 'Jadwal Ujian'
    }
    const day = inPeriod.value.find(
      (item) => dayKeyOf(item.startsAt) === dayId.value,
    )
    return day ? dateText.format(new Date(day.startsAt)) : 'Jadwal Ujian'
  })

  const backLabel = computed(() =>
    level.value === 'schedule'
      ? 'Kembali ke daftar hari'
      : 'Kembali ke semua periode',
  )

  function go(periode: string | null, hari: string | null = null) {
    const query: Record<string, string> = {}
    if (periode !== null) query.periode = periode
    if (hari !== null) query.hari = hari
    void router.push({ path: route.path, query })
  }

  function goBack() {
    if (level.value === 'schedule') {
      go(hasPeriods.value ? periodId.value : null)
    } else if (level.value === 'day' && hasPeriods.value) go(null)
  }

  useBreadcrumbs(() => [
    { title: 'Ujian', href: '#' },
    { title: 'Jadwal Ujian', href: route.path },
    ...(levelTitle.value !== 'Jadwal Ujian'
      ? [{ title: levelTitle.value }]
      : []),
  ])

  onMounted(async () => {
    if (category.value !== 'EXAM') {
      periodNames.value = new Map()
      periodEvents.value = new Map()
      return
    }
    const result = await examEventService.loadAllEvents()
    if (result.success) {
      periodNames.value = new Map(
        result.data.map((event) => [event.id, event.name]),
      )
      periodEvents.value = new Map(
        result.data.map((event) => [event.id, event]),
      )
    }
  })

  const periodRows = computed(() => groupPeriods(schedules.value))
  const dayRows = computed(() => groupDays(inPeriod.value))
  const scheduleRows = computed(() =>
    inPeriod.value
      .filter((item) => dayKeyOf(item.startsAt) === dayId.value)
      .sort(byClassroom),
  )

  const periodColumns = buildPeriodColumns({
    eventOf: (id) => periodEvents.value.get(id),
    periodName,
    onOpen: (id) => go(id),
  })
  const dayColumns = buildDayColumns({
    subjectName,
    onOpen: (id) => go(hasPeriods.value ? periodId.value : null, id),
  })

  const actions = useScheduleListActions({
    category,
    sectionPrefix,
    subjectName,
    scheduleRows,
    refresh,
  })

  return {
    category,
    subjectName,
    loading,
    listError,
    filtersPending,
    refresh,
    periodId,
    dayId,
    hasPeriods,
    level,
    levelTitle,
    backLabel,
    go,
    goBack,
    periodRows,
    dayRows,
    scheduleRows,
    periodColumns,
    dayColumns,
    ...actions,
  }
}
