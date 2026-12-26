import type {
  SchoolUnitAddress,
  SchoolUnitProfile,
  SchoolUnitStatus,
} from './types'

export const EMPTY_SCHOOL_UNIT: SchoolUnitProfile = {
  name: '',
  surname: '',
  nsm: '',
  npsn: '',
  status: 'PRIVATE',
  typeId: null,
  type: null,
  npwp: '',
  phone: '',
  email: '',
  website: '',
  socialMedias: [],
}

export const EMPTY_ADDRESS: SchoolUnitAddress = {
  street: '',
  rt: '',
  rw: '',
  village: '',
  district: '',
  city: '',
  province: '',
  country: 'Indonesia',
  postalCode: '',
  latitude: null,
  longitude: null,
}

export const STATUS_OPTIONS: readonly {
  value: SchoolUnitStatus
  label: string
}[] = [
  { value: 'PUBLIC', label: 'Negeri' },
  { value: 'PRIVATE', label: 'Swasta' },
]

export const INFO_TOP_FIELDS = [
  { name: 'name', label: 'Nama Resmi' },
  { name: 'surname', label: 'Nama Singkat' },
  { name: 'nsm', label: 'NSM' },
  { name: 'npsn', label: 'NPSN' },
] as const

export const INFO_BOTTOM_FIELDS = [
  { name: 'npwp', label: 'NPWP' },
  { name: 'phone', label: 'Telepon' },
  { name: 'email', label: 'Email' },
  { name: 'website', label: 'Website' },
] as const
