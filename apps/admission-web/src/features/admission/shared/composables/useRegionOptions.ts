import { useQuery } from '@tanstack/vue-query'
import { computed } from 'vue'
import type { MaybeRefOrGetter } from 'vue'
import { toValue } from 'vue'
import { getProvinces, getRegionChildren } from '../api/referenceApi'
import { admissionKeys } from '../queryKeys'

const REGION_STALE_MS = 60 * 60_000

export function useProvinces() {
  return useQuery({
    queryKey: admissionKeys.reference.provinces(),
    queryFn: getProvinces,
    staleTime: REGION_STALE_MS,
  })
}

export function useRegionChildren(parentCode: MaybeRefOrGetter<string>) {
  const code = computed(() => toValue(parentCode).trim())
  return useQuery({
    queryKey: computed(() =>
      admissionKeys.reference.regionChildren(code.value),
    ),
    queryFn: () => getRegionChildren(code.value),
    enabled: computed(() => code.value.length > 0),
    staleTime: REGION_STALE_MS,
  })
}
