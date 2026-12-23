import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { downloadBlob } from '@mts241alikhlash/web-shared/utils/download'
import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { fundsService } from '../../settings/services/fundsService'
import { isOperationalFund } from '../../shared/format'
import { invalidateFinanceLedgerQueries } from '../../shared/invalidate'
import { referencesService } from '../../shared/services/referencesService'
import type { UpdateBudgetPlanPayload } from '../../shared/types'
import { budgetsService } from '../services/budgetsService'

export function useBudgetDetail(budgetId: () => string) {
  const { hasPermission } = useAuthSession()
  const queryClient = useQueryClient()

  const canRead = computed(() => hasPermission('finance-budgets.read'))
  const canManage = computed(() => hasPermission('finance-budgets.manage'))
  const canApprove = computed(() => hasPermission('finance-budgets.approve'))
  const canExport = computed(
    () =>
      hasPermission('finance-budgets.read') &&
      hasPermission('finance-reports.export'),
  )

  const planQuery = useQuery({
    queryKey: computed(() => ['finance', 'budgets', 'detail', budgetId()]),
    queryFn: () => budgetsService.getById(budgetId()),
    enabled: computed(() => canRead.value && Boolean(budgetId())),
  })

  const realizationQuery = useQuery({
    queryKey: computed(() => ['finance', 'budgets', 'realization', budgetId()]),
    queryFn: () => budgetsService.getRealization(budgetId()),
    enabled: computed(() => canRead.value && Boolean(budgetId())),
  })

  const academicYearsQuery = useQuery({
    queryKey: ['finance', 'references', 'academic-years'],
    queryFn: () => referencesService.listAcademicYears(),
    enabled: canRead,
  })

  const fundsQuery = useQuery({
    queryKey: ['finance', 'funds'],
    queryFn: () => fundsService.listFunds(),
    enabled: canManage,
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
    enabled: computed(
      () => canManage.value && operationalFunds.value.length > 0,
    ),
  })

  const updateMutation = useMutation({
    mutationFn: (payload: UpdateBudgetPlanPayload) =>
      budgetsService.update(budgetId(), payload),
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
    mutationFn: () => budgetsService.approve(budgetId()),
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
    mutationFn: () => budgetsService.revise(budgetId()),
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

  const exportMutation = useMutation({
    mutationFn: async () => {
      const blob = await budgetsService.exportRealization(budgetId())
      downloadBlob(blob, `realisasi-rapbm-${budgetId()}.xlsx`)
    },
    onError: (error) => {
      toast.error(
        readServiceError(error, 'Gagal mengekspor realisasi RAPBM.'),
      )
    },
  })

  return {
    canRead,
    canManage,
    canApprove,
    canExport,
    plan: planQuery.data,
    realization: realizationQuery.data,
    isPending: computed(
      () => planQuery.isPending.value || realizationQuery.isPending.value,
    ),
    isError: computed(
      () => planQuery.isError.value || realizationQuery.isError.value,
    ),
    refetch: async () => {
      await Promise.all([planQuery.refetch(), realizationQuery.refetch()])
    },
    academicYears: computed(() => academicYearsQuery.data.value ?? []),
    funds: computed(() => fundsQuery.data.value ?? []),
    categories: computed(() => categoriesQuery.data.value ?? []),
    updateMutation,
    approveMutation,
    reviseMutation,
    exportMutation,
  }
}
