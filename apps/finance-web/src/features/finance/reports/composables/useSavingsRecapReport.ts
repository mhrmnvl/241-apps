import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { keepPreviousData, useMutation, useQuery } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import type { SavingsRecapReportQuery } from '../../shared/types'
import { reportsService } from '../services/reportsService'

export function useSavingsRecapReport() {
  const { hasPermission } = useAuthSession()
  const canExport = computed(() => hasPermission('finance-reports.export'))

  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const asOfDate = ref<string>(todayWib())
  const activeStatusFilter = ref<'ALL' | 'ACTIVE' | 'INACTIVE'>('ALL')
  const search = ref('')

  watch([asOfDate, activeStatusFilter, search, pageSize], () => {
    page.value = 1
  })

  const queryParams = computed<SavingsRecapReportQuery>(() => ({
    ...(asOfDate.value && { asOfDate: asOfDate.value }),
    ...(activeStatusFilter.value === 'ACTIVE' && { isActive: true }),
    ...(activeStatusFilter.value === 'INACTIVE' && { isActive: false }),
    ...(search.value.trim() && { search: search.value.trim() }),
  }))

  const reportQuery = useQuery({
    queryKey: ['finance', 'reports', 'savings-recap', queryParams],
    queryFn: () => reportsService.getSavingsRecap(queryParams.value),
    placeholderData: keepPreviousData,
  })

  const exportMutation = useMutation({
    mutationFn: () =>
      reportsService.exportExcel('savings-recap', queryParams.value),
    onSuccess: () => {
      toast.success('Berkas Excel Rekap Tabungan berhasil diunduh.')
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal mengekspor Rekap Tabungan.'),
      )
    },
  })

  function resetFilters() {
    asOfDate.value = todayWib()
    activeStatusFilter.value = 'ALL'
    search.value = ''
    page.value = 1
  }

  const activeFiltersCount = computed(() => {
    let count = 0
    if (activeStatusFilter.value !== 'ALL') count += 1
    if (asOfDate.value && asOfDate.value !== todayWib()) count += 1
    return count
  })

  return {
    canExport,
    page,
    pageSize,
    asOfDate,
    activeStatusFilter,
    search,
    activeFiltersCount,
    resetFilters,
    report: reportQuery.data,
    items: computed(() => reportQuery.data.value?.items ?? []),
    isPending: reportQuery.isPending,
    isFetching: reportQuery.isFetching,
    isError: reportQuery.isError,
    refetch: reportQuery.refetch,
    exportMutation,
  }
}
