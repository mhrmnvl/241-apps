import { ref } from 'vue'
import { describe, expect, it } from 'vitest'
import {
  PERMISSION_APP_LABELS,
  resolveAppLabel,
  translateModule,
  translatePermission,
  getPermissionOrder,
} from '../constants/permissionLabels'
import type { PermissionCatalogItem } from '../types'
import { usePermissionMatrix } from './usePermissionMatrix'

function makePermission(
  overrides: Partial<PermissionCatalogItem> = {},
): PermissionCatalogItem {
  return {
    id: 'perm-1',
    code: 'students.read',
    module: 'students',
    action: 'read',
    description: null,
    app: 'academic',
    createdAt: '2026-01-01T00:00:00Z',
    updatedAt: '2026-01-01T00:00:00Z',
    ...overrides,
  }
}

describe('permission labels and ordering', () => {
  it('covers all 13 Rust identity-service app buckets and falls back unknown apps to Sistem', () => {
    expect(PERMISSION_APP_LABELS).toHaveLength(13)
    expect(resolveAppLabel('exam')).toBe('Istiqra')
    expect(resolveAppLabel('employee')).toBe('Kepegawaian')
    expect(resolveAppLabel('finance')).toBe('Keuangan')
    expect(resolveAppLabel('correspondence')).toBe('Persuratan')
    expect(resolveAppLabel('counseling')).toBe('BK & Kesantrian')
    expect(resolveAppLabel('library')).toBe('Perpustakaan')
    expect(resolveAppLabel('future-unknown-app')).toBe('Sistem')
  })

  it('translates modules and actions cleanly with ordering read < create < update < delete < other', () => {
    expect(translateModule('students')).toBe('Siswa')
    expect(translateModule('some-unknown-module')).toBe('Some Unknown Module')
    expect(translatePermission('students.read')).toBe('Lihat')
    expect(translatePermission('students.custom', 'Kustom')).toBe('Kustom')
    expect(getPermissionOrder('a.read')).toBeLessThan(
      getPermissionOrder('a.create'),
    )
    expect(getPermissionOrder('a.create')).toBeLessThan(
      getPermissionOrder('a.update'),
    )
    expect(getPermissionOrder('a.update')).toBeLessThan(
      getPermissionOrder('a.delete'),
    )
    expect(getPermissionOrder('a.approve')).toBe(5)
  })
})

describe('usePermissionMatrix', () => {
  it('groups by app label then module, places Sistem last, and keeps unknown apps visible under Sistem', () => {
    const permissions = ref<PermissionCatalogItem[]>([
      makePermission({
        id: 'p-sys',
        code: 'roles.read',
        module: 'roles',
        app: 'platform',
      }),
      makePermission({
        id: 'p-unknown',
        code: 'mystery.read',
        module: 'mystery',
        app: 'unregistered-app',
      }),
      makePermission({
        id: 'p-lib',
        code: 'library-catalog.read',
        module: 'library-catalog',
        app: 'library',
      }),
      makePermission({
        id: 'p-stu',
        code: 'students.read',
        module: 'students',
        app: 'academic',
      }),
    ])
    const { filteredGroupedPermissions, expandedGroups } = usePermissionMatrix(
      permissions,
      ref([]),
    )

    const keys = Object.keys(filteredGroupedPermissions.value)
    expect(keys[0]).toBe('Akademik · Siswa')
    expect(keys).toContain('Perpustakaan · Katalog Perpustakaan')
    expect(keys).toContain('Sistem · Mystery')
    expect(keys[keys.length - 1]?.startsWith('Sistem')).toBe(true)
    expect(expandedGroups.value['Akademik · Siswa']).toBe(true)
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
        app: 'finance',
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

    searchQuery.value = 'students'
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
