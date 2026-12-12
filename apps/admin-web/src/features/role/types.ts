import type { components as IdentityComponents } from '@mts241alikhlash/identity-api'
import type { components as InventoryComponents } from '@mts241alikhlash/inventory-api'

export type Role =
  IdentityComponents['schemas']['RoleWithPermissionsResponseDto']
export type RolePermission =
  IdentityComponents['schemas']['RolePermissionResponseDto']
export type PermissionCatalogItem =
  IdentityComponents['schemas']['PermissionCatalogItemResponseDto']
export type CreateRolePayload = IdentityComponents['schemas']['CreateRoleDto']
export type UpdateRolePayload = IdentityComponents['schemas']['UpdateRoleDto']
export type RoleUsage = InventoryComponents['schemas']['RoleUsageDto']
