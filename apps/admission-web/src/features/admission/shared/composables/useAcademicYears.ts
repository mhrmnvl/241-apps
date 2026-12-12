import { useQuery } from '@tanstack/vue-query'
import { getAcademicYears } from '../api/referenceApi'
import { admissionKeys } from '../queryKeys'

export function useAcademicYears() {
  return useQuery({
    queryKey: admissionKeys.reference.academicYears(),
    queryFn: getAcademicYears,
    staleTime: 10 * 60_000,
  })
}
