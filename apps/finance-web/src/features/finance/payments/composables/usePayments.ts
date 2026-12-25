import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch, type Ref } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { accountsService } from '../../settings/services/accountsService'
import { PAYER_KINDS } from '../../shared/config'
import { referencesService } from '../../shared/services/referencesService'
import type {
  DateRangeValue,
  ListPaymentsQuery,
  StudentBillItem,
  StudentPaymentItem,
} from '../../shared/types'
import { paymentsService } from '../services/paymentsService'
import { usePaymentsMutations } from './usePaymentsMutations'
import { queryKeys } from '@/shared/queryKeys'

export type PaymentSortState = { id: string; desc: boolean } | null

export interface PayerDirectoryEntry {
  userId: string
  name: string
  code: string
  kind: StudentBillItem['payerKind']
  gradeId?: string | null
  gradeName?: string | null
}

export function usePayments() {
  const { can } = useRoleGuard()

  const canRead = computed(() => can('finance-payments.read'))
  const canCreate = computed(() => can('finance-payments.create'))
  const canVoid = computed(() => can('finance-payments.void'))
  const canReadBills = computed(() => can('finance-bills.read'))
  const canReadReferences = computed(() => can('finance-reports.read'))

  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const sort: Ref<PaymentSortState> = ref({ id: 'paymentDate', desc: true })
  const payerFilter = ref('ALL')
  const gradeFilter = ref('ALL')
  const cashAccountFilter = ref('ALL')
  const statusFilter = ref<'ALL' | StudentPaymentItem['status']>('ALL')
  const dateRange = ref<DateRangeValue>({ start: '', end: '' })
  const search = ref('')

  watch(
    [
      payerFilter,
      gradeFilter,
      cashAccountFilter,
      statusFilter,
      dateRange,
      search,
      pageSize,
    ],
    () => {
      page.value = 1
    },
  )

  const queryParams = computed<ListPaymentsQuery>(() => {
    const sortId = sort.value?.id
    const sortBy: ListPaymentsQuery['sortBy'] =
      sortId === 'receiptNumber' ||
      sortId === 'totalAmount' ||
      sortId === 'createdAt'
        ? sortId
        : 'paymentDate'
    const sortOrder: ListPaymentsQuery['sortOrder'] =
      sort.value === null ? 'desc' : sort.value.desc ? 'desc' : 'asc'

    return {
      page: page.value,
      limit: pageSize.value,
      sortBy,
      sortOrder,
      ...(payerFilter.value !== 'ALL' &&
        payerFilter.value !== '' && { payerUserId: payerFilter.value }),
      ...(cashAccountFilter.value !== 'ALL' && {
        cashAccountId: cashAccountFilter.value,
      }),
      ...(statusFilter.value !== 'ALL' && { status: statusFilter.value }),
      ...(gradeFilter.value !== 'ALL' && { gradeId: gradeFilter.value }),
      ...(search.value.trim() && { search: search.value.trim() }),
      ...(dateRange.value.start && { fromDate: dateRange.value.start }),
      ...(dateRange.value.end && { toDate: dateRange.value.end }),
    }
  })

  const paymentsQuery = useQuery({
    queryKey: queryKeys.payments(queryParams),
    queryFn: () => paymentsService.list(queryParams.value),
    enabled: canRead,
  })

  const cashAccountsQuery = useQuery({
    queryKey: queryKeys.cashAccounts,
    queryFn: () => accountsService.listCashAccounts(),
  })

  const gradesQuery = useQuery({
    queryKey: queryKeys.referencesGrades,
    queryFn: () => referencesService.listGrades(),
    enabled: canReadReferences,
  })

  const studentsQuery = useQuery({
    queryKey: queryKeys.referencesStudentsAll,
    queryFn: () => referencesService.searchStudents(),
    enabled: canReadReferences,
  })

  const applicantsQuery = useQuery({
    queryKey: queryKeys.referencesApplicantsAll,
    queryFn: () => referencesService.searchApplicants(),
    enabled: canReadReferences,
  })

  const payerDirectory = computed(() => {
    const map = new Map<string, PayerDirectoryEntry>()
    for (const student of studentsQuery.data.value ?? []) {
      map.set(student.userId, {
        userId: student.userId,
        name: student.fullName?.trim() || student.nis,
        code: student.nis,
        kind: PAYER_KINDS.STUDENT,
        gradeId: student.gradeId ?? null,
        gradeName: student.gradeName ?? null,
      })
    }
    for (const applicant of applicantsQuery.data.value ?? []) {
      if (map.has(applicant.userId)) continue
      map.set(applicant.userId, {
        userId: applicant.userId,
        name: applicant.fullName,
        code: applicant.registrationNumber,
        kind: PAYER_KINDS.APPLICANT,
      })
    }
    return map
  })

  function resetFilters() {
    payerFilter.value = 'ALL'
    gradeFilter.value = 'ALL'
    cashAccountFilter.value = 'ALL'
    statusFilter.value = 'ALL'
    dateRange.value = { start: '', end: '' }
    search.value = ''
  }

  const activeFiltersCount = computed(() => {
    let count = 0
    if (payerFilter.value !== 'ALL' && payerFilter.value !== '') count += 1
    if (gradeFilter.value !== 'ALL') count += 1
    if (cashAccountFilter.value !== 'ALL') count += 1
    if (statusFilter.value !== 'ALL') count += 1
    if (dateRange.value.start || dateRange.value.end) count += 1
    return count
  })

  const mutations = usePaymentsMutations()

  return {
    canRead,
    canCreate,
    canVoid,
    canReadBills,
    page,
    pageSize,
    sort,
    payerFilter,
    gradeFilter,
    cashAccountFilter,
    statusFilter,
    dateRange,
    search,
    activeFiltersCount,
    resetFilters,
    payments: computed(() => paymentsQuery.data.value?.data ?? []),
    totalItems: computed(() => paymentsQuery.data.value?.meta.total ?? 0),
    isPending: paymentsQuery.isPending,
    isError: paymentsQuery.isError,
    refetch: paymentsQuery.refetch,
    cashAccounts: computed(() => cashAccountsQuery.data.value ?? []),
    grades: computed(() => gradesQuery.data.value ?? []),
    students: computed(() => studentsQuery.data.value ?? []),
    applicants: computed(() => applicantsQuery.data.value ?? []),
    payerDirectory,
    ...mutations,
  }
}
