import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, onMounted, ref, watch, type Ref } from 'vue'
import { toast } from 'vue-sonner'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { examActivityApi } from '../api/examActivityApi'
import type { ActivityScheduleRow } from '../components/activityDetailColumns'
import type { ExamActivityDetail, ExamPolicy } from '../types'

export function useActivityDetail(activityId: Ref<string>) {
  const { hasPermission } = useAuthSession()

  const detail = ref<ExamActivityDetail | null>(null)
  const loading = ref(false)
  const error = ref<string | null>(null)
  const policyOpen = ref(false)
  const statusOpen = ref(false)
  const attachOpen = ref(false)
  const assignOpen = ref(false)
  const autoStatusError = ref<string | null>(null)
  const autoStatusSaving = ref(false)

  const canManageAll = computed(() =>
    hasPermission('exam-schedules.manage-all'),
  )
  const canManage = computed(() =>
    detail.value?.category === 'EXAM'
      ? hasPermission('exam-schedules.manage-all') ||
        hasPermission('exam-events.manage')
      : hasPermission('exam-schedules.manage') ||
        hasPermission('exam-schedules.manage-all'),
  )
  const isOffline = computed(() => detail.value?.deliveryMode === 'OFFLINE')
  const canAttach = computed(
    () =>
      detail.value !== null &&
      !isOffline.value &&
      detail.value.packageId === null,
  )
  const assignedIds = computed(() =>
    (detail.value?.schedules ?? []).map((item) => item.classroomId),
  )

  const sortedSchedules = computed<ActivityScheduleRow[]>(() =>
    [...(detail.value?.schedules ?? [])].sort((left, right) => {
      const grade = (name: string | null | undefined): number =>
        Number(/(\d+)/.exec(name ?? '')?.[1] ?? Number.MAX_SAFE_INTEGER)
      return (
        grade(left.classroomName) - grade(right.classroomName) ||
        (left.classroomName ?? '').localeCompare(
          right.classroomName ?? '',
          'id',
          { numeric: true },
        )
      )
    }),
  )

  async function toggleAutoStatus(next: boolean): Promise<void> {
    const current = detail.value
    if (current === null || autoStatusSaving.value) return
    autoStatusSaving.value = true
    autoStatusError.value = null
    try {
      await examActivityApi.setAutoStatus(current.id, next)
      detail.value = { ...current, autoStatus: next }
    } catch (err: unknown) {
      autoStatusError.value = readServiceError(
        err,
        'Status otomatis gagal diubah.',
      )
    } finally {
      autoStatusSaving.value = false
    }
  }

  async function load(): Promise<void> {
    if (!activityId.value) return
    loading.value = true
    error.value = null
    try {
      detail.value = await examActivityApi.get(activityId.value)
    } catch (err: unknown) {
      error.value = readServiceError(err, 'Gagal memuat detail kegiatan.')
    } finally {
      loading.value = false
    }
  }

  function onPolicySaved(nextPolicy: ExamPolicy): void {
    if (!detail.value) return
    detail.value = { ...detail.value, policy: nextPolicy }
    toast.success('Kebijakan kegiatan disimpan.')
  }

  watch(activityId, () => void load())
  onMounted(load)

  return {
    detail,
    loading,
    error,
    policyOpen,
    statusOpen,
    attachOpen,
    assignOpen,
    autoStatusError,
    autoStatusSaving,
    canManageAll,
    canManage,
    isOffline,
    canAttach,
    assignedIds,
    sortedSchedules,
    toggleAutoStatus,
    load,
    onPolicySaved,
  }
}
