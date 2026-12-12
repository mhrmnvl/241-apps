import { identityClient, inventoryClient, unwrap } from '@/shared/api/clients'
import type {
  CreateRolePayload,
  PermissionCatalogItem,
  Role,
  RoleUsage,
  UpdateRolePayload,
} from '../types'

export const rolesApi = {
  listRoles: () => unwrap<Role[]>(identityClient.GET('/roles')),

  getRoleById: (id: string) =>
    unwrap<Role>(
      identityClient.GET('/roles/{id}', {
        params: { path: { id } },
      }),
    ),

  createRole: (body: CreateRolePayload) =>
    unwrap<Role>(identityClient.POST('/roles', { body })),

  updateRole: (id: string, body: UpdateRolePayload) =>
    unwrap<Role>(
      identityClient.PATCH('/roles/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  deleteRole: (id: string) =>
    unwrap<void>(
      identityClient.DELETE('/roles/{id}', {
        params: { path: { id } },
      }),
    ),

  listPermissions: () =>
    unwrap<PermissionCatalogItem[]>(identityClient.GET('/permissions')),

  getRoleUsage: () =>
    unwrap<RoleUsage[]>(inventoryClient.GET('/inventory/workflows/role-usage')),
}
