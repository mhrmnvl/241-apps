import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { formatDate } from '@mts241alikhlash/web-shared/utils/format'
import { computed, watch } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import {
  queryBoolean,
  queryEnum,
  queryInt,
  queryPageSize,
  querySort,
  queryString,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { toast } from 'vue-sonner'
import { circulationService } from '../services/circulationService'
import type {
  BorrowerType,
  ListLoansQuery,
  LoanSortBy,
  LoanStatus,
  MarkLostInput,
  ReturnLoanInput,
} from '../types'

const SORT_MAP: Record<string, LoanSortBy> = {
  borrowedAt: 'BORROWED_AT',
  dueDate: 'DUE_DATE',
  status: 'STATUS',
}

const LOAN_STATUS_FILTER: readonly (LoanStatus | 'ALL')[] = [
  'ALL',
  'ACTIVE',
  'RETURNED',
  'LOST',
]

const BORROWER_TYPE_FILTER: readonly (BorrowerType | 'ALL')[] = [
  'ALL',
  'STUDENT',
  'EMPLOYEE',
]

export function useLoans() {
  const queryClient = useQueryClient()
  const page = useQueryState('page', queryInt(1))
  const pageSize = useQueryState('limit', queryPageSize())
  const search = useQueryState('search', queryString(''))
  const status = useQueryState(
    'status',
    queryEnum(LOAN_STATUS_FILTER, 'ACTIVE'),
  )
  const borrowerType = useQueryState(
    'borrowerType',
    queryEnum(BORROWER_TYPE_FILTER, 'ALL'),
  )
  const overdueOnly = useQueryState('overdue', queryBoolean(false))
  const sort = useQueryState(
    'sort',
    querySort({ id: 'borrowedAt', desc: true }),
  )

  watch([search, status, borrowerType, overdueOnly, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<ListLoansQuery>(() => ({
    page: page.value,
    limit: pageSize.value,
    search: search.value.trim() || undefined,
    status: status.value === 'ALL' ? undefined : status.value,
    borrowerType: borrowerType.value === 'ALL' ? undefined : borrowerType.value,
    overdueOnly: overdueOnly.value ? true : undefined,
    sortBy: sort.value ? SORT_MAP[sort.value.id] : undefined,
    sortOrder: sort.value ? (sort.value.desc ? 'desc' : 'asc') : undefined,
  }))

  const query = useQuery({
    queryKey: ['library', 'loans', queryParams],
    queryFn: () => circulationService.listLoans(queryParams.value),
  })

  async function invalidateAll() {
    await Promise.all([
      queryClient.invalidateQueries({ queryKey: ['library', 'loans'] }),
      queryClient.invalidateQueries({ queryKey: ['library', 'fines'] }),
      queryClient.invalidateQueries({ queryKey: ['library', 'titles'] }),
      queryClient.invalidateQueries({ queryKey: ['library', 'title'] }),
      queryClient.invalidateQueries({ queryKey: ['library', 'title-copies'] }),
      queryClient.invalidateQueries({
        queryKey: ['library', 'classroom-clearance'],
      }),
      queryClient.invalidateQueries({ queryKey: ['library', 'my-loans'] }),
      queryClient.invalidateQueries({ queryKey: ['library', 'my-fines'] }),
      queryClient.invalidateQueries({ queryKey: ['library', 'dashboard'] }),
    ])
  }

  const returnMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: ReturnLoanInput }) =>
      circulationService.returnLoan(id, data),
    onSuccess: async (settled) => {
      toast.success(`Buku "${settled.loan.title}" berhasil dikembalikan.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memproses pengembalian.'))
    },
  })

  const renewMutation = useMutation({
    mutationFn: (id: string) => circulationService.renewLoan(id),
    onSuccess: async (loan) => {
      toast.success(
        `Pinjaman "${loan.title}" diperpanjang hingga ${formatDate(loan.dueDate)}.`,
      )
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal memperpanjang pinjaman.'))
    },
  })

  const markLostMutation = useMutation({
    mutationFn: ({ id, data }: { id: string; data: MarkLostInput }) =>
      circulationService.markLost(id, data),
    onSuccess: async (settled) => {
      toast.success(`Pinjaman "${settled.loan.title}" ditandai hilang.`)
      await invalidateAll()
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal menandai buku hilang.'))
    },
  })

  return {
    page,
    pageSize,
    search,
    status,
    borrowerType,
    overdueOnly,
    sort,
    loans: computed(() => query.data.value?.data ?? []),
    totalItems: computed(() => query.data.value?.meta.total ?? 0),
    isPending: query.isPending,
    isError: query.isError,
    refetch: query.refetch,
    returnMutation,
    renewMutation,
    markLostMutation,
  }
}
