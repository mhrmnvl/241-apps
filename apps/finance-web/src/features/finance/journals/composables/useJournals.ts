import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { accountsService } from '../../settings/services/accountsService'
import { fundsService } from '../../settings/services/fundsService'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import type {
  DateRangeValue,
  JournalEntryItem,
  ListJournalsQuery,
  PostManualJournalPayload,
} from '../../shared/types'
import { journalsService } from '../services/journalsService'

export type JournalSortState = { id: string; desc: boolean } | null

export function useJournals() {
  const queryClient = useQueryClient()
  const { hasPermission } = useAuthSession()

  const canManageJournals = computed(() =>
    hasPermission('finance-journals.manage'),
  )

  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const sort: Ref<JournalSortState> = ref({ id: 'entryDate', desc: true })
  const sourceTypeFilter = ref<'ALL' | JournalEntryItem['sourceType']>('ALL')
  const statusFilter = ref<'ALL' | JournalEntryItem['status']>('ALL')
  const fundFilter = ref('ALL')
  const accountFilter = ref('ALL')
  const dateRange = ref<DateRangeValue>({ start: '', end: '' })

  watch(
    [
      sourceTypeFilter,
      statusFilter,
      fundFilter,
      accountFilter,
      dateRange,
      pageSize,
    ],
    () => {
      page.value = 1
    },
  )

  const queryParams = computed<ListJournalsQuery>(() => {
    const sortId = sort.value?.id
    const sortBy: ListJournalsQuery['sortBy'] =
      sortId === 'entryNumber' || sortId === 'createdAt' ? sortId : 'entryDate'
    const sortOrder: ListJournalsQuery['sortOrder'] =
      sort.value === null ? 'desc' : sort.value.desc ? 'desc' : 'asc'

    return {
      page: page.value,
      limit: pageSize.value,
      sortBy,
      sortOrder,
      ...(sourceTypeFilter.value !== 'ALL' && {
        sourceType: sourceTypeFilter.value,
      }),
      ...(statusFilter.value !== 'ALL' && { status: statusFilter.value }),
      ...(fundFilter.value !== 'ALL' && { fundId: fundFilter.value }),
      ...(accountFilter.value !== 'ALL' && { accountId: accountFilter.value }),
      ...(dateRange.value.start && { fromDate: dateRange.value.start }),
      ...(dateRange.value.end && { toDate: dateRange.value.end }),
    }
  })

  const journalsQuery = useQuery({
    queryKey: ['finance', 'journals', queryParams],
    queryFn: () => journalsService.list(queryParams.value),
  })

  const accountsQuery = useQuery({
    queryKey: ['finance', 'accounts'],
    queryFn: () => accountsService.listAccounts(),
  })

  const cashAccountsQuery = useQuery({
    queryKey: ['finance', 'cash-accounts'],
    queryFn: () => accountsService.listCashAccounts(),
  })

  const fundsQuery = useQuery({
    queryKey: ['finance', 'funds'],
    queryFn: () => fundsService.listFunds(),
  })

  async function invalidateAll() {
    await invalidateFinanceLedgerQueries(queryClient, [])
  }

  const postManualMutation = useMutation({
    mutationFn: (payload: PostManualJournalPayload) =>
      journalsService.postManual(payload),
    onSuccess: async (created) => {
      toast.success(`Jurnal manual ${created.entryNumber} diposting.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memposting jurnal manual.'))
    },
  })

  const reverseMutation = useMutation({
    mutationFn: ({
      id,
      reason,
      reversalDate,
    }: {
      id: string
      reason: string
      reversalDate?: string
    }) => journalsService.reverse(id, { reason, reversalDate }),
    onSuccess: async (reversal) => {
      toast.success(`Jurnal pembalik ${reversal.entryNumber} diposting.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal membalik jurnal.'))
    },
  })

  function resetFilters() {
    sourceTypeFilter.value = 'ALL'
    statusFilter.value = 'ALL'
    fundFilter.value = 'ALL'
    accountFilter.value = 'ALL'
    dateRange.value = { start: '', end: '' }
  }

  const activeFiltersCount = computed(() => {
    let count = 0
    if (sourceTypeFilter.value !== 'ALL') count += 1
    if (statusFilter.value !== 'ALL') count += 1
    if (fundFilter.value !== 'ALL') count += 1
    if (accountFilter.value !== 'ALL') count += 1
    if (dateRange.value.start || dateRange.value.end) count += 1
    return count
  })

  return {
    canManageJournals,
    page,
    pageSize,
    sort,
    sourceTypeFilter,
    statusFilter,
    fundFilter,
    accountFilter,
    dateRange,
    activeFiltersCount,
    resetFilters,
    journals: computed(() => journalsQuery.data.value?.data ?? []),
    totalItems: computed(() => journalsQuery.data.value?.meta.total ?? 0),
    isPending: journalsQuery.isPending,
    isError: journalsQuery.isError,
    refetch: journalsQuery.refetch,
    accounts: computed(() => accountsQuery.data.value ?? []),
    cashAccounts: computed(() => cashAccountsQuery.data.value ?? []),
    funds: computed(() => fundsQuery.data.value ?? []),
    postManualMutation,
    reverseMutation,
  }
}
