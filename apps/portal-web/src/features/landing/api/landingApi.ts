import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { portalClient } from '@/shared/api/clients'
import type { PublicSchoolProfile, PublicSearchResult } from '../types'

export const landingApi = {
  getSchoolProfile: (): Promise<PublicSchoolProfile> =>
    unwrap(portalClient.GET('/portal/public/school-profile')),

  search: (q: string): Promise<PublicSearchResult> =>
    unwrap(
      portalClient.GET('/portal/public/search', {
        params: { query: { search: q } },
      }),
    ),
}
