import type { Schemas } from '../../../clients/identity'

export type AddressSavePayload = Schemas['CreateAddressDto']
export type AddressRecord = Schemas['ProfileAddressResponseDto']
export type RegionNode = Schemas['RegionNodeResponseDto']

export const EMPTY_REGION_CODES = {
  provinceCode: '',
  regencyCode: '',
  districtCode: '',
  villageCode: '',
}

export type RegionCodes = typeof EMPTY_REGION_CODES

export type RegionNames = Pick<
  AddressSavePayload,
  'province' | 'city' | 'district' | 'village'
>
