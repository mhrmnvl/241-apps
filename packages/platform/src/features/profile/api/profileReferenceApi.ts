import type { ApiPaginatedResponse } from '@mts241alikhlash/web-shared/types/api'
import api from '@mts241alikhlash/web-shared/utils/api'
import { fetchAllPages } from '@mts241alikhlash/web-shared/utils/fetch-all-pages'

export interface ProfileReference {
  id: string
  name: string
  isActive: boolean
}

function loadActive(path: string): Promise<ProfileReference[]> {
  return fetchAllPages(async (page, limit) => {
    const response = await api.get<ApiPaginatedResponse<ProfileReference>>(
      path,
      { params: { page, limit, isActive: true } },
    )
    return response.data
  })
}

export const profileReferenceApi = {
  getReligions: () => loadActive('/religions'),
  getBloodTypes: () => loadActive('/blood-types'),
}
