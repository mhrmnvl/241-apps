import { identityClient, unwrap, unwrapPage } from '@/shared/api/clients'
import type {
  ListUsersQuery,
  RoleSummary,
  UpdatedUser,
  UpdateUserPayload,
  UserAccount,
  UserSession,
} from '../types'

export const userRoleApi = {
  listUsers: (query?: ListUsersQuery) =>
    unwrapPage<UserAccount>(
      identityClient.GET('/users', {
        params: { query },
      }),
    ),

  getUserById: (id: string) =>
    unwrap<UserAccount>(
      identityClient.GET('/users/{id}', {
        params: { path: { id } },
      }),
    ),

  updateUser: (id: string, body: UpdateUserPayload) =>
    unwrap<UpdatedUser>(
      identityClient.PATCH('/users/{id}', {
        params: { path: { id } },
        body,
      }),
    ),

  unlockUser: (id: string) =>
    unwrap<void>(
      identityClient.POST('/users/{id}/unlock', {
        params: { path: { id } },
      }),
    ),

  listSessions: (userId: string) =>
    unwrap<UserSession[]>(
      identityClient.GET('/sessions/users/{userId}', {
        params: { path: { userId } },
      }),
    ),

  revokeSessions: (userId: string) =>
    unwrap<void>(
      identityClient.POST('/sessions/users/{userId}/revoke-all', {
        params: { path: { userId } },
      }),
    ),

  listRoles: () => unwrap<RoleSummary[]>(identityClient.GET('/roles')),

  assignRole: (roleId: string, userId: string) =>
    unwrap<void>(
      identityClient.POST('/roles/{id}/assign', {
        params: { path: { id: roleId } },
        body: { userId },
      }),
    ),

  unassignRole: (roleId: string, userId: string) =>
    unwrap<void>(
      identityClient.DELETE('/roles/{id}/users/{userId}', {
        params: { path: { id: roleId, userId } },
      }),
    ),
}
