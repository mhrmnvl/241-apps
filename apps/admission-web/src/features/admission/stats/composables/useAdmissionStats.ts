import { useQuery } from '@tanstack/vue-query'
import { computed } from 'vue'
import type { Ref } from 'vue'
import { useAcademicYears } from '../../shared/composables/useAcademicYears'
import { admissionKeys } from '../../shared/queryKeys'
import { listWaves } from '../../waves/api/waveApi'
import { getAdmissionStats } from '../api/statsApi'

export function useAdmissionStats(
  yearFilter: Ref<string>,
  waveFilter: Ref<string>,
) {
  const academicYearsQuery = useAcademicYears()
  const wavesQuery = useQuery({
    queryKey: admissionKeys.waves.list({ limit: 100 }),
    queryFn: () => listWaves({ limit: 100 }),
    staleTime: 60_000,
  })

  const waves = computed(() => wavesQuery.data.value?.data ?? [])
  const academicYears = computed(() => academicYearsQuery.data.value ?? [])
  const waveOptions = computed(() =>
    yearFilter.value === 'ALL'
      ? waves.value
      : waves.value.filter((wave) => wave.academicYearId === yearFilter.value),
  )

  const filterParams = computed(() => ({
    academicYearId: yearFilter.value === 'ALL' ? undefined : yearFilter.value,
    waveId: waveOptions.value.some((wave) => wave.id === waveFilter.value)
      ? waveFilter.value
      : undefined,
  }))

  const statsQuery = useQuery({
    queryKey: computed(() =>
      admissionKeys.stats.byYear(
        `${filterParams.value.academicYearId ?? 'all'}:${filterParams.value.waveId ?? 'all'}`,
      ),
    ),
    queryFn: () => getAdmissionStats(filterParams.value),
  })

  return {
    statsQuery,
    waves,
    waveOptions,
    academicYears,
    filterParams,
  }
}
