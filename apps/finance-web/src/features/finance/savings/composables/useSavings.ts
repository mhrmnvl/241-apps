import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch, type Ref } from 'vue'
import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { accountsService } from '../../settings/services/accountsService'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import { referencesService } from '../../shared/services/referencesService'
import type {
  DepositSavingsPayload,
  ListSavingsAccountsQuery,
  WithdrawSavingsPayload,
} from '../../shared/types'
import { savingsService } from '../services/savingsService'

export type SavingsAccountSortState = { id: string; desc: boolean } | null

export function useSavings() {
  const queryClient = useQueryClient()
  const { hasPermission } = useAuthSession()

  const canRead = computed(() => hasPermission('finance-savings.read'))
  const canTransact = computed(() => hasPermission('finance-savings.transact'))
  const canReadReferences = computed(() =>
    hasPermission('finance-reports.read'),
  )

  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const sort: Ref<SavingsAccountSortState> = ref({
    id: 'updatedAt',
    desc: true,
  })
  const activeStatusFilter = ref<'ALL' | 'ACTIVE' | 'INACTIVE'>('ALL')
  const search = ref('')

  watch([activeStatusFilter, search, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<ListSavingsAccountsQuery>(() => {
    const sortId = sort.value?.id
    const sortBy: ListSavingsAccountsQuery['sortBy'] =
      sortId === 'currentBalance' || sortId === 'createdAt'
        ? sortId
        : 'updatedAt'
    const sortOrder: ListSavingsAccountsQuery['sortOrder'] =
      sort.value === null ? 'desc' : sort.value.desc ? 'desc' : 'asc'

    return {
      page: page.value,
      limit: pageSize.value,
      sortBy,
      sortOrder,
      ...(activeStatusFilter.value === 'ACTIVE' && { isActive: true }),
      ...(activeStatusFilter.value === 'INACTIVE' && { isActive: false }),
      ...(search.value.trim() && { search: search.value.trim() }),
    }
  })

  const accountsQuery = useQuery({
    queryKey: ['finance', 'savings', 'accounts', queryParams],
    queryFn: () => savingsService.listAccounts(queryParams.value),
    enabled: canRead,
    placeholderData: keepPreviousData,
  })

  const cashAccountsQuery = useQuery({
    queryKey: ['finance', 'cash-accounts'],
    queryFn: () => accountsService.listCashAccounts(),
  })

  const studentsQuery = useQuery({
    queryKey: ['finance', 'references', 'students', 'all'],
    queryFn: () => referencesService.searchStudents({ limit: 1000 }),
    enabled: canReadReferences,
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

  function resetFilters() {
    activeStatusFilter.value = 'ALL'
    search.value = ''
  }

  const activeFiltersCount = computed(() =>
    activeStatusFilter.value !== 'ALL' ? 1 : 0,
  )

  return {
    canRead,
    canTransact,
    page,
    pageSize,
    sort,
    activeStatusFilter,
    search,
    activeFiltersCount,
    resetFilters,
    accounts: computed(() => accountsQuery.data.value?.data ?? []),
    totalItems: computed(() => accountsQuery.data.value?.meta.total ?? 0),
    totalSavingsLiability: computed(
      () => accountsQuery.data.value?.meta.totalSavingsLiability ?? 0,
    ),
    isPending: accountsQuery.isPending,
    isError: accountsQuery.isError,
    refetch: accountsQuery.refetch,
    cashAccounts: computed(() => cashAccountsQuery.data.value ?? []),
    students: computed(() => studentsQuery.data.value ?? []),
    depositMutation,
    withdrawMutation,
  }
}
