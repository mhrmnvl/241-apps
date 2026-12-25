import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import { useMutation, useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { accountsService } from '../../settings/services/accountsService'
import { fundsService } from '../../settings/services/fundsService'
import type { CashbookQuery, DateRangeValue } from '../../shared/types'
import {
  defaultMonthDateRange,
  reportsService,
} from '../services/reportsService'
import { useSemesterPresets } from './useSemesterPresets'
import { queryKeys } from '@/shared/queryKeys'

export function useCashbookReport() {
  const { can } = useRoleGuard()
  const canExport = computed(() => can('finance-reports.export'))
  const { semesterPresets } = useSemesterPresets()

  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const cashAccountFilter = ref('ALL')
  const fundFilter = ref('ALL')
  const dateRange = ref<DateRangeValue>(defaultMonthDateRange())

  watch([cashAccountFilter, fundFilter, dateRange, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<CashbookQuery>(() => ({
    ...(dateRange.value.start && { fromDate: dateRange.value.start }),
    ...(dateRange.value.end && { toDate: dateRange.value.end }),
    ...(cashAccountFilter.value !== 'ALL' && {
      cashAccountId: cashAccountFilter.value,
    }),
    ...(fundFilter.value !== 'ALL' && { fundId: fundFilter.value }),
  }))

  const reportQuery = useQuery({
    queryKey: queryKeys.reportsCashbook(queryParams),
    queryFn: () => reportsService.getCashbook(queryParams.value),
  })

  const cashAccountsQuery = useQuery({
    queryKey: queryKeys.cashAccounts,
    queryFn: () => accountsService.listCashAccounts(),
  })

  const fundsQuery = useQuery({
    queryKey: queryKeys.funds,
    queryFn: () => fundsService.listFunds(),
  })

  const exportMutation = useMutation({
    mutationFn: () => reportsService.exportExcel('cashbook', queryParams.value),
    onSuccess: () => {
      toast.success('Berkas Excel Buku Kas Umum berhasil diunduh.')
    },
    onError: (error: unknown) => {
      toast.error(readServiceError(error, 'Gagal mengekspor Buku Kas Umum.'))
    },
  })

  function resetFilters() {
    cashAccountFilter.value = 'ALL'
    fundFilter.value = 'ALL'
    dateRange.value = defaultMonthDateRange()
    page.value = 1
  }

  const activeFiltersCount = computed(() => {
    let count = 0
    if (cashAccountFilter.value !== 'ALL') count += 1
    if (fundFilter.value !== 'ALL') count += 1
    const defaults = defaultMonthDateRange()
    if (
      dateRange.value.start !== defaults.start ||
      dateRange.value.end !== defaults.end
    ) {
      count += 1
    }
    return count
  })

  return {
    canExport,
    page,
    pageSize,
    cashAccountFilter,
    fundFilter,
    dateRange,
    activeFiltersCount,
    resetFilters,
    report: reportQuery.data,
    entries: computed(() => reportQuery.data.value?.entries ?? []),
    isPending: reportQuery.isPending,
    isError: reportQuery.isError,
    refetch: reportQuery.refetch,
    cashAccounts: computed(() => cashAccountsQuery.data.value ?? []),
    funds: computed(() => fundsQuery.data.value ?? []),
    semesterPresets,
    exportMutation,
  }
}
