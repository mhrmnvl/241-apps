import { type Ref, computed, ref, watch } from 'vue'
import type { PermissionCatalogItem } from '../types'

export interface AppBucketOption {
  key: string
  label: string
  total: number
  selected: number
}

const groupKeyOf = (permission: PermissionCatalogItem) =>
  `${permission.appLabel} · ${permission.moduleLabel}`

export function usePermissionMatrix(
  permissions: Ref<PermissionCatalogItem[]>,
  permissionIds: Ref<string[]>,
) {
  const expandedGroups = ref<Record<string, boolean>>({})
  const searchQuery = ref('')
  const selectedApp = ref<string>('ALL')

  watch(
    permissions,
    (newPerms) => {
      if (newPerms.length === 0) return
      const groups: Record<string, boolean> = {}
      for (const perm of newPerms) {
        const key = groupKeyOf(perm)
        groups[key] = expandedGroups.value[key] ?? true
      }
      expandedGroups.value = groups
    },
    { immediate: true },
  )

  const appBuckets = computed<AppBucketOption[]>(() => {
    const buckets = new Map<string, AppBucketOption>()
    for (const { id, app, appLabel } of permissions.value) {
      const bucket = buckets.get(app) ?? {
        key: app,
        label: appLabel,
        total: 0,
        selected: 0,
      }
      bucket.total += 1
      if (permissionIds.value.includes(id)) bucket.selected += 1
      buckets.set(app, bucket)
    }
    return [...buckets.values()]
  })

  function toggleGroup(groupKey: string) {
    expandedGroups.value[groupKey] = !expandedGroups.value[groupKey]
  }

  const filteredGroupedPermissions = computed(() => {
    const query = searchQuery.value.toLowerCase().trim()
    const groups: Record<string, PermissionCatalogItem[]> = {}

    for (const perm of permissions.value) {
      if (selectedApp.value !== 'ALL' && perm.app !== selectedApp.value)
        continue
      const key = groupKeyOf(perm)
      const text = `${key} ${perm.module} ${perm.code} ${perm.description ?? ''}`
      if (!text.toLowerCase().includes(query)) continue
      groups[key] ??= []
      groups[key].push(perm)
    }
    return groups
  })

  const totalFilteredPermissionsCount = computed(
    () => Object.values(filteredGroupedPermissions.value).flat().length,
  )

  function isAllModuleSelected(modulePerms: PermissionCatalogItem[]): boolean {
    if (modulePerms.length === 0) return false
    return modulePerms.every((p) => permissionIds.value.includes(p.id))
  }

  function isSomeModuleSelected(modulePerms: PermissionCatalogItem[]): boolean {
    const selected = modulePerms.filter((p) =>
      permissionIds.value.includes(p.id),
    )
    return selected.length > 0 && selected.length < modulePerms.length
  }

  function toggleModuleAll(
    modulePerms: PermissionCatalogItem[],
    checked: boolean | 'indeterminate',
  ) {
    const moduleIds = modulePerms.map((p) => p.id)
    permissionIds.value =
      checked === true
        ? [...new Set([...permissionIds.value, ...moduleIds])]
        : permissionIds.value.filter((id) => !moduleIds.includes(id))
  }

  function togglePermission(id: string) {
    const index = permissionIds.value.indexOf(id)
    permissionIds.value =
      index > -1
        ? permissionIds.value.filter((item) => item !== id)
        : [...permissionIds.value, id]
  }

  function selectAll() {
    if (searchQuery.value || selectedApp.value !== 'ALL') {
      const filteredIds = Object.values(filteredGroupedPermissions.value)
        .flat()
        .map((p) => p.id)
      permissionIds.value = [
        ...new Set([...permissionIds.value, ...filteredIds]),
      ]
      return
    }
    permissionIds.value = permissions.value.map((p) => p.id)
  }

  function deselectAll() {
    if (searchQuery.value || selectedApp.value !== 'ALL') {
      const filteredIds = Object.values(filteredGroupedPermissions.value)
        .flat()
        .map((p) => p.id)
      permissionIds.value = permissionIds.value.filter(
        (id) => !filteredIds.includes(id),
      )
      return
    }
    permissionIds.value = []
  }

  return {
    expandedGroups,
    searchQuery,
    selectedApp,
    appBuckets,
    filteredGroupedPermissions,
    totalFilteredPermissionsCount,
    toggleGroup,
    isAllModuleSelected,
    isSomeModuleSelected,
    toggleModuleAll,
    togglePermission,
    selectAll,
    deselectAll,
  }
}
