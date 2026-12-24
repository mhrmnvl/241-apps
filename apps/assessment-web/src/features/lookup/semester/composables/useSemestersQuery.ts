import { computed, type MaybeRefOrGetter, toValue } from 'vue'
import { useQuery } from '@tanstack/vue-query'
import { useRoleGuard } from '@mts241alikhlash/platform/auth'
import { semesterApi } from '../api/semesterApi'
import type { SemesterQueryParams } from '../types'

export const semesterQueryKeys = {
  all: ['lookup', 'semesters'] as const,
  list: (params?: SemesterQueryParams) =>
    [...semesterQueryKeys.all, params ?? {}] as const,
}

export function useSemestersQuery(options?: {
  params?: MaybeRefOrGetter<SemesterQueryParams | undefined>
  enabled?: MaybeRefOrGetter<boolean>
}) {
  const { can } = useRoleGuard()
  const canRead = computed(() => can('semesters.read'))
  const isEnabled = computed(
    () =>
      canRead.value &&
      (options?.enabled === undefined ? true : toValue(options.enabled)),
  )

  return useQuery({
    queryKey: computed(() => semesterQueryKeys.list(toValue(options?.params))),
    queryFn: () => semesterApi.listAll(toValue(options?.params)),
    enabled: isEnabled,
    staleTime: 5 * 60_000,
  })
}
