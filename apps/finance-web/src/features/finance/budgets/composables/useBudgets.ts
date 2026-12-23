import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { computed, ref } from 'vue'
import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { fundsService } from '../../settings/services/fundsService'
import { referencesService } from '../../shared/services/referencesService'
import { isOperationalFund } from '../../shared/format'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import type {
  BudgetPlanStatus,
  CreateBudgetPlanPayload,
  UpdateBudgetPlanPayload,
} from '../../shared/types'
import { budgetsService } from '../services/budgetsService'

export function useBudgets() {
  const { hasPermission } = useAuthSession()
  const queryClient = useQueryClient()

  const canRead = computed(() => hasPermission('finance-budgets.read'))
  const canManage = computed(() => hasPermission('finance-budgets.manage'))
  const canApprove = computed(() => hasPermission('finance-budgets.approve'))

  const academicYearFilter = ref<string>('ALL')
  const statusFilter = ref<'ALL' | BudgetPlanStatus>('ALL')
  const search = ref('')

  const activeFiltersCount = computed(() => {
    let count = 0
    if (academicYearFilter.value !== 'ALL') count++
    if (statusFilter.value !== 'ALL') count++
    return count
  })

  function resetFilters() {
    academicYearFilter.value = 'ALL'
    statusFilter.value = 'ALL'
    search.value = ''
  }

  const plansQuery = useQuery({
    queryKey: computed(() => [
      'finance',
      'budgets',
      academicYearFilter.value,
      statusFilter.value,
    ]),
    queryFn: () =>
      budgetsService.list({
        academicYearId:
          academicYearFilter.value === 'ALL'
            ? undefined
            : academicYearFilter.value,
        status: statusFilter.value === 'ALL' ? undefined : statusFilter.value,
      }),
    enabled: canRead,
    placeholderData: keepPreviousData,
  })

  const academicYearsQuery = useQuery({
    queryKey: ['finance', 'references', 'academic-years'],
    queryFn: () => referencesService.listAcademicYears(),
    enabled: canRead,
  })

  const fundsQuery = useQuery({
    queryKey: ['finance', 'funds'],
    queryFn: () => fundsService.listFunds(),
    enabled: canRead,
  })

  const operationalFunds = computed(() =>
    (fundsQuery.data.value ?? []).filter(isOperationalFund),
  )

  const categoriesQuery = useQuery({
    queryKey: computed(() => [
      'finance',
      'categories',
      'by-funds',
      operationalFunds.value.map((fund) => fund.id).join(','),
    ]),
    queryFn: async () => {
      const lists = await Promise.all(
        operationalFunds.value.map((fund) =>
          fundsService.listCategories(fund.id),
        ),
      )
      return lists.flat()
    },
    enabled: computed(() => canRead.value && operationalFunds.value.length > 0),
  })

  const createMutation = useMutation({
    mutationFn: (payload: CreateBudgetPlanPayload) =>
      budgetsService.create(payload),
    onSuccess: async () => {
      toast.success('Draf RAPBM berhasil dibuat.')
      await invalidateFinanceLedgerQueries(queryClient, [
        ['finance', 'budgets'],
      ])
    },
    onError: (error) => {
      toast.error(readServiceError(error, 'Gagal membuat rencana anggaran.'))
    },
  })

  const updateMutation = useMutation({
    mutationFn: ({
      id,
      payload,
    }: {
      id: string
      payload: UpdateBudgetPlanPayload
    }) => budgetsService.update(id, payload),
    onSuccess: async () => {
      toast.success('Draf RAPBM berhasil diperbarui.')
      await invalidateFinanceLedgerQueries(queryClient, [
        ['finance', 'budgets'],
      ])
    },
    onError: (error) => {
      toast.error(
        readServiceError(error, 'Gagal memperbarui rencana anggaran.'),
      )
    },
  })

  const approveMutation = useMutation({
    mutationFn: (id: string) => budgetsService.approve(id),
    onSuccess: async () => {
      toast.success('RAPBM berhasil disetujui dan diaktifkan.')
      await invalidateFinanceLedgerQueries(queryClient, [
        ['finance', 'budgets'],
      ])
    },
    onError: (error) => {
      toast.error(readServiceError(error, 'Gagal menyetujui RAPBM.'))
    },
  })

  const reviseMutation = useMutation({
    mutationFn: (id: string) => budgetsService.revise(id),
    onSuccess: async () => {
      toast.success('Revisi Draf RAPBM berhasil dibuat.')
      await invalidateFinanceLedgerQueries(queryClient, [
        ['finance', 'budgets'],
      ])
    },
    onError: (error) => {
      toast.error(readServiceError(error, 'Gagal membuat revisi RAPBM.'))
    },
  })

  return {
    canRead,
    canManage,
    canApprove,
    academicYearFilter,
    statusFilter,
    search,
    activeFiltersCount,
    resetFilters,
    plans: computed(() => plansQuery.data.value ?? []),
    isPending: plansQuery.isPending,
    isError: plansQuery.isError,
    refetch: plansQuery.refetch,
    academicYears: computed(() => academicYearsQuery.data.value ?? []),
    funds: computed(() => fundsQuery.data.value ?? []),
    categories: computed(() => categoriesQuery.data.value ?? []),
    createMutation,
    updateMutation,
    approveMutation,
    reviseMutation,
  }
}
