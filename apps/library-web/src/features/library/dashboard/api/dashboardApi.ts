import { unwrap } from '@mts241alikhlash/web-shared/utils/service-client'
import { libraryClient } from '@/shared/api/clients'

export const dashboardApi = {
  getSummary: () => unwrap(libraryClient.GET('/library/dashboard')),
}
