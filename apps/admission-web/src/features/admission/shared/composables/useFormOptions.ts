import { REFERENCE_EXPIRY_MS } from '@mts241alikhlash/platform/reference-data'
import { useQuery } from '@tanstack/vue-query'
import { getFormOptions } from '../api/referenceApi'
import { admissionKeys } from '../queryKeys'

export function useFormOptions() {
  return useQuery({
    queryKey: admissionKeys.reference.formOptions(),
    queryFn: getFormOptions,
    staleTime: REFERENCE_EXPIRY_MS.admissionFormOptions,
  })
}
