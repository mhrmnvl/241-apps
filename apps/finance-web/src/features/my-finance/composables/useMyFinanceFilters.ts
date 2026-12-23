import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch, type Ref } from 'vue'
import type {
  DateRangeValue,
  ListMeTransferConfirmationsQuery,
  MeBillsQuery,
  MePaymentsQuery,
  MeSavingsQuery,
  StudentBillItem,
  StudentPaymentItem,
  StudentSavingsTransactionItem,
  TransferConfirmationStatus,
} from '@/features/finance/shared/types'

export type MyFinanceTab = 'bills' | 'payments' | 'transfers' | 'savings'
export type MySortState = { id: string; desc: boolean } | null

export function useMyFinanceFilters() {
  const billsPage = ref(1)
  const billsPageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const billsSort: Ref<MySortState> = ref({ id: 'issueDate', desc: true })
  const billStatusFilter = ref<'ALL' | StudentBillItem['status']>('ALL')
  const billScheduleFilter = ref<'ALL' | 'OVERDUE'>('ALL')

  watch([billStatusFilter, billScheduleFilter, billsPageSize], () => {
    billsPage.value = 1
  })

  const billsQueryParams = computed<MeBillsQuery>(() => {
    const sortId = billsSort.value?.id
    const sortBy: MeBillsQuery['sortBy'] =
      sortId === 'billNumber' ||
      sortId === 'dueDate' ||
      sortId === 'totalAmount' ||
      sortId === 'createdAt'
        ? sortId
        : 'issueDate'
    const sortOrder: MeBillsQuery['sortOrder'] =
      billsSort.value === null ? 'desc' : billsSort.value.desc ? 'desc' : 'asc'

    return {
      page: billsPage.value,
      limit: billsPageSize.value,
      sortBy,
      sortOrder,
      ...(billStatusFilter.value !== 'ALL' && {
        status: billStatusFilter.value,
      }),
      ...(billScheduleFilter.value === 'OVERDUE' && { overdueOnly: true }),
    }
  })

  const paymentsPage = ref(1)
  const paymentsPageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const paymentsSort: Ref<MySortState> = ref({ id: 'paymentDate', desc: true })
  const paymentStatusFilter = ref<'ALL' | StudentPaymentItem['status']>('ALL')
  const paymentDateRange = ref<DateRangeValue>({ start: '', end: '' })

  watch([paymentStatusFilter, paymentDateRange, paymentsPageSize], () => {
    paymentsPage.value = 1
  })

  const paymentsQueryParams = computed<MePaymentsQuery>(() => {
    const sortId = paymentsSort.value?.id
    const sortBy: MePaymentsQuery['sortBy'] =
      sortId === 'receiptNumber' ||
      sortId === 'totalAmount' ||
      sortId === 'createdAt'
        ? sortId
        : 'paymentDate'
    const sortOrder: MePaymentsQuery['sortOrder'] =
      paymentsSort.value === null
        ? 'desc'
        : paymentsSort.value.desc
          ? 'desc'
          : 'asc'

    return {
      page: paymentsPage.value,
      limit: paymentsPageSize.value,
      sortBy,
      sortOrder,
      ...(paymentStatusFilter.value !== 'ALL' && {
        status: paymentStatusFilter.value,
      }),
      ...(paymentDateRange.value.start && {
        fromDate: paymentDateRange.value.start,
      }),
      ...(paymentDateRange.value.end && { toDate: paymentDateRange.value.end }),
    }
  })

  const savingsPage = ref(1)
  const savingsPageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const savingsSort: Ref<MySortState> = ref({
    id: 'transactionDate',
    desc: true,
  })
  const savingsTypeFilter = ref<'ALL' | StudentSavingsTransactionItem['type']>(
    'ALL',
  )
  const savingsStatusFilter = ref<
    'ALL' | StudentSavingsTransactionItem['status']
  >('ALL')
  const savingsDateRange = ref<DateRangeValue>({ start: '', end: '' })

  watch(
    [savingsTypeFilter, savingsStatusFilter, savingsDateRange, savingsPageSize],
    () => {
      savingsPage.value = 1
    },
  )

  const savingsQueryParams = computed<MeSavingsQuery>(() => {
    const sortId = savingsSort.value?.id
    const sortBy: MeSavingsQuery['sortBy'] =
      sortId === 'slipNumber' || sortId === 'amount' || sortId === 'createdAt'
        ? sortId
        : 'transactionDate'
    const sortOrder: MeSavingsQuery['sortOrder'] =
      savingsSort.value === null
        ? 'desc'
        : savingsSort.value.desc
          ? 'desc'
          : 'asc'

    return {
      page: savingsPage.value,
      limit: savingsPageSize.value,
      sortBy,
      sortOrder,
      ...(savingsTypeFilter.value !== 'ALL' && {
        type: savingsTypeFilter.value,
      }),
      ...(savingsStatusFilter.value !== 'ALL' && {
        status: savingsStatusFilter.value,
      }),
      ...(savingsDateRange.value.start && {
        fromDate: savingsDateRange.value.start,
      }),
      ...(savingsDateRange.value.end && { toDate: savingsDateRange.value.end }),
    }
  })

  const transferPage = ref(1)
  const transferPageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const transferStatusFilter = ref<'ALL' | TransferConfirmationStatus>('ALL')

  watch([transferStatusFilter, transferPageSize], () => {
    transferPage.value = 1
  })

  const transferQueryParams = computed<ListMeTransferConfirmationsQuery>(
    () => ({
      page: transferPage.value,
      limit: transferPageSize.value,
      ...(transferStatusFilter.value !== 'ALL' && {
        status: transferStatusFilter.value,
      }),
    }),
  )

  function resetBillFilters() {
    billStatusFilter.value = 'ALL'
    billScheduleFilter.value = 'ALL'
  }

  function resetPaymentFilters() {
    paymentStatusFilter.value = 'ALL'
    paymentDateRange.value = { start: '', end: '' }
  }

  function resetSavingsFilters() {
    savingsTypeFilter.value = 'ALL'
    savingsStatusFilter.value = 'ALL'
    savingsDateRange.value = { start: '', end: '' }
  }

  const activeBillFiltersCount = computed(() => {
    let count = 0
    if (billStatusFilter.value !== 'ALL') count += 1
    if (billScheduleFilter.value !== 'ALL') count += 1
    return count
  })

  const activePaymentFiltersCount = computed(() => {
    let count = 0
    if (paymentStatusFilter.value !== 'ALL') count += 1
    if (paymentDateRange.value.start || paymentDateRange.value.end) count += 1
    return count
  })

  const activeSavingsFiltersCount = computed(() => {
    let count = 0
    if (savingsTypeFilter.value !== 'ALL') count += 1
    if (savingsStatusFilter.value !== 'ALL') count += 1
    if (savingsDateRange.value.start || savingsDateRange.value.end) count += 1
    return count
  })

  return {
    billsPage,
    billsPageSize,
    billsSort,
    billStatusFilter,
    billScheduleFilter,
    billsQueryParams,
    activeBillFiltersCount,
    resetBillFilters,
    paymentsPage,
    paymentsPageSize,
    paymentsSort,
    paymentStatusFilter,
    paymentDateRange,
    paymentsQueryParams,
    activePaymentFiltersCount,
    resetPaymentFilters,
    savingsPage,
    savingsPageSize,
    savingsSort,
    savingsTypeFilter,
    savingsStatusFilter,
    savingsDateRange,
    savingsQueryParams,
    activeSavingsFiltersCount,
    resetSavingsFilters,
    transferPage,
    transferPageSize,
    transferStatusFilter,
    transferQueryParams,
  }
}
