import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { portalClient } from '@/shared/api/clients'
import type {
  HomepageResponse,
  HomepageSectionSetting,
  UpdateHomepageSectionInput,
} from '../types'

export const homepageApi = {
  getPublic: (): Promise<HomepageResponse> =>
    unwrap(portalClient.GET('/portal/public/homepage')),

  getSections: (): Promise<HomepageSectionSetting[]> =>
    unwrap(portalClient.GET('/portal/homepage/sections')),

  updateSection: (
    key: string,
    body: UpdateHomepageSectionInput,
  ): Promise<HomepageSectionSetting> =>
    unwrap(
      portalClient.PATCH('/portal/homepage/sections/{key}', {
        params: { path: { key } },
        body,
      }),
    ),
}
