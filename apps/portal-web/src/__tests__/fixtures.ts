import type { AuthUser } from '@mts241alikhlash/platform/auth'

export function makeTestUser(permissions: string[]): AuthUser {
  return {
    id: 'user-1',
    identifier: 'editor@mts241.sch.id',
    name: 'Editor Portal',
    isActive: true,
    roles: [],
    permissions,
  }
}
