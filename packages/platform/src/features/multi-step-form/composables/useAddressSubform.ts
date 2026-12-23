import { computed, ref } from 'vue'
import type { AddressFormState } from '../types'

const REQUIRED_ADDRESS_KEYS: (keyof AddressFormState)[] = [
  'street',
  'rt',
  'rw',
  'village',
  'district',
  'city',
  'province',
  'postalCode',
]

export function useAddressSubform() {
  const address = ref<AddressFormState>({
    street: '',
    rt: '',
    rw: '',
    village: '',
    district: '',
    city: '',
    province: '',
    postalCode: '',
    country: 'Indonesia',
    provinceCode: '',
    regencyCode: '',
    districtCode: '',
    villageCode: '',
  })

  const hasAddress = computed(() =>
    REQUIRED_ADDRESS_KEYS.some((key) => address.value[key].trim() !== ''),
  )

  function validateAddress(): boolean {
    if (!hasAddress.value) return true
    return REQUIRED_ADDRESS_KEYS.every(
      (key) => address.value[key].trim() !== '',
    )
  }

  return { address, hasAddress, validateAddress }
}
