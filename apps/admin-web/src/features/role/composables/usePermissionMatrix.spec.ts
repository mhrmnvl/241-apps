import { ref } from 'vue'
import { describe, expect, it } from 'vitest'
import type { PermissionCatalogItem } from '../types'
import { usePermissionMatrix } from './usePermissionMatrix'

function makePermission(
  overrides: Partial<PermissionCatalogItem> = {},
): PermissionCatalogItem {
  return {
    id: 'perm-1',
    code: 'students.read',
    module: 'students',
    moduleLabel: 'Siswa',
    action: 'read',
    actionLabel: 'Lihat',
    description: null,
    app: 'academic',
    appLabel: 'Akademik',
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    ...overrides,
  }
}

describe('usePermissionMatrix', () => {
  it('groups by the names and in the order that the server sends', () => {
    const permissions = ref<PermissionCatalogItem[]>([
      makePermission({ id: 'p-stu' }),
      makePermission({
        id: 'p-lib',
        app: 'library',
        appLabel: 'Perpustakaan',
        moduleLabel: 'Katalog Perpustakaan',
      }),
      makePermission({
        id: 'p-sys',
        app: 'platform',
        appLabel: 'Sistem',
        moduleLabel: 'Role',
      }),
    ])
    const { filteredGroupedPermissions, expandedGroups, appBuckets } =
      usePermissionMatrix(permissions, ref(['p-lib']))

    expect(Object.keys(filteredGroupedPermissions.value)).toEqual([
      'Akademik · Siswa',
      'Perpustakaan · Katalog Perpustakaan',
      'Sistem · Role',
    ])
    expect(expandedGroups.value['Akademik · Siswa']).toBe(true)
    expect(appBuckets.value[1]).toEqual({
      key: 'library',
      label: 'Perpustakaan',
      total: 1,
      selected: 1,
    })
  })

  it('filters by selected app tab and search query, scoping selectAll and deselectAll to filtered permissions', () => {
    const permissions = ref<PermissionCatalogItem[]>([
      makePermission({
        id: 'p1',
        code: 'students.read',
        module: 'students',
        app: 'academic',
      }),
      makePermission({
        id: 'p2',
        code: 'finance-bills.read',
        module: 'finance-bills',
        moduleLabel: 'Tagihan Siswa',
        app: 'finance',
        appLabel: 'Keuangan',
      }),
    ])
    const permissionIds = ref<string[]>([])
    const { selectedApp, searchQuery, selectAll, deselectAll } =
      usePermissionMatrix(permissions, permissionIds)

    selectedApp.value = 'finance'
    selectAll()
    expect(permissionIds.value).toEqual(['p2'])

    selectedApp.value = 'ALL'
    selectAll()
    expect(permissionIds.value).toEqual(['p1', 'p2'])

    searchQuery.value = 'akademik'
    deselectAll()
    expect(permissionIds.value).toEqual(['p2'])
  })

  it('toggles module all and computes all/some selection states', () => {
    const modulePerms = [
      makePermission({ id: 'p1', code: 'students.read' }),
      makePermission({ id: 'p2', code: 'students.create' }),
    ]
    const permissionIds = ref<string[]>([])
    const {
      togglePermission,
      toggleModuleAll,
      isAllModuleSelected,
      isSomeModuleSelected,
    } = usePermissionMatrix(ref(modulePerms), permissionIds)

    togglePermission('p1')
    expect(isSomeModuleSelected(modulePerms)).toBe(true)
    expect(isAllModuleSelected(modulePerms)).toBe(false)

    toggleModuleAll(modulePerms, true)
    expect(isAllModuleSelected(modulePerms)).toBe(true)
    expect(isSomeModuleSelected(modulePerms)).toBe(false)
  })
})
