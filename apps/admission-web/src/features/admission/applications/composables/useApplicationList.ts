import { useQuery } from '@tanstack/vue-query'
import { computed } from 'vue'
import type { ComputedRef } from 'vue'
import { admissionKeys } from '../../shared/queryKeys'
import { listApplications } from '../api/applicationAdminApi'
import type { ApplicationListQuery } from '../types'

export function useApplicationList(
  queryParams: ComputedRef<ApplicationListQuery>,
) {
  return useQuery({
    queryKey: computed(() =>
      admissionKeys.applications.list({
        search: queryParams.value.search,
        status: queryParams.value.status,
        waveId: queryParams.value.waveId,
        page: queryParams.value.page,
        limit: queryParams.value.limit,
      }),
    ),
    queryFn: () => listApplications(queryParams.value),
  })
}
