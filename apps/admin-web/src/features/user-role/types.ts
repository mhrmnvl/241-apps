import type { components } from '@mts241alikhlash/identity-api'

export type UserAccount = components['schemas']['UserWithRolesDto']
export type UpdatedUser = components['schemas']['UserPublicResponseDto']
export type UpdateUserPayload = components['schemas']['UpdateUserDto']
export type UserSession = components['schemas']['AuthSessionResponseDto']
export type RoleSummary =
  components['schemas']['RoleWithPermissionsResponseDto']

export interface ListUsersQuery {
  page?: number
  limit?: number
  roleCode?: string
  search?: string
}
