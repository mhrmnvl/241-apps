import { computed } from 'vue'
import { useMutation, useQuery, useQueryClient } from '@tanstack/vue-query'
import { toast } from 'vue-sonner'
import {
  extractAdminError,
  isSchoolUnitNotSetUpError,
} from '@/shared/api/errorMessage'
import { schoolUnitApi } from '../api/schoolUnitApi'
import type {
  CreateAddressPayload,
  CreateSchoolUnitPayload,
  SchoolUnitAddress,
  SchoolUnitProfile,
} from '../types'
import { toSchoolUnitAddress, toSchoolUnitProfile } from '../utils'

export function useSchoolUnit() {
  const queryClient = useQueryClient()

  const unitQuery = useQuery({
    queryKey: ['school-unit'],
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
    queryKey: ['school-unit-address'],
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
      return extractAdminError(
        unitQuery.error.value,
        'Gagal memuat data unit sekolah dari backend.',
      )
    }
    if (addressQuery.isError.value) {
      return extractAdminError(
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
      void queryClient.invalidateQueries({ queryKey: ['school-unit'] })
      toast.success('Informasi unit sekolah berhasil disimpan.')
    },
    onError: (error: unknown) => {
      toast.error(
        extractAdminError(error, 'Gagal menyimpan informasi unit sekolah.'),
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
      void queryClient.invalidateQueries({ queryKey: ['school-unit-address'] })
      void queryClient.invalidateQueries({ queryKey: ['school-unit'] })
      toast.success('Alamat unit sekolah berhasil disimpan.')
    },
    onError: (error: unknown) => {
      toast.error(
        extractAdminError(error, 'Gagal menyimpan alamat unit sekolah.'),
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
