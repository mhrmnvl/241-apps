import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'
import { unwrapPage } from '@mts241alikhlash/web-shared/utils/service-client'
import { identityClient } from '../../../clients/identity'

const activePage = (page: number, limit: number) => ({
  params: { query: { page, limit, isActive: true } },
})

export const profileReferenceApi = {
  getReligions: () =>
    fetchAllPages((page, limit) =>
      unwrapPage(identityClient.GET('/religions', activePage(page, limit))),
    ),

  getBloodTypes: () =>
    fetchAllPages((page, limit) =>
      unwrapPage(identityClient.GET('/blood-types', activePage(page, limit))),
    ),
}
