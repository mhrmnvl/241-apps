import { identityClient, unwrap } from '@/shared/api/clients'
import type { PermissionCatalogItem, PermissionSyncResult } from '../types'

export const permissionsApi = {
  listPermissions: () =>
    unwrap<PermissionCatalogItem[]>(identityClient.GET('/permissions')),

  syncPermissions: () =>
    unwrap<PermissionSyncResult>(identityClient.POST('/permissions/sync')),
}
