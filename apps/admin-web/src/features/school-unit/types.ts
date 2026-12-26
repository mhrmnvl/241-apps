import type { components } from '@mts241alikhlash/identity-api'

export type SchoolUnitDetail =
  components['schemas']['SchoolUnitDetailResponseDto']
export type SchoolUnitAddressRecord =
  components['schemas']['SchoolUnitAddressResponseDto']
export type CreateSchoolUnitPayload =
  components['schemas']['CreateSchoolUnitDto']
export type UpdateSchoolUnitPayload =
  components['schemas']['UpdateSchoolUnitDto']
export type CreateAddressPayload = components['schemas']['CreateAddressDto']
export type UpdateAddressPayload = components['schemas']['UpdateAddressDto']

export type SchoolUnitSocialMedia =
  components['schemas']['SchoolUnitSocialMediaDto']
export type SocialMediaChoice = components['schemas']['SocialMediaChoiceDto']
export type ReplaceSocialMediasPayload =
  components['schemas']['ReplaceSocialMediasRequest']

export type SchoolUnitStatus = 'PUBLIC' | 'PRIVATE'

export interface SchoolUnitProfile {
  id?: string
  name: string
  surname: string
  nsm: string
  npsn: string
  status: SchoolUnitStatus
  typeId: string | null
  type: { id: string; name: string } | null
  npwp: string
  phone: string
  email: string
  website: string
  socialMedias: SchoolUnitSocialMedia[]
}

export interface SchoolUnitAddress {
  street: string
  rt: string
  rw: string
  village: string
  district: string
  city: string
  province: string
  country: string
  postalCode: string
  latitude: number | null
  longitude: number | null
}
