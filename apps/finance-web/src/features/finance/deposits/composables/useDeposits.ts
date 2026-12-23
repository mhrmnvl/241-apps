import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import type {
  CashierDepositSourceType,
  CashierDepositStatus,
  CreateCashierDepositPayload,
  DateRangeValue,
  ListCashierDepositsQuery,
  ListUnremittedPaymentsQuery,
  UpdateCashierDepositPayload,
} from '../../shared/types'
import { depositsService } from '../services/depositsService'

export function useDeposits() {
  const { hasPermission } = useAuthSession()
  const queryClient = useQueryClient()

  const canRead = computed(() => hasPermission('finance-payments.read'))
  const canCreate = computed(() => hasPermission('finance-payments.create'))
  const canApprove = computed(() =>
    hasPermission('finance-transactions.approve'),
  )

  const unremittedSourceFilter = ref<'ALL' | CashierDepositSourceType>('ALL')
  const unremittedDateRange = ref<DateRangeValue>({ start: '', end: '' })
  const unremittedSearch = ref('')
  const depositsPage = ref(1)
  const depositsStatusFilter = ref<'ALL' | CashierDepositStatus>('ALL')
  const depositsSearch = ref('')

  watch([depositsStatusFilter, depositsSearch], () => {
    depositsPage.value = 1
  })

  const unremittedParams = computed<ListUnremittedPaymentsQuery>(() => ({
    ...(unremittedSourceFilter.value !== 'ALL' && {
      sourceType: unremittedSourceFilter.value,
    }),
    ...(unremittedDateRange.value.start && {
      fromDate: unremittedDateRange.value.start,
    }),
    ...(unremittedDateRange.value.end && {
      toDate: unremittedDateRange.value.end,
    }),
    ...(unremittedSearch.value.trim() && {
      search: unremittedSearch.value.trim(),
    }),
  }))

  const depositsParams = computed<ListCashierDepositsQuery>(() => ({
    page: depositsPage.value,
    limit: PAGINATION.DEFAULT_PAGE_SIZE,
    ...(depositsStatusFilter.value !== 'ALL' && {
      status: depositsStatusFilter.value,
    }),
    ...(depositsSearch.value.trim() && {
      search: depositsSearch.value.trim(),
    }),
  }))

  const unremittedQuery = useQuery({
    queryKey: ['finance', 'deposits', 'unremitted', unremittedParams],
    queryFn: () => depositsService.listUnremitted(unremittedParams.value),
    enabled: canRead,
  })

  const depositsQuery = useQuery({
    queryKey: ['finance', 'deposits', 'list', depositsParams],
    queryFn: () => depositsService.list(depositsParams.value),
    enabled: canRead,
    placeholderData: keepPreviousData,
  })

  function invalidateAll() {
    void queryClient.invalidateQueries({ queryKey: ['finance', 'deposits'] })
  }

  const createMutation = useMutation({
    mutationFn: (body: CreateCashierDepositPayload) =>
      depositsService.create(body),
    onSuccess: (created) => {
      toast.success(`Konsep setoran ${created.depositNumber} berhasil dibuat.`)
      invalidateAll()
    },
  })

  const updateMutation = useMutation({
    mutationFn: (payload: { id: string; body: UpdateCashierDepositPayload }) =>
      depositsService.update(payload.id, payload.body),
    onSuccess: (updated) => {
      toast.success(`Konsep setoran ${updated.depositNumber} diperbarui.`)
      invalidateAll()
    },
  })

  const submitMutation = useMutation({
    mutationFn: (id: string) => depositsService.submit(id),
    onSuccess: (submitted) => {
      toast.success(`Setoran ${submitted.depositNumber} diajukan ke bendahara.`)
      invalidateAll()
    },
  })

  const receiveMutation = useMutation({
    mutationFn: (id: string) => depositsService.receive(id),
    onSuccess: (received) => {
      toast.success(`Setoran ${received.depositNumber} dikonfirmasi diterima.`)
      invalidateAll()
    },
  })

  const rejectMutation = useMutation({
    mutationFn: (payload: { id: string; rejectionReason: string }) =>
      depositsService.reject(payload.id, {
        rejectionReason: payload.rejectionReason,
      }),
    onSuccess: (rejected) => {
      toast.success(`Setoran ${rejected.depositNumber} ditolak.`)
      invalidateAll()
    },
  })

  return {
    canRead,
    canCreate,
    canApprove,
    unremittedSourceFilter,
    unremittedDateRange,
    unremittedSearch,
    unremitted: computed(() => unremittedQuery.data.value ?? []),
    unremittedLoading: unremittedQuery.isPending,
    unremittedError: unremittedQuery.isError,
    refetchUnremitted: unremittedQuery.refetch,
    depositsPage,
    depositsStatusFilter,
    depositsSearch,
    deposits: computed(() => depositsQuery.data.value?.data ?? []),
    depositsMeta: computed(() => depositsQuery.data.value?.meta ?? null),
    depositsLoading: depositsQuery.isPending,
    depositsError: depositsQuery.isError,
    refetchDeposits: depositsQuery.refetch,
    createMutation,
    updateMutation,
    submitMutation,
    receiveMutation,
    rejectMutation,
  }
}
