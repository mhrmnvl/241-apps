import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { accountsService } from '../../settings/services/accountsService'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import type {
  DateRangeValue,
  DepositSavingsPayload,
  ListSavingsTransactionsQuery,
  StudentSavingsTransactionItem,
  StudentSavingsTransactionsMeta,
  VoidSavingsTransactionPayload,
  WithdrawSavingsPayload,
} from '../../shared/types'
import { savingsService } from '../services/savingsService'

export type SavingsLedgerSortState = { id: string; desc: boolean } | null

export function useStudentSavingsDetail(userId: Ref<string>) {
  const queryClient = useQueryClient()
  const { hasPermission } = useAuthSession()

  const canRead = computed(() => hasPermission('finance-savings.read'))
  const canTransact = computed(() => hasPermission('finance-savings.transact'))
  const canVoid = computed(() => hasPermission('finance-savings.void'))

  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const sort: Ref<SavingsLedgerSortState> = ref({
    id: 'transactionDate',
    desc: true,
  })
  const typeFilter = ref<'ALL' | StudentSavingsTransactionItem['type']>('ALL')
  const statusFilter = ref<'ALL' | StudentSavingsTransactionItem['status']>(
    'ALL',
  )
  const dateRange = ref<DateRangeValue>({ start: '', end: '' })

  watch([userId, typeFilter, statusFilter, dateRange, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<ListSavingsTransactionsQuery>(() => {
    const sortId = sort.value?.id
    const sortBy: ListSavingsTransactionsQuery['sortBy'] =
      sortId === 'slipNumber' || sortId === 'amount' || sortId === 'createdAt'
        ? sortId
        : 'transactionDate'
    const sortOrder: ListSavingsTransactionsQuery['sortOrder'] =
      sort.value === null ? 'desc' : sort.value.desc ? 'desc' : 'asc'

    return {
      page: page.value,
      limit: pageSize.value,
      sortBy,
      sortOrder,
      ...(typeFilter.value !== 'ALL' && { type: typeFilter.value }),
      ...(statusFilter.value !== 'ALL' && { status: statusFilter.value }),
      ...(dateRange.value.start && { fromDate: dateRange.value.start }),
      ...(dateRange.value.end && { toDate: dateRange.value.end }),
    }
  })

  const transactionsQuery = useQuery({
    queryKey: ['finance', 'savings', 'transactions', userId, queryParams],
    queryFn: () =>
      savingsService.listTransactions(userId.value, queryParams.value),
    enabled: computed(() => canRead.value && Boolean(userId.value)),
    placeholderData: (previousData) =>
      previousData?.meta.userId === userId.value ? previousData : undefined,
  })

  const lastAccountMeta = ref<StudentSavingsTransactionsMeta | null>(null)

  watch(userId, () => {
    lastAccountMeta.value = null
  })

  watch(
    () => transactionsQuery.data.value?.meta,
    (meta) => {
      if (meta?.userId === userId.value) {
        lastAccountMeta.value = meta
      }
    },
    { immediate: true },
  )

  const accountMeta = computed(() => {
    const live = transactionsQuery.data.value?.meta
    if (live?.userId === userId.value) return live
    return lastAccountMeta.value
  })

  const cashAccountsQuery = useQuery({
    queryKey: ['finance', 'cash-accounts'],
    queryFn: () => accountsService.listCashAccounts(),
  })

  async function invalidateAll() {
    await invalidateFinanceLedgerQueries(queryClient, [['finance', 'savings']])
  }

  const depositMutation = useMutation({
    mutationFn: (payload: DepositSavingsPayload) =>
      savingsService.deposit(payload),
    onSuccess: async (created) => {
      toast.success(`Setoran ${created.slipNumber} berhasil dicatat.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal mencatat setoran tabungan.'),
      )
    },
  })

  const withdrawMutation = useMutation({
    mutationFn: (payload: WithdrawSavingsPayload) =>
      savingsService.withdraw(payload),
    onSuccess: async (created) => {
      toast.success(`Penarikan ${created.slipNumber} berhasil dicatat.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal mencatat penarikan tabungan.'),
      )
    },
  })

  const voidMutation = useMutation({
    mutationFn: ({
      id,
      payload,
    }: {
      id: string
      payload: VoidSavingsTransactionPayload
    }) => savingsService.voidTransaction(id, payload),
    onSuccess: async (updated) => {
      toast.success(`Mutasi ${updated.slipNumber} telah dibatalkan.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal membatalkan mutasi tabungan.'),
      )
    },
  })

  function resetFilters() {
    typeFilter.value = 'ALL'
    statusFilter.value = 'ALL'
    dateRange.value = { start: '', end: '' }
  }

  const activeFiltersCount = computed(() => {
    let count = 0
    if (typeFilter.value !== 'ALL') count += 1
    if (statusFilter.value !== 'ALL') count += 1
    if (dateRange.value.start || dateRange.value.end) count += 1
    return count
  })

  return {
    canRead,
    canTransact,
    canVoid,
    page,
    pageSize,
    sort,
    typeFilter,
    statusFilter,
    dateRange,
    activeFiltersCount,
    resetFilters,
    accountMeta,
    transactions: computed(() => transactionsQuery.data.value?.data ?? []),
    totalItems: computed(() => transactionsQuery.data.value?.meta.total ?? 0),
    isPending: computed(
      () => transactionsQuery.isPending.value && !accountMeta.value,
    ),
    isFetching: transactionsQuery.isFetching,
    isError: transactionsQuery.isError,
    refetch: transactionsQuery.refetch,
    cashAccounts: computed(() => cashAccountsQuery.data.value ?? []),
    depositMutation,
    withdrawMutation,
    voidMutation,
  }
}
