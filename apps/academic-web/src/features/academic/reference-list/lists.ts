import type { components } from '@mts241alikhlash/academic-api'

export type ReferenceListPath =
  | 'occupations'
  | 'educations'
  | 'income-ranges'
  | 'financing-sources'
  | 'disability-types'
  | 'special-needs'
  | 'student-residences'
  | 'parent-residences'
  | 'transportations'
  | 'travel-distances'
  | 'travel-times'
  | 'parent-life-statuses'
  | 'domiciles'
  | 'scholarship-categories'
  | 'scholarship-provider-types'
  | 'competition-fields'
  | 'competition-levels'

export interface ReferenceList {
  key: string
  path: ReferenceListPath
  singular: string
  menuLabel: string
}

export type ReferenceListItem = components['schemas']['SimpleListItemDto']
export type CreateReferenceListPayload =
  components['schemas']['CreateSimpleListRequest']
export type UpdateReferenceListPayload =
  components['schemas']['UpdateSimpleListRequest']

export const OCCUPATIONS: ReferenceList = {
  key: 'occupations',
  path: 'occupations',
  singular: 'Pekerjaan',
  menuLabel: 'Pekerjaan',
}

export const REFERENCE_LISTS: ReferenceList[] = [
  OCCUPATIONS,
  {
    key: 'educations',
    path: 'educations',
    singular: 'Pendidikan',
    menuLabel: 'Pendidikan',
  },
  {
    key: 'incomeRanges',
    path: 'income-ranges',
    singular: 'Rentang Penghasilan',
    menuLabel: 'Rentang Penghasilan',
  },
  {
    key: 'financingSources',
    path: 'financing-sources',
    singular: 'Pembiaya Sekolah',
    menuLabel: 'Pembiaya Sekolah',
  },
  {
    key: 'disabilityTypes',
    path: 'disability-types',
    singular: 'Jenis Disabilitas',
    menuLabel: 'Jenis Disabilitas',
  },
  {
    key: 'specialNeeds',
    path: 'special-needs',
    singular: 'Kebutuhan Khusus',
    menuLabel: 'Kebutuhan Khusus',
  },
  {
    key: 'studentResidences',
    path: 'student-residences',
    singular: 'Status Tempat Tinggal Santri',
    menuLabel: 'Tempat Tinggal Santri',
  },
  {
    key: 'parentResidences',
    path: 'parent-residences',
    singular: 'Status Tempat Tinggal Orang Tua',
    menuLabel: 'Tempat Tinggal Orang Tua',
  },
  {
    key: 'transportations',
    path: 'transportations',
    singular: 'Transportasi',
    menuLabel: 'Transportasi',
  },
  {
    key: 'travelDistances',
    path: 'travel-distances',
    singular: 'Jarak Tempat Tinggal',
    menuLabel: 'Jarak Tempat Tinggal',
  },
  {
    key: 'travelTimes',
    path: 'travel-times',
    singular: 'Waktu Tempuh',
    menuLabel: 'Waktu Tempuh',
  },
  {
    key: 'parentLifeStatuses',
    path: 'parent-life-statuses',
    singular: 'Status Orang Tua',
    menuLabel: 'Status Orang Tua',
  },
  {
    key: 'domiciles',
    path: 'domiciles',
    singular: 'Domisili',
    menuLabel: 'Domisili',
  },
  {
    key: 'scholarshipCategories',
    path: 'scholarship-categories',
    singular: 'Kategori Beasiswa',
    menuLabel: 'Kategori Beasiswa',
  },
  {
    key: 'scholarshipProviderTypes',
    path: 'scholarship-provider-types',
    singular: 'Jenis Instansi Pemberi Beasiswa',
    menuLabel: 'Instansi Pemberi Beasiswa',
  },
  {
    key: 'competitionFields',
    path: 'competition-fields',
    singular: 'Bidang Lomba',
    menuLabel: 'Bidang Lomba',
  },
  {
    key: 'competitionLevels',
    path: 'competition-levels',
    singular: 'Tingkat Lomba',
    menuLabel: 'Tingkat Lomba',
  },
]
