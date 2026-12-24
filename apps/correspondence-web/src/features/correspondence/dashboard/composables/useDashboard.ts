import { currentYearWib } from '@mts241alikhlash/web-shared/utils/format'
import { computed } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import {
  queryInt,
  useQueryState,
} from '@mts241alikhlash/web-shared/composables/useQueryState'
import { useAuthenticatedAsset } from '@mts241alikhlash/web-shared/composables/useAuthenticatedAsset'
import { dashboardService } from '../services/dashboardService'
import { queryKeys } from '@/shared/queryKeys'

export function useDashboard() {
  const { can } = useRoleGuard()
  const currentYear = currentYearWib()
  const selectedYear = useQueryState('year', queryInt(currentYear, 2000))

  const yearOptions = computed(() => {
    const years = [
      currentYear - 2,
      currentYear - 1,
      currentYear,
      currentYear + 1,
    ]
    if (!years.includes(selectedYear.value)) {
      years.push(selectedYear.value)
    }
    return [...new Set(years)].sort((left, right) => right - left)
  })

  const canReadLetters = computed(() => can('correspondence-letters.read'))
  const canCreateLetters = computed(() => can('correspondence-letters.create'))
  const canReadIncoming = computed(() => can('correspondence-incoming.read'))
  const canCreateIncoming = computed(() =>
    can('correspondence-incoming.create'),
  )
  const canReadMyDispositions = computed(() =>
    can('correspondence-dispositions.read-own'),
  )
  const canReadTemplates = computed(() => can('correspondence-categories.read'))
  const canReadSettings = computed(() => can('correspondence-settings.read'))
  const canLoadLogoPreview = computed(() =>
    can('correspondence-settings.read', 'correspondence-letters.read'),
  )

  const summaryQuery = useQuery({
    queryKey: computed(() => [
      'correspondence',
      'dashboard',
      selectedYear.value,
    ]),
    queryFn: () => dashboardService.getSummary(selectedYear.value),
  })

  const contextQuery = useQuery({
    queryKey: queryKeys.lookupsContext,
    queryFn: () => dashboardService.getContext(),
  })

  const logoAsset = useAuthenticatedAsset(() =>
    canLoadLogoPreview.value
      ? dashboardService.getLogoPreviewBlob()
      : Promise.resolve(null),
  )

  function setYear(year: number): void {
    selectedYear.value = year
  }

  async function refetchAll(): Promise<void> {
    await Promise.all([summaryQuery.refetch(), contextQuery.refetch()])
    if (canLoadLogoPreview.value) {
      await logoAsset.reload()
    }
  }

  return {
    selectedYear,
    yearOptions,
    setYear,
    canReadLetters,
    canCreateLetters,
    canReadIncoming,
    canCreateIncoming,
    canReadMyDispositions,
    canReadTemplates,
    canReadSettings,
    summary: summaryQuery.data,
    context: contextQuery.data,
    logoUrl: logoAsset.objectUrl,
    isPending: computed(
      () => summaryQuery.isPending.value || contextQuery.isPending.value,
    ),
    isError: computed(() => summaryQuery.isError.value),
    refetch: refetchAll,
  }
}
