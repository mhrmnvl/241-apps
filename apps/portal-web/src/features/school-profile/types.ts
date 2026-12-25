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
export type SchoolLiveSnapshot = components['schemas']['SchoolLiveSnapshotDto']
export type PortalFileResponse = components['schemas']['PortalFileResponseDto']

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
}

export type SchoolProfileTab =
  'hero' | 'about' | 'vision' | 'accreditation' | 'live'

export const BUILT_IN_HERO_OPTIONS: readonly {
  label: string
  src: string
}[] = [
  { label: "Bai'at Santri", src: '/hero/baiat.webp' },
  { label: "Tahfidz Al-Qur'an", src: '/hero/tahfidz.webp' },
  { label: 'Mabit Rijaalul Ghad', src: '/hero/mabit-rg.webp' },
  { label: 'Mabit Ummahatul Ghad', src: '/hero/mabit-ug.webp' },
  { label: 'Rapat Orang Tua', src: '/hero/rapat-orangtua.webp' },
  { label: 'In-House Training Guru', src: '/hero/inhouse-training.webp' },
  { label: 'Rapat Evaluasi', src: '/hero/rapat-evaluasi.webp' },
]
