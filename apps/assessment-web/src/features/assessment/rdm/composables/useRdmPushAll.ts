import { computed, ref, watch } from 'vue'
import { useMutation, useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { useSemestersQuery } from '@/features/lookup/semester'
import { rdmApi } from '../api/rdmApi'
import { rdmKeys } from '../queryKeys'
import { rdmErrorMessage } from '../utils/rdmDownload'

const POLL_MS = 3000

export function useRdmPushAll() {
  const { can } = useRoleGuard()
  const canReadSemesters = computed(() => can('semesters.read'))

  const semesterId = ref('')
  const resend = ref(false)
  const activeBatchId = ref<string | null>(null)
  const batchStartedAt = ref(0)
  const actionError = ref('')

  const semestersQuery = useSemestersQuery({ enabled: canReadSemesters })
  const semesters = computed(() => semestersQuery.data.value ?? [])

  watch(
    semesters,
    (list) => {
      if (list.length === 0 || semesterId.value) return
      const active = list.find((s) => s.isActive) ?? list[0]
      if (active) semesterId.value = active.id
    },
    { immediate: true },
  )

  const running = computed(() => activeBatchId.value !== null)

  const statusQuery = useQuery({
    queryKey: computed(() => rdmKeys.pushStatus(semesterId.value)),
    queryFn: () => rdmApi.pushStatus(semesterId.value),
    enabled: computed(
      () => canReadSemesters.value && semesterId.value.length > 0,
    ),
    refetchInterval: computed(() =>
      activeBatchId.value !== null ? POLL_MS : false,
    ),
    refetchIntervalInBackground: true,
  })

  const rows = computed(() => statusQuery.data.value ?? [])

  watch(
    () => [statusQuery.dataUpdatedAt.value, statusQuery.data.value] as const,
    ([updatedAt, data]) => {
      if (!activeBatchId.value || !data || updatedAt <= batchStartedAt.value) {
        return
      }
      const pending = data.some(
        (row) => row.lastPush?.batchId !== activeBatchId.value,
      )
      if (!pending) {
        activeBatchId.value = null
      }
    },
  )

  const pushAllMutation = useMutation({
    mutationFn: () => rdmApi.pushAll(semesterId.value, resend.value),
    onSuccess: (res) => {
      actionError.value = ''
      batchStartedAt.value = statusQuery.dataUpdatedAt.value
      activeBatchId.value = res.batchId
    },
    onError: (err) => {
      actionError.value = rdmErrorMessage(err, 'Gagal memulai kirim ke RDM.')
    },
  })

  const error = computed(() => {
    if (actionError.value) return actionError.value
    if (statusQuery.error.value) {
      return rdmErrorMessage(
        statusQuery.error.value,
        'Gagal memuat status kirim ke RDM.',
      )
    }
    return ''
  })

  const loading = computed(
    () =>
      canReadSemesters.value &&
      (semestersQuery.isPending.value ||
        (semesterId.value.length > 0 && statusQuery.isPending.value)),
  )

  return {
    canReadSemesters,
    semesterId,
    rows,
    loading,
    error,
    resend,
    running,
    pushAll: async () => {
      if (!semesterId.value || running.value) return
      actionError.value = ''
      try {
        await pushAllMutation.mutateAsync()
      } catch {
        return
      }
    },
  }
}
