import { readServiceError } from '@mts241alikhlash/web-shared/utils/error-reader'
import { PAGINATION } from '@mts241alikhlash/web-shared/constants/pagination'
import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed, ref, watch } from 'vue'
import { useRoute, type LocationQueryValue } from 'vue-router'
import { keepPreviousData, useMutation, useQuery } from '@tanstack/vue-query'
import { useAuthSession } from '@mts241alikhlash/platform/auth'
import { toast } from 'vue-sonner'
import { fundsService } from '../../settings/services/fundsService'
import { referencesService } from '../../shared/services/referencesService'
import type {
  ArrearsPayerItem,
  ArrearsReportQuery,
  ArrearsStudentStatus,
} from '../../shared/types'
import { reportsService } from '../services/reportsService'

const VALID_STUDENT_STATUSES = new Set<string>([
  'ACTIVE',
  'GRADUATED',
  'TRANSFERRED',
  'DROPPED',
])

function parseInitialStudentStatus(
  value: LocationQueryValue | LocationQueryValue[] | undefined,
): 'ALL' | ArrearsStudentStatus {
  if (typeof value === 'string' && VALID_STUDENT_STATUSES.has(value)) {
    return value as ArrearsStudentStatus
  }
  return 'ALL'
}

export function useArrearsReport() {
  const route = useRoute()
  const { hasPermission } = useAuthSession()
  const canExport = computed(() => hasPermission('finance-reports.export'))
  const canCreatePayment = computed(() =>
    hasPermission('finance-payments.create'),
  )

  const page = ref(1)
  const pageSize = ref(PAGINATION.DEFAULT_PAGE_SIZE)
  const payerKindFilter = ref<'ALL' | ArrearsPayerItem['payerKind']>('ALL')
  const studentStatusFilter = ref<'ALL' | ArrearsStudentStatus>(
    parseInitialStudentStatus(route.query.studentStatus),
  )

  watch(
    () => route.query.studentStatus,
    (nextStatus) => {
      studentStatusFilter.value = parseInitialStudentStatus(nextStatus)
    },
  )
  const fundFilter = ref('ALL')
  const academicYearFilter = ref('ALL')
  const overdueOnlyFilter = ref<'ALL' | 'OVERDUE'>('ALL')
  const gradeFilter = ref('ALL')
  const asOfDate = ref<string>(todayWib())
  const search = ref('')

  watch(
    [
      payerKindFilter,
      studentStatusFilter,
      fundFilter,
      academicYearFilter,
      overdueOnlyFilter,
      gradeFilter,
      asOfDate,
      search,
      pageSize,
    ],
    () => {
      page.value = 1
    },
  )

  const queryParams = computed<ArrearsReportQuery>(() => ({
    ...(asOfDate.value && { asOfDate: asOfDate.value }),
    ...(payerKindFilter.value !== 'ALL' && {
      payerKind: payerKindFilter.value,
    }),
    ...(studentStatusFilter.value !== 'ALL' && {
      studentStatus: studentStatusFilter.value,
    }),
    ...(fundFilter.value !== 'ALL' && { fundId: fundFilter.value }),
    ...(academicYearFilter.value !== 'ALL' && {
      academicYearId: academicYearFilter.value,
    }),
    ...(overdueOnlyFilter.value === 'OVERDUE' && { overdueOnly: true }),
    ...(search.value.trim() && { search: search.value.trim() }),
  }))

  const reportQuery = useQuery({
    queryKey: ['finance', 'reports', 'arrears', queryParams],
    queryFn: () => reportsService.getArrears(queryParams.value),
    placeholderData: keepPreviousData,
  })

  const fundsQuery = useQuery({
    queryKey: ['finance', 'funds'],
    queryFn: () => fundsService.listFunds(),
  })

  const academicYearsQuery = useQuery({
    queryKey: ['finance', 'references', 'academic-years'],
    queryFn: () => referencesService.listAcademicYears(),
  })

  const exportMutation = useMutation({
    mutationFn: () => reportsService.exportExcel('arrears', queryParams.value),
    onSuccess: () => {
      toast.success('Berkas Excel Laporan Tunggakan berhasil diunduh.')
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal mengekspor Laporan Tunggakan.'),
      )
    },
  })

  function resetFilters() {
    payerKindFilter.value = 'ALL'
    studentStatusFilter.value = 'ALL'
    fundFilter.value = 'ALL'
    academicYearFilter.value = 'ALL'
    overdueOnlyFilter.value = 'ALL'
    gradeFilter.value = 'ALL'
    asOfDate.value = todayWib()
    search.value = ''
    page.value = 1
  }

  const activeFiltersCount = computed(() => {
    let count = 0
    if (payerKindFilter.value !== 'ALL') count += 1
    if (studentStatusFilter.value !== 'ALL') count += 1
    if (fundFilter.value !== 'ALL') count += 1
    if (academicYearFilter.value !== 'ALL') count += 1
    if (overdueOnlyFilter.value !== 'ALL') count += 1
    if (gradeFilter.value !== 'ALL') count += 1
    if (asOfDate.value && asOfDate.value !== todayWib()) count += 1
    return count
  })

  const gradeOptions = computed(() => {
    const names = new Set<string>()
    for (const item of reportQuery.data.value?.items ?? []) {
      if (item.gradeName) names.add(item.gradeName)
    }
    return [...names].sort((a, b) => a.localeCompare(b, 'id'))
  })

  watch(gradeOptions, (options) => {
    if (gradeFilter.value !== 'ALL' && !options.includes(gradeFilter.value)) {
      gradeFilter.value = 'ALL'
    }
  })

  const filteredItems = computed(() => {
    const all = reportQuery.data.value?.items ?? []
    if (gradeFilter.value === 'ALL') return all
    return all.filter((item) => item.gradeName === gradeFilter.value)
  })

  return {
    canExport,
    canCreatePayment,
    page,
    pageSize,
    payerKindFilter,
    studentStatusFilter,
    fundFilter,
    academicYearFilter,
    overdueOnlyFilter,
    gradeFilter,
    gradeOptions,
    asOfDate,
    search,
    activeFiltersCount,
    resetFilters,
    report: reportQuery.data,
    items: filteredItems,
    isPending: reportQuery.isPending,
    isFetching: reportQuery.isFetching,
    isError: reportQuery.isError,
    refetch: reportQuery.refetch,
    funds: computed(() => fundsQuery.data.value ?? []),
    academicYears: computed(() => academicYearsQuery.data.value ?? []),
    exportMutation,
  }
}
