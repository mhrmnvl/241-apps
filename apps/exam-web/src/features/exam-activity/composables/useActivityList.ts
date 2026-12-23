import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { examEventService } from '@/features/exam-event/services/examEventService'
import type { ExamEvent } from '@/features/exam-event/types'
import { useRouteCategory } from '@/features/exam-shared/useRouteCategory'
import { examActivityApi } from '../api/examActivityApi'
import { NO_PERIOD } from '../components/activityPeriodColumns'
import type { ActivityStatus, ExamActivityRecord } from '../types'
import {
  filterAndSortActivities,
  ORPHAN_PERIOD,
} from '../utils/activityListHelpers'

export function useActivityList() {
  const router = useRouter()
  const route = useRoute()
  const { hasPermission } = useAuthSession()
  const { category, sectionPrefix } = useRouteCategory()

  const canManage = computed(() =>
    category.value === 'EXAM'
      ? hasPermission('exam-schedules.manage-all') ||
        hasPermission('exam-events.manage')
      : hasPermission('exam-schedules.manage') ||
        hasPermission('exam-schedules.manage-all'),
  )

  const periodId = computed(() => {
    const raw = route.query.periode
    const value = Array.isArray(raw) ? raw[0] : raw
    return typeof value === 'string' && value !== '' ? value : null
  })
  const hierarchical = computed(() => category.value === 'EXAM')
  const level = computed<'period' | 'activity'>(() =>
    hierarchical.value && periodId.value === null ? 'period' : 'activity',
  )

  const events = ref(new Map<string, ExamEvent>())
  const semesterId = ref('')
  const activities = ref<ExamActivityRecord[]>([])
  const loading = ref(false)
  const error = ref<string | null>(null)
  const attachTarget = ref<ExamActivityRecord | null>(null)
  const statusTarget = ref<ExamActivityRecord | null>(null)
  const statusPreset = ref<ActivityStatus | undefined>(undefined)
  const readinessDate = ref(todayWib())
  const search = ref('')
  const statusFilter = ref<'ALL' | ActivityStatus>('ALL')
  const filterOpen = ref(false)
  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)

  const periodKey = (item: ExamActivityRecord): string =>
    item.eventId !== null &&
    item.eventId !== undefined &&
    events.value.has(item.eventId)
      ? item.eventId
      : NO_PERIOD

  const activeEvent = computed(() =>
    periodId.value === null ? null : (events.value.get(periodId.value) ?? null),
  )

  const heading = computed(() => {
    if (category.value === 'NON_EXAM') return 'Kegiatan Non-ujian'
    if (level.value === 'activity' && periodId.value !== null) {
      return periodId.value === NO_PERIOD
        ? 'Tanpa periode'
        : (activeEvent.value?.name ?? 'Kegiatan Ujian')
    }
    return 'Kegiatan Ujian'
  })

  const readinessEventId = computed(() =>
    periodId.value === null || periodId.value === NO_PERIOD
      ? ''
      : periodId.value,
  )

  const inScope = computed(() =>
    hierarchical.value
      ? activities.value.filter((item) => periodKey(item) === periodId.value)
      : activities.value,
  )
  const filtered = computed(() =>
    filterAndSortActivities(inScope.value, statusFilter.value, search.value),
  )
  const activeFilters = computed(() => Number(statusFilter.value !== 'ALL'))
  const countOf = (id: string): number =>
    activities.value.filter((item) => periodKey(item) === id).length

  const periodRows = computed<ExamEvent[]>(() => {
    const rows = [...events.value.values()].sort((left, right) =>
      right.startsAt.localeCompare(left.startsAt),
    )
    return countOf(NO_PERIOD) > 0 ? [...rows, ORPHAN_PERIOD] : rows
  })

  function closeStatus() {
    statusTarget.value = null
    statusPreset.value = undefined
  }
  function openStatus(item: ExamActivityRecord, preset?: ActivityStatus) {
    statusPreset.value = preset
    statusTarget.value = item
  }
  function open(item: ExamActivityRecord) {
    void router.push(`${sectionPrefix.value}/activities/${item.id}`)
  }
  function openPeriod(id: string) {
    page.value = 1
    void router.push({ path: route.path, query: { periode: id } })
  }
  function goBack() {
    page.value = 1
    void router.push({ path: route.path })
  }
  function openCreate() {
    const query =
      periodId.value !== null && periodId.value !== NO_PERIOD
        ? { periode: periodId.value }
        : undefined
    void router.push({ path: `${sectionPrefix.value}/activities/new`, query })
  }
  function changePageSize(size: number) {
    pageSize.value = size
    page.value = 1
  }

  async function loadEvents(): Promise<void> {
    if (semesterId.value === '') return
    const result = await examEventService.loadAllEvents({
      semesterId: semesterId.value,
    })
    if (result.success) {
      events.value = new Map(result.data.map((event) => [event.id, event]))
    }
  }

  async function load(): Promise<void> {
    loading.value = true
    error.value = null
    try {
      activities.value = await examActivityApi.list(
        category.value ? { category: category.value } : undefined,
      )
    } catch {
      error.value = 'Gagal memuat daftar kegiatan.'
    } finally {
      loading.value = false
    }
  }

  watch(
    [search, statusFilter],
    () => {
      page.value = 1
    },
    { flush: 'sync' },
  )
  watch(category, () => void load())
  watch(periodId, () => {
    page.value = 1
  })
  watch(semesterId, () => {
    page.value = 1
    if (hierarchical.value) void loadEvents()
  })
  onMounted(load)

  return {
    canManage,
    hierarchical,
    level,
    semesterId,
    heading,
    loading,
    error,
    attachTarget,
    statusTarget,
    statusPreset,
    readinessDate,
    readinessEventId,
    search,
    statusFilter,
    filterOpen,
    page,
    pageSize,
    inScope,
    filtered,
    periodRows,
    activeFilters,
    countOf,
    closeStatus,
    openStatus,
    open,
    openPeriod,
    goBack,
    openCreate,
    changePageSize,
    load,
  }
}
