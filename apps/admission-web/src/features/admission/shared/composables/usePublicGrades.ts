import { useQuery } from '@tanstack/vue-query'
import { getGrades } from '../api/referenceApi'
import { admissionKeys } from '../queryKeys'

export function usePublicGrades() {
  return useQuery({
    queryKey: admissionKeys.public.grades(),
    queryFn: getGrades,
    staleTime: 10 * 60_000,
  })
}
