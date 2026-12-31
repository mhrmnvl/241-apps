import {
  unwrap,
  unwrapPage,
} from '@mts241alikhlash/web-shared/utils/service-client'
import { portalClient } from '@/shared/api/clients'
import type {
  EmployeeMessage,
  LibraryTitle,
  PublicAdmission,
  PublicSchoolProfile,
  PublicSearchResult,
  StoryKind,
  WorkKind,
} from '../types'

export const landingApi = {
  getSchoolProfile: (): Promise<PublicSchoolProfile> =>
    unwrap(portalClient.GET('/portal/public/school-profile')),

  search: (q: string): Promise<PublicSearchResult> =>
    unwrap(
      portalClient.GET('/portal/public/search', {
        params: { query: { search: q } },
      }),
    ),

  getEmployeeMessages: (): Promise<EmployeeMessage[]> =>
    unwrap(portalClient.GET('/portal/public/employee-messages')),

  getAdmission: (): Promise<PublicAdmission> =>
    unwrap(portalClient.GET('/portal/public/admission')),

  getLibraryTitles: (): Promise<LibraryTitle[]> =>
    unwrap(portalClient.GET('/portal/public/library-titles')),

  getStories: (kind: StoryKind, page: number) =>
    unwrapPage(
      portalClient.GET('/portal/public/stories', {
        params: { query: { kind, page, limit: 1 } },
      }),
    ),

  getWorks: (kind: WorkKind, page: number) =>
    unwrapPage(
      portalClient.GET('/portal/public/works', {
        params: { query: { kind, page, limit: 1 } },
      }),
    ),
}
