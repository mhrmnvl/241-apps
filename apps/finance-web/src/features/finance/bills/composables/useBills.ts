import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch, type Ref } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import type {
  BulkSppPayload,
  IssueBillPayload,
  ListBillsQuery,
  StudentBillItem,
} from '../../shared/types'
import { billsService } from '../services/billsService'
import { useBillsReferences } from './useBillsReferences'

export type BillSortState = { id: string; desc: boolean } | null

export function useBills() {
  const queryClient = useQueryClient()
  const { hasPermission } = useAuthSession()

  const canRead = computed(() => hasPermission('finance-bills.read'))
  const canCreate = computed(() => hasPermission('finance-bills.create'))
  const canCreatePayment = computed(() =>
    hasPermission('finance-payments.create'),
  )

  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const sort: Ref<BillSortState> = ref({
    id: 'issueDate',
    desc: true,
  })
  const fundFilter = ref('ALL')
  const academicYearFilter = ref('ALL')
  const gradeFilter = ref('ALL')
  const statusFilter = ref<'ALL' | StudentBillItem['status']>('ALL')
  const overdueOnlyFilter = ref<'ALL' | 'OVERDUE'>('ALL')
  const openingBalanceFilter = ref<'ALL' | 'OPENING' | 'REGULAR'>('ALL')
  const search = ref('')

  watch(
    [
      fundFilter,
      academicYearFilter,
      gradeFilter,
      statusFilter,
      overdueOnlyFilter,
      openingBalanceFilter,
      search,
      pageSize,
    ],
    () => {
      page.value = 1
    },
  )

  const queryParams = computed<ListBillsQuery>(() => {
    const sortId = sort.value?.id
    const sortBy: ListBillsQuery['sortBy'] =
      sortId === 'billNumber' ||
      sortId === 'dueDate' ||
      sortId === 'totalAmount' ||
      sortId === 'createdAt'
        ? sortId
        : 'issueDate'
    const sortOrder: ListBillsQuery['sortOrder'] =
      sort.value === null ? 'desc' : sort.value.desc ? 'desc' : 'asc'

    return {
      page: page.value,
      limit: pageSize.value,
      sortBy,
      sortOrder,
      ...(fundFilter.value !== 'ALL' && { fundId: fundFilter.value }),
      ...(academicYearFilter.value !== 'ALL' && {
        academicYearId: academicYearFilter.value,
      }),
      ...(statusFilter.value !== 'ALL' && { status: statusFilter.value }),
      ...(overdueOnlyFilter.value === 'OVERDUE' && { overdueOnly: true }),
      ...(openingBalanceFilter.value === 'OPENING' && {
        isOpeningBalance: true,
      }),
      ...(openingBalanceFilter.value === 'REGULAR' && {
        isOpeningBalance: false,
      }),
      ...(search.value.trim() && { search: search.value.trim() }),
    }
  })

  const billsQuery = useQuery({
    queryKey: ['finance', 'bills', queryParams],
    queryFn: () => billsService.list(queryParams.value),
    enabled: canRead,
  })

  const references = useBillsReferences()

  async function invalidateAll() {
    await invalidateFinanceLedgerQueries(queryClient, [['finance', 'bills']])
  }

  const issueMutation = useMutation({
    mutationFn: (payload: IssueBillPayload) => billsService.issue(payload),
    onSuccess: async (created) => {
      toast.success(`Tagihan ${created.billNumber} berhasil diterbitkan.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menerbitkan tagihan.'))
    },
  })

  const bulkSppMutation = useMutation({
    mutationFn: (payload: BulkSppPayload) => billsService.bulkSpp(payload),
    onSuccess: async (result) => {
      toast.success(
        `Generate SPP selesai: ${result.createdCount} dibuat, ${result.skippedCount} dilewati.`,
      )
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal membuat tagihan SPP massal.'),
      )
    },
  })

  function resetFilters() {
    fundFilter.value = 'ALL'
    academicYearFilter.value = 'ALL'
    gradeFilter.value = 'ALL'
    statusFilter.value = 'ALL'
    overdueOnlyFilter.value = 'ALL'
    openingBalanceFilter.value = 'ALL'
    search.value = ''
  }

  const activeFiltersCount = computed(() => {
    let count = 0
    if (fundFilter.value !== 'ALL') count += 1
    if (academicYearFilter.value !== 'ALL') count += 1
    if (gradeFilter.value !== 'ALL') count += 1
    if (statusFilter.value !== 'ALL') count += 1
    if (overdueOnlyFilter.value !== 'ALL') count += 1
    if (openingBalanceFilter.value !== 'ALL') count += 1
    return count
  })

  const visibleBills = computed(() => {
    const list = billsQuery.data.value?.data ?? []
    if (gradeFilter.value === 'ALL') return list
    return list.filter(
      (bill) =>
        references.studentGradeByUserId.value.get(bill.payerUserId)?.gradeId ===
        gradeFilter.value,
    )
  })

  return {
    canRead,
    canCreate,
    canCreatePayment,
    page,
    pageSize,
    sort,
    fundFilter,
    academicYearFilter,
    gradeFilter,
    statusFilter,
    overdueOnlyFilter,
    openingBalanceFilter,
    search,
    activeFiltersCount,
    resetFilters,
    bills: visibleBills,
    totalItems: computed(() =>
      gradeFilter.value === 'ALL'
        ? (billsQuery.data.value?.meta.total ?? 0)
        : visibleBills.value.length,
    ),
    isPending: billsQuery.isPending,
    isError: billsQuery.isError,
    refetch: billsQuery.refetch,
    ...references,
    issueMutation,
    bulkSppMutation,
  }
}
