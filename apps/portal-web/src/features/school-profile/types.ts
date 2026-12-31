import type { components } from '@mts241alikhlash/portal-api'
import type {
  SchoolAcademicSnapshot,
  SchoolEmployeeSnapshot,
  SchoolIdentitySnapshot,
  SchoolProfileAbout,
  SchoolProfileAccreditation,
  SchoolProfileEditorial,
  SchoolProfileHero,
  SchoolProfileHeroSlide,
  SchoolProfileHighlight,
  SchoolStudentSnapshot,
} from '@/features/landing'
import type { SchoolOutfit } from '@/shared/outfits'

export type {
  SchoolAcademicSnapshot,
  SchoolEmployeeSnapshot,
  SchoolIdentitySnapshot,
  SchoolProfileAbout,
  SchoolProfileAccreditation,
  SchoolProfileEditorial,
  SchoolProfileHero,
  SchoolProfileHeroSlide,
  SchoolProfileHighlight,
  SchoolStudentSnapshot,
}

export type AdminSchoolProfile = components['schemas']['AdminSchoolProfileDto']
export type SchoolProfileRevision = Pick<
  AdminSchoolProfile,
  'draftUpdatedAt' | 'publishedAt'
>
export type SchoolLiveSnapshot = components['schemas']['SchoolLiveSnapshotDto']
export type PortalFileResponse = components['schemas']['PortalFileResponseDto']

export type SchoolProfileRole = components['schemas']['SchoolProfileRoleDto']
export type SchoolProfileNeed = components['schemas']['SchoolProfileNeedDto']

export type SchoolProfileOrganization =
  components['schemas']['SchoolProfileOrganizationDto']
export type SchoolProfileMilestone =
  components['schemas']['SchoolProfileMilestoneDto']
export type SchoolProfileDayActivity =
  components['schemas']['SchoolProfileDayActivityDto']

export type SchoolProfileFacility =
  components['schemas']['SchoolProfileFacilityDto']
export type SchoolProfileFormOutfit = SchoolOutfit | 'NONE'
export type SchoolProfileTitledText =
  components['schemas']['SchoolProfileTitledTextDto']

export interface SchoolProfileFormVideo {
  address: string
  title: string
}

export interface SchoolProfileFormVisit {
  days: number[]
  times: string
  maxPeople: string
}

export interface SchoolProfileFormSafetyGuides {
  victim: string
  witness: string
  parent: string
}

export interface SchoolProfileFormLetter {
  name: string
  needs: string
}

export interface SchoolProfileFormStructure {
  roles: SchoolProfileRole[]
  needs: SchoolProfileNeed[]
}

export interface SchoolProfileFormDownload {
  title: string
  description: string
  fileId: string | null
}

export interface SchoolProfileFormSlide {
  fileId: string | null
  builtInSrc: string | null
  title: string
  caption: string
  alt: string
}

export interface SchoolProfileFormValues {
  [key: string]: unknown
  hero: {
    headline: string
    description: string
    primaryCtaLabel: string
    primaryCtaUrl: string
    slides: SchoolProfileFormSlide[]
  }
  about: {
    principalGreetingTitle: string
    principalGreetingBody: string
    principalPhotoFileId: string | null
    history: string
    vision: string
    missions: string[]
    accreditation: {
      grade: string
      certificateNumber: string
      year: string
    }
    serviceHours: string
  }
  highlights: SchoolProfileHighlight[]
  gravityPills: string[]
  structure: SchoolProfileFormStructure
  downloads: SchoolProfileFormDownload[]
  organizations: SchoolProfileOrganization[]
  milestones: SchoolProfileMilestone[]
  graduates: { name: string; interest: string; text: string; schools: string }[]
  dayActivities: SchoolProfileDayActivity[]
  letters: SchoolProfileFormLetter[]
  facilities: SchoolProfileFacility[]
  uniforms: SchoolProfileFormOutfit[]
  video: SchoolProfileFormVideo
  visit: SchoolProfileFormVisit
  pillars: SchoolProfileTitledText[]
  supportWays: SchoolProfileTitledText[]
  safetyGuides: SchoolProfileFormSafetyGuides
}

export type SchoolProfileTab =
  | 'hero'
  | 'about'
  | 'vision'
  | 'accreditation'
  | 'structure'
  | 'downloads'
  | 'organizations'
  | 'milestones'
  | 'graduates'
  | 'dayActivities'
  | 'letters'
  | 'facilities'
  | 'uniforms'
  | 'video'
  | 'visit'
  | 'pillars'
  | 'supportWays'
  | 'safetyGuides'
  | 'live'

export const BUILT_IN_HERO_OPTIONS: readonly {
  label: string
  src: string
}[] = [
  { label: "Bai'at Siswa", src: '/hero/baiat.webp' },
  { label: "Tahfidz Al-Qur'an", src: '/hero/tahfidz.webp' },
  { label: 'Mabit Rijaalul Ghad', src: '/hero/mabit-rg.webp' },
  { label: 'Mabit Ummahatul Ghad', src: '/hero/mabit-ug.webp' },
  { label: 'Rapat Orang Tua', src: '/hero/rapat-orangtua.webp' },
  { label: 'In-House Training Guru', src: '/hero/inhouse-training.webp' },
  { label: 'Rapat Evaluasi', src: '/hero/rapat-evaluasi.webp' },
]
