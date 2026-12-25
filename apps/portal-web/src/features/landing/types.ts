import type { components } from '@mts241alikhlash/portal-api'

export type PublicSchoolProfile =
  components['schemas']['PublicSchoolProfileDto']
export type SchoolProfileEditorial =
  components['schemas']['SchoolProfileEditorialDto']
export type SchoolProfileHero = components['schemas']['SchoolProfileHeroDto']
export type SchoolProfileHeroSlide =
  components['schemas']['SchoolProfileHeroSlideDto']
export type SchoolProfileAbout = components['schemas']['SchoolProfileAboutDto']
export type SchoolProfileAccreditation =
  components['schemas']['SchoolProfileAccreditationDto']
export type SchoolProfileHighlight =
  components['schemas']['SchoolProfileHighlightDto']
export type SchoolIdentitySnapshot =
  components['schemas']['SchoolIdentitySnapshot']
export type SchoolAddressPartsSnapshot =
  components['schemas']['SchoolAddressPartsSnapshot']
export type SchoolSocialMediaSnapshot =
  components['schemas']['SchoolSocialMediaSnapshot']
export type SchoolAcademicSnapshot =
  components['schemas']['SchoolAcademicSnapshot']
export type SchoolAcademicGrade =
  components['schemas']['SchoolAcademicGradeSnapshot']
export type SchoolAcademicSubjectGroup =
  components['schemas']['SchoolAcademicSubjectGroupSnapshot']
export type SchoolAcademicSubject =
  components['schemas']['SchoolAcademicSubjectSnapshot']
export type SchoolAcademicExtracurricular =
  components['schemas']['SchoolAcademicExtracurricularSnapshot']
export type SchoolEmployeeSnapshot =
  components['schemas']['SchoolEmployeeSnapshot']
export type SchoolLeadershipMember =
  components['schemas']['SchoolLeadershipMemberDto']
export type SchoolStudentSnapshot =
  components['schemas']['SchoolStudentSnapshot']

export type PublicSearchResult =
  components['schemas']['PublicSearchResponseDto']
export type PublicSearchPageItem =
  components['schemas']['PublicSearchPageItemDto']
export type PublicNavItem = components['schemas']['PublicNavItemDto']

export interface LocalSearchHit {
  id: string
  title: string
  category: string
  to: string
}
