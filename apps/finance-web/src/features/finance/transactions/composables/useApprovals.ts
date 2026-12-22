import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { accountsService } from '../../settings/services/accountsService'
import { fundsService } from '../../settings/services/fundsService'
import {
  extractFinanceError,
  extractFinanceErrorCode,
} from '../../shared/format'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import type {
  CashTransactionItem,
  DateRangeValue,
  ListCashTransactionsQuery,
} from '../../shared/types'
import { transactionsService } from '../services/transactionsService'
import type { TransactionSortState } from './useTransactions'

export function useApprovals() {
  const queryClient = useQueryClient()
  const { hasPermission } = useAuthSession()

  const canRead = computed(() => hasPermission('finance-transactions.read'))

  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const sort: Ref<TransactionSortState> = ref({
    id: 'transactionDate',
    desc: false,
  })
  const fundFilter = ref('ALL')
  const dateRange = ref<DateRangeValue>({ start: '', end: '' })
  const search = ref('')
  const selectedId = ref<string | null>(null)

  watch([fundFilter, dateRange, search, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<ListCashTransactionsQuery>(() => {
    const sortId = sort.value?.id
    const sortBy: ListCashTransactionsQuery['sortBy'] =
      sortId === 'documentNumber' ||
      sortId === 'amount' ||
      sortId === 'createdAt'
        ? sortId
        : 'transactionDate'
    const sortOrder: ListCashTransactionsQuery['sortOrder'] =
      sort.value === null ? 'asc' : sort.value.desc ? 'desc' : 'asc'

    return {
      page: page.value,
      limit: pageSize.value,
      sortBy,
      sortOrder,
      status: 'PENDING_APPROVAL',
      ...(fundFilter.value !== 'ALL' && { fundId: fundFilter.value }),
      ...(dateRange.value.start && { fromDate: dateRange.value.start }),
      ...(dateRange.value.end && { toDate: dateRange.value.end }),
      ...(search.value.trim() && { search: search.value.trim() }),
    }
  })

  const queueQuery = useQuery({
    queryKey: ['finance', 'transactions', 'approvals', queryParams],
    queryFn: () => transactionsService.list(queryParams.value),
    enabled: canRead,
  })

  const cashAccountsQuery = useQuery({
    queryKey: ['finance', 'cash-accounts'],
    queryFn: () => accountsService.listCashAccounts(),
  })

  const fundsQuery = useQuery({
    queryKey: ['finance', 'funds'],
    queryFn: () => fundsService.listFunds(),
  })

  const items = computed(() => queueQuery.data.value?.data ?? [])

  const selectedTransaction = computed(
    () => items.value.find((item) => item.id === selectedId.value) ?? null,
  )

  async function invalidateAll() {
    await invalidateFinanceLedgerQueries(queryClient, [
      ['finance', 'transactions'],
    ])
  }

  const approveMutation = useMutation({
    mutationFn: ({
      id,
      confirmOverBudget,
    }: {
      id: string
      confirmOverBudget?: boolean
    }) =>
      transactionsService.approve(id, {
        confirmOverBudget: Boolean(confirmOverBudget),
      }),
    onSuccess: async (approved) => {
      toast.success(`Pengeluaran ${approved.documentNumber} disetujui.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      if (
        extractFinanceErrorCode(error) === 'OVER_BUDGET_CONFIRMATION_REQUIRED'
      ) {
        return
      }
      toast.error(
        extractFinanceError(error, 'Gagal menyetujui pengajuan pengeluaran.'),
      )
    },
  })

  const rejectMutation = useMutation({
    mutationFn: ({
      id,
      rejectionReason,
    }: {
      id: string
      rejectionReason: string
    }) => transactionsService.reject(id, { rejectionReason }),
    onSuccess: async (rejected) => {
      toast.success(`Pengeluaran ${rejected.documentNumber} ditolak.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(
        extractFinanceError(error, 'Gagal menolak pengajuan pengeluaran.'),
      )
    },
  })

  async function downloadProof(tx: CashTransactionItem): Promise<void> {
    try {
      const blob = await transactionsService.downloadProof(tx.id)
      const fileName = tx.proofFile?.originalName ?? `${tx.documentNumber}.pdf`
      downloadBlob(blob, fileName)
    } catch (error: unknown) {
      toast.error(extractFinanceError(error, 'Gagal mengunduh berkas bukti.'))
    }
  }

  function resetFilters() {
    fundFilter.value = 'ALL'
    dateRange.value = { start: '', end: '' }
    search.value = ''
  }

  const activeFiltersCount = computed(() => {
    let count = 0
    if (fundFilter.value !== 'ALL') count += 1
    if (dateRange.value.start || dateRange.value.end) count += 1
    return count
  })

  return {
    canRead,
    page,
    pageSize,
    sort,
    fundFilter,
    dateRange,
    search,
    activeFiltersCount,
    resetFilters,
    items,
    totalItems: computed(() => queueQuery.data.value?.meta.total ?? 0),
    isPending: queueQuery.isPending,
    isError: queueQuery.isError,
    refetch: queueQuery.refetch,
    cashAccounts: computed(() => cashAccountsQuery.data.value ?? []),
    funds: computed(() => fundsQuery.data.value ?? []),
    selectedId,
    selectedTransaction,
    approveMutation,
    rejectMutation,
    downloadProof,
  }
}
