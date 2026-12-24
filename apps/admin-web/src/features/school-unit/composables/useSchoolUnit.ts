import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import {
  readFailure,
  readServiceError,
} from '@mts241alikhlash/web-shared/utils/error-reader'
import { schoolUnitApi } from '../api/schoolUnitApi'
import type {
  CreateAddressPayload,
  CreateSchoolUnitPayload,
  SchoolUnitAddress,
  SchoolUnitProfile,
} from '../types'
import { toSchoolUnitAddress, toSchoolUnitProfile } from '../utils'
import { queryKeys } from '@/shared/queryKeys'

function isSchoolUnitNotSetUpError(error: unknown): boolean {
  return readFailure(error).code === 'SCHOOL_UNIT_NOT_SET_UP'
}

export function useSchoolUnit() {
  const queryClient = useQueryClient()

  const unitQuery = useQuery({
    queryKey: queryKeys.schoolUnit,
    queryFn: schoolUnitApi.getSchoolUnit,
    retry: false,
  })

  const isNotSetUp = computed(
    () =>
      unitQuery.isError.value &&
      isSchoolUnitNotSetUpError(unitQuery.error.value),
  )

  const isSetUp = computed(() => Boolean(unitQuery.data.value))

  const addressQuery = useQuery({
    queryKey: queryKeys.schoolUnitAddress,
    queryFn: async () => {
      try {
        return await schoolUnitApi.getSchoolUnitAddress()
      } catch (error: unknown) {
        if (isSchoolUnitNotSetUpError(error)) return null
        throw error
      }
    },
    retry: false,
  })

  const schoolUnit = computed<SchoolUnitProfile>(() =>
    toSchoolUnitProfile(unitQuery.data.value),
  )

  const address = computed<SchoolUnitAddress>(() =>
    toSchoolUnitAddress(addressQuery.data.value),
  )

  const hasAddress = computed(() => Boolean(addressQuery.data.value))

  const isLoading = computed(
    () =>
      unitQuery.isPending.value ||
      (isSetUp.value && addressQuery.isPending.value),
  )

  const loadError = computed<string | null>(() => {
    if (unitQuery.isError.value) {
      return readServiceError(
        unitQuery.error.value,
        'Gagal memuat data unit sekolah dari backend.',
      )
    }
    if (addressQuery.isError.value) {
      return readServiceError(
        addressQuery.error.value,
        'Gagal memuat alamat unit sekolah.',
      )
    }
    return null
  })

  const saveUnitMutation = useMutation({
    mutationFn: (payload: CreateSchoolUnitPayload) =>
      isSetUp.value
        ? schoolUnitApi.updateSchoolUnit(payload)
        : schoolUnitApi.createSchoolUnit(payload),
    onSuccess: (updated) => {
      queryClient.setQueryData(['school-unit'], updated)
      void queryClient.invalidateQueries({ queryKey: queryKeys.schoolUnit })
      toast.success('Informasi unit sekolah berhasil disimpan.')
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal menyimpan informasi unit sekolah.'),
      )
    },
  })

  const saveAddressMutation = useMutation({
    mutationFn: (payload: CreateAddressPayload) =>
      hasAddress.value
        ? schoolUnitApi.updateSchoolUnitAddress(payload)
        : schoolUnitApi.createSchoolUnitAddress(payload),
    onSuccess: (updated) => {
      queryClient.setQueryData(['school-unit-address'], updated)
      void queryClient.invalidateQueries({
        queryKey: queryKeys.schoolUnitAddress,
      })
      void queryClient.invalidateQueries({ queryKey: queryKeys.schoolUnit })
      toast.success('Alamat unit sekolah berhasil disimpan.')
    },
    onError: (error: unknown) => {
      toast.error(
        readServiceError(error, 'Gagal menyimpan alamat unit sekolah.'),
      )
    },
  })

  return {
    schoolUnit,
    address,
    isSetUp,
    isNotSetUp,
    hasAddress,
    isLoading,
    loadError,
    saveUnitMutation,
    saveAddressMutation,
  }
}
