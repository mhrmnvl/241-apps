import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { useBreadcrumbs } from '@mts241alikhlash/web-shared/composables/useBreadcrumbs'
import { useRouteCategory } from '@/features/exam-shared/useRouteCategory'
import { buildGradingItemColumns } from '../components/gradingItemColumns'
import { examGradingService } from '../services/examGradingService'
import { isCorrectable } from '../types'
import type { GradingDetail, GradingItem } from '../types'

export function useGradingDetail() {
  const route = useRoute()
  const router = useRouter()
  const sessionId = computed(() => String(route.params.sessionId ?? ''))
  const scheduleId = computed(() => String(route.params.scheduleId ?? ''))

  const { hasPermission } = useAuthSession()
  const { sectionPrefix } = useRouteCategory()
  const gradingBaseHref = computed(() => `${sectionPrefix.value}/grading`)
  const examTitle = computed(() =>
    typeof route.query.title === 'string' && route.query.title !== ''
      ? route.query.title
      : 'Daftar Siswa',
  )
  const sessionsLocation = computed(() => ({
    path: `${gradingBaseHref.value}/${scheduleId.value}`,
    query: route.query,
  }))

  const detail = ref<GradingDetail | null>(null)
  let request = 0
  const loading = ref(true)
  const error = ref<string | null>(null)
  const bonusOpen = ref(false)
  const filter = ref('ALL')
  const openId = ref<string | null>(null)

  const studentLabel = computed(
    () => detail.value?.session.studentName ?? 'Siswa',
  )
  const finished = computed(
    () => detail.value?.session.status !== 'IN_PROGRESS',
  )
  const hasGradePermission = computed(() => hasPermission('exam-grading.grade'))
  const canGrade = computed(() => hasGradePermission.value && finished.value)
  const waiting = computed(
    () => detail.value?.items.filter((item) => item.needsGrading).length ?? 0,
  )

  useBreadcrumbs(() => [
    { title: 'Penilaian Ujian', href: gradingBaseHref.value },
    {
      title: examTitle.value,
      href: router.resolve(sessionsLocation.value).href,
    },
    { title: studentLabel.value },
  ])

  async function load() {
    const current = ++request
    loading.value = true
    const result = await examGradingService.loadSession(sessionId.value)
    if (current !== request) return
    loading.value = false
    if (result.success) {
      detail.value = result.data
      error.value = null
    } else {
      detail.value = null
      error.value = result.error
    }
  }

  async function onGraded(item: GradingItem) {
    if (!detail.value) return
    detail.value = {
      ...detail.value,
      items: detail.value.items.map((row) =>
        row.questionId === item.questionId ? item : row,
      ),
    }
    const current = ++request
    const result = await examGradingService.loadSession(sessionId.value)
    if (current === request && result.success) detail.value = result.data
  }

  const blankObjective = computed(
    () =>
      detail.value?.items.filter(
        (item) => isCorrectable(item) && item.gradedAt == null,
      ) ?? [],
  )

  const shown = computed(() => {
    const items = detail.value?.items ?? []
    const rows =
      filter.value === 'WAITING'
        ? items.filter((item) => item.needsGrading)
        : items
    return [...rows].sort((left, right) => left.number - right.number)
  })

  const opened = computed(
    () =>
      detail.value?.items.find((item) => item.questionId === openId.value) ??
      null,
  )

  const columns = computed(() =>
    buildGradingItemColumns({
      sessionId: sessionId.value,
      canGrade: canGrade.value,
      onOpen: (item) => {
        openId.value = item.questionId
      },
      onGraded: (item) => {
        void onGraded(item)
      },
    }),
  )

  watch(sessionId, load)
  onMounted(load)

  return {
    router,
    sessionId,
    sessionsLocation,
    detail,
    loading,
    error,
    studentLabel,
    finished,
    hasGradePermission,
    canGrade,
    waiting,
    blankObjective,
    bonusOpen,
    filter,
    openId,
    shown,
    opened,
    columns,
    load,
    onGraded,
  }
}
