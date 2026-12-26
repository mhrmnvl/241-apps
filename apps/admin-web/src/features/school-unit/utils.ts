import { EMPTY_ADDRESS, EMPTY_SCHOOL_UNIT } from './constants'
import type {
  SchoolUnitAddress,
  SchoolUnitAddressRecord,
  SchoolUnitDetail,
  SchoolUnitProfile,
  SchoolUnitStatus,
} from './types'

export function formatValue(value: string | null | undefined): string {
  const trimmed = value?.trim()
  return trimmed || '-'
}

function normalizeStatus(raw: string | undefined): SchoolUnitStatus {
  return raw === 'PUBLIC' ? 'PUBLIC' : 'PRIVATE'
}

export function toSchoolUnitProfile(
  data: SchoolUnitDetail | null | undefined,
): SchoolUnitProfile {
  if (!data) return { ...EMPTY_SCHOOL_UNIT }
  return {
    id: data.id,
    name: data.name,
    surname: data.surname,
    nsm: data.nsm,
    npsn: data.npsn,
    status: normalizeStatus(data.status),
    typeId: data.typeId ?? data.type?.id ?? null,
    type: data.type ?? null,
    npwp: data.npwp,
    phone: data.phone,
    email: data.email,
    website: data.website,
    socialMedias: data.socialMedias,
  }
}

export function toSchoolUnitAddress(
  data: SchoolUnitAddressRecord | null | undefined,
): SchoolUnitAddress {
  if (!data) return { ...EMPTY_ADDRESS }
  return {
    street: data.street,
    rt: data.rt,
    rw: data.rw,
    village: data.village,
    district: data.district,
    city: data.city,
    province: data.province,
    country: data.country || 'Indonesia',
    postalCode: data.postalCode,
    latitude: data.latitude ?? null,
    longitude: data.longitude ?? null,
  }
}

export function hasCoordinates(
  address: Pick<SchoolUnitAddress, 'latitude' | 'longitude'>,
): boolean {
  return (
    typeof address.latitude === 'number' &&
    typeof address.longitude === 'number'
  )
}

export function formatCoordinate(value: number | null): string {
  return typeof value === 'number' ? value.toFixed(6) : '-'
}

export function buildFullAddress(address: SchoolUnitAddress): string {
  const rtRw = [
    address.rt && `RT ${address.rt}`,
    address.rw && `RW ${address.rw}`,
  ]
    .filter(Boolean)
    .join(' / ')

  const parts = [
    address.street,
    rtRw,
    address.village,
    address.district,
    address.city,
    address.province,
    address.country,
    address.postalCode,
  ]
    .map((part) => (part ? part.trim() : ''))
    .filter(Boolean)

  return parts.length > 0 ? parts.join(', ') : '-'
}
