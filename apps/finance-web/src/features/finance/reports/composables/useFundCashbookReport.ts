import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { computed, ref, watch } from 'vue'
import { useMutation, useQuery } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { fundsService } from '../../settings/services/fundsService'
import type { DateRangeValue, FundCashbookQuery } from '../../shared/types'
import {
  defaultMonthDateRange,
  reportsService,
} from '../services/reportsService'
import { useSemesterPresets } from './useSemesterPresets'

export function useFundCashbookReport() {
  const { hasPermission } = useAuthSession()
  const canExport = computed(() => hasPermission('finance-reports.export'))
  const { semesterPresets } = useSemesterPresets()

  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const fundFilter = ref('ALL')
  const dateRange = ref<DateRangeValue>(defaultMonthDateRange())

  watch([fundFilter, dateRange, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<FundCashbookQuery>(() => ({
    ...(dateRange.value.start && { fromDate: dateRange.value.start }),
    ...(dateRange.value.end && { toDate: dateRange.value.end }),
    ...(fundFilter.value !== 'ALL' && { fundId: fundFilter.value }),
  }))

  const reportQuery = useQuery({
    queryKey: ['finance', 'reports', 'fund-cashbook', queryParams],
    queryFn: () => reportsService.getFundCashbook(queryParams.value),
  })

  const fundsQuery = useQuery({
    queryKey: ['finance', 'funds'],
    queryFn: () => fundsService.listFunds(),
  })

  const exportMutation = useMutation({
    mutationFn: () =>
      reportsService.exportExcel('fund-cashbook', queryParams.value),
    onSuccess: () => {
      toast.success('Berkas Excel Buku Kas per Pos berhasil diunduh.')
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal mengekspor Buku Kas per Pos.'),
      )
    },
  })

  function resetFilters() {
    fundFilter.value = 'ALL'
    dateRange.value = defaultMonthDateRange()
    page.value = 1
  }

  const activeFiltersCount = computed(() => {
    let count = 0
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
    fundFilter,
    dateRange,
    activeFiltersCount,
    resetFilters,
    report: reportQuery.data,
    entries: computed(() => reportQuery.data.value?.entries ?? []),
    categoryBreakdown: computed(
      () => reportQuery.data.value?.categoryBreakdown ?? [],
    ),
    isPending: reportQuery.isPending,
    isError: reportQuery.isError,
    refetch: reportQuery.refetch,
    funds: computed(() => fundsQuery.data.value ?? []),
    semesterPresets,
    exportMutation,
  }
}
