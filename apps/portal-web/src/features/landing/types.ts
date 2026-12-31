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
export type SchoolProfileTitledText =
  components['schemas']['SchoolProfileTitledTextDto']
export type SchoolProfileOrganization =
  components['schemas']['SchoolProfileOrganizationDto']
export type SchoolProfileMilestone =
  components['schemas']['SchoolProfileMilestoneDto']
export type SchoolProfileDayActivity =
  components['schemas']['SchoolProfileDayActivityDto']
export type SchoolProfileLetter =
  components['schemas']['SchoolProfileLetterDto']
export type SchoolProfileFacility =
  components['schemas']['SchoolProfileFacilityDto']
export type SchoolProfileVideo = components['schemas']['SchoolProfileVideoDto']
export type SchoolProfileVisit = components['schemas']['SchoolProfileVisitDto']
export type SchoolProfileSafetyGuides =
  components['schemas']['SchoolProfileSafetyGuidesDto']
export type ExtracurricularSchedule =
  components['schemas']['SchoolAcademicScheduleSnapshot']
export type UniformDay = components['schemas']['SchoolProfileUniformDto']
export type SchoolProfileStructure =
  components['schemas']['SchoolProfileStructureDto']
export type SchoolProfileDownload =
  components['schemas']['SchoolProfileDownloadDto']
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

export type SchoolAchievement =
  components['schemas']['SchoolAcademicAchievementSnapshot']
export type ClassTimetable =
  components['schemas']['SchoolAcademicTimetableSnapshot']
export type AcademicCalendarEntry =
  components['schemas']['SchoolAcademicCalendarEntrySnapshot']
export type SchoolDay = components['schemas']['SchoolAcademicDay']
export type LessonSlot = ClassTimetable['days'][number]['slots'][number]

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
export type StoryKind = components['schemas']['StoryKind']
export type WorkKind = components['schemas']['WorkKind']
type StoryPage = components['schemas']['KindListResponse_StoryDto_StoryKind']
type WorkPage = components['schemas']['KindListResponse_WorkDto_WorkKind']
export type StoryItem = StoryPage['data'][number]
export type WorkItem = WorkPage['data'][number]
export type EmployeeMessage = components['schemas']['EmployeeMessageDto']
export type EmployeeGroup = components['schemas']['EmployeeGroup']
export type PublicAdmission = components['schemas']['PublicAdmissionDto']
export type AdmissionWave = components['schemas']['AdmissionWave']
export type AdmissionDocument = components['schemas']['AdmissionDocument']
export type LibraryTitle = components['schemas']['LibraryTitle']
